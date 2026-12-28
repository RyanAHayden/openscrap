//! Where a window shows a picture: from the picture's own pixels to the screen and back, mirrored
//! as the object shows it.

use egui::{Color32, Mesh, Pos2, Rect, Shape, TextureId, Vec2, vec2};

/// A picture drawn as large as fits, in the middle of its room.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct PictureView {
    /// Where the whole picture is on the screen.
    pub at: Rect,
    /// The picture's own size, in pixels.
    size: Vec2,
    /// Mirrored left to right, top to bottom.
    flips: (bool, bool),
}

impl PictureView {
    pub fn fit(room: Rect, (width, height): (u32, u32), flips: (bool, bool)) -> PictureView {
        let size = vec2(width.max(1) as f32, height.max(1) as f32);
        let scale = (room.width() / size.x).min(room.height() / size.y);
        PictureView { at: Rect::from_center_size(room.center(), size * scale), size, flips }
    }

    /// How many points a pixel of the picture takes.
    pub fn scale(&self) -> f32 {
        self.at.width() / self.size.x
    }

    fn mirrored(&self, part: Vec2) -> Vec2 {
        let one = |v: f32, flip: bool| if flip { 1.0 - v } else { v };
        vec2(one(part.x, self.flips.0), one(part.y, self.flips.1))
    }

    /// Where this place in the picture is on the screen.
    pub fn on_screen(&self, place: Pos2) -> Pos2 {
        self.at.min + self.mirrored(place.to_vec2() / self.size) * self.at.size()
    }

    /// Which place in the picture this is. It can be outside.
    pub fn in_picture(&self, place: Pos2) -> Pos2 {
        (self.mirrored((place - self.at.min) / self.at.size()) * self.size).to_pos2()
    }

    /// Draw this texture of the whole picture.
    pub fn draw(&self, painter: &egui::Painter, texture: TextureId) {
        let corner = |x: f32, y: f32| self.mirrored(vec2(x, y)).to_pos2();
        let part = Rect { min: corner(0.0, 0.0), max: corner(1.0, 1.0) };
        let mut mesh = Mesh::with_texture(texture);
        mesh.add_rect_with_uv(self.at, part, Color32::WHITE);
        painter.add(Shape::mesh(mesh));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::pos2;

    #[test]
    fn a_place_goes_to_the_screen_and_back() {
        let room = Rect::from_min_max(pos2(100.0, 50.0), pos2(300.0, 150.0));
        let plain = PictureView::fit(room, (50, 50), (false, false));
        assert_eq!(plain.on_screen(pos2(0.0, 0.0)), pos2(150.0, 50.0));
        assert_eq!(plain.scale(), 2.0);
        let view = PictureView::fit(room, (50, 50), (true, false));
        assert_eq!(view.on_screen(pos2(10.0, 10.0)), pos2(230.0, 70.0));
        let back = view.in_picture(pos2(230.0, 70.0));
        assert!(back.distance(pos2(10.0, 10.0)) < 1e-3, "{back:?}");
    }
}
