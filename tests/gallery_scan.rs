use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use openscrap::gallery::*;
use openscrap::install::{ContentKind, Found, Install};

/// A fresh, empty folder under the system temp dir, removed when dropped.
struct TempDir(PathBuf);

impl TempDir {
    fn new(name: &str) -> TempDir {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let n = NEXT.fetch_add(1, Ordering::SeqCst);
        let dir = std::env::temp_dir()
            .join(format!("openscrap-gallery-{}-{n}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        TempDir(dir)
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn write_png(path: &Path, w: u32, h: u32) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    let img = image::RgbaImage::from_pixel(w, h, image::Rgba([10, 20, 30, 128]));
    img.save_with_format(path, image::ImageFormat::Png).unwrap();
}

fn write_gray_png(path: &Path, w: u32, h: u32) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    let img = image::GrayImage::from_pixel(w, h, image::Luma([200]));
    img.save_with_format(path, image::ImageFormat::Png).unwrap();
}

fn write_jpeg(path: &Path, w: u32, h: u32) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    let img = image::RgbImage::from_pixel(w, h, image::Rgb([200, 100, 50]));
    img.save_with_format(path, image::ImageFormat::Jpeg).unwrap();
}

fn write(path: &Path, bytes: &[u8]) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, bytes).unwrap();
}

/// A tiny gallery laid out like the original's `Gallery/Images`.
fn fixture(images: &Path) {
    write_jpeg(&images.join("Backgrounds/Hints of Autumn/_sbmax.jpg"), 4, 4);
    write_jpeg(&images.join("Backgrounds/Hints of Autumn/Autumn Paper 01.jpg"), 8, 8);
    write_jpeg(&images.join("Backgrounds/Crafty Charm/_sbmax.jpg"), 4, 4);
    write_jpeg(&images.join("Backgrounds/Crafty Charm/Charm 02.JPG"), 8, 8);
    write_jpeg(&images.join("Backgrounds/Crafty Charm/Charm 01.jpg"), 8, 8);
    write_png(&images.join("Embellishments/Crafty Charm/button.png"), 5, 3);
    write_jpeg(&images.join("Embellishments/Crafty Charm/Crafty Charm Paper 04.jpg"), 6, 6);
    write(&images.join("Embellishments/Crafty Charm/Thumbs.db"), b"not a picture");
    write_jpeg(&images.join("Paper Scraps/Wood/_SBMAX.JPG"), 4, 4);
    write_jpeg(&images.join("Paper Scraps/Wood/oak.jpg"), 10, 10);
    write_gray_png(&images.join("Shapes/Fancy/photoshape-0005.png"), 7, 7);
    write_gray_png(&images.join("Shapes/Objects/photoshape-airplane.png"), 7, 7);
    write_jpeg(&images.join("Photos/bunny.jpg"), 9, 6);
    write_jpeg(&images.join("Photos/sunflower.jpg"), 9, 6);
}

fn names(pictures: &[GalleryPicture]) -> Vec<&str> {
    pictures.iter().map(|p| p.name.as_str()).collect()
}

fn set_names(cat: &GalleryCategory) -> Vec<&str> {
    cat.sets.iter().map(|s| s.name.as_str()).collect()
}

#[test]
fn scans_categories_sets_and_files() {
    let dir = TempDir::new("scan");
    fixture(&dir.0);
    let gallery = scan_gallery(&dir.0).unwrap();

    let kinds: Vec<_> = gallery.categories.iter().map(|c| c.kind).collect();
    assert_eq!(kinds, CATEGORIES.to_vec());

    let bg = gallery.category(ContentKind::Backgrounds).unwrap();
    assert_eq!(set_names(bg), ["Crafty Charm", "Hints of Autumn"]);
    let charm = bg.set("crafty charm").unwrap();
    assert_eq!(names(&charm.pictures), ["Charm 01", "Charm 02"]);
    assert_eq!(
        charm.icon.as_deref(),
        Some(dir.0.join("Backgrounds/Crafty Charm/_sbmax.jpg").as_path())
    );
    assert_eq!(bg.picture_count(), 3);

    let emb = gallery.category(ContentKind::Embellishments).unwrap();
    let emb_charm = emb.set("Crafty Charm").unwrap();
    assert_eq!(names(&emb_charm.pictures), ["button", "Crafty Charm Paper 04"]);
    assert_eq!(emb_charm.pictures[0].format, PictureFormat::Png);
    assert_eq!(emb_charm.pictures[1].format, PictureFormat::Jpeg);
    assert_eq!(emb_charm.icon, None);

    let paper = gallery.category(ContentKind::PaperScraps).unwrap();
    let wood = paper.set("Wood").unwrap();
    assert_eq!(names(&wood.pictures), ["oak"], "_SBMAX.JPG is the icon, not a picture");
    assert!(wood.icon.is_some());

    let shapes = gallery.category(ContentKind::Shapes).unwrap();
    assert_eq!(set_names(shapes), ["Fancy", "Objects"]);

    let photos = gallery.category(ContentKind::Photos).unwrap();
    assert!(photos.sets.is_empty());
    assert_eq!(names(&photos.pictures), ["bunny", "sunflower"]);

    let report = gallery.report();
    assert!(report.contains("Backgrounds: 3 pictures"), "{report}");
    assert!(report.contains("  Hints of Autumn: 1"), "{report}");
}

