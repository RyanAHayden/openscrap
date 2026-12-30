//! Downloading a newer openscrap, from a server of the test's own: nothing here asks the real GitHub.

use std::collections::HashMap;
use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, channel};
use std::time::{Duration, Instant};

use openscrap::update::download::{DownloadError, Downloads, Package, SUMS};
use openscrap::update::{Release, ReleaseFile, UpdateError};
use sha2::{Digest, Sha256};

const ALL: [Package; 3] = [Package::WindowsInstaller, Package::WindowsZip, Package::LinuxArchive];

/// A folder of the test's own, deleted at its end.
struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Folder {
        let name = format!("openscrap-update-{name}-{}", std::process::id());
        let folder = Folder(std::env::temp_dir().join(name));
        let _ = std::fs::remove_dir_all(&folder.0);
        std::fs::create_dir_all(&folder.0).unwrap();
        folder
    }

    fn downloads(&self) -> Downloads {
        Downloads { folder: self.0.join("updates"), patience: Duration::from_secs(30) }
    }

    /// What is in the downloads' folder, but for the lock.
    fn kept(&self) -> Vec<String> {
        let found = std::fs::read_dir(self.0.join("updates")).unwrap();
        let names = found.map(|it| it.unwrap().file_name().into_string().unwrap());
        let mut names: Vec<String> = names.filter(|name| name != "lock").collect();
        names.sort();
        names
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// How the server sends a file.
#[derive(Clone)]
enum Sent {
    Whole(Vec<u8>),
    /// The line is closed before all that was announced has come.
    CutOff(Vec<u8>),
    /// Closed early too, but the length was never announced.
    CutOffUnannounced(Vec<u8>),
    /// The line stays open, and nothing more comes.
    Stuck(Vec<u8>),
    Status(&'static str),
}

/// A stand-in for GitHub with one release, and which files it was asked for.
struct GitHub {
    release: Release,
    asked: Receiver<String>,
}

impl GitHub {
    fn new(version: &str, files: Vec<(String, Sent)>) -> GitHub {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let sizes = files.iter().map(|(name, sent)| {
            let size = match sent {
                Sent::Whole(all) => all.len(),
                _ => program(version).len(),
            };
            ReleaseFile {
                name: name.clone(),
                address: format!("http://{address}/{name}"),
                size: size as u64,
            }
        });
        let release = Release {
            version: version.into(),
            notes: String::new(),
            page: String::new(),
            files: sizes.collect(),
        };
        let files: HashMap<String, Sent> = files.into_iter().collect();
        let (tell, asked) = channel();
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                let (tell, files) = (tell.clone(), files.clone());
                std::thread::spawn(move || {
                    let stream = stream.unwrap();
                    let lines = BufReader::new(stream.try_clone().unwrap()).lines();
                    let question: Vec<String> =
                        lines.map_while(Result::ok).take_while(|line| !line.is_empty()).collect();
                    let name = question[0].split(' ').nth(1).unwrap()[1..].to_string();
                    let sent = files[&name].clone();
                    let _ = tell.send(name);
                    send(stream, sent);
                });
            }
        });
        GitHub { release, asked }
    }

    /// A release with every file whole and right.
    fn good(version: &str) -> GitHub {
        GitHub::with(version, Package::LinuxArchive, Sent::Whole(program(version)))
    }

    /// The same, but the file of this package is sent so. The sums are of the right files.
    fn with(version: &str, package: Package, sent: Sent) -> GitHub {
        let mut files: Vec<(String, Sent)> =
            ALL.iter().map(|it| (it.file_name(version), Sent::Whole(program(version)))).collect();
        files.push((SUMS.into(), Sent::Whole(sums(version).into_bytes())));
        files.iter_mut().find(|(name, _)| *name == package.file_name(version)).unwrap().1 = sent;
        GitHub::new(version, files)
    }

    fn asked(&self) -> Vec<String> {
        self.asked.try_iter().collect()
    }
}

fn send(mut stream: TcpStream, sent: Sent) {
    let mut say = |head: String, body: &[u8]| {
        let _ = stream.write_all(format!("HTTP/1.1 {head}Connection: close\r\n\r\n").as_bytes());
        let _ = stream.write_all(body);
    };
    match sent {
        Sent::Whole(all) => say(format!("200 OK\r\nContent-Length: {}\r\n", all.len()), &all),
        Sent::CutOff(part) => {
            say(format!("200 OK\r\nContent-Length: {}\r\n", part.len() + 1000), &part);
        }
        Sent::CutOffUnannounced(part) => say("200 OK\r\n".into(), &part),
        Sent::Stuck(part) => {
            say(format!("200 OK\r\nContent-Length: {}\r\n", part.len() + 1000), &part);
            // Until the one who asks hangs up.
            let _ = BufReader::new(stream).read_line(&mut String::new());
        }
        Sent::Status(status) => say(format!("{status}\r\nContent-Length: 0\r\n"), &[]),
    }
}

