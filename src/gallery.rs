//! The gallery: the pictures to put on a page (backgrounds, embellishments,
//! paper scraps, shapes, photos).
//!
//! The original keeps no catalog file: the gallery is the folder tree under
//! `Gallery/Images` (see `research/content-formats.md`). Each category folder
//! (`Backgrounds`, `Embellishments`, `Paper Scraps`, `Shapes`, `Photos`) holds
//! set folders, and the set's name is its folder's name. A folder's
//! `_sbmax.jpg` is the icon shown for that folder, not a picture of the set.
//! A category can also hold pictures of its own outside any set (`Photos`
//! does).
//!
//! The shipped gallery has only PNG and JPEG files. The other formats the original
//! takes for the user's own pictures (GIF, BMP, TIFF) are listed too; other files
//! are left out.

use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// The kinds of content, as the original names them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ContentKind {
    Backgrounds,
    Embellishments,
    PaperScraps,
    Shapes,
    Photos,
    Music,
    Templates,
}

impl ContentKind {
    /// The name the gallery shows for this kind.
    pub fn label(self) -> &'static str {
        match self {
            ContentKind::Backgrounds => "Backgrounds",
            ContentKind::Embellishments => "Embellishments",
            ContentKind::PaperScraps => "Paper Scraps",
            ContentKind::Shapes => "Shapes",
            ContentKind::Photos => "Photos",
            ContentKind::Music => "Music",
            ContentKind::Templates => "Templates",
        }
    }
}

/// A folder's icon file name (matched ignoring case).
pub const FOLDER_ICON: &str = "_sbmax.jpg";

/// The gallery's picture categories, in the order a gallery lists them.
pub const CATEGORIES: [ContentKind; 5] = [
    ContentKind::Backgrounds,
    ContentKind::Embellishments,
    ContentKind::PaperScraps,
    ContentKind::Shapes,
    ContentKind::Photos,
];

/// A picture file format the gallery reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PictureFormat {
    Png,
    Jpeg,
    Gif,
    Bmp,
    Tiff,
}

impl PictureFormat {
    /// The format a file name's extension names, if the gallery reads it.
    pub fn from_path(path: &Path) -> Option<PictureFormat> {
        let ext = path.extension()?.to_str()?.to_ascii_lowercase();
        match ext.as_str() {
            "png" => Some(PictureFormat::Png),
            "jpg" | "jpeg" => Some(PictureFormat::Jpeg),
            "gif" => Some(PictureFormat::Gif),
            "bmp" => Some(PictureFormat::Bmp),
            "tif" | "tiff" => Some(PictureFormat::Tiff),
            _ => None,
        }
    }

    fn image_format(self) -> image::ImageFormat {
        match self {
            PictureFormat::Png => image::ImageFormat::Png,
            PictureFormat::Jpeg => image::ImageFormat::Jpeg,
            PictureFormat::Gif => image::ImageFormat::Gif,
            PictureFormat::Bmp => image::ImageFormat::Bmp,
            PictureFormat::Tiff => image::ImageFormat::Tiff,
        }
    }
}

/// One picture in the gallery.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GalleryPicture {
    /// The file name without its extension (what a gallery shows under it).
    pub name: String,
    pub path: PathBuf,
    pub format: PictureFormat,
}

impl GalleryPicture {
    /// Decodes the picture.
    pub fn load(&self) -> Result<image::DynamicImage, GalleryError> {
        load_picture(&self.path, self.format)
    }
}

/// A set: one folder of pictures in a category, named by its folder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GallerySet {
    /// The folder's name.
    pub name: String,
    pub path: PathBuf,
    /// The folder's `_sbmax.jpg`, if it has one.
    pub icon: Option<PathBuf>,
    /// The pictures in the folder, by name.
    pub pictures: Vec<GalleryPicture>,
    /// Folders inside this one (the shipped gallery has none).
    pub sets: Vec<GallerySet>,
}

impl GallerySet {
    /// Pictures in this set and the sets under it.
    pub fn picture_count(&self) -> usize {
        self.pictures.len() + self.sets.iter().map(GallerySet::picture_count).sum::<usize>()
    }
}

/// One category folder of the gallery.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GalleryCategory {
    pub kind: ContentKind,
    pub path: PathBuf,
    /// The category folder's own `_sbmax.jpg`, if it has one.
    pub icon: Option<PathBuf>,
    /// The set folders, by name.
    pub sets: Vec<GallerySet>,
    /// Pictures right in the category folder, outside any set (Photos).
    pub pictures: Vec<GalleryPicture>,
}

