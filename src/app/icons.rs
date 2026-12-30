//! The commands' icons: pictures in `assets/Icons`, one for each. They are made small here for the
//! screen's own pixels, so they are sharp at any size. A greyed command's icon is the same picture
//! in greys.

use egui::{
    Color32, ColorImage, Context, Id, Painter, Pos2, Rect, TextureHandle, TextureOptions, pos2,
    vec2,
};
use image::imageops::{self, FilterType};

use super::colours;
use super::colours::bars::Greys;

/// An icon: a function that names its picture.
pub type Icon = fn() -> Picture;

/// An icon's picture.
#[derive(Debug, Clone, Copy)]
pub struct Picture {
    /// Its file in `assets/Icons`, without the ending.
    pub name: &'static str,
    /// The file: a square PNG, clear round the drawing.
    pub png: &'static [u8],
}

/// An icon's side in a menu, in points.
pub const SIZE: f32 = 16.0;

/// Draw an icon in this square, in greys when its command is greyed.
pub fn draw(painter: &Painter, at: Rect, icon: Icon, enabled: bool) {
    let ctx = painter.ctx();
    // One pixel of the texture for one of the screen, on the same grid.
    let scale = ctx.pixels_per_point();
    let side = (at.width() * scale).round().max(1.0);
    let corner = (at.min.to_vec2() * scale).round() / scale;
    let at = Rect::from_min_size(corner.to_pos2(), vec2(side, side) / scale);
    let greys = (!enabled).then(|| colours::of(ctx).bars.greys);
    let texture = texture(ctx, icon(), side as u32, greys);
    let whole = Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0));
    painter.image(texture.id(), at, whole, Color32::WHITE);
}

/// The picture at this many pixels, made the first time it is asked for.
fn texture(ctx: &Context, picture: Picture, side: u32, greys: Option<Greys>) -> TextureHandle {
    let id = Id::unique(("icon", picture.name, side, greys));
    if let Some(made) = ctx.data(|data| data.get_temp::<TextureHandle>(id)) {
        return made;
    }
    let pixels = pixels(picture, side, greys);
    let made = ctx.load_texture(picture.name, pixels, TextureOptions::LINEAR);
    ctx.data_mut(|data| data.insert_temp(id, made.clone()));
    made
}

/// The picture made this many pixels wide and high, in greys when there are any.
pub fn pixels(picture: Picture, side: u32, greys: Option<Greys>) -> ColorImage {
    let read = image::load_from_memory_with_format(picture.png, image::ImageFormat::Png);
    let mut large = read.expect("the icons in the program are good PNGs").to_rgba8();
    // Each colour as much as it shows, so clear pixels lend none of theirs to the edges.
    for pixel in large.pixels_mut() {
        let [r, g, b, a] = pixel.0;
        let [r, g, b] = greys.map_or([r, g, b], |greys| [greys.of([r, g, b]); 3]);
        let shown = |c: u8| ((u16::from(c) * u16::from(a) + 127) / 255) as u8;
        pixel.0 = [shown(r), shown(g), shown(b), a];
    }
    let small = imageops::resize(&large, side, side, FilterType::CatmullRom);
    let colour = |pixel: &image::Rgba<u8>| {
        let [r, g, b, a] = pixel.0;
        Color32::from_rgba_premultiplied(r.min(a), g.min(a), b.min(a), a)
    };
    ColorImage::new([side as usize; 2], small.pixels().map(colour).collect())
}

/// Every icon, and the function for each.
macro_rules! icons {
    ($($name:ident)*) => {
        $(pub fn $name() -> Picture {
            Picture {
                name: stringify!($name),
                png: include_bytes!(concat!("../../assets/Icons/", stringify!($name), ".png")),
            }
        })*

        /// All of them, in the order of the menus.
        pub const ALL: &[Icon] = &[$($name),*];
    };
}

icons! {
    // The File menu.
    new open save print print_preview images pdf html
    // The Edit menu.
    undo redo cut copy paste delete select_all next_below next_above
    bring_to_front bring_forward send_backward send_to_back group lock pin
    // The Align menu, and the lines of a text.
    text_left text_center text_right
    align_left align_center_horizontal align_right align_top align_center_vertical align_bottom
    distribute_vertical distribute_horizontal same_width same_height same_size to_page
    // The Page menu.
    page_add page_remove page_organize page_settings
    // The Object menu.
    photo embellishment paper_scrap caption ribbon_text journal_text properties spelling crop
    // The Effects menu.
    eraser un_erase round_brush square_brush
    // The View menu.
    previous_page next_page
    // The Help menu.
    help about
    // The status bar.
    magnifier mouse position size
    // The places in Select Photo.
    back folder_up folder drive pictures_folder gallery documents_folder computer
}
