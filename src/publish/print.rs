//! Pages laid out on sheets of paper, for printing: a sheet for each page, and a PDF file of them.
//!
//! The [`system`] part finds the printers and hands them those sheets. What is decided here is in
//! `research/printing.md`.

use super::images::{full_size, page_jpeg};
use super::pdf::{self, Picture, Sheet};
use super::{Progress, PublishError};
use crate::model::{Page, Size};
use crate::page_render::{Gpu, Images};

pub mod system;

/// The edge most printers cannot print on, in inches.
const MARGIN: f64 = 0.25;

/// The sheets most printers know: the name here and to the printing system, and inches.
const PAPERS: [(&str, &str, f64, f64); 14] = [
    ("Letter", "Letter", 8.5, 11.0),
    ("Legal", "Legal", 8.5, 14.0),
    ("Executive", "Executive", 7.25, 10.5),
    ("Statement", "Statement", 5.5, 8.5),
    ("Tabloid", "Tabloid", 11.0, 17.0),
    ("12 x 12 inches", "12x12", 12.0, 12.0),
    ("13 x 19 inches", "13x19", 13.0, 19.0),
    ("8 x 10 inches", "8x10", 8.0, 10.0),
    ("5 x 7 inches", "5x7", 5.0, 7.0),
    ("4 x 6 inches", "4x6", 4.0, 6.0),
    ("A3", "A3", 297.0 / 25.4, 420.0 / 25.4),
    ("A4", "A4", 210.0 / 25.4, 297.0 / 25.4),
    ("A5", "A5", 148.0 / 25.4, 210.0 / 25.4),
    ("A6", "A6", 105.0 / 25.4, 148.0 / 25.4),
];

/// A kind of paper, upright.
#[derive(Debug, Clone, PartialEq)]
pub struct Paper {
    pub name: String,
    /// The printing system's name for it.
    pub media: String,
    pub size: Size,
    /// The edge that stays white, in inches.
    pub margin: f64,
}

impl Paper {
    /// All sheets known here.
    pub fn all() -> Vec<Paper> {
        PAPERS.iter().filter_map(|(_, media, ..)| Paper::of(media)).collect()
    }

    /// The one the printing system calls this; `None` when it is not known here.
    pub fn of(media: &str) -> Option<Paper> {
        let (plain, margin) = match media.strip_suffix(".Borderless") {
            Some(plain) => (plain, 0.0),
            None => (media, MARGIN),
        };
        let known = PAPERS.iter().find(|one| one.1 == plain);
        let (name, width, height) = match known {
            Some((name, _, width, height)) => (name.to_string(), *width, *height),
            // Others are named by their inches, such as 3.5x5.
            None => {
                let (width, height) = plain.split_once('x')?;
                let name = format!("{width} x {height} inches");
                let side =
                    |text: &str| text.parse().ok().filter(|side| (1.0..=200.0).contains(side));
                (name, side(width)?, side(height)?)
            }
        };
        let borderless = if margin == 0.0 { ", borderless" } else { "" };
        let name = format!("{name}{borderless}");
        Some(Paper { name, media: media.to_string(), size: Size::new(width, height), margin })
    }
}

impl Default for Paper {
    fn default() -> Paper {
        let (name, media, width, height) = PAPERS[0];
        let size = Size::new(width, height);
        Paper { name: name.to_string(), media: media.to_string(), size, margin: MARGIN }
    }
}

/// How large a page is printed. It always keeps its shape.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Scaling {
    /// At its own size, or smaller when it does not fit inside the paper's margins.
    Shrink,
    /// As large as fits inside the paper's margins.
    Fit,
    /// As large as fits in this size, whatever the paper.
    Size(Size),
}

/// How pages lie on the paper.
#[derive(Debug, Clone, PartialEq)]
pub struct Layout {
    pub paper: Paper,
    pub landscape: bool,
    pub scaling: Scaling,
}

impl Layout {
    /// The paper's size, turned as it is printed on.
    pub fn sheet(&self) -> Size {
        let Size { width, height } = self.paper.size;
        if self.landscape { Size::new(height, width) } else { Size::new(width, height) }
    }

