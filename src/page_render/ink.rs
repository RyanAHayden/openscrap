//! Where a text item's letters are on its page: the upright box round what is drawn, not round
//! the item's own box. Aligning goes by it, as in the original.

use skrifa::instance::{NormalizedCoord, Size};
use skrifa::outline::{DrawSettings, OutlinePen};
use skrifa::{FontRef, GlyphId, MetadataProvider};
use vello::Scene;
use vello::kurbo::{Affine, BezPath, Rect, Shape};

use super::text::draw_text;
use super::{Images, TEXT, item_transform};
use crate::model::{Placement, TextItem};

/// The top-left and bottom-right of the box round a text item's letters, in inches on the page;
/// `None` when it shows no letters. `images` knows the user's install, which has fonts too.
pub fn text_ink(p: &Placement, text: &TextItem, images: &Images) -> Option<[(f64, f64); 2]> {
    // The letters exactly as the page shows them, read back from the drawing.
    let mut scene = Scene::new();
    TEXT.with(|layouts| {
        let mut layouts = layouts.borrow_mut();
        for root in images.roots() {
            layouts.add_fonts_for_root(root);
        }
        let (w, h) = (p.size.width, p.size.height);
        draw_text(&mut scene, item_transform(p, 1.0), w, h, text, &mut layouts);
    });
    let drawn = &scene.encoding().resources;
    let mut all: Option<Rect> = None;
    for run in &drawn.glyph_runs {
        let Ok(font) = FontRef::from_index(run.font.data.data(), run.font.index) else { continue };
        let coords: Vec<NormalizedCoord> = drawn.normalized_coords[run.normalized_coords.clone()]
            .iter()
            .map(|c| NormalizedCoord::from_bits(*c))
            .collect();
        let outlines = font.outline_glyphs();
        let [a, b, c, d] = run.transform.matrix.map(f64::from);
        let [e, f] = run.transform.translation.map(f64::from);
        let to_page = Affine::new([a, b, c, d, e, f]);
        for glyph in &drawn.glyphs[run.glyphs.clone()] {
            let Some(outline) = outlines.get(GlyphId::new(glyph.id)) else { continue };
            let mut path = Path(BezPath::new());
            let settings = DrawSettings::unhinted(Size::new(run.font_size), coords.as_slice());
            if outline.draw(settings, &mut path).is_err() || path.0.is_empty() {
                continue;
            }
            // A font's y grows upwards.
            let place = Affine::translate((f64::from(glyph.x), f64::from(glyph.y)))
                * Affine::scale_non_uniform(1.0, -1.0);
            let letter = (to_page * place * path.0).bounding_box();
            all = Some(all.map_or(letter, |all| all.union(letter)));
        }
    }
    all.map(|r| [(r.x0, r.y0), (r.x1, r.y1)])
}

/// A glyph's outline as a path.
struct Path(BezPath);

impl OutlinePen for Path {
    fn move_to(&mut self, x: f32, y: f32) {
        self.0.move_to((x, y));
    }
    fn line_to(&mut self, x: f32, y: f32) {
        self.0.line_to((x, y));
    }
    fn quad_to(&mut self, cx: f32, cy: f32, x: f32, y: f32) {
        self.0.quad_to((cx, cy), (x, y));
    }
    fn curve_to(&mut self, ax: f32, ay: f32, bx: f32, by: f32, x: f32, y: f32) {
        self.0.curve_to((ax, ay), (bx, by), (x, y));
    }
    fn close(&mut self) {
        self.0.close_path();
    }
}
