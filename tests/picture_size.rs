//! A picture's size is told from the start of its file: the window asks for it, and a large photo, or
//! a slow drive, must not hold it up.

use std::fs;
use std::io::Cursor;
use std::path::{Path, PathBuf};

use image::ImageFormat;
use openscrap::gallery::picture_size;

/// A file of the test's own, gone when the test ends.
struct Kept(PathBuf);

impl Kept {
    fn new(name: &str, bytes: &[u8]) -> Kept {
        let name = format!("openscrap-picture-size-{}-{name}", std::process::id());
        let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
        fs::write(&path, bytes).unwrap();
        Kept(path)
    }
}

impl Drop for Kept {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

/// The file of a picture of noise, so that it is long.
fn picture(format: ImageFormat) -> Vec<u8> {
    let grain = |x: u32, y: u32| {
        let mixed = (x ^ (y << 13)).wrapping_mul(0x9e37_79b1).rotate_left(13);
        let [r, g, b, _] = mixed.wrapping_mul(0x85eb_ca6b).to_le_bytes();
        image::Rgb([r, g, b])
    };
    let picture = image::DynamicImage::from(image::RgbImage::from_fn(1200, 900, grain));
    let mut bytes = Cursor::new(Vec::new());
    picture.write_to(&mut bytes, format).unwrap();
    bytes.into_inner()
}

/// This JPEG file with so many full comments of its own before the rest.
fn with_comments(jpeg: &[u8], comments: usize) -> Vec<u8> {
    let mut comment = vec![0xff, 0xfe, 0xff, 0xff];
    comment.resize(2 + 0xffff, b' ');
    [&jpeg[..2], &comment.repeat(comments), &jpeg[2..]].concat()
}

/// How many bytes this thread has read from files; `None` where that is not told.
fn bytes_read() -> Option<u64> {
    let told = fs::read_to_string("/proc/thread-self/io").ok()?;
    told.lines().find_map(|line| line.strip_prefix("rchar: "))?.parse().ok()
}

#[test]
fn the_size_is_told_without_reading_the_whole_file() {
    use ImageFormat::{Bmp, Gif, Jpeg, Png, Tiff};
    for format in [Jpeg, Png, Gif, Bmp, Tiff] {
        let bytes = picture(format);
        let file = Kept::new(&format!("whole-{format:?}"), &bytes);
        let before = bytes_read();
        assert_eq!(picture_size(&file.0).unwrap(), (1200, 900), "{format:?}");
        let read = before.zip(bytes_read()).map_or(0, |(before, after)| after - before);
        println!("{format:?}: read {read} of {} bytes", bytes.len());
        assert!(read < bytes.len() as u64 / 4, "{format:?}: read {read} of {}", bytes.len());
    }
}

/// A camera or a photo program can put a lot before the picture itself.
#[test]
fn a_jpeg_file_with_a_long_start_has_its_size_too() {
    let jpeg = picture(ImageFormat::Jpeg);
    for comments in [1, 2, 5, 40] {
        let file = Kept::new(&format!("comments-{comments}"), &with_comments(&jpeg, comments));
        assert_eq!(picture_size(&file.0).unwrap(), (1200, 900), "{comments} comments");
    }
}

/// One that is cut off within the picture still has its size, as before; others are no pictures.
#[test]
fn a_broken_jpeg_file_is_told_from_a_picture() {
    let jpeg = picture(ImageFormat::Jpeg);
    let cut = Kept::new("cut", &jpeg[..jpeg.len() / 2]);
    assert_eq!(picture_size(&cut.0).unwrap(), (1200, 900));
    let noise = [&jpeg[..2], &[0x20; 500_000]].concat();
    for (name, bytes) in [("start", &jpeg[..20]), ("noise", &noise[..]), ("empty", &[])] {
        let file = Kept::new(name, bytes);
        assert!(picture_size(&file.0).is_err(), "{name}");
    }
}