/// What stands for openscrap of this version: more than is read at once.
fn program(version: &str) -> Vec<u8> {
    version.bytes().cycle().take(200_000).collect()
}

/// As sha256sum writes them in the release workflow.
fn sums(version: &str) -> String {
    let sum: String =
        Sha256::digest(program(version)).iter().map(|byte| format!("{byte:02x}")).collect();
    ALL.iter().map(|it| format!("{sum}  {}\n", it.file_name(version))).collect()
}

#[test]
fn each_kind_of_copy_gets_its_own_file() {
    let folder = Folder::new("kinds");
    let (installed, unpacked) = (folder.0.join("installed"), folder.0.join("unpacked"));
    std::fs::create_dir_all(&installed).unwrap();
    std::fs::create_dir_all(&unpacked).unwrap();
    let of = |os, at: &Path, installed| Package::of(true, os, at, installed);

    assert_eq!(of("windows", &installed, Some(&installed)), Some(Package::WindowsInstaller));
    // The same folder, written in another way.
    let other = unpacked.join("..").join("installed");
    assert_eq!(of("windows", &installed, Some(&other)), Some(Package::WindowsInstaller));
    assert_eq!(of("windows", &unpacked, None), Some(Package::WindowsZip));
    // An unpacked copy beside an installed one, and an entry whose folder is gone.
    assert_eq!(of("windows", &unpacked, Some(&installed)), Some(Package::WindowsZip));
    let gone = folder.0.join("gone");
    assert_eq!(of("windows", &unpacked, Some(&gone)), Some(Package::WindowsZip));
    assert_eq!(of("linux", &unpacked, None), Some(Package::LinuxArchive));
    assert_eq!(of("macos", &unpacked, None), None);
}

#[test]
fn a_build_from_source_gets_no_file() {
    let here = std::env::temp_dir();
    for os in ["windows", "linux", "macos"] {
        assert_eq!(Package::of(false, os, &here, Some(&here)), None, "{os}");
    }
    // This test is one.
    assert_eq!(Package::of_this_copy(), None);
}

#[test]
fn the_right_file_is_downloaded_and_kept() {
    let folder = Folder::new("good");
    for package in ALL {
        let github = GitHub::good("0.3.0");
        let name = package.file_name("0.3.0");
        let place = folder.downloads().fetch(&github.release, package).unwrap();
        assert_eq!(place, folder.0.join("updates").join(&name));
        assert_eq!(std::fs::read(place).unwrap(), program("0.3.0"));
        assert_eq!(github.asked(), [SUMS.to_string(), name.clone()]);
        assert_eq!(folder.kept(), [name]);
    }
}

#[test]
fn a_wrong_file_is_deleted() {
    let mut changed = program("0.3.0");
    changed[150_000] ^= 1;
    let mut longer = program("0.3.0");
    longer.extend([0; 100_000]);
    for wrong in [changed, longer, Vec::new()] {
        let folder = Folder::new("wrong");
        let mut github = GitHub::with("0.3.0", Package::LinuxArchive, Sent::Whole(wrong.clone()));
        for file in &mut github.release.files {
            file.size = file.size.min(200_000);
        }
        let done = folder.downloads().fetch(&github.release, Package::LinuxArchive);
        assert_eq!(done, Err(DownloadError::Wrong), "{} bytes", wrong.len());
        assert!(folder.kept().is_empty(), "{:?}", folder.kept());
    }
}

#[test]
fn a_file_that_is_cut_off_is_deleted() {
    let part = program("0.3.0")[..120_000].to_vec();
    for sent in [Sent::CutOff(part.clone()), Sent::CutOffUnannounced(part)] {
        let folder = Folder::new("cut-off");
        let github = GitHub::with("0.3.0", Package::WindowsZip, sent);
        assert!(folder.downloads().fetch(&github.release, Package::WindowsZip).is_err());
        assert!(folder.kept().is_empty(), "{:?}", folder.kept());
    }
}

#[test]
fn a_download_that_stops_coming_is_given_up() {
    let folder = Folder::new("stuck");
    let part = program("0.3.0")[..120_000].to_vec();
    let github = GitHub::with("0.3.0", Package::LinuxArchive, Sent::Stuck(part));
    let mut downloads = folder.downloads();
    // Long enough for a computer under load to get the sums.
    downloads.patience = Duration::from_secs(3);
    let start = Instant::now();
    let done = downloads.fetch(&github.release, Package::LinuxArchive);
    assert_eq!(done, Err(DownloadError::GitHub(UpdateError::Offline)));
    assert!(start.elapsed() < Duration::from_secs(25), "{:?}", start.elapsed());
    assert!(folder.kept().is_empty(), "{:?}", folder.kept());
}

