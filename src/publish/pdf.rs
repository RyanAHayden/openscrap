//! All pages as one PDF file: a page of the PDF for each, at its size in inches, with its picture
//! over all of it. What is decided here is in `research/publishing-pdf-html.md`.

use std::path::PathBuf;

use pdf_writer::{Content, Filter, Finish, Name, Pdf, Rect, Ref, TextStr};

use super::images::{page_jpeg, write_file};
use super::{Progress, PublishError};
use crate::model::{Page, Size};
use crate::page_render::{self, Gpu, Images};

/// The pixels per inch for the screen, on a page that has as many.
const SCREEN: f64 = 96.0;

/// The longest side a PDF page may have, in its own units.
const MOST_UNITS: f64 = 14_400.0;

/// How sharp the pages are.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PdfResolution {
    /// As sharp as the page itself.
    Print,
    /// Less sharp, for a smaller file.
    Screen,
}

impl PdfResolution {
    /// The size of this page's picture in pixels, and its JPEG quality.
    fn picture(self, page: &Page) -> ((u32, u32), u8) {
        let (pixels_per_inch, quality) = match self {
            PdfResolution::Print => (page.dpi(), 95),
            PdfResolution::Screen => (page.dpi().min(SCREEN), 80),
        };
        (page_render::pixel_size(page, pixels_per_inch), quality)
    }
}

/// A PDF file to make.
#[derive(Debug, Clone)]
pub struct PdfJob {
    /// The scrapbook's name: a PDF viewer shows it.
    pub title: String,
    pub pages: Vec<Page>,
    pub resolution: PdfResolution,
    pub file: PathBuf,
}

/// A page's picture, ready for the PDF.
#[derive(Debug, Clone, PartialEq)]
pub struct Picture {
    pub jpeg: Vec<u8>,
    /// Its pixels, across and down.
    pub size: (u32, u32),
}

/// A page of the PDF, with one picture on it.
#[derive(Debug, Clone, PartialEq)]
pub struct Sheet {
    /// Its size in inches.
    pub size: Size,
    /// Where the picture lies on it, in inches: left, top, width, height.
    pub place: [f64; 4],
    pub picture: Picture,
}

impl PdfJob {
    /// Make the file, with the pictures from `images`. It is written whole or not at all.
    pub fn run(
        &self,
        gpu: &mut Gpu,
        images: &Images,
        progress: &Progress,
    ) -> Result<(), PublishError> {
        let mut sheets = Vec::new();
        for (at, page) in self.pages.iter().enumerate() {
            let part = progress.part(at, self.pages.len());
            let (size, quality) = self.resolution.picture(page);
            let jpeg = page_jpeg(gpu, page, images, size, quality, part)?;
            let place = [0.0, 0.0, page.size.width, page.size.height];
            sheets.push(Sheet { size: page.size, place, picture: Picture { jpeg, size } });
        }
        let order: Vec<_> = (0..sheets.len()).map(Some).collect();
        Ok(write_file(&self.file, &bytes(&self.title, &sheets, &order))?)
    }
}

/// The PDF file with these sheets as its pages, in this order: the places of the sheets, each as
/// often as it comes, or `None` for an empty page.
pub(super) fn bytes(title: &str, sheets: &[Sheet], order: &[Option<usize>]) -> Vec<u8> {
    let (catalog, tree, info) = (Ref::new(1), Ref::new(2), Ref::new(3));
    // Each sheet has two parts, after those of the whole file. Then come the pages.
    let part = |sheet: usize, part: i32| Ref::new(4 + 2 * sheet as i32 + part);
    let page_ref = |page: usize| part(sheets.len(), page as i32);
    // How many points a sheet's unit is, and its sides in that unit. A page longer than a PDF's
    // units reach has larger ones.
    let measure = |size: &Size| {
        let points = [size.width * 72.0, size.height * 72.0];
        let unit = (points[0].max(points[1]) / MOST_UNITS).ceil().max(1.0);
        (unit, points.map(|side| (side / unit) as f32))
    };
    let mut pdf = Pdf::new();
    pdf.catalog(catalog).pages(tree);
    pdf.pages(tree).kids((0..order.len()).map(page_ref)).count(order.len() as i32);
    pdf.document_info(info).title(TextStr(title)).producer(TextStr(crate::NAME));
    for (at, shown) in order.iter().enumerate() {
        // An empty one is as large as the first.
        let Some(sheet) = sheets.get(shown.unwrap_or(0)) else { continue };
        let (unit, [width, height]) = measure(&sheet.size);
        let mut one = pdf.page(page_ref(at));
        one.parent(tree).media_box(Rect::new(0.0, 0.0, width, height));
        if unit > 1.0 {
            one.user_unit(unit as f32);
        }
        if let Some(sheet) = *shown {
            one.contents(part(sheet, 0));
            one.resources().x_objects().pair(Name(b"Page"), part(sheet, 1));
        } else {
            one.resources();
        }
        one.finish();
    }
    for (at, Sheet { size, place, picture }) in sheets.iter().enumerate() {
        let (content_ref, picture_ref) = (part(at, 0), part(at, 1));
        let (unit, [_, height]) = measure(size);
        let mut content = Content::new();
        content.save_state();
        // A PDF's places are counted from the bottom.
        let [left, top, wide, high] = place.map(|inches| (inches * 72.0 / unit) as f32);
        content.transform([wide, 0.0, 0.0, high, left, height - top - high]);
        content.x_object(Name(b"Page"));
        content.restore_state();
        pdf.stream(content_ref, &content.finish());

        let mut image = pdf.image_xobject(picture_ref, &picture.jpeg);
        image.filter(Filter::DctDecode);
        image.width(picture.size.0 as i32).height(picture.size.1 as i32);
        image.color_space().device_rgb();
        image.bits_per_component(8);
    }
    pdf.finish()
}
