//! The brush of the Eraser window, and the strokes it makes on an eraser's mask: one grey per
//! pixel of the picture, where white keeps the picture and black erases it.

use egui::{Pos2, Rect, Vec2, pos2, vec2};
use image::GrayImage;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Brush {
    pub round: bool,
    /// Its width, in pixels of the picture.
    pub size: u32,
    /// How much of it, from the edge in, fades out, in percent.
    pub softness: u32,
    /// How much of the picture one stroke leaves, in percent.
    pub transparency: u32,
}

impl Default for Brush {
    /// The original's.
    fn default() -> Brush {
        Brush { round: true, size: 50, softness: 40, transparency: 0 }
    }
}

impl Brush {
    /// How far from its middle it reaches.
    fn reach(&self) -> f32 {
        self.size as f32 / 2.0 + 0.5
    }

    /// How much it does this far from its middle: 1 is all.
    fn cover(&self, far: f32) -> f32 {
        // A hard edge still goes over one pixel, or it would have steps.
        let fade = (self.size as f32 / 2.0 * self.softness as f32 / 100.0).max(1.0);
        let part = ((self.reach() - far) / fade).clamp(0.0, 1.0);
        part * part * (3.0 - 2.0 * part)
    }

    /// How much a stroke that only touches one place does this far from there: 1 is all.
    pub fn touch(&self, off: Vec2) -> f32 {
        self.cover(self.far(off, Vec2::ZERO)) * self.strength()
    }

    fn strength(&self) -> f32 {
        1.0 - self.transparency.min(100) as f32 / 100.0
    }

    /// How far a place is from the line that goes from here by `along`: as the crow flies for a
    /// round brush, along the longer side for a square one. `off` is from the line's start.
    fn far(&self, off: Vec2, along: Vec2) -> f32 {
        let at = |t: f32| off - along * t.clamp(0.0, 1.0);
        if self.round {
            let long = along.length_sq();
            return at(if long > 0.0 { off.dot(along) / long } else { 0.0 }).length();
        }
        // The nearest place is an end, or where one side, or both alike, count.
        let part = |of: f32, by: f32| if by.abs() > 1e-6 { of / by } else { 0.0 };
        let places = [
            0.0,
            1.0,
            part(off.x, along.x),
            part(off.y, along.y),
            part(off.x - off.y, along.x - along.y),
            part(off.x + off.y, along.x + along.y),
        ];
        places.into_iter().map(|t| at(t).abs().max_elem()).fold(f32::MAX, f32::min)
    }
}

/// A stroke that is being made. Going over a place twice in one stroke does no more than once.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Stroke {
    brush: Brush,
    erase: bool,
    before: GrayImage,
    /// How much of the brush each pixel got.
    covered: Vec<u8>,
    last: Pos2,
}

impl Stroke {
    /// Put the brush down here. `erase`: else it brings the picture back.
    pub fn new(mask: &GrayImage, brush: Brush, erase: bool, at: Pos2) -> Stroke {
        let covered = vec![0; mask.as_raw().len()];
        Stroke { brush, erase, before: mask.clone(), covered, last: at }
    }

