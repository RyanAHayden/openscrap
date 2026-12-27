//! Template writer: a scrapbook's pages as a `.sm2t`, as the original's Export Template writes it.
//! What it writes, and where this differs, is in `research/templates.md`.

use std::collections::{HashMap, HashSet};
use std::io::{Cursor, Write};
use std::path::PathBuf;

use image::codecs::jpeg::JpegEncoder;
use image::imageops::{self, FilterType};
use zip::ZipWriter;
use zip::write::SimpleFileOptions;

use super::{
    AUTHOR_ENTRY, AuthorInfo, FILE_MAP_ENTRY, ImageKind, PAGE_MAP_ENTRY, PAGES_ENTRY,
    THUMBNAIL_ENTRY, image_kind, resource_entry,
};
use crate::project::{Document, InteractiveRectangle, Object, ObjectBody, PictureKind, Transforms};

/// How many pixels an embellishment keeps for each page pixel it covers.
const SPARE: f64 = 1.2;
/// The folder pictures are in, as a page names it.
const IMAGES: &str = r"AutoPlay\Images";

/// What Export Template asks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Choices {
    /// The template's name: the names of its pages start with it.
    pub name: String,
    /// Leave the photos out: their frames stay, empty.
    pub remove_photos: bool,
    /// Make embellishments smaller that have more pixels than the page shows.
    pub optimize: bool,
    /// Take groups apart, and unpin and unlock every object.
    pub ungroup: bool,
    pub author: AuthorInfo,
    /// A comma list.
    pub tags: String,
}

impl Default for Choices {
    fn default() -> Choices {
        Choices {
            name: String::new(),
            remove_photos: true,
            optimize: false,
            ungroup: true,
            author: AuthorInfo::default(),
            tags: String::new(),
        }
    }
}

/// The scrapbook as the template holds it: without what is only the scrapbook's, and with the photos
/// and groups as chosen.
pub fn prepare(document: &Document, choices: &Choices) -> Document {
    let mut made = document.clone();
    made.declaration = true;
    made.publish_locations = None;
    made.master_pipeline_settings = None;
    // Where this scrapbook's own theme is says who the user is.
    made.project_info.template_name.clear();
    made.project_info.lowercase_tags = false;
    made.project_info.tags = choices.tags.trim().to_string();
    for page in &mut made.pages {
        page.thumbnail.clear();
        if choices.ungroup {
            page.objects = std::mem::take(&mut page.objects).into_iter().flat_map(apart).collect();
        }
        if choices.remove_photos {
            page.objects.iter_mut().for_each(remove_photo);
        }
    }
    made
}

/// An object, or what is in it when it is a group, free to be selected and moved.
fn apart(mut object: Object) -> Vec<Object> {
    if let ObjectBody::Group(group) = object.body {
        return group.objects.into_iter().flat_map(apart).collect();
    }
    (object.locked, object.pinned) = (false, false);
    vec![object]
}

/// Make a photo an empty frame. Its shape and crop stay, its flips and erased parts go with it.
fn remove_photo(object: &mut Object) {
    match &mut object.body {
        ObjectBody::Group(group) => group.objects.iter_mut().for_each(remove_photo),
        ObjectBody::Picture(picture) if picture.image.kind == PictureKind::Photo => {
            let image = &mut picture.image;
            image.file.clear();
            let plain = Transforms::identity("0000", 0.0, 0.0);
            image.transforms.preadjust_matrix = plain.preadjust_matrix;
            (image.transforms.flip_x, image.transforms.flip_y) = (false, false);
            if let Some(eraser) = &mut image.eraser {
                (eraser.apply, eraser.invert) = (false, false);
                eraser.file.clear();
                image.eraser_transforms = image.eraser_transforms.as_ref().map(|_| plain);
            }
        }
        _ => {}
    }
}

