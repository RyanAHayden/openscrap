//! Downloads the file of a newer release that fits this copy of openscrap, and checks it.
//!
//! It waits for the network, so the app calls it from a thread of its own. Which copy gets which
//! file, and what is checked, is in `research/updates.md`.

use std::fmt;
use std::fs::{File, OpenOptions, TryLockError};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;

use sha2::{Digest, Sha256};

use super::{Release, ReleaseFile, UpdateError, agent, answered, broken, failure};

/// The file of a release that holds the SHA-256 of each of the others.
pub const SUMS: &str = "SHA256SUMS.txt";
/// The most bytes of it that are read.
const LARGEST_SUMS: u64 = 64 * 1024;
/// Set while the packaging scripts build a download. Any other build is one from source, which its
/// owner updates.
const PACKAGED: bool = option_env!("OPENSCRAP_PACKAGED").is_some();
/// What the names of all downloads start with.
const START: &str = "openscrap-";

/// The files of a release that hold openscrap. A copy is updated with the kind it came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Package {
    WindowsInstaller,
    WindowsZip,
    LinuxArchive,
}

impl Package {
    /// The one that updates the copy that runs. None on a Mac, and for a build from source.
    pub fn of_this_copy() -> Option<Package> {
        let program = std::env::current_exe().ok()?;
        let installed = installed_folder();
        Package::of(PACKAGED, std::env::consts::OS, program.parent()?, installed.as_deref())
    }

    /// The one for a copy in `folder` on the system `os`. `installed` is where the Windows installer
    /// says that it put openscrap: an unpacked copy may be used beside an installed one.
    pub fn of(
        packaged: bool,
        os: &str,
        folder: &Path,
        installed: Option<&Path>,
    ) -> Option<Package> {
        match os {
            _ if !packaged => None,
            "windows" if installed.is_some_and(|it| is_same_folder(it, folder)) => {
                Some(Package::WindowsInstaller)
            }
            "windows" => Some(Package::WindowsZip),
            "linux" => Some(Package::LinuxArchive),
            _ => None,
        }
    }

    /// Its name in the release of this version, as .github/workflows/release.yml publishes it.
    pub fn file_name(self, version: &str) -> String {
        let end = match self {
            Package::WindowsInstaller => "windows-x64-setup.exe",
            Package::WindowsZip => "windows-x64.zip",
            Package::LinuxArchive => "linux-x64.tar.gz",
        };
        format!("{START}{version}-{end}")
    }
}

/// Why a release was not downloaded. No part of its file is kept.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DownloadError {
    /// GitHub did not give the file, or not all of it.
    GitHub(UpdateError),
    /// The release has no file with this name.
    Missing(String),
    /// What came is not the file that the release's SHA-256 is of.
    Wrong,
    /// Another openscrap is downloading now.
    Underway,
    /// The file cannot be kept on this computer.
    Disk(String),
}

impl fmt::Display for DownloadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DownloadError::GitHub(why) => why.fmt(f),
            DownloadError::Missing(name) => write!(f, "The release has no {name}."),
            DownloadError::Wrong => f.write_str("The download is damaged."),
            DownloadError::Underway => f.write_str("Another openscrap is downloading it."),
            DownloadError::Disk(why) => write!(f, "The download cannot be saved: {why}"),
        }
    }
}

impl std::error::Error for DownloadError {}

impl From<UpdateError> for DownloadError {
    fn from(why: UpdateError) -> DownloadError {
        DownloadError::GitHub(why)
    }
}

impl From<io::Error> for DownloadError {
    fn from(why: io::Error) -> DownloadError {
        DownloadError::Disk(why.to_string())
    }
}

/// Downloads releases to a folder.
#[derive(Debug, Clone)]
pub struct Downloads {
    /// openscrap's own: older downloads in it are deleted.
    pub folder: PathBuf,
    /// The longest wait for the next bytes. The whole file may take longer.
    pub patience: Duration,
}

impl Downloads {
    /// To openscrap's folder in the user's cache. None when the user has no such folder.
    pub fn in_cache() -> Option<Downloads> {
        let folder = cache_folder()?.join(crate::NAME).join("updates");
        Some(Downloads { folder, patience: Duration::from_secs(30) })
    }

    /// Downloads this file of the release and gives its place, once it is known to be right. One
    /// that is already there and right is not downloaded again.
    pub fn fetch(&self, release: &Release, package: Package) -> Result<PathBuf, DownloadError> {
        let name = package.file_name(&release.version);
        let file = named(release, &name)?;
        let sums = named(release, SUMS)?;

        std::fs::create_dir_all(&self.folder)?;
        // Held to the end, so that two openscraps never write the same file.
        let lock = OpenOptions::new()
            .create(true)
            .write(true)
            .truncate(false)
            .open(self.folder.join("lock"))?;
        lock.try_lock().map_err(|why| match why {
            TryLockError::WouldBlock => DownloadError::Underway,
            TryLockError::Error(why) => why.into(),
        })?;

        let expected = self.expected(sums, &name)?;
        self.delete_all_but(&name)?;
        let place = self.folder.join(&name);
        if place.exists() {
            if sum(&place)? == expected {
                return Ok(place);
            }
            std::fs::remove_file(&place)?;
        }

        // Only a file that is right ever gets the real name.
        let part = self.folder.join(format!("{name}.part"));
        let done = self.download(file, &expected, &part).and_then(|()| {
            std::fs::rename(&part, &place)?;
            Ok(place)
        });
        if done.is_err() {
            let _ = std::fs::remove_file(&part);
        }
        done
    }

