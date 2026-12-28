//! The Faded set: shapes that let a picture's edges fade away. Each is worked out pixel by pixel
//! from how far the pixel is from the sides, but for the heart, which is a blurred path.

use image::{GrayImage, Luma};

use super::{Art, Drawing, LONG_SIDE, MARGIN, Shape, ShapeSet, heart, wander};

/// The shorter side of a wide or tall fade: the shape of a 6 x 4 inch photo.
const SHORT_SIDE: u32 = 1067;
/// Fades on all four sides, as shares of the shorter side.
const LIGHT: f64 = 0.12;
const MEDIUM: f64 = 0.26;
const WIDE: f64 = 0.46;
/// Fades on one side or two opposite ones, as shares of the way across.
const ONE_SIDE: f64 = 0.5;
const TWO_SIDES: f64 = 0.33;

macro_rules! fades {
    ($($name:literal => $draw:expr),* $(,)?) => {
        &[$(Shape { name: $name, art: Art::Fade($draw) }),*]
    };
}

pub(super) const SET: ShapeSet = ShapeSet {
    name: "Faded",
    icon: (["Soft Circle", "Fade Right", "Fade Misty", "Soft Heart"], [246, 240, 250]),
    shapes: fades! {
        "Fade All Light" => || all_sides(LONG_SIDE, SHORT_SIDE, LIGHT),
        "Fade All Light Tall" => || all_sides(SHORT_SIDE, LONG_SIDE, LIGHT),
        "Fade All Medium" => || all_sides(LONG_SIDE, SHORT_SIDE, MEDIUM),
        "Fade All Medium Tall" => || all_sides(SHORT_SIDE, LONG_SIDE, MEDIUM),
        "Fade All Wide" => || all_sides(LONG_SIDE, SHORT_SIDE, WIDE),
        "Fade All Wide Tall" => || all_sides(SHORT_SIDE, LONG_SIDE, WIDE),
        "Fade Left" => || across(|x, _| ramp(x / ONE_SIDE)),
        "Fade Right" => || across(|x, _| ramp((1.0 - x) / ONE_SIDE)),
        "Fade Top" => || across(|_, y| ramp(y / ONE_SIDE)),
        "Fade Bottom" => || across(|_, y| ramp((1.0 - y) / ONE_SIDE)),
        "Fade Sides" => || across(|x, _| ramp(x.min(1.0 - x) / TWO_SIDES)),
        "Fade Top And Bottom" => || across(|_, y| ramp(y.min(1.0 - y) / TWO_SIDES)),
        "Fade Corner Top Left" => || across(corner),
        "Fade Corner Top Right" => || across(|x, y| corner(1.0 - x, y)),
        "Fade Corner Bottom Left" => || across(|x, y| corner(x, 1.0 - y)),
        "Fade Corner Bottom Right" => || across(|x, y| corner(1.0 - x, 1.0 - y)),
        "Soft Circle" => || round(LONG_SIDE, LONG_SIDE),
        "Soft Oval Tall" => || round(SHORT_SIDE, LONG_SIDE),
        "Soft Square" => || all_sides(LONG_SIDE, LONG_SIDE, 0.2),
        "Soft Rounded Rectangle" => rounded_rectangle,
        "Soft Heart" => || Drawing::of(heart()).soft(11.0).render(LONG_SIDE),
        "Fade Misty" => misty,
        "Fade Brushed" => brushed,
        "Fade Speckled" => speckled,
    },
};

/// From 0 to 1 with a gentle start and end, so that no line shows where a fade begins.
fn ramp(at: f64) -> f64 {
    let at = at.clamp(0.0, 1.0);
    at * at * (3.0 - 2.0 * at)
}

/// A mask from the share to keep at each place, given in pixels from inside the black border.
/// `keep` also gets the width and height inside it.
fn mask(w: u32, h: u32, keep: impl Fn(f64, f64, f64, f64) -> f64) -> GrayImage {
    let inside = |side: u32| f64::from(side) - 2.0 * MARGIN;
    let (wide, high) = (inside(w), inside(h));
    GrayImage::from_fn(w, h, |x, y| {
        let (x, y) = (f64::from(x) + 0.5 - MARGIN, f64::from(y) + 0.5 - MARGIN);
        if x < 0.0 || y < 0.0 || x > wide || y > high {
            return Luma([0]);
        }
        Luma([(keep(x, y, wide, high) * 255.0).round() as u8])
    })
}

/// A wide mask whose places are shares of the way across and down.
fn across(keep: impl Fn(f64, f64) -> f64) -> GrayImage {
    mask(LONG_SIDE, SHORT_SIDE, |x, y, w, h| keep(x / w, y / h))
}