/// The template's file: the prepared pages, the files they name (`find` says where one is), and each
/// page's picture as a JPEG, the first of which is the template's own.
pub fn write(
    document: &Document,
    choices: &Choices,
    find: &dyn Fn(&str) -> Option<PathBuf>,
    pictures: &[Vec<u8>],
) -> Result<Vec<u8>, String> {
    let mut document = document.clone();
    let files = take_files(&mut document, find);
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    let mut add = |name: &str, bytes: &[u8]| {
        let options = SimpleFileOptions::default();
        let added = zip.start_file(name, options).map_err(std::io::Error::other);
        added.and_then(|()| zip.write_all(bytes)).map_err(|e| format!("{name}: {e}"))
    };

    let mut map = String::from(MAP_START);
    for file in &files {
        let mut bytes =
            std::fs::read(&file.from).map_err(|e| format!("{}: {e}", file.from.display()))?;
        if let Some(needs) = file.needs.filter(|_| choices.optimize)
            && let Some(smaller) = shrunk(&bytes, needs)
        {
            bytes = smaller;
        }
        add(&resource_entry(&file.kept_as), &bytes)?;
        let kept_as = escaped(&file.kept_as);
        if file.kept_as == file.named {
            map += &format!("<FileMapItem FileToInclude=\"{kept_as}\"/>\r\n");
        } else {
            let named = escaped(&file.named);
            map += &format!(
                "<FileMapItem FileToInclude=\"{kept_as}\">\r\n<FileMapsTo>{named}</FileMapsTo>\r\n\
                 </FileMapItem>\r\n"
            );
        }
    }
    map += MAP_END;

    let mut pages = String::from(MAP_START);
    for (at, page) in document.pages.iter().enumerate() {
        let name = escaped(&page.name);
        pages += &format!(
            "<PageTemplate TemplateName=\"{} {name}\" Thumbnail=\"_pgImage_{at}.jpg\" \
             PageName=\"{name}\"/>\r\n",
            escaped(&choices.name)
        );
        if let Some(picture) = pictures.get(at) {
            add(&format!("_pgImage_{at}.jpg"), picture)?;
        }
    }
    pages += MAP_END;

    if let Some(picture) = pictures.first() {
        add(THUMBNAIL_ENTRY, picture)?;
    }
    let author = &choices.author;
    let author = format!(
        "{DECLARATION}<AuthorInfo Copyright=\"{}\" Designer=\"{}\" Email=\"{}\" Website=\"{}\"/>",
        escaped(&author.copyright),
        escaped(&author.designer),
        escaped(&author.email),
        escaped(&author.website)
    );
    add(FILE_MAP_ENTRY, &latin1_bytes(&map))?;
    add(PAGE_MAP_ENTRY, &latin1_bytes(&pages))?;
    add(AUTHOR_ENTRY, &latin1_bytes(&author))?;
    add(PAGES_ENTRY, &document.to_bytes())?;
    Ok(zip.finish().map_err(|e| e.to_string())?.into_inner())
}

const DECLARATION: &str = "<?xml version=\"1.0\" encoding=\"iso-8859-1\"?>";
const MAP_START: &str = "<?xml version=\"1.0\" encoding=\"iso-8859-1\"?><FileMap>\r\n";
const MAP_END: &str = "</FileMap>\r\n";

/// Text as an attribute or an element of these files holds it.
fn escaped(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out += "&amp;",
            '<' => out += "&lt;",
            '>' => out += "&gt;",
            '"' => out += "&quot;",
            c if c.is_control() => {}
            c if u32::from(c) > 0xFF => out += &format!("&#{};", u32::from(c)),
            c => out.push(c),
        }
    }
    out
}

fn latin1_bytes(text: &str) -> Vec<u8> {
    text.chars().map(|c| c as u32 as u8).collect()
}

/// A file the pages use.
struct Used {
    from: PathBuf,
    /// How the pages name it (`AutoPlay\Images\x.png`).
    named: String,
    /// The name it has in the ZIP. The ZIP's own is plain ASCII, which every reader reads alike.
    kept_as: String,
    /// How many pixels it needs, when only embellishments use it.
    needs: Option<(f64, f64)>,
}

/// The files the pages name, each once. One that is named by a place outside the scrapbook gets a
/// name inside it: the place says who the user is. One that is not found is left out: it was
/// missing before, too.
fn take_files(document: &mut Document, find: &dyn Fn(&str) -> Option<PathBuf>) -> Vec<Used> {
    let lower = |name: &str| name.replace('/', "\\").to_lowercase();
    let mut taken = HashSet::new();
    each_file(document, &mut |file, _| _ = taken.insert(lower(file)));

    let mut files: Vec<Used> = Vec::new();
    let mut known: HashMap<String, usize> = HashMap::new();
    each_file(document, &mut |file, needs| {
        let key = lower(file);
        if let Some(at) = known.get(&key) {
            let used = &mut files[*at];
            used.needs = used.needs.zip(needs).map(|(a, b)| (a.0.max(b.0), a.1.max(b.1)));
            *file = used.named.clone();
            return;
        }
        let from = find(file);
        let end = file.rsplit(['\\', '/', ':']).next().unwrap_or_default().to_string();
        let safe = super::inside(file)
            .is_some_and(|parts| parts.len() > 1 && parts[0].eq_ignore_ascii_case("AutoPlay"));
        if !safe {
            *file = free_name(&end, &mut taken);
        }
        let Some(from) = from else { return };
        let kept_as = if file.is_ascii() {
            file.clone()
        } else {
            let plain: String = end.chars().map(|c| if c.is_ascii() { c } else { '_' }).collect();
            free_name(&plain, &mut taken)
        };
        known.insert(key, files.len());
        files.push(Used { from, named: file.clone(), kept_as, needs });
    });
    files
}

