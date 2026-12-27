//! Where a text item's letters are on its page: the upright box round what is drawn, not round
//! the item's own box. Aligning goes by it, as in the original.

use vello::kurbo::{Rect, Shape};

use super::text::text_units;
use super::{Images, TEXT, item_transform};
use crate::model::{Placement, TextItem};

/// The top-left and bottom-right of the box round a text item's letters, in inches on the page;
/// `None` when it shows no letters. `images` knows the user's install, which has fonts too.
pub fn text_ink(p: &Placement, text: &TextItem, images: &Images) -> Option<[(f64, f64); 2]> {
    // The letters exactly as the page shows them.
    let units = TEXT.with(|layouts| {
        let mut layouts = layouts.borrow_mut();
        for root in images.roots() {
            layouts.add_fonts_for_root(root);
        }
        text_units(text, p.size.width, p.size.height, &mut layouts)
    });
    let to_page = item_transform(p, 1.0);
    let boxes = units.iter().map(|unit| (to_page * &unit.path).bounding_box());
    boxes.reduce(|a: Rect, b| a.union(b)).map(|r| [(r.x0, r.y0), (r.x1, r.y1)])
}
