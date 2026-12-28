//! Where a text item's letters are on its page: the upright box round what is drawn, not round
//! the item's own box. Aligning goes by it, as in the original.

use vello::kurbo::{Rect, Shape};

use super::text::text_units;
use super::{Images, TEXT, TextLayouts, item_transform};
use crate::model::{Placement, TextItem};

/// Do something with the fonts a page with these pictures is drawn in.
pub(super) fn with_fonts<T>(images: &Images, work: impl FnOnce(&mut TextLayouts) -> T) -> T {
    TEXT.with(|layouts| {
        let mut layouts = layouts.borrow_mut();
        for root in images.roots() {
            layouts.add_fonts_for_root(root);
        }
        work(&mut layouts)
    })
}

/// The top-left and bottom-right of the box round a text item's letters, in inches on the page;
/// `None` when it shows no letters. `images` knows the user's install, which has fonts too.
pub fn text_ink(p: &Placement, text: &TextItem, images: &Images) -> Option<[(f64, f64); 2]> {
    // The letters exactly as the page shows them.
    let (width, height) = (p.size.width, p.size.height);
    let units = with_fonts(images, |layouts| text_units(text, width, height, layouts));
    let to_page = item_transform(p, 1.0);
    let boxes = units.iter().map(|unit| (to_page * &unit.path).bounding_box());
    boxes.reduce(|a: Rect, b| a.union(b)).map(|r| [(r.x0, r.y0), (r.x1, r.y1)])
}
