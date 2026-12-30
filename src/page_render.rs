//! The page renderer: a [`Page`] drawn through vello, with its real pictures.
//!
//! As `research/gui-stack.md` picks: one vello scene per page ([`scene`]), rendered on the GPU
//! into a texture ([`Gpu`]); the editor shows that texture through egui, and a readback of it is
//! the page as an image ([`render_page`]).
//!
//! Pictures are named by the paths the project file keeps (`AutoPlay\Images\beach.jpg`, relative
//! to the project's `Resources` folder) or by paths in the user's install or their own files.
//! [`Images`] finds each one on disk, decodes it once and keeps it. A picture that cannot be found
//! or read is drawn as a placeholder, as the editor drew every picture before.
//!
//! A picture is drawn with its item's look ([`crate::model::PictureLook`]): mirrored by its flips,
//! cropped, its colours changed ([`Images::adjusted`]), see-through, then cut by its eraser (mirrored
//! and cropped with it) and by its shape (stretched over the frame), each a mask ([`Images::mask`]).
//! Its shadow is drawn under it. Embellishments never show their shape, though their shadow does.
//!
//! Text items are drawn here too, in their layer order among the pictures. Their letters are the
//! fonts' outlines, set one by one as the original sets them and painted with the text's fill,
//! outline and shadow ([`crate::model::TextStyle`], `research/text-look.md`). Journal text wraps
//! inside its box; a caption is one line stretched to fill its box, or
//! between its two bent lines ([`bend`]); ribbon text stands
//! along its curve ([`smooth_ribbon_path`]) from its start. An empty photo frame shows the
//! original's prompt, laid out with parley ([`TextLayouts`]).
//! Fonts are the system's and the user's install's ([`font_folders_for`]), so a template's text is
//! drawn in the font it names.
//!
//! The work is split by area: [`pictures`] (reading, tiling, flips, crops, colours,
//! masks), [`recolour`] (changed colours worked out beside the window), [`shadow`] (a picture's or
//! a text's shadow), [`reshaped`] (a shadow while its object is resized, turned or bent), [`fonts`] (finding fonts, and the prompt's layout), [`glyphs`] (a text's
//! letters and their sizes), [`text`] (setting and drawing a text item), [`ribbon`] (the curve and
//! letters along it),
//! [`halves`] (smaller pictures for the screen), [`in_view`] (what of the page is in view),
//! [`loading`] (a page's pictures read beside the window), [`follow`] (a zoomed page drawn from what
//! is there until the sharp pictures and shadows are), [`next_card`] (a new vello renderer filled
//! beside the window), [`first_copies`] (the graphics card made ready before the window is seen),
//! [`frames`] (an empty photo frame's prompt), [`ink`] (where a text's letters are) and [`gpu`]
//! (rendering and readback). This file draws
//! a page from them. Everything public is re-exported here.

use std::cell::RefCell;

use vello::Scene;
use vello::kurbo::{Affine, Rect as KRect};
use vello::peniko::{Color, Fill};

use crate::model::{ItemKind, Page, Paper, PictureLook, Placement, Rgba, TextFill};

mod atlas;
mod bend;
mod copies;
mod first_copies;
mod fit;
mod follow;
mod fonts;
mod frames;
mod glyphs;
mod gpu;
mod halves;
mod in_view;
mod ink;
mod loading;
mod next_card;
mod pictures;
mod recolour;
mod reshaped;
mod ribbon;
mod room;
mod shadow;
mod steps;
mod text;
mod turns;

pub(crate) use first_copies::copy_once;
pub use fit::{
    font_families, font_sample, journal_height, letters_height, text_fits, text_picture,
};
pub use follow::Unfinished;
pub use fonts::*;
pub use frames::*;
pub use gpu::*;
pub(crate) use halves::all_halves;
pub use in_view::SeenPlaces;
pub use ink::text_ink;
pub(crate) use loading::{NOT_READ, item_source};
pub(crate) use next_card::{ForNextCard, NextCard};
pub use pictures::*;
pub use recolour::screen_scene;
pub use ribbon::{nearest_on_ribbon, ribbon_path, smooth_ribbon_path};
pub(crate) use room::picture_bytes;
pub use shadow::shadow_offset;
pub use steps::{Step, StepTimes, take_step_times};