#[test]
fn loads_png_and_jpeg_pictures() {
    let dir = TempDir::new("load");
    fixture(&dir.0);
    let gallery = scan_gallery(&dir.0).unwrap();

    let button = &gallery
        .category(ContentKind::Embellishments)
        .unwrap()
        .set("Crafty Charm")
        .unwrap()
        .pictures[0];
    let img = button.load().unwrap();
    assert_eq!((img.width(), img.height()), (5, 3));
    assert!(img.color().has_alpha());

    let shape = &gallery.category(ContentKind::Shapes).unwrap().set("Fancy").unwrap().pictures[0];
    let img = shape.load().unwrap();
    assert_eq!(img.color(), image::ColorType::L8);

    let photo = &gallery.category(ContentKind::Photos).unwrap().pictures[0];
    let img = photo.load().unwrap();
    assert_eq!((img.width(), img.height()), (9, 6));
}

#[test]
fn broken_picture_is_a_decode_error() {
    let dir = TempDir::new("broken");
    write(&dir.0.join("Photos/broken.jpg"), b"not a jpeg");
    let gallery = scan_gallery(&dir.0).unwrap();
    let pic = &gallery.category(ContentKind::Photos).unwrap().pictures[0];
    assert!(matches!(pic.load(), Err(GalleryError::Decode { .. })));
}

#[test]
fn missing_categories_are_left_out_and_case_is_ignored() {
    let dir = TempDir::new("partial");
    write_jpeg(&dir.0.join("paper scraps/Stone/granite.jpg"), 4, 4);
    let gallery = scan_gallery(&dir.0).unwrap();
    assert_eq!(gallery.categories.len(), 1);
    assert_eq!(gallery.categories[0].kind, ContentKind::PaperScraps);
}

#[test]
fn no_gallery_folder_is_an_error() {
    let dir = TempDir::new("none");
    assert!(matches!(scan_gallery(&dir.0.join("Gallery/Images")), Err(GalleryError::NoGallery(_))));
}

#[test]
fn from_install_reads_gallery_images() {
    let dir = TempDir::new("install");
    write(&dir.0.join("Scrapbook MAX!.exe"), b"MZ");
    fs::create_dir_all(dir.0.join("Templates")).unwrap();
    fixture(&dir.0.join("Gallery/Images"));
    let install = Install::open(&dir.0, Found::Configured).unwrap();
    let gallery = Gallery::from_install(&install).unwrap();
    assert_eq!(gallery.categories.len(), 5);
}

#[cfg(unix)]
#[test]
fn linked_folder_loop_is_not_followed() {
    let dir = TempDir::new("symlink");
    fixture(&dir.0);
    let fancy = dir.0.join("Shapes/Fancy");
    std::os::unix::fs::symlink(&fancy, fancy.join("loop")).unwrap();
    let gallery = scan_gallery(&dir.0).unwrap();
    let set = gallery.category(ContentKind::Shapes).unwrap().set("Fancy").unwrap();
    assert!(set.sets.is_empty());
    assert_eq!(set.picture_count(), 1);
}

/// Runs against a real install when `OPENSCRAP_REAL_INSTALL` names its folder
/// (e.g. the one in context/wine-full); does nothing otherwise.
#[test]
fn real_gallery_when_given() {
    let Some(path) = std::env::var_os("OPENSCRAP_REAL_INSTALL") else { return };
    let install =
        openscrap::install::find_install(Some(Path::new(&path)), &Default::default()).unwrap();
    let gallery = Gallery::from_install(&install).unwrap();
    println!("{}", gallery.report());
    for cat in &gallery.categories {
        for set in &cat.sets {
            for pic in &set.pictures {
                pic.load().unwrap_or_else(|e| panic!("{e}"));
            }
        }
        for pic in &cat.pictures {
            pic.load().unwrap_or_else(|e| panic!("{e}"));
        }
    }
}