impl GalleryCategory {
    /// The category's name, as the original's gallery shows it.
    pub fn label(&self) -> &'static str {
        self.kind.label()
    }

    /// The set with this name (letter case ignored).
    pub fn set(&self, name: &str) -> Option<&GallerySet> {
        self.sets.iter().find(|s| s.name.eq_ignore_ascii_case(name))
    }

    /// Pictures in the category, in its sets and outside them.
    pub fn picture_count(&self) -> usize {
        self.pictures.len() + self.sets.iter().map(GallerySet::picture_count).sum::<usize>()
    }
}

/// The whole gallery: the categories found, in [`CATEGORIES`] order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Gallery {
    /// The `Gallery/Images` folder.
    pub root: PathBuf,
    pub categories: Vec<GalleryCategory>,
}

impl Gallery {
    /// The category of one kind, if the gallery has it.
    pub fn category(&self, kind: ContentKind) -> Option<&GalleryCategory> {
        self.categories.iter().find(|c| c.kind == kind)
    }

    /// A few lines for the user: each category, its sets and picture counts.
    pub fn report(&self) -> String {
        let mut out = String::new();
        for cat in &self.categories {
            out.push_str(&format!("{}: {} pictures\n", cat.label(), cat.picture_count()));
            for set in &cat.sets {
                out.push_str(&format!("  {}: {}\n", set.name, set.picture_count()));
            }
        }
        out
    }
}

/// What went wrong reading the gallery.
#[derive(Debug)]
pub enum GalleryError {
    /// The `Gallery/Images` folder is not there.
    NoGallery(PathBuf),
    /// A folder could not be read.
    Read { path: PathBuf, error: io::Error },
    /// A picture could not be decoded.
    Decode { path: PathBuf, error: image::ImageError },
}

impl fmt::Display for GalleryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            GalleryError::NoGallery(p) => write!(f, "no gallery folder at {}", p.display()),
            GalleryError::Read { path, error } => {
                write!(f, "cannot read {}: {error}", path.display())
            }
            GalleryError::Decode { path, error } => {
                write!(f, "cannot open picture {}: {error}", path.display())
            }
        }
    }
}

impl std::error::Error for GalleryError {}

/// Scans a `Gallery/Images` folder into categories and sets.
///
/// Category folders are matched by name ignoring case; a missing one is left
/// out. Sets and pictures are sorted by name, ignoring case.
pub fn scan_gallery(images_root: &Path) -> Result<Gallery, GalleryError> {
    if !images_root.is_dir() {
        return Err(GalleryError::NoGallery(images_root.to_path_buf()));
    }
    let top = read_folder(images_root)?;
    let mut categories = Vec::new();
    for kind in CATEGORIES {
        // A category's folder has the name the gallery shows.
        let want = kind.label();
        let Some(path) = top.dirs.iter().find(|d| file_name(d).eq_ignore_ascii_case(want)) else {
            continue;
        };
        let folder = scan_set(path)?;
        categories.push(GalleryCategory {
            kind,
            path: folder.path,
            icon: folder.icon,
            sets: folder.sets,
            pictures: folder.pictures,
        });
    }
    Ok(Gallery { root: images_root.to_path_buf(), categories })
}

/// Scans several `Gallery/Images` folders as one gallery: each category has the sets and pictures
/// of every folder, in the order the folders are given. A folder that is not there, or cannot be
/// read, is left out.
pub fn scan_galleries<P: AsRef<Path>>(
    images_roots: impl IntoIterator<Item = P>,
) -> Vec<GalleryCategory> {
    let mut all: Vec<GalleryCategory> = Vec::new();
    for gallery in images_roots.into_iter().filter_map(|root| scan_gallery(root.as_ref()).ok()) {
        for category in gallery.categories {
            match all.iter_mut().find(|one| one.kind == category.kind) {
                Some(one) => {
                    one.sets.extend(category.sets);
                    one.pictures.extend(category.pictures);
                    one.icon = one.icon.take().or(category.icon);
                }
                None => all.push(category),
            }
        }
    }
    all.sort_by_key(|one| CATEGORIES.iter().position(|kind| *kind == one.kind));
    all
}