/// A name for this file among the pictures that no other has.
fn free_name(end: &str, taken: &mut HashSet<String>) -> String {
    let (stem, kind) = end.rsplit_once('.').unwrap_or((end, ""));
    let dot = if kind.is_empty() { "" } else { "." };
    let names = (0..).map(|n| match n {
        0 => format!(r"{IMAGES}\{end}"),
        n => format!(r"{IMAGES}\{stem}_{n}{dot}{kind}"),
    });
    let mut free = names.filter(|name| taken.insert(name.to_lowercase()));
    free.next().unwrap_or_default()
}

/// What is done with a file's name. An embellishment's comes with how many pixels it needs.
type Visit<'v> = dyn FnMut(&mut String, Option<(f64, f64)>) + 'v;

/// Visit the name of every file the document uses.
fn each_file(document: &mut Document, visit: &mut Visit<'_>) {
    for track in &mut document.project_info.tracks {
        named(&mut track.text, None, visit);
    }
    for page in &mut document.pages {
        named(&mut page.background.image_file, None, visit);
        page.objects.iter_mut().for_each(|object| each_file_of(object, visit));
    }
}

fn each_file_of(object: &mut Object, visit: &mut Visit<'_>) {
    match &mut object.body {
        ObjectBody::Picture(picture) => {
            let needs = match picture.image.kind {
                PictureKind::Embellishment => pixels(&picture.rectangle, &picture.image.transforms),
                _ => None,
            };
            named(&mut picture.image.file, needs, visit);
            named(&mut picture.image.shape_file, None, visit);
            if let Some(eraser) = &mut picture.image.eraser {
                named(&mut eraser.file, None, visit);
            }
        }
        ObjectBody::Group(group) => group.objects.iter_mut().for_each(|o| each_file_of(o, visit)),
        ObjectBody::Caption(text) => named(&mut text.fill.pattern_image, None, visit),
        ObjectBody::JournalText(text) => named(&mut text.fill.pattern_image, None, visit),
        ObjectBody::RibbonText(text) => named(&mut text.fill.pattern_image, None, visit),
        _ => {}
    }
}

fn named(file: &mut String, needs: Option<(f64, f64)>, visit: &mut Visit<'_>) {
    if !file.is_empty() {
        visit(file, needs);
    }
}

/// How many pixels, across and down, a whole picture needs for its part that is shown in this box.
fn pixels(box_: &InteractiveRectangle, shown: &Transforms) -> Option<(f64, f64)> {
    let [a, b, c, ..] = &box_.points[..] else { return None };
    let (across, down) = (f64::hypot(b.x - a.x, b.y - a.y), f64::hypot(c.x - b.x, c.y - b.y));
    let part = (shown.crop_matrix.sx.abs(), shown.crop_matrix.sy.abs());
    let needs = (across * SPARE / part.0, down * SPARE / part.1);
    (needs.0.is_finite() && needs.1.is_finite()).then_some(needs)
}

/// This picture with no more pixels than it needs, in the format it has; `None` when it has none to
/// spare, or is no PNG or JPEG.
fn shrunk(bytes: &[u8], needs: (f64, f64)) -> Option<Vec<u8>> {
    let format = match image_kind(bytes) {
        ImageKind::Png => image::ImageFormat::Png,
        ImageKind::Jpeg => image::ImageFormat::Jpeg,
        ImageKind::Unknown => return None,
    };
    let picture = image::load_from_memory_with_format(bytes, format).ok()?;
    let (width, height) = (f64::from(picture.width()), f64::from(picture.height()));
    let scale = (needs.0 / width).max(needs.1 / height);
    if scale >= 1.0 {
        return None;
    }
    let side = |pixels: f64| ((pixels * scale).round() as u32).max(1);
    let size = (side(width), side(height));
    let mut out = Cursor::new(Vec::new());
    if format == image::ImageFormat::Jpeg {
        let small = imageops::resize(&picture.into_rgb8(), size.0, size.1, FilterType::Triangle);
        small.write_with_encoder(JpegEncoder::new_with_quality(&mut out, 90)).ok()?;
    } else {
        // Weighed by how solid each pixel is: what is see-through has no colour to mix in.
        let mut picture = picture.into_rgba32f();
        for pixel in picture.pixels_mut() {
            let [r, g, b, a] = pixel.0;
            pixel.0 = [r * a, g * a, b * a, a];
        }
        let mut small = imageops::resize(&picture, size.0, size.1, FilterType::Triangle);
        for pixel in small.pixels_mut() {
            let [r, g, b, a] = pixel.0;
            pixel.0 = if a > 0.0 { [r / a, g / a, b / a, a] } else { [0.0; 4] };
        }
        image::DynamicImage::ImageRgba32F(small).into_rgba8().write_to(&mut out, format).ok()?;
    }
    let out = out.into_inner();
    (out.len() < bytes.len()).then_some(out)
}