    /// Where a page of this size lies on the sheet, in inches: left, top, width, height. It is in
    /// the middle, and can reach over the edges.
    pub fn place(&self, page: Size) -> [f64; 4] {
        let sheet = self.sheet();
        let within = |room: Size| (room.width / page.width).min(room.height / page.height);
        let edges = 2.0 * self.paper.margin;
        let inside = within(Size::new(sheet.width - edges, sheet.height - edges));
        let scale = match self.scaling {
            Scaling::Shrink => inside.min(1.0),
            Scaling::Fit => inside,
            Scaling::Size(size) => within(size),
        };
        let (width, height) = (page.width * scale, page.height * scale);
        [(sheet.width - width) / 2.0, (sheet.height - height) / 2.0, width, height]
    }
}

/// Pages to print.
#[derive(Debug, Clone)]
pub struct PrintJob {
    /// The scrapbook's name.
    pub title: String,
    pub pages: Vec<Page>,
    pub layout: Layout,
    /// How often each page comes in the file before the next one does: copies that are not
    /// collated. The printing system cannot be relied on for those.
    pub each: u32,
    /// Whether it is printed on both sides of the paper.
    pub two_sided: bool,
}

/// The sheets of a job, drawn and laid out, ready for a printing system.
#[derive(Debug, Clone, PartialEq)]
pub struct Sheets {
    pub title: String,
    /// Whether the paper is turned. The sheets' sizes are as turned.
    pub landscape: bool,
    pub sheets: Vec<Sheet>,
    /// The places of the sheets in the order they are printed in, each as often as it comes; `None`
    /// is an empty side.
    pub order: Vec<Option<usize>>,
}

impl Sheets {
    /// The PDF file with these sheets as its pages.
    pub fn pdf(&self) -> Vec<u8> {
        pdf::bytes(&self.title, &self.sheets, &self.order)
    }
}

/// The places of the pages in the order they are printed in; `None` is an empty side.
fn order(count: usize, each: u32, two_sided: bool) -> Vec<Option<usize>> {
    let pages: Vec<usize> = (0..count).collect();
    let mut order = Vec::new();
    // What is on one piece of paper stays together.
    for paper in pages.chunks(if two_sided { 2 } else { 1 }) {
        for _ in 0..each.max(1) {
            order.extend(paper.iter().copied().map(Some));
            if each > 1 && two_sided && paper.len() == 1 {
                order.push(None);
            }
        }
    }
    order
}

impl PrintJob {
    /// Draw the sheets to print, with the pictures from `images`.
    pub fn sheets(
        &self,
        gpu: &mut Gpu,
        images: &Images,
        progress: &Progress,
    ) -> Result<Sheets, PublishError> {
        let mut sheets = Vec::new();
        for (at, page) in self.pages.iter().enumerate() {
            let part = progress.part(at, self.pages.len());
            let size = full_size(page);
            let jpeg = page_jpeg(gpu, page, images, size, 95, part)?;
            let picture = Picture { jpeg, size };
            sheets.push(Sheet {
                size: self.layout.sheet(),
                place: self.layout.place(page.size),
                picture,
            });
        }
        let order = order(sheets.len(), self.each, self.two_sided);
        Ok(Sheets { title: self.title.clone(), landscape: self.layout.landscape, sheets, order })
    }
}

#[cfg(test)]
mod tests {
    use super::order;

    #[test]
    fn copies_not_collated_keep_each_paper_whole() {
        let some = |pages: &[usize]| pages.iter().copied().map(Some).collect::<Vec<_>>();
        assert_eq!(order(3, 1, false), some(&[0, 1, 2]));
        assert_eq!(order(3, 1, true), some(&[0, 1, 2]));
        assert_eq!(order(2, 3, false), some(&[0, 0, 0, 1, 1, 1]));
        let odd = [Some(0), Some(1), Some(0), Some(1), Some(2), None, Some(2), None];
        assert_eq!(order(3, 2, true), odd);
    }
}