/// A picture file, read by what is in it: the original's effects write PNG data in `.jpg` files.
fn reader(path: &Path) -> Result<image::ImageReader<io::BufReader<fs::File>>, GalleryError> {
    image::ImageReader::open(path)
        .and_then(image::ImageReader::with_guessed_format)
        .map_err(|error| GalleryError::Read { path: path.to_path_buf(), error })
}

/// Decodes a picture file, whatever its name ends in.
pub fn open_picture(path: &Path) -> Result<image::DynamicImage, GalleryError> {
    let decoded = reader(path)?.decode();
    decoded.map_err(|error| GalleryError::Decode { path: path.to_path_buf(), error })
}

/// A picture file's width and height in pixels, from the start of the file: the window waits for it.
pub fn picture_size(path: &Path) -> Result<(u32, u32), GalleryError> {
    let reader = reader(path)?;
    let size = match reader.format() {
        Some(image::ImageFormat::Jpeg) => jpeg_size(reader.into_inner()),
        _ => reader.into_dimensions(),
    };
    size.map_err(|error| GalleryError::Decode { path: path.to_path_buf(), error })
}

/// The size of a JPEG picture. The decoder takes all it is given before it tells the size, so it is
/// given the file's start, and more only while that is not enough. A broken file is read to its end.
fn jpeg_size(mut file: impl io::Read) -> image::ImageResult<(u32, u32)> {
    use image::ImageDecoder as _;
    use io::Read as _;
    let mut start = Vec::new();
    let mut wanted = 64 * 1024;
    loop {
        let more = wanted - start.len();
        let read = file.by_ref().take(more as u64).read_to_end(&mut start)?;
        let decoder = image::codecs::jpeg::JpegDecoder::new(io::Cursor::new(&start));
        match decoder {
            Err(_) if read == more => wanted *= 4,
            decoder => return decoder.map(|decoder| decoder.dimensions()),
        }
    }
}

/// Decodes a picture of this format.
pub fn load_picture(
    path: &Path,
    format: PictureFormat,
) -> Result<image::DynamicImage, GalleryError> {
    let file = fs::File::open(path)
        .map_err(|error| GalleryError::Read { path: path.to_path_buf(), error })?;
    image::ImageReader::with_format(io::BufReader::new(file), format.image_format())
        .decode()
        .map_err(|error| GalleryError::Decode { path: path.to_path_buf(), error })
}

/// Whether a file is a folder icon (`_sbmax.jpg`, any letter case).
pub fn is_folder_icon(path: &Path) -> bool {
    file_name(path).eq_ignore_ascii_case(FOLDER_ICON)
}

struct Listing {
    dirs: Vec<PathBuf>,
    files: Vec<PathBuf>,
}

fn read_folder(path: &Path) -> Result<Listing, GalleryError> {
    let err = |error| GalleryError::Read { path: path.to_path_buf(), error };
    let mut dirs = Vec::new();
    let mut files = Vec::new();
    for entry in fs::read_dir(path).map_err(err)? {
        let entry = entry.map_err(err)?;
        let p = entry.path();
        let linked = entry.file_type().map_err(err)?.is_symlink();
        // Linked folders are not followed (a link loop would never end);
        // linked files are read.
        if p.is_dir() {
            if !linked {
                dirs.push(p);
            }
        } else if p.is_file() {
            files.push(p);
        }
    }
    dirs.sort_by_key(|p| sort_key(p));
    files.sort_by_key(|p| sort_key(p));
    Ok(Listing { dirs, files })
}

fn scan_set(path: &Path) -> Result<GallerySet, GalleryError> {
    let listing = read_folder(path)?;
    let mut icon = None;
    let mut pictures = Vec::new();
    for file in listing.files {
        if is_folder_icon(&file) {
            icon = Some(file);
            continue;
        }
        let Some(format) = PictureFormat::from_path(&file) else { continue };
        let name = file.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
        pictures.push(GalleryPicture { name, path: file, format });
    }
    let sets = listing.dirs.iter().map(|d| scan_set(d)).collect::<Result<Vec<_>, _>>()?;
    Ok(GallerySet {
        name: file_name(path).to_string(),
        path: path.to_path_buf(),
        icon,
        pictures,
        sets,
    })
}

fn file_name(path: &Path) -> &str {
    path.file_name().and_then(|n| n.to_str()).unwrap_or_default()
}

fn sort_key(path: &Path) -> String {
    path.file_name().map(|n| n.to_string_lossy().to_lowercase()).unwrap_or_default()
}