    /// Draw on to here. Returns the part of the mask that may have changed.
    pub fn go_to(&mut self, mask: &mut GrayImage, to: Pos2) -> Rect {
        let from = std::mem::replace(&mut self.last, to);
        let (width, height) = mask.dimensions();
        let whole = Rect::from_min_size(Pos2::ZERO, vec2(width as f32, height as f32));
        let part = Rect::from_two_pos(from, to).expand(self.brush.reach() + 1.0);
        let part = Rect { min: part.min.floor(), max: part.max.ceil() }.intersect(whole);
        if !part.is_positive() {
            return Rect::ZERO;
        }
        let (target, strength) = (if self.erase { 0.0 } else { 255.0 }, self.brush.strength());
        for y in part.min.y as u32..part.max.y as u32 {
            for x in part.min.x as u32..part.max.x as u32 {
                let off = pos2(x as f32 + 0.5, y as f32 + 0.5) - from;
                let cover = self.brush.cover(self.brush.far(off, to - from));
                let cover = (cover * 255.0).round() as u8;
                let at = y as usize * width as usize + x as usize;
                if cover > self.covered[at] {
                    self.covered[at] = cover;
                    let was = f32::from(self.before.as_raw()[at]);
                    let now = was + (target - was) * strength * f32::from(cover) / 255.0;
                    mask.as_mut()[at] = now.round() as u8;
                }
            }
        }
        part
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::Luma;

    const HARD: Brush = Brush { round: true, size: 10, softness: 0, transparency: 0 };

    fn white() -> GrayImage {
        GrayImage::from_pixel(60, 40, Luma([255]))
    }

    fn stroke(mask: &mut GrayImage, brush: Brush, erase: bool, places: &[(f32, f32)]) {
        let mut stroke = Stroke::new(mask, brush, erase, places[0].into());
        for place in places {
            stroke.go_to(mask, (*place).into());
        }
    }

    fn at(mask: &GrayImage, x: u32, y: u32) -> u8 {
        mask.get_pixel(x, y)[0]
    }

    #[test]
    fn a_stroke_is_as_wide_as_the_brush_and_un_erase_brings_it_back() {
        let mut mask = white();
        stroke(&mut mask, HARD, true, &[(10.0, 20.0), (50.0, 20.0)]);
        assert_eq!([at(&mask, 30, 15), at(&mask, 30, 24)], [0, 0]);
        assert_eq!([at(&mask, 30, 14), at(&mask, 30, 25)], [255, 255]);
        stroke(&mut mask, HARD, false, &[(30.0, 20.0)]);
        assert_eq!([at(&mask, 30, 20), at(&mask, 15, 20)], [255, 0]);
        // A little wider, for the edge.
        let wide = Brush { size: 14, ..HARD };
        stroke(&mut mask, wide, false, &[(10.0, 20.0), (50.0, 20.0)]);
        assert!(mask.pixels().all(|p| p[0] == 255));
    }

    #[test]
    fn a_square_brush_fills_its_corners_and_a_round_one_does_not() {
        let mut round = white();
        stroke(&mut round, HARD, true, &[(20.0, 20.0)]);
        let mut square = white();
        stroke(&mut square, Brush { round: false, ..HARD }, true, &[(20.0, 20.0)]);
        assert_eq!([at(&round, 15, 15), at(&square, 15, 15)], [255, 0]);
        assert_eq!(square.pixels().filter(|p| p[0] == 0).count(), 100);
        // On a slant it leaves no gaps, and nothing beyond its sides.
        let mut slant = white();
        stroke(&mut slant, Brush { round: false, ..HARD }, true, &[(10.0, 10.0), (30.0, 30.0)]);
        assert_eq!([at(&slant, 20, 20), at(&slant, 24, 16), at(&slant, 26, 13)], [0, 0, 255]);
    }

    #[test]
    fn softness_fades_the_edge_and_transparency_leaves_some() {
        let mut soft = white();
        stroke(&mut soft, Brush { softness: 100, size: 30, ..HARD }, true, &[(30.0, 20.0)]);
        let row: Vec<u8> = (30..45).map(|x| at(&soft, x, 20)).collect();
        assert!(row[0] < 5 && row[14] > 240, "{row:?}");
        assert!(row.windows(2).all(|two| two[0] <= two[1]), "{row:?}");
        let half = Brush { transparency: 50, ..HARD };
        let mut mask = white();
        // Back over itself in one stroke changes nothing more; a second stroke does.
        stroke(&mut mask, half, true, &[(20.0, 20.0), (40.0, 20.0), (20.0, 20.0)]);
        assert_eq!(at(&mask, 30, 20), 128);
        stroke(&mut mask, half, true, &[(30.0, 20.0)]);
        assert_eq!(at(&mask, 30, 20), 64);
    }

    #[test]
    fn a_stroke_can_leave_the_picture() {
        let mut mask = white();
        stroke(&mut mask, HARD, true, &[(-50.0, 20.0), (5.0, 20.0), (5.0, 90.0)]);
        assert_eq!([at(&mask, 0, 20), at(&mask, 5, 39), at(&mask, 30, 20)], [0, 0, 255]);
    }
}