/// How much is kept here when all four sides fade over this many pixels.
fn from_sides(x: f64, y: f64, w: f64, h: f64, fade: f64) -> f64 {
    ramp(x.min(w - x) / fade) * ramp(y.min(h - y) / fade)
}

fn all_sides(w: u32, h: u32, share: f64) -> GrayImage {
    mask(w, h, |x, y, w, h| from_sides(x, y, w, h, share * w.min(h)))
}

/// The top left corner fades, in a quarter oval that reaches most of the way across and down.
fn corner(x: f64, y: f64) -> f64 {
    ramp(x.hypot(y) / 0.8)
}

fn round(w: u32, h: u32) -> GrayImage {
    mask(w, h, |x, y, w, h| {
        let far = (2.0 * x / w - 1.0).hypot(2.0 * y / h - 1.0);
        ramp((1.0 - far) / 0.42)
    })
}

fn rounded_rectangle() -> GrayImage {
    mask(LONG_SIDE, SHORT_SIDE, |x, y, w, h| {
        // The fade is shorter than the corner's radius, so it bends round the corner evenly.
        let (radius, fade) = (0.38 * h, 0.24 * h);
        let (dx, dy) = (radius - x.min(w - x), radius - y.min(h - y));
        let outside = dx.max(0.0).hypot(dy.max(0.0)) + dx.max(dy).min(0.0);
        ramp((radius - outside) / fade)
    })
}

/// Even noise from 0 to 1 over the picture, with lumps about this wide and high.
fn lumps(seed: u32, wide: f64, high: f64, x: f64, y: f64) -> f64 {
    let (x, y) = (x / wide, y / high);
    let at = |dx: f64, dy: f64| wander(seed, 1.0, (y.floor() + dy) * 8192.0 + x.floor() + dx);
    let (right, down) = (ramp(x.fract()), ramp(y.fract()));
    let row = |dy: f64| at(0.0, dy) * (1.0 - right) + at(1.0, dy) * right;
    row(0.0) * (1.0 - down) + row(1.0) * down
}

/// Sums of noise keep near the middle: this spreads them over 0 to 1 again.
fn spread(noise: f64) -> f64 {
    ((noise - 0.5) * 2.0 + 0.5).clamp(0.0, 1.0)
}

/// Lets noise (0 to 1) eat into a fade. The lower `soft` is, the harder the edges it leaves.
/// Nothing stays where the fade is 0, and everything where it is 1.
fn eaten(fade: f64, noise: f64, soft: f64) -> f64 {
    ramp((fade * (1.0 + soft) - noise) / soft)
}

/// Fog drifting in from all sides.
fn misty() -> GrayImage {
    mask(LONG_SIDE, SHORT_SIDE, |x, y, w, h| {
        let parts = [(230.0, 0.45), (110.0, 0.3), (50.0, 0.16), (22.0, 0.09)];
        let fog = (300..).zip(parts).map(|(seed, (size, high))| {
            // Fog lies in banks that are wider than high.
            lumps(seed, size * 1.3, size, x, y) * high
        });
        let side = |at: f64, long: f64| (at.min(long - at) / (0.34 * h)).min(1.0);
        eaten(side(x, w) * side(y, h), spread(fog.sum()), 1.5)
    })
}

/// The bristles of a dry brush, painted from side to side.
fn brushed() -> GrayImage {
    mask(LONG_SIDE, SHORT_SIDE, |x, y, w, h| {
        // A hand does not draw a straight line.
        let y_hand = y + 40.0 + 26.0 * lumps(320, 700.0, 500.0, x, y);
        let parts = [(900.0, 46.0, 0.4), (520.0, 15.0, 0.35), (260.0, 5.0, 0.25)];
        let bristles = (321..)
            .zip(parts)
            .map(|(seed, (long, thick, high))| lumps(seed, long, thick, x, y_hand) * high);
        // The strokes run out slowly at their ends, and lie close together above and below.
        let fade = ramp(x.min(w - x) / (0.62 * h)) * ramp(y.min(h - y) / (0.3 * h));
        eaten(fade, spread(bristles.sum()), 0.35)
    })
}

/// Spattered ink: fewer and fewer specks toward the sides.
fn speckled() -> GrayImage {
    mask(LONG_SIDE, SHORT_SIDE, |x, y, w, h| {
        // Turned, so the specks do not line up with the sides.
        let (across, down) = (0.8 * x + 0.6 * y, 0.8 * y - 0.6 * x + 2000.0);
        let specks = lumps(340, 13.0, 13.0, across, down) * 0.6 + lumps(341, 6.0, 6.0, x, y) * 0.4;
        eaten(from_sides(x, y, w, h, 0.4 * h), spread(specks), 0.12)
    })
}