use frames::draw_prompt;
use loading::draw_stand_in;
use pictures::{Content, draw_picture, draw_with_look, embellishment_look};
use shadow::{draw_shadow, draw_text_shadow};
use steps::during;
use text::{draw_text, text_units};
pub(crate) use turns::{have_card_alone, share_card};

/// Points per inch: text sizes are in points.
const POINTS_PER_INCH: f64 = 72.0;

fn color(c: Rgba) -> Color {
    Color::from_rgba8(c.r, c.g, c.b, c.a)
}

/// The transform from an item's own frame (0..w, 0..h in inches, unturned) to page pixels.
fn item_transform(p: &Placement, pixels_per_inch: f64) -> Affine {
    let (w, h) = (p.size.width, p.size.height);
    Affine::scale(pixels_per_inch)
        * Affine::translate((p.x + w / 2.0, p.y + h / 2.0))
        * Affine::rotate(p.rotation.to_radians())
        * Affine::translate((-w / 2.0, -h / 2.0))
}
thread_local! {
    /// The text layouts the page renderer uses on this thread: finding the fonts takes a while,
    /// so it is done once.
    static TEXT: RefCell<TextLayouts> = RefCell::new(TextLayouts::new());
}

/// The vello scene of a page at this many pixels per inch: the background paper, then each paper,
/// photo, embellishment and text, bottom first, each turned with its item.
pub fn scene(page: &Page, images: &mut Images, pixels_per_inch: f64) -> Scene {
    TEXT.with(|tl| scene_with(page, images, &mut tl.borrow_mut(), pixels_per_inch))
}

/// [`scene`], laying text out with these text layouts.
pub fn scene_with(
    page: &Page,
    images: &mut Images,
    text_layouts: &mut TextLayouts,
    pixels_per_inch: f64,
) -> Scene {
    // The fonts of the user's install (found where its pictures are) as well as the system's.
    for root in images.roots() {
        text_layouts.add_fonts_for_root(root);
    }
    let scene = during(Step::Fit, || {
        copies::fitting_scene(images, |images| {
            during(Step::Scene, || draw_page(page, images, text_layouts, pixels_per_inch))
        })
    });
    images.end_scene();
    scene
}

