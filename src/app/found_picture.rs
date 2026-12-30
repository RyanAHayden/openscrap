//! The small picture in the tile of something found on the internet. It is never just blank: one
//! that is still loading and one that could not be loaded say so, and a drawing that would not be
//! seen on the tile, such as a white one, gets a grey ground.

use egui::{Align2, Color32, CornerRadius, FontId, Rect, Theme, Ui, pos2, vec2};
use image::{Rgba, RgbaImage};

use super::colours::windows;
use super::icons;
use super::open::Picture;

/// Behind a drawing that would not be seen: white, black and strong colours all are on this.
const GROUND: Color32 = Color32::from_gray(200);
/// How much lighter or darker than the tile a pixel is that can be seen.
const SEEN: i32 = 32;

/// Whether a picture can be seen on a tile, in the light look and in Dark Mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Contrast {
    light: bool,
    dark: bool,
}

impl Contrast {
    /// That of a picture that can be seen everywhere.
    pub(super) const ENOUGH: Contrast = Contrast { light: true, dark: true };

    pub(super) fn of(picture: &RgbaImage) -> Contrast {
        let on = |tile: Color32| {
            // Without clear parts it covers the tile, and no ground would show.
            if picture.pixels().all(|pixel| pixel.0[3] == 255) {
                return true;
            }
            let drawn = picture.pixels().filter(|pixel| i32::from(pixel.0[3]) >= SEEN);
            let (seen, all) = drawn.fold((0, 0), |(seen, all), pixel| {
                (seen + usize::from(differs(pixel, tile)), all + 1)
            });
            // A thin edge alone, as a white drawing gets when it is made small, is not enough.
            all > 0 && seen * 4 >= all
        };
        Contrast { light: on(windows::LIGHT.field), dark: on(windows::DARK.field) }
    }

    fn is_enough(self, theme: Theme) -> bool {
        match theme {
            Theme::Light => self.light,
            Theme::Dark => self.dark,
        }
    }
}

/// Whether this pixel can be told from the tile it is drawn on.
fn differs(pixel: &Rgba<u8>, tile: Color32) -> bool {
    let [r, g, b, a] = pixel.0.map(i32::from);
    let strength = |ink: i32, under: u8| ((ink - i32::from(under)) * a / 255).abs();
    [(r, tile.r()), (g, tile.g()), (b, tile.b())]
        .into_iter()
        .any(|(ink, under)| strength(ink, under) >= SEEN)
}

/// Draw it in this frame.
pub(super) fn draw(ui: &Ui, frame: Rect, picture: &Picture, contrast: Contrast) {
    let painter = ui.painter();
    let colours = windows::of(ui.ctx());
    let say = |at: f32, words: &str| {
        let at = pos2(frame.center().x, at);
        painter.text(at, Align2::CENTER_CENTER, words, FontId::proportional(11.0), colours.hint);
    };
    match picture {
        Picture::NotRead => {
            painter.rect_filled(frame, CornerRadius::ZERO, colours.field_off);
            say(frame.center().y, "Loading...");
        }
        Picture::Missing => {
            painter.rect_filled(frame, CornerRadius::ZERO, colours.field_off);
            let icon = Rect::from_center_size(frame.center() - vec2(0.0, 14.0), vec2(32.0, 32.0));
            icons::draw(painter, icon, icons::photo, false);
            say(frame.center().y + 14.0, "No preview");
        }
        Picture::Shown(texture) => {
            if !contrast.is_enough(ui.ctx().theme()) {
                painter.rect_filled(frame, CornerRadius::ZERO, GROUND);
            }
            let shown = Rect::from_center_size(frame.center(), texture.resolution_vec2());
            let whole = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
            painter.image(texture.id(), shown, whole, Color32::WHITE);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 96 by 96, clear but for a bar of this ink.
    fn bar(ink: [u8; 4]) -> Contrast {
        let picture = |_, y| if y < 20 { Rgba(ink) } else { Rgba([0; 4]) };
        Contrast::of(&RgbaImage::from_fn(96, 96, picture))
    }

    #[test]
    fn a_drawing_is_seen_only_where_it_is_not_like_the_tile() {
        let seen = |light, dark| Contrast { light, dark };
        assert_eq!(bar([250, 250, 250, 255]), seen(false, true));
        assert_eq!(bar([255, 255, 230, 255]), seen(false, true), "pale cream");
        assert_eq!(bar([20, 20, 20, 255]), seen(true, false));
        assert_eq!(bar([220, 30, 40, 255]), seen(true, true));
        assert_eq!(bar([0, 0, 0, 12]), seen(false, false), "nearly clear");
        assert_eq!(bar([255, 255, 160, 255]), seen(true, true), "light yellow is no white");
        let edged = RgbaImage::from_fn(96, 96, |x, y| match (x, y) {
            (_, 20..) => Rgba([0; 4]),
            (_, 0 | 19) | (0 | 95, _) => Rgba([128, 128, 128, 128]),
            _ => Rgba([255; 4]),
        });
        assert_eq!(Contrast::of(&edged), seen(false, true), "only its edge is seen");
        let photo = RgbaImage::from_pixel(96, 96, Rgba([255; 4]));
        assert_eq!(Contrast::of(&photo), seen(true, true), "no ground would show");
    }
}
