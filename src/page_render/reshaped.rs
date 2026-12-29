//! The shadow of an object while it is resized, turned or bent: the window does not wait for a sharp
//! one at every step. It is drawn from one made for another size or turn of the same object, stretched
//! and turned to where the object is now. A text whose letters lie otherwise than before has a small one
//! made of them at once ([`small_scale`]). The sharp shadow is made beside the window once the object stays as it is
//! ([`super::follow`]).

use vello::kurbo::{Affine, Vec2};

use crate::model::Placement;

/// The size (inches) and the turn (degrees) of the object a shadow is of.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Shape {
    size: (f64, f64),
    turn: f64,
}

impl Shape {
    pub(super) fn of(p: &Placement) -> Shape {
        Shape { size: (p.size.width, p.size.height), turn: p.rotation }
    }

    /// How far a shadow made for this shape is from one for the other: how much it is stretched. A
    /// turn takes nothing away from it.
    pub(super) fn apart(&self, other: &Shape) -> f64 {
        let stretched = |a: f64, b: f64| if a == b { 0.0 } else { (a / b).abs().ln().abs() };
        stretched(self.size.0, other.size.0) + stretched(self.size.1, other.size.1)
    }

    /// Takes the places round the middle of an object of this shape to those round the middle of one
    /// of the other.
    pub(super) fn to(self, other: &Shape) -> Affine {
        if self == *other {
            return Affine::IDENTITY;
        }
        let times = |from: f64, to: f64| if from > 0.0 { to / from } else { 1.0 };
        Affine::rotate(other.turn.to_radians())
            * Affine::scale_non_uniform(
                times(self.size.0, other.size.0),
                times(self.size.1, other.size.1),
            )
            * Affine::rotate(-self.turn.to_radians())
    }

    /// The same for places from the unturned object's top left corner.
    pub(super) fn to_from_corner(self, other: &Shape) -> Affine {
        if self == *other {
            return Affine::IDENTITY;
        }
        let middle = |shape: &Shape| Vec2::new(shape.size.0 / 2.0, shape.size.1 / 2.0);
        Affine::translate(middle(other)) * self.to(other) * Affine::translate(-middle(&self))
    }
}

/// How far a small shadow is blurred, in its own pixels, and its longest side at most.
const SMALL_BLUR: f64 = 3.0;
const SMALL_SIDE: f64 = 512.0;

/// How many pixels a small shadow has for one of the page's, when it is blurred this far and this long
/// there. It is made in a moment, and looks much like the sharp one, as a blur has nothing fine in it.
pub(super) fn small_scale(blur: f64, longest: f64) -> f64 {
    (SMALL_BLUR / blur.max(SMALL_BLUR)).min(SMALL_SIDE / longest.max(SMALL_SIDE))
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;
    use std::time::{Duration, Instant};

    use vello::kurbo::Point;

    use super::*;
    use crate::model::{ItemKind, Page, PictureLook, Shadow, Size, TextItem};
    use crate::page_render::atlas::pictures;
    use crate::page_render::follow::OnCard;
    use crate::page_render::{Images, screen_scene};

    #[test]
    fn a_shape_is_taken_to_another_with_its_corners() {
        let from = Placement::new(1.0, 2.0, 2.0, 1.0).rotated(90.0);
        let to = Placement::new(5.0, 1.0, 6.0, 4.0).rotated(-90.0);
        let there = Shape::of(&from).to(&Shape::of(&to));
        // The top left corner of the first, turned to the right: up and to the right of the middle.
        let at = there * Point::new(0.5, -1.0);
        // That of the other, turned to the left: down and to the left.
        assert!((at - Point::new(-2.0, 3.0)).hypot() < 1e-9, "{at:?}");
        // From the unturned corners: the middle goes to the middle.
        let middle = Shape::of(&from).to_from_corner(&Shape::of(&to)) * Point::new(1.0, 0.5);
        assert!((middle - Point::new(3.0, 2.0)).hypot() < 1e-9, "{middle:?}");
    }

    #[test]
    fn a_turn_costs_nothing_and_a_stretch_does() {
        let shape = |w, h, turn| Shape::of(&Placement::new(0.0, 0.0, w, h).rotated(turn));
        let one = shape(2.0, 1.0, 0.0);
        assert_eq!(one.apart(&shape(2.0, 1.0, 30.0)), 0.0);
        assert!(one.apart(&shape(2.2, 1.0, 0.0)) < one.apart(&shape(4.0, 1.0, 0.0)));
    }

    #[test]
    fn a_small_shadow_is_small_and_still_blurred() {
        assert_eq!(small_scale(12.0, 300.0), 0.25);
        // One that is hardly blurred keeps its size, unless it is long.
        assert_eq!(small_scale(1.0, 300.0), 1.0);
        assert_eq!(small_scale(1.0, 2048.0), 0.25);
    }

    /// The ids of the pictures on the page as the window draws it, for a card with this on it.
    fn drawn(page: &Page, images: &mut Images, card: Option<OnCard>) -> HashSet<u64> {
        images.follow(false, card);
        let scene = screen_scene(page, images, 96.0, || ());
        pictures(&scene).iter().map(|picture| picture.data.id()).collect()
    }

    /// Have all that is wanted made beside the window.
    fn wait(images: &mut Images) {
        images.start_loading();
        let began = Instant::now();
        while images.makes_more() {
            assert!(began.elapsed() < Duration::from_secs(60), "it is never made");
            images.take_loaded();
            std::thread::sleep(Duration::from_millis(1));
        }
    }

    /// A card without room is given nothing for a text that was bent, not even the sharp shadow once it
    /// is there: the window would make a new renderer for it. The card that starts anew has it.
    #[test]
    fn a_bent_text_sends_nothing_to_a_full_card() {
        let mut page = Page::new(Size::new(8.0, 6.0));
        let text = TextItem::ribbon("The best days of the year");
        let id = page.add(ItemKind::Text(text.clone()), Placement::new(1.0, 1.0, 5.0, 2.0));
        let shadow = Shadow { enabled: true, ..Shadow::default() };
        page.set_look(id, PictureLook { shadow, ..PictureLook::default() }).unwrap();
        let mut images = Images::new();
        while drawn(&page, &mut images, None).is_empty() || images.page_loads() {
            wait(&mut images);
        }
        let there = drawn(&page, &mut images, None);
        assert_eq!(there.len(), 1);

        let curve = vec![(0.0, 0.2), (0.5, 0.9), (1.0, 0.1)];
        let mut bent = Page::new(page.size);
        let id = bent
            .add(ItemKind::Text(TextItem { curve, ..text }), Placement::new(1.0, 1.0, 5.0, 2.0));
        bent.set_look(id, PictureLook { shadow, ..PictureLook::default() }).unwrap();
        // With room a small one is sent at once.
        let card = OnCard { pictures: there.clone(), full: false };
        assert_eq!(drawn(&bent, &mut images, Some(card)).difference(&there).count(), 1);
        for sharp_is_there in [false, true] {
            let card = OnCard { pictures: there.clone(), full: true };
            assert!(drawn(&bent, &mut images, Some(card)).is_subset(&there));
            assert_eq!(images.wanted().len(), usize::from(sharp_is_there));
            assert!(images.unfinished().rough);
            wait(&mut images);
        }
    }
}