/// The scene of a page, whether or not its pictures fit the atlas together.
fn draw_page(
    page: &Page,
    images: &mut Images,
    text_layouts: &mut TextLayouts,
    pixels_per_inch: f64,
) -> Scene {
    images.start_view();
    images.start_following();
    let mut s = Scene::new();
    let (pw, ph) = (page.size.width, page.size.height);
    let root = Affine::scale(pixels_per_inch);
    let page_box = KRect::new(0.0, 0.0, pw, ph);
    match &page.background {
        Paper::Solid(c) => s.fill(Fill::NonZero, root, color(*c), None, &page_box),
        Paper::Image(source) if !images.background_is_there(source) => {
            // Until its picture is there, the page's colour is all.
            s.fill(Fill::NonZero, root, color(page.colour()), None, &page_box);
        }
        Paper::Image(source) => {
            // The page's colour is seen through what is see-through of the picture.
            s.fill(Fill::NonZero, root, color(page.colour()), None, &page_box);
            let pic = images.get(source);
            let opacity = page.background_look.opacity;
            if page.background_tiled && pic.is_some() {
                let tiles = Content::Tiled(pic.as_ref(), page.dpi());
                let look = PictureLook { opacity, ..PictureLook::default() };
                draw_with_look(&mut s, root, pw, ph, &look, images, &tiles);
            } else {
                let opacity = opacity.clamp(0.0, 1.0) as f32;
                draw_picture(&mut s, root, (pw, ph), pic.as_ref(), opacity, images);
            }
        }
    }
    for item in page.items() {
        let p = &item.placement;
        let t = item_transform(p, pixels_per_inch);
        let (w, h) = (p.size.width, p.size.height);
        if !images.start_item(item) {
            match &item.kind {
                // Its letters in their own colour, until the picture that fills them is there.
                ItemKind::Text(text) => {
                    let mut text = text.clone();
                    text.style.fill = TextFill::Solid;
                    let units = text_units(&text, w, h, text_layouts);
                    draw_text(&mut s, t, p, &text, &units, images);
                }
                // Only its shadow waits.
                ItemKind::Paper { paper: Paper::Solid(c) } => {
                    s.fill(Fill::NonZero, t, color(*c), None, &KRect::new(0.0, 0.0, w, h));
                }
                _ => draw_stand_in(&mut s, t, (w, h), item.look.opacity),
            }
            images.end_item();
            continue;
        }
        match &item.kind {
            ItemKind::Paper { paper: Paper::Solid(c) } => {
                s.fill(Fill::NonZero, t, color(*c), None, &KRect::new(0.0, 0.0, w, h));
            }
            ItemKind::Photo { source } if source.is_empty() => {
                let [r, g, b, a] = EMPTY_FRAME;
                let frame = Content::Plain(Color::from_rgba8(r, g, b, a));
                draw_shadow(&mut s, p, pixels_per_inch, &item.look, source, &frame, images);
                draw_with_look(&mut s, t, w, h, &item.look, images, &frame);
                let centre = (p.x + w / 2.0, p.y + h / 2.0);
                let scale = empty_frame_prompt_scale(w, h);
                draw_prompt(&mut s, centre, scale, p.rotation, pixels_per_inch, text_layouts);
            }
            ItemKind::Paper { paper: Paper::Image(source) } => {
                let pic = images.item_picture(item.id, source, &item.look.adjust);
                let content = Content::Tiled(pic.as_ref(), page.dpi());
                draw_shadow(&mut s, p, pixels_per_inch, &item.look, source, &content, images);
                draw_with_look(&mut s, t, w, h, &item.look, images, &content);
            }
            ItemKind::Photo { source } => {
                let pic = images.item_picture(item.id, source, &item.look.adjust);
                let content = Content::Stretched(pic.as_ref());
                draw_shadow(&mut s, p, pixels_per_inch, &item.look, source, &content, images);
                draw_with_look(&mut s, t, w, h, &item.look, images, &content);
            }
            ItemKind::Embellishment { source } => {
                let pic = images.item_picture(item.id, source, &item.look.adjust);
                let content = Content::Stretched(pic.as_ref());
                draw_shadow(&mut s, p, pixels_per_inch, &item.look, source, &content, images);
                let look = embellishment_look(&item.look);
                draw_with_look(&mut s, t, w, h, &look, images, &content);
            }
            ItemKind::Text(text) => {
                let units = text_units(text, w, h, text_layouts);
                let shadow = &item.look.shadow;
                during(Step::Shadows, || {
                    draw_text_shadow(&mut s, p, pixels_per_inch, shadow, text, &units, images);
                });
                draw_text(&mut s, t, p, text, &units, images);
            }
        }
        images.end_item();
    }
    s
}

/// The page's size in pixels at this many pixels per inch (at least 1 x 1).
pub fn pixel_size(page: &Page, pixels_per_inch: f64) -> (u32, u32) {
    let px = |inches: f64| ((inches * pixels_per_inch).round() as u32).max(1);
    (px(page.size.width), px(page.size.height))
}

/// A page as an image at this many pixels per inch, through vello on this GPU.
pub fn render_page(
    gpu: &mut Gpu,
    page: &Page,
    images: &mut Images,
    pixels_per_inch: f64,
) -> Result<image::RgbaImage, String> {
    let (w, h) = pixel_size(page, pixels_per_inch);
    let texture = gpu.texture(w, h);
    gpu.render(&scene(page, images, pixels_per_inch), &texture)?;
    gpu.read_back(&texture)
}
