//! How much room on the graphics card the pictures of a page will take, before they are read.

use vello::kurbo::Rect;

use super::loading::item_source;
use crate::model::{Page, Paper};

/// The pixels a picture is drawn from, for each it shows at: up to four when it is halved, with some
/// more for its shadow.
const DRAWN_FROM: f64 = 2.0;
/// The least bytes for one picture: a paper or a cut-out picture is drawn from more than it shows.
const LEAST: f64 = 1_000_000.0;

/// About how many bytes of pictures this part of the page (in its pixels) is drawn from.
pub(crate) fn picture_bytes(page: &Page, pixels_per_inch: f64, part: Rect) -> usize {
    let bytes = |width: f64, height: f64| {
        (width * height * pixels_per_inch * pixels_per_inch * 4.0 * DRAWN_FROM).max(LEAST)
    };
    let in_view = page.items().iter().filter(|item| item_source(item).is_some()).filter(|item| {
        let (place, size) = (item.placement.centre(), item.placement.size);
        // However it is turned.
        let reach = size.width.hypot(size.height) / 2.0;
        let around = Rect::from_center_size(place, (reach * 2.0, reach * 2.0));
        around.scale_from_origin(pixels_per_inch).overlaps(part)
    });
    let items: f64 =
        in_view.map(|item| bytes(item.placement.size.width, item.placement.size.height)).sum();
    let background = match &page.background {
        Paper::Image(_) => bytes(page.size.width, page.size.height),
        Paper::Solid(_) => 0.0,
    };
    (items + background) as usize
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{ItemKind, Placement, Size};

    #[test]
    fn only_pictures_in_view_take_room() {
        let mut page = Page::new(Size::new(10.0, 10.0));
        let all = Rect::new(0.0, 0.0, 1000.0, 1000.0);
        assert_eq!(picture_bytes(&page, 100.0, all), 0);
        for x in [0.0, 6.0] {
            let kind = ItemKind::Photo { source: "photo.jpg".into() };
            page.add(kind, Placement::new(x, 1.0, 4.0, 4.0));
        }
        page.add(ItemKind::Photo { source: String::new() }, Placement::new(1.0, 1.0, 4.0, 4.0));
        let two = picture_bytes(&page, 100.0, all);
        assert_eq!(two, 2 * 400 * 400 * 4 * 2);
        assert_eq!(picture_bytes(&page, 100.0, Rect::new(0.0, 0.0, 300.0, 900.0)), two / 2);
        // Zoomed in they take more.
        assert_eq!(picture_bytes(&page, 200.0, Rect::new(0.0, 0.0, 2000.0, 2000.0)), two * 4);
    }
}
