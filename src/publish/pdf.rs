//! All pages as one PDF file: a page of the PDF for each, at its size in inches, with its picture
//! over all of it. What is decided here is in `research/publishing-pdf-html.md`.

use std::path::PathBuf;

use pdf_writer::{Content, Filter, Finish, Name, Pdf, Rect, Ref, TextStr};

use super::images::{page_jpeg, write_file};
use super::{Progress, PublishError};
use crate::model::Page;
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
struct Picture {
    jpeg: Vec<u8>,
    size: (u32, u32),
}

impl PdfJob {
    /// Make the file, with the pictures from `images`. It is written whole or not at all.
    pub fn run(
        &self,
        gpu: &mut Gpu,
        images: &Images,
        progress: &Progress,
    ) -> Result<(), PublishError> {
        let mut pictures = Vec::new();
        for (at, page) in self.pages.iter().enumerate() {
            let part = progress.part(at, self.pages.len());
            let (size, quality) = self.resolution.picture(page);
            let jpeg = page_jpeg(gpu, page, images, size, quality, part)?;
            pictures.push(Picture { jpeg, size });
        }
        Ok(write_file(&self.file, &self.bytes(&pictures))?)
    }

    fn bytes(&self, pictures: &[Picture]) -> Vec<u8> {
        let (catalog, tree, info) = (Ref::new(1), Ref::new(2), Ref::new(3));
        // Each page has three parts, after those of the whole file.
        let part = |page: usize, part: i32| Ref::new(4 + 3 * page as i32 + part);
        let mut pdf = Pdf::new();
        pdf.catalog(catalog).pages(tree);
        let kids = (0..self.pages.len()).map(|at| part(at, 0));
        pdf.pages(tree).kids(kids).count(self.pages.len() as i32);
        pdf.document_info(info).title(TextStr(&self.title)).producer(TextStr(crate::NAME));
        for (at, (page, picture)) in self.pages.iter().zip(pictures).enumerate() {
            let (page_ref, content_ref, picture_ref) = (part(at, 0), part(at, 1), part(at, 2));
            let points = [page.size.width * 72.0, page.size.height * 72.0];
            // A page longer than a PDF's units reach has larger ones.
            let unit = (points[0].max(points[1]) / MOST_UNITS).ceil().max(1.0);
            let [width, height] = points.map(|side| (side / unit) as f32);
            let mut one = pdf.page(page_ref);
            one.parent(tree).media_box(Rect::new(0.0, 0.0, width, height));
            if unit > 1.0 {
                one.user_unit(unit as f32);
            }
            one.contents(content_ref);
            one.resources().x_objects().pair(Name(b"Page"), picture_ref);
            one.finish();

            let mut content = Content::new();
            content.save_state();
            content.transform([width, 0.0, 0.0, height, 0.0, 0.0]);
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
}