#[test]
fn a_file_without_its_sha_256_is_not_downloaded() {
    let name = Package::LinuxArchive.file_name("0.3.0");
    let right = sums("0.3.0");
    let others = right.lines().filter(|line| !line.ends_with(&name)).collect::<Vec<_>>().join("\n");
    let short = format!("abc123  {name}\n");
    let longer_name = format!("{}  not-{name}\n", &right[..64]);
    for sums in [others, short, longer_name, String::new()] {
        let folder = Folder::new("no-sum");
        let files = vec![
            (name.clone(), Sent::Whole(program("0.3.0"))),
            (SUMS.to_string(), Sent::Whole(sums.clone().into_bytes())),
        ];
        let github = GitHub::new("0.3.0", files);
        let done = folder.downloads().fetch(&github.release, Package::LinuxArchive);
        assert!(
            matches!(done, Err(DownloadError::GitHub(UpdateError::Broken(_)))),
            "{sums}: {done:?}"
        );
        assert_eq!(github.asked(), [SUMS]);
        assert!(folder.kept().is_empty(), "{:?}", folder.kept());
    }
}

#[test]
fn a_release_without_the_file_or_the_sums_is_an_error() {
    let name = Package::LinuxArchive.file_name("0.3.0");
    for missing in [name.as_str(), SUMS] {
        let folder = Folder::new("missing");
        let mut github = GitHub::good("0.3.0");
        github.release.files.retain(|file| file.name != missing);
        let done = folder.downloads().fetch(&github.release, Package::LinuxArchive);
        assert_eq!(done, Err(DownloadError::Missing(missing.into())));
        assert!(github.asked().is_empty());
    }
}

#[test]
fn a_busy_github_is_an_error() {
    let folder = Folder::new("busy");
    let busy = Sent::Status("503 Service Unavailable");
    let github = GitHub::with("0.3.0", Package::LinuxArchive, busy);
    let done = folder.downloads().fetch(&github.release, Package::LinuxArchive);
    assert_eq!(done, Err(DownloadError::GitHub(UpdateError::Busy)));
    assert!(folder.kept().is_empty(), "{:?}", folder.kept());
}

#[test]
fn a_file_that_is_there_is_downloaded_again_only_when_it_is_wrong() {
    let folder = Folder::new("again");
    let github = GitHub::good("0.3.0");
    let name = Package::LinuxArchive.file_name("0.3.0");
    let fetch = || folder.downloads().fetch(&github.release, Package::LinuxArchive).unwrap();
    let place = fetch();
    assert_eq!(github.asked(), [SUMS.to_string(), name.clone()]);
    fetch();
    assert_eq!(github.asked(), [SUMS]);

    std::fs::write(&place, "changed").unwrap();
    fetch();
    assert_eq!(github.asked(), [SUMS.to_string(), name]);
    assert_eq!(std::fs::read(place).unwrap(), program("0.3.0"));
}

#[test]
fn older_downloads_are_deleted_and_nothing_else() {
    let folder = Folder::new("older");
    let updates = folder.0.join("updates");
    std::fs::create_dir_all(&updates).unwrap();
    let old = Package::LinuxArchive.file_name("0.2.0");
    for name in [old.clone(), format!("{old}.part"), "notes.txt".into()] {
        std::fs::write(updates.join(name), "old").unwrap();
    }
    let github = GitHub::good("0.3.0");
    folder.downloads().fetch(&github.release, Package::LinuxArchive).unwrap();
    assert_eq!(folder.kept(), ["notes.txt".into(), Package::LinuxArchive.file_name("0.3.0")]);
}

#[test]
fn two_openscraps_do_not_download_at_once() {
    let folder = Folder::new("two");
    let updates = folder.0.join("updates");
    std::fs::create_dir_all(&updates).unwrap();
    let other = std::fs::File::create(updates.join("lock")).unwrap();
    other.lock().unwrap();
    let github = GitHub::good("0.3.0");
    let fetch = || folder.downloads().fetch(&github.release, Package::LinuxArchive);
    assert_eq!(fetch(), Err(DownloadError::Underway));
    drop(other);
    assert!(fetch().is_ok());
}

#[test]
fn downloads_go_to_the_apps_own_folder() {
    // The build machine may have no home folder.
    if let Some(downloads) = Downloads::in_cache() {
        assert!(downloads.folder.ends_with("openscrap/updates"), "{:?}", downloads.folder);
        assert!(downloads.folder.is_absolute());
    }
}