    /// The SHA-256 that the release gives for the file with this name.
    fn expected(&self, sums: &ReleaseFile, name: &str) -> Result<[u8; 32], DownloadError> {
        let mut answer = self.open(&sums.address)?;
        let text = answer
            .body_mut()
            .with_config()
            .limit(LARGEST_SUMS)
            .read_to_string()
            .map_err(failure)?;
        // As sha256sum writes them: the sum, a space, a space or a star, the name.
        let sum = text.lines().find_map(|line| {
            let (sum, file) = line.split_once(' ')?;
            (file.strip_prefix([' ', '*'])? == name).then_some(sum)
        });
        let sum = sum.and_then(bytes);
        Ok(sum.ok_or_else(|| broken(&format!("{SUMS} has no SHA-256 of {name}")))?)
    }

    fn download(
        &self,
        file: &ReleaseFile,
        expected: &[u8; 32],
        to: &Path,
    ) -> Result<(), DownloadError> {
        let mut answer = self.open(&file.address)?;
        let mut from = answer.body_mut().as_reader();
        let mut out = File::create(to)?;
        let mut sum = Sha256::new();
        let mut size = 0;
        let mut piece = vec![0; 64 * 1024];
        loop {
            let length = match from.read(&mut piece) {
                Ok(0) => break,
                Ok(length) => length,
                Err(why) => return Err(failure(why.into()).into()),
            };
            size += length as u64;
            // No answer fills the disk.
            if size > file.size {
                return Err(DownloadError::Wrong);
            }
            sum.update(&piece[..length]);
            out.write_all(&piece[..length])?;
        }
        if sum.finalize()[..] != expected[..] {
            return Err(DownloadError::Wrong);
        }
        // All of it is on the disk before it gets its real name, even if the computer stops now.
        out.sync_all()?;
        Ok(())
    }

    fn open(&self, address: &str) -> Result<ureq::http::Response<ureq::Body>, UpdateError> {
        let agent: ureq::Agent = agent()
            // GitHub sends on to another server. That one must be as safe as the first.
            .https_only(address.starts_with("https:"))
            .timeout_resolve(Some(self.patience))
            .timeout_connect(Some(self.patience))
            .timeout_per_read(Some(self.patience))
            .build()
            .into();
        answered(agent.get(address).call())
    }

    /// Deletes downloads of other versions, and what a crash left of one.
    fn delete_all_but(&self, name: &str) -> io::Result<()> {
        for entry in std::fs::read_dir(&self.folder)? {
            let entry = entry?;
            let found = entry.file_name();
            if found != name && found.to_string_lossy().starts_with(START) {
                // One that is in use stays until the next time.
                let _ = std::fs::remove_file(entry.path());
            }
        }
        Ok(())
    }
}

fn named<'a>(release: &'a Release, name: &str) -> Result<&'a ReleaseFile, DownloadError> {
    let found = release.files.iter().find(|file| file.name == name);
    found.ok_or_else(|| DownloadError::Missing(name.to_string()))
}

fn sum(file: &Path) -> io::Result<[u8; 32]> {
    let mut file = File::open(file)?;
    let mut sum = Sha256::new();
    let mut piece = vec![0; 64 * 1024];
    loop {
        match file.read(&mut piece)? {
            0 => return Ok(sum.finalize().into()),
            length => sum.update(&piece[..length]),
        }
    }
}

/// The bytes of a SHA-256 written as 64 hexadecimal digits.
fn bytes(sum: &str) -> Option<[u8; 32]> {
    if sum.len() != 64 || !sum.bytes().all(|digit| digit.is_ascii_hexdigit()) {
        return None;
    }
    let mut bytes = [0; 32];
    for (at, byte) in bytes.iter_mut().enumerate() {
        *byte = u8::from_str_radix(&sum[2 * at..2 * at + 2], 16).ok()?;
    }
    Some(bytes)
}

/// Whether both are the same folder on the disk, however each is written.
fn is_same_folder(one: &Path, other: &Path) -> bool {
    matches!((one.canonicalize(), other.canonicalize()), (Ok(one), Ok(other)) if one == other)
}

/// Where the Windows installer put openscrap, by its entry in Windows' list of installed programs.
/// tools/windows_installer.nsi writes it.
#[cfg(windows)]
fn installed_folder() -> Option<PathBuf> {
    let entry = r"Software\Microsoft\Windows\CurrentVersion\Uninstall\openscrap";
    let entry = windows_registry::CURRENT_USER.open(entry).ok()?;
    Some(entry.get_string("InstallLocation").ok()?.into())
}

#[cfg(not(windows))]
fn installed_folder() -> Option<PathBuf> {
    None
}

/// The folder where programs keep what they can get again, for this user.
fn cache_folder() -> Option<PathBuf> {
    let set = |name| {
        let folder = std::env::var_os(name).map(PathBuf::from);
        folder.filter(|folder| folder.is_absolute())
    };
    if cfg!(windows) {
        set("LOCALAPPDATA")
    } else {
        set("XDG_CACHE_HOME").or_else(|| Some(set("HOME")?.join(".cache")))
    }
}
