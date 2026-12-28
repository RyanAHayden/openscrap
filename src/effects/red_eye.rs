//! Red Eye Removal: the red of a flash in an eye is made a dark grey, inside a box only.
//!
//! The two settings say which pixels are red. How they do was decided here, as the original's rule
//! is not known: see `research/effects.md`, section 9.

use image::RgbaImage;

/// What counts as red.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RedEye {
    /// How strong a colour must be, in percent: 0 is grey, 100 a pure colour.
    pub saturation_threshold: u32,
    /// How far from pure red a colour can be, in degrees of the colour circle, on either side.
    pub color_range: u32,
}

impl Default for RedEye {
    fn default() -> RedEye {
        RedEye { saturation_threshold: 50, color_range: 15 }
    }
}

/// A box in a picture, in its pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Area {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

/// How much weaker than the threshold a colour can be and still be changed in part, so that the
/// changed spot has no hard edge.
const SOFT_SATURATION: f32 = 0.1;
/// The same for the colour range, in degrees.
const SOFT_RANGE: f32 = 5.0;

/// The picture with the red inside `area` taken away. All outside it, and how see-through each
/// pixel is, stays.
pub fn red_eye(picture: &RgbaImage, settings: RedEye, area: Area) -> RgbaImage {
    let mut out = picture.clone();
    let right = area.x.saturating_add(area.width).min(out.width());
    let bottom = area.y.saturating_add(area.height).min(out.height());
    for y in area.y..bottom {
        for x in area.x..right {
            let p = out.get_pixel_mut(x, y);
            let share = redness([p[0], p[1], p[2]], settings);
            if share > 0.0 {
                // The flash is in the red alone: the other two tell how dark the pupil is.
                let grey = (f32::from(p[1]) + f32::from(p[2])) / 2.0;
                for c in &mut p.0[..3] {
                    *c = (f32::from(*c) + (grey - f32::from(*c)) * share).round() as u8;
                }
            }
        }
    }
    out
}

/// How far this colour is one to change: 0 not at all, 1 fully.
fn redness([r, g, b]: [u8; 3], settings: RedEye) -> f32 {
    let (most, least) = (r.max(g).max(b), r.min(g).min(b));
    if r != most || most == least {
        // Red is not the strongest, which puts it 60 degrees away or more; or a grey.
        return 0.0;
    }
    let spread = f32::from(most - least);
    let saturation = spread / f32::from(most);
    let degrees = 60.0 * (f32::from(g) - f32::from(b)).abs() / spread;
    let threshold = settings.saturation_threshold as f32 / 100.0;
    let strong = 1.0 - (threshold - saturation) / SOFT_SATURATION;
    let near = 1.0 - (degrees - settings.color_range as f32) / SOFT_RANGE;
    strong.clamp(0.0, 1.0) * near.clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::Rgba;

    fn changed(colour: [u8; 3], settings: RedEye) -> [u8; 3] {
        let [r, g, b] = colour;
        let picture = RgbaImage::from_pixel(1, 1, Rgba([r, g, b, 200]));
        let made = red_eye(&picture, settings, Area { x: 0, y: 0, width: 9, height: 9 });
        let [r, g, b, a] = made.get_pixel(0, 0).0;
        assert_eq!(a, 200);
        [r, g, b]
    }

    #[test]
    fn red_becomes_dark_and_what_is_round_it_stays() {
        let set = RedEye::default();
        assert_eq!(changed([210, 40, 50], set), [45; 3]);
        // Skin, light, dark and lit by a flash; white, a brown and a blue iris, black.
        for colour in [
            [224, 172, 140],
            [210, 150, 110],
            [141, 85, 36],
            [225, 160, 150],
            [250, 248, 248],
            [97, 71, 41],
            [70, 110, 160],
            [0, 0, 0],
        ] {
            assert_eq!(changed(colour, set), colour);
        }
    }

    #[test]
    fn the_settings_say_what_is_red() {
        let set = |saturation_threshold, color_range| RedEye { saturation_threshold, color_range };
        // A pale red, 40 percent strong.
        let pale = [200, 120, 120];
        assert_eq!(changed(pale, set(60, 20)), pale);
        assert_eq!(changed(pale, set(40, 20)), [120; 3]);
        // An orange, 30 degrees from red.
        let orange = [200, 100, 0];
        assert_eq!(changed(orange, set(40, 20)), orange);
        assert_eq!(changed(orange, set(40, 30)), [50; 3]);
        // Half way over the soft edge, half is changed.
        assert_eq!(changed(pale, set(45, 20)), [160, 120, 120]);
    }
}
