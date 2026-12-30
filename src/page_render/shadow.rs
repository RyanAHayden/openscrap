//! A picture's drop shadow: the picture's own see-through-ness (its transparency, shape and
//! eraser with it) in one colour, blurred and moved aside, drawn under the picture.
//!
//! The blur is the original's: triangle weights over the blur's radius on each side, along the
//! page's rows and then its columns, whatever way the picture is turned (`research/picture-look.md`).

use vello::Scene;
use vello::kurbo::{
    Affine, BezPath, PathEl, Point, Rect, Shape, Stroke, StrokeOpts, Vec2, flatten, stroke,
};
use vello::peniko::{Blob, Fill, ImageAlphaType, ImageBrush, ImageData, ImageFormat, ImageQuality};

use super::pictures::{Content, Images, Picture, any_see_through};
use super::reshaped::{Shape as Reshaped, small_scale, small_side, small_size};
use super::steps::{Step, during};
use super::text::{Unit, outline_stroke};
use super::{color, item_transform};
use crate::model::{PictureLook, Placement, Rgba, Shadow, ShadowStyle, TextItem, TextKind};

/// The longest side a shadow is worked out at, in pixels; a bigger one is made smaller and
/// stretched, to stay inside the GPU's image limits.
const MAX_SHADOW_SIDE: f64 = 4096.0;
/// How often a picture is read along each side of a shadow's pixel, at most, and for a small shadow.
const READINGS: usize = 4;
const SMALL_READINGS: usize = 2;
/// How many shadows [`Images`] keeps, or as many as one page has.
pub(super) const KEPT_SHADOWS: usize = 64;

/// A shadow made for one picture at one size: its pixels, and where its middle is in them.
#[derive(Debug, Clone)]
pub(super) struct ShadowPicture {
    pub(super) image: ImageData,
    centre: (f64, f64),
    /// Shadow pixels per target pixel (1, or less for a very big one).
    scale: f64,
    /// The page pixels per inch it was made for.
    pub(super) pixels_per_inch: f64,
    /// And the size and turn of its object.
    pub(super) shape: Reshaped,
}

/// How far a shadow lies from its picture, in inches right and down. The angle is the one the
/// Shadow Settings dialog shows: 0 casts straight down, 90 left, 180 up, 270 right.
pub fn shadow_offset(style: &ShadowStyle) -> (f64, f64) {
    let (sin, cos) = (style.angle + 90.0).to_radians().sin_cos();
    (style.distance * cos, style.distance * sin)
}

/// Draw the shadow of a picture placed at `p`, when its look has one. The look is the item's own:
/// an embellishment's shape cuts its shadow, though not the embellishment.
pub(super) fn draw_shadow(
    s: &mut Scene,
    p: &Placement,
    pixels_per_inch: f64,
    look: &PictureLook,
    source: &str,
    content: &Content,
    images: &mut Images,
) {
    let style = look.shadow.style;
    let opacity = look.opacity.clamp(0.0, 1.0) as f32;
    if !look.shadow.enabled || style.colour.a == 0 || opacity == 0.0 {
        return;
    }
    let (w, h) = (p.size.width, p.size.height);
    let ppi = pixels_per_inch;
    if !(w * ppi > 0.0 && h * ppi > 0.0) {
        return;
    }
    let centre = ((p.x + w / 2.0) * ppi, (p.y + h / 2.0) * ppi);
    // The picture's middle is on a pixel's edge or its middle; the shadow is made the same way, so
    // its straight edges stay sharp. On the screen it is always made for a pixel's edge: moving the
    // picture about then uses the same shadow again.
    let screen = images.for_screen();
    let half = |v: f64| if screen { 0.0 } else { ((v - v.floor()) * 2.0).round() / 2.0 % 1.0 };
    let phase = (half(centre.0), half(centre.1));
    let (dx, dy) = shadow_offset(&style);
    let at = (centre.0 + dx * ppi, centre.1 + dy * ppi);
    let (sin, cos) = p.rotation.to_radians().sin_cos();
    let room = style.blur.max(0.0) * ppi + 4.0;
    let across = (w * cos.abs() + h * sin.abs()) / 2.0 * ppi + room;
    let down = (w * sin.abs() + h * cos.abs()) / 2.0 * ppi + room;
    let seen = images.in_view(Rect::new(at.0 - across, at.1 - down, at.0 + across, at.1 + down));
    let look_alike = format!(
        "{source}|{:?}|{:?}|{:?}|{:?}|{:?}|{:?}|{} {:?}|",
        content.kind(),
        look.crop,
        look.pattern,
        (look.flip_x, look.flip_y),
        look.shape,
        look.eraser,
        style.blur,
        style.colour,
    );
    let shape = Reshaped::of(p);
    let name = ShadowName { look: look_alike, shape, pixels_per_inch: ppi, phase };
    if seen && images.kept_shadow(&name.key()).is_none() {
        make_small_shadow(p, ppi, look, content, &name, images);
    }
    let made = shadow_now(&name, seen, images, |images, now| {
        let cuts = Cuts::of(look, images);
        let picture = content.picture().cloned();
        let known = picture.as_ref().and_then(|pic| {
            if now {
                Some(images.see_through(&pic.data))
            } else {
                images.known_see_through(&pic.data)
            }
        });
        let dpi = if let Content::Tiled(_, dpi) = content { Some(*dpi) } else { None };
        let (p, look) = (*p, look.clone());
        move || {
            let see_through = known
                .unwrap_or_else(|| picture.as_ref().is_some_and(|pic| any_see_through(&pic.data)));
            let content = match dpi {
                Some(dpi) => Content::Tiled(picture.as_ref(), dpi),
                // An empty frame's too: with no picture they are the same.
                None => Content::Stretched(picture.as_ref()),
            };
            make_shadow(&p, ppi, &look, &content, (&cuts, see_through), phase, None)
        }
    });
    if let Some(made) = made.filter(|_| seen) {
        let reshape = made.made.shape.to(&shape);
        draw_made(s, &made, ppi, (at, reshape), opacity, images);
    }
}

/// While a picture is resized, make a small shadow for the size it has now, when the ones there are
/// would be stretched too far: its blur is to stay as wide as it is.
fn make_small_shadow(
    p: &Placement,
    ppi: f64,
    look: &PictureLook,
    content: &Content,
    name: &ShadowName,
    images: &mut Images,
) {
    let see_through = match content.picture() {
        // Looking for it takes too long for now.
        Some(pic) => match images.known_see_through(&pic.data) {
            Some(see_through) => see_through,
            None => return,
        },
        None => false,
    };
    let blur = look.shadow.style.blur.max(0.0) * ppi;
    let (across, down) = half_sides(p);
    let (across, down) = ((across * ppi + blur) * 2.0 + 8.0, (down * ppi + blur) * 2.0 + 8.0);
    let cut_by = [see_through, look.eraser.is_some(), look.shape.is_some()];
    let each = 1 + cut_by.into_iter().filter(|cut| *cut).count() * SMALL_READINGS * SMALL_READINGS;
    let side = small_side(each);
    let (scale, radius) = small_size(blur, across.max(down), side);
    if radius == 0 {
        // Too small for a blur as narrow as this: a stretched one looks better.
        return;
    }
    let reads = (across * down * scale * scale) as usize * each;
    if !images.wants_small_shadow(&name.look, &name.shape, blur, reads) {
        return;
    }
    let made = during(Step::Shadows, || {
        let cuts = Cuts::of(look, images);
        make_shadow(p, ppi, look, content, (&cuts, see_through), name.phase, Some(side))
    });
    images.small_shadows.keep(&name.look, made);
}

/// Half the width and height, in inches, of the upright box round a picture placed so.
fn half_sides(p: &Placement) -> (f64, f64) {
    let (w, h) = (p.size.width, p.size.height);
    let (sin, cos) = p.rotation.to_radians().sin_cos();
    ((w * cos.abs() + h * sin.abs()) / 2.0, (w * sin.abs() + h * cos.abs()) / 2.0)
}

/// What a shadow is kept by.
struct ShadowName {
    /// All it was made from but its object's size and turn, and its size on the screen.
    look: String,
    shape: Reshaped,
    pixels_per_inch: f64,
    /// Where in a pixel it lies.
    phase: (f64, f64),
}

impl ShadowName {
    fn key(&self) -> String {
        let ShadowName { look, shape, pixels_per_inch, phase } = self;
        format!("{look}{shape:?}|{pixels_per_inch} {phase:?}")
    }
}

/// The shadow to draw now.
struct ShadowNow {
    made: ShadowPicture,
    /// The one made for this zoom and shape, when it is there but the graphics card cannot be given it yet.
    sharp: Option<ImageData>,
}

/// The shadow to draw: the one of this name, or while the page is zoomed or the object changed, and
/// until that is made, the same one from another zoom or for another size or turn. `None` when none is
/// there yet. `work` gives what makes it, and is told whether that is done at once.
fn shadow_now<Make: FnOnce() -> ShadowPicture + Send + 'static>(
    name: &ShadowName,
    seen: bool,
    images: &mut Images,
    work: impl FnOnce(&mut Images, bool) -> Make,
) -> Option<ShadowNow> {
    let ShadowName { look, shape, pixels_per_inch, .. } = name;
    let key = name.key();
    let kept = images.kept_shadow(&key);
    let as_it_is = |made| ShadowNow { made, sharp: None };
    if kept.as_ref().is_some_and(|made| !seen || images.can_draw_now(&made.image)) {
        return kept.map(as_it_is);
    }
    if let Some(near) = images.near_shadow(look, shape, *pixels_per_inch) {
        if seen && kept.is_some() {
            images.note_rough();
        } else if seen {
            let make = work(images, false);
            images.shadow_follows(&key, make);
        }
        return Some(ShadowNow { made: near, sharp: kept.map(|made| made.image) });
    }
    if kept.is_some() {
        return kept.map(as_it_is);
    }
    if images.item_waits_for_shadow() {
        let make = work(images, false);
        images.want_shadow(&key, make);
        return None;
    }
    let make = during(Step::Shadows, || work(images, true));
    let made = during(Step::Shadows, make);
    images.keep_shadow(key, made.clone());
    Some(as_it_is(made))
}

/// Draw a shadow with its middle at this page pixel, stretched when it was made for another zoom, and
/// taken by `reshape` (in inches from there) from the shape it was made for to its object's.
fn draw_made(
    s: &mut Scene,
    ShadowNow { made, sharp }: &ShadowNow,
    pixels_per_inch: f64,
    ((x, y), reshape): ((f64, f64), Affine),
    opacity: f32,
    images: &mut Images,
) {
    let Some((image, back)) = images.shadow_image(&made.image, sharp.as_ref()) else { return };
    let brush = ImageBrush::new(image).with_quality(ImageQuality::Medium).with_alpha(opacity);
    let [a, b, c, d, right, down] = reshape.as_coeffs();
    let reshape = Affine::new([a, b, c, d, right * pixels_per_inch, down * pixels_per_inch]);
    let place = Affine::translate((x, y))
        * reshape
        * Affine::scale(pixels_per_inch / made.pixels_per_inch / made.scale)
        * Affine::translate((-made.centre.0, -made.centre.1));
    s.draw_image(&brush, place * back);
}

/// The masks that cut a picture, and so its shadow.
struct Cuts {
    eraser: Option<Picture>,
    shape: Option<Picture>,
}

impl Cuts {
    fn of(look: &PictureLook, images: &mut Images) -> Cuts {
        Cuts {
            eraser: look.eraser.as_ref().and_then(|m| images.mask(m)),
            shape: look.shape.as_ref().and_then(|m| images.mask(m)),
        }
    }
}

/// The shadow of a picture in its frame. `see_through`: whether any of its own pixels are. `small`: the
/// longest side of one to be made in a moment, drawn until the sharp one is there.
fn make_shadow(
    p: &Placement,
    ppi: f64,
    look: &PictureLook,
    content: &Content,
    (cuts, see_through): (&Cuts, bool),
    phase: (f64, f64),
    small: Option<f64>,
) -> ShadowPicture {
    let (w, h) = (p.size.width, p.size.height);
    let (sin, cos) = p.rotation.to_radians().sin_cos();
    let blur = look.shadow.style.blur.max(0.0);
    let (half_w, half_h) = half_sides(p);
    let longest = (half_w.max(half_h) + blur) * 2.0 * ppi + 8.0;
    let (scale, radius) = if let Some(side) = small {
        small_size(blur * ppi, longest, side)
    } else {
        let scale = (MAX_SHADOW_SIDE / longest).min(1.0);
        (scale, (blur * ppi * scale).round() as usize)
    };
    let pixels_per_inch = ppi;
    let ppi = ppi * scale;
    let readings = if small.is_some() { SMALL_READINGS } else { READINGS };
    let side = |half: f64| (half * ppi).ceil() as usize + radius + 2;
    let (left, top) = (side(half_w), side(half_h));
    let (bw, bh) = (left * 2 + 1, top * 2 + 1);
    let centre = (left as f64 + phase.0, top as f64 + phase.1);

    let Cuts { eraser, shape } = cuts;
    let picture = content.picture().filter(|_| see_through);
    // From the frame (inches) to each picture's pixels.
    let from_frame = |pic: &Picture| content.to_frame(look, w, h, pic).inverse();
    let samplers = [
        picture.map(|pic| Sampler::new(pic, from_frame(pic), 3, content.tiled(), (ppi, readings))),
        eraser.as_ref().map(|m| Sampler::new(m, from_frame(m), 0, false, (ppi, readings))),
        shape.as_ref().map(|m| {
            let fit = Affine::scale_non_uniform(f64::from(m.width) / w, f64::from(m.height) / h);
            Sampler::new(m, fit, 0, false, (ppi, readings))
        }),
    ];

    let mut alpha = vec![0f32; bw * bh];
    for (y, row) in alpha.chunks_exact_mut(bw).enumerate() {
        for (x, out) in row.iter_mut().enumerate() {
            let (px, py) = (x as f64 + 0.5 - centre.0, y as f64 + 0.5 - centre.1);
            let fx = (px * cos + py * sin) / ppi + w / 2.0;
            let fy = (-px * sin + py * cos) / ppi + h / 2.0;
            // How much of this pixel the frame covers.
            let cover = |v: f64, len: f64| (v.min(len - v) * ppi + 0.5).clamp(0.0, 1.0);
            let mut a = cover(fx, w) * cover(fy, h);
            if a > 0.0 {
                let at = (fx.clamp(0.0, w), fy.clamp(0.0, h));
                for sampler in samplers.iter().flatten() {
                    a *= sampler.at(at);
                }
            }
            *out = a as f32;
        }
    }
    stack_blur(&mut alpha, bw, bh, radius);
    let image = coloured(&alpha, bw, bh, look.shadow.style.colour);
    ShadowPicture { image, centre, scale, pixels_per_inch, shape: Reshaped::of(p) }
}

/// Reads one channel of a picture at places in the frame, as 0 to 1.
struct Sampler<'a> {
    pixels: &'a [u8],
    width: i64,
    height: i64,
    from_frame: Affine,
    channel: usize,
    tiled: bool,
    /// Readings along each side of a target pixel (more than one when the picture is shrunk), and
    /// the inches between them.
    steps: usize,
    step: f64,
}

impl<'a> Sampler<'a> {
    fn new(
        pic: &'a Picture,
        from_frame: Affine,
        channel: usize,
        tiled: bool,
        (ppi, most): (f64, usize),
    ) -> Sampler<'a> {
        let c = from_frame.as_coeffs();
        let shrink = c[0].hypot(c[1]).max(c[2].hypot(c[3])) / ppi;
        let steps = (shrink.ceil().max(1.0) as usize).min(most);
        Sampler {
            pixels: pic.data.data.data(),
            width: i64::from(pic.width),
            height: i64::from(pic.height),
            from_frame,
            channel,
            tiled,
            steps,
            step: 1.0 / ppi / steps as f64,
        }
    }

    fn at(&self, (x, y): (f64, f64)) -> f64 {
        let first = -(self.steps as f64 - 1.0) / 2.0;
        let mut sum = 0.0;
        for i in 0..self.steps {
            for j in 0..self.steps {
                sum += self
                    .one(x + (first + i as f64) * self.step, y + (first + j as f64) * self.step);
            }
        }
        sum / (self.steps * self.steps) as f64
    }

    fn one(&self, x: f64, y: f64) -> f64 {
        let at = self.from_frame * vello::kurbo::Point::new(x, y);
        let (u, v) = (at.x - 0.5, at.y - 0.5);
        let (x0, y0) = (u.floor(), v.floor());
        let (fx, fy) = (u - x0, v - y0);
        let (x0, y0) = (x0 as i64, y0 as i64);
        let top = self.pixel(x0, y0) * (1.0 - fx) + self.pixel(x0 + 1, y0) * fx;
        let bottom = self.pixel(x0, y0 + 1) * (1.0 - fx) + self.pixel(x0 + 1, y0 + 1) * fx;
        (top * (1.0 - fy) + bottom * fy) / 255.0
    }

    fn pixel(&self, x: i64, y: i64) -> f64 {
        let (x, y) = if self.tiled {
            (x.rem_euclid(self.width), y.rem_euclid(self.height))
        } else {
            (x.clamp(0, self.width - 1), y.clamp(0, self.height - 1))
        };
        f64::from(self.pixels[((y * self.width + x) * 4) as usize + self.channel])
    }
}

/// Blur in place, rows then columns: each value becomes the mean of those up to `radius` away,
/// weighted `radius + 1` at the middle down to 1 at the ends. That is two running means of
/// `radius + 1` values, one looking back and one looking ahead.
fn stack_blur(values: &mut [f32], width: usize, height: usize, radius: usize) {
    if radius == 0 {
        return;
    }
    let n = radius + 1;
    let mut line = vec![0f32; width.max(height)];
    for row in values.chunks_exact_mut(width) {
        blur_line(row, &mut line[..width], n);
    }
    let mut column = vec![0f32; height];
    for x in 0..width {
        for (y, v) in column.iter_mut().enumerate() {
            *v = values[y * width + x];
        }
        blur_line(&mut column, &mut line[..height], n);
        for (y, v) in column.iter().enumerate() {
            values[y * width + x] = *v;
        }
    }
}

/// Beyond a line's ends everything is clear (the shadow's border is wider than its blur).
fn blur_line(line: &mut [f32], work: &mut [f32], n: usize) {
    let share = 1.0 / n as f64;
    let mut sum = 0.0;
    for i in 0..line.len() {
        sum += f64::from(line[i]);
        if i >= n {
            sum -= f64::from(line[i - n]);
        }
        work[i] = (sum * share) as f32;
    }
    let mut sum = 0.0;
    for i in (0..line.len()).rev() {
        sum += f64::from(work[i]);
        if i + n < line.len() {
            sum -= f64::from(work[i + n]);
        }
        line[i] = (sum * share) as f32;
    }
}

/// Draw the shadow of a text placed at `p`: the shadow of its letters and their outline as they
/// lie on the page, fading with the letters' own colour.
pub(super) fn draw_text_shadow(
    s: &mut Scene,
    p: &Placement,
    pixels_per_inch: f64,
    shadow: &Shadow,
    text: &TextItem,
    units: &[Unit],
    images: &mut Images,
) {
    let style = shadow.style;
    let opacity = f32::from(text.colour.a) / 255.0;
    if !shadow.enabled || style.colour.a == 0 || opacity == 0.0 || units.is_empty() {
        return;
    }
    let place = item_transform(p, pixels_per_inch);
    let Some(ink) = ink_box(place, outline_stroke(text).as_ref(), units) else { return };
    let blur = style.blur.max(0.0) * pixels_per_inch;
    let longest = ink.width().max(ink.height()) + 2.0 * blur + 8.0;
    if !longest.is_finite() {
        return;
    }
    let scale = (MAX_SHADOW_SIDE / longest).min(1.0);
    let (dx, dy) = shadow_offset(&style);
    let (dx, dy) = (dx * pixels_per_inch * scale, dy * pixels_per_inch * scale);
    // Where the shadow lies.
    let (across, down) = (p.x * pixels_per_inch * scale + dx, p.y * pixels_per_inch * scale + dy);
    // On the screen it is made for a whole pixel, as a picture's is, and laid where it belongs:
    // moving the text about then uses the same shadow again.
    let screen = images.for_screen();
    let part = |v: f64| if screen { 0.0 } else { v - v.floor() };
    let phase = (part(across), part(down));
    let corner = ((across - phase.0) / scale, (down - phase.1) / scale);
    // From the text's frame to page pixels from its corner.
    let from_corner = Affine::translate((-p.x * pixels_per_inch, -p.y * pixels_per_inch)) * place;
    // A caption's letters are stretched with its box, but other letters are set anew in another box:
    // a shadow of the old ones is of no use then.
    let set_in = (text.kind != TextKind::Caption).then_some(p.size);
    let look = format!("text|{text:?}|{set_in:?}|{} {:?}|", style.blur, style.colour);
    let shape = Reshaped::of(p);
    let name = ShadowName { look, shape, pixels_per_inch, phase };
    let room = blur + 4.0;
    let seen = images.in_view(ink.inflate(room, room) + Vec2::new(dx, dy) / scale);
    let work = |(scale, radius): (f64, usize)| {
        // The letters with their frame's corner at the phase.
        let place = Affine::translate(phase) * Affine::scale(scale) * from_corner;
        let (text, units) = (text.clone(), units.to_vec());
        let sizes = (scale, radius);
        move || make_text_shadow(place, shape, pixels_per_inch, style, &text, &units, sizes)
    };
    let sized = |scale: f64| (scale, (blur * scale).round() as usize);
    // None that fits these letters, as while they are bent: a small one is made at once. When the card
    // has no room even for that, the letters themselves are drawn, as pale as a blur.
    if images.can_be_rough() && images.lacks_shadow(&name.look) {
        if !seen {
            return;
        }
        match images.kept_shadow(&name.key()) {
            Some(made) => images.shadow_waits_for_room(&made.image),
            None => images.shadow_follows(&name.key(), work(sized(scale))),
        }
        if images.card_is_full() {
            let place = Affine::translate(Vec2::new(dx, dy) / scale) * place;
            let colour = color(style.colour).multiply_alpha(opacity / 2.0);
            for unit in units {
                s.fill(Fill::NonZero, place, colour, None, &unit.path);
            }
            return;
        }
        // Its blur is as wide as the sharp one's, unless that is too narrow for so few pixels, or enough
        // was made for this drawing: then it is made as small as can be.
        let least = small_scale(blur, longest).min(scale);
        let each = 1 + units.len() * (1 + usize::from(outline_stroke(text).is_some()));
        let small = small_size(blur, longest, small_side(each).max(longest * least));
        let (across, down) = (ink.width() + 2.0 * blur + 8.0, ink.height() + 2.0 * blur + 8.0);
        let reads = (across * down * small.0 * small.0) as usize * each;
        let as_wide = small.1 > 0 && images.reads_now(reads);
        let made = during(Step::Shadows, work(if as_wide { small } else { sized(least) }));
        let now = ShadowNow { made, sharp: None };
        draw_made(s, &now, pixels_per_inch, (corner, Affine::IDENTITY), opacity, images);
        return;
    }
    // While a caption is resized its blur is to stay as wide as it is, as a picture's.
    if seen && text.kind == TextKind::Caption && images.kept_shadow(&name.key()).is_none() {
        // Its letters are one path, and so is their outline: each goes over all the pixels once.
        let each = 1 + units.len() * (1 + usize::from(outline_stroke(text).is_some()));
        let small = small_size(blur, longest, small_side(each));
        let (across, down) = (ink.width() + 2.0 * blur + 8.0, ink.height() + 2.0 * blur + 8.0);
        let reads = (across * down * small.0 * small.0) as usize * each;
        // Without a radius it is too small for a blur as narrow as this: a stretched one looks better.
        if small.1 > 0 && images.wants_small_shadow(&name.look, &shape, blur, reads) {
            let made = during(Step::Shadows, work(small));
            images.small_shadows.keep(&name.look, made);
        }
    }
    let made = shadow_now(&name, seen, images, |_, _| work(sized(scale)));
    if let Some(made) = made.filter(|_| seen) {
        let reshape = made.made.shape.to_from_corner(&shape);
        draw_made(s, &made, pixels_per_inch, (corner, reshape), opacity, images);
    }
}

/// The shadow of a text's letters, `place` taking them to shadow pixels, `scale` of these to a page
/// pixel. Its middle is where `place` puts 0, 0.
fn make_text_shadow(
    place: Affine,
    shape: Reshaped,
    pixels_per_inch: f64,
    style: ShadowStyle,
    text: &TextItem,
    units: &[Unit],
    (scale, radius): (f64, usize),
) -> ShadowPicture {
    let outline = outline_stroke(text);
    let ink = ink_box(place, outline.as_ref(), units).unwrap_or_default();
    let edge = radius as f64 + 2.0;
    // Whole pixels, so the shadow is not blurred again by where it lies.
    let (left, top) = (ink.x0.floor() - edge, ink.y0.floor() - edge);
    let width = (ink.x1.ceil() + edge - left) as usize;
    let height = (ink.y1.ceil() + edge - top) as usize;
    let place = Affine::translate((-left, -top)) * place;

    let mut alpha = vec![0f32; width * height];
    let outline_alpha = f32::from(text.style.outline.colour.a) / 255.0;
    for unit in units {
        let letters = coverage(&(place * &unit.path), width, height);
        let around = outline.as_ref().map(|line| {
            let options = StrokeOpts::default();
            let path = stroke(unit.path.iter(), line, &options, 0.1 / pixels_per_inch);
            coverage(&(place * path), width, height)
        });
        for (i, out) in alpha.iter_mut().enumerate() {
            let around = around.as_ref().map_or(0.0, |a| a[i] * outline_alpha);
            let a = letters[i] + around * (1.0 - letters[i]);
            *out += a * (1.0 - *out);
        }
    }
    stack_blur(&mut alpha, width, height, radius);
    let image = coloured(&alpha, width, height, style.colour);
    ShadowPicture { image, centre: (-left, -top), scale, pixels_per_inch, shape }
}

/// The box round a text's letters and their outline, as `place` puts them.
pub(super) fn ink_box(place: Affine, outline: Option<&Stroke>, units: &[Unit]) -> Option<Rect> {
    let margin = outline.map_or(0.0, |o| o.width);
    let boxes = units.iter().map(|u| u.path.bounding_box().inflate(margin, margin));
    boxes.map(|b| place.transform_rect_bbox(b)).reduce(|a, b| a.union(b))
}

/// How much of each pixel a path covers, 0 to 1, over `width` x `height` pixels.
fn coverage(path: &BezPath, width: usize, height: usize) -> Vec<f32> {
    /// Rows looked at in each pixel's height.
    const ROWS: usize = 8;
    let mut out = vec![0f32; width * height];
    // Each side: its upper end, its lower end, and which way it runs.
    let mut crossings: Vec<Vec<(f64, i32)>> = vec![Vec::new(); height * ROWS];
    let mut side = |a: Point, b: Point| {
        let (from, to, way) = if a.y < b.y { (a, b, 1) } else { (b, a, -1) };
        let row = |y: f64| (y * ROWS as f64 - 0.5).ceil().max(0.0) as usize;
        for i in row(from.y)..row(to.y).min(crossings.len()) {
            let y = (i as f64 + 0.5) / ROWS as f64;
            crossings[i].push((from.x + (to.x - from.x) * (y - from.y) / (to.y - from.y), way));
        }
    };
    let (mut start, mut at) = (Point::ORIGIN, Point::ORIGIN);
    flatten(path, 0.05, |el| match el {
        PathEl::MoveTo(p) => {
            side(at, start);
            (start, at) = (p, p);
        }
        PathEl::LineTo(p) => {
            side(at, p);
            at = p;
        }
        PathEl::ClosePath => {
            side(at, start);
            at = start;
        }
        _ => {}
    });
    side(at, start);
    let share = 1.0 / ROWS as f32;
    for (i, row) in crossings.iter_mut().enumerate() {
        row.sort_by(|a, b| a.0.total_cmp(&b.0));
        let line = &mut out[i / ROWS * width..][..width];
        let (mut winding, mut from) = (0, 0.0);
        for (x, way) in row.iter() {
            if winding == 0 {
                from = *x;
            }
            winding += way;
            if winding == 0 {
                add_span(line, from, *x, share);
            }
        }
    }
    out
}

/// Add `share` to the pixels from `from` to `to`, less to those it covers in part.
fn add_span(line: &mut [f32], from: f64, to: f64, share: f32) {
    let (from, to) = (from.max(0.0), to.min(line.len() as f64));
    if from >= to {
        return;
    }
    let (first, last) = (from as usize, (to.ceil() as usize).min(line.len()));
    for (x, pixel) in line.iter_mut().enumerate().take(last).skip(first) {
        let covered = (x as f64 + 1.0).min(to) - (x as f64).max(from);
        *pixel += share * covered as f32;
    }
}

fn coloured(alpha: &[f32], width: usize, height: usize, c: Rgba) -> ImageData {
    let mut pixels = Vec::with_capacity(alpha.len() * 4);
    for a in alpha {
        let a = (a * f32::from(c.a)).round().clamp(0.0, 255.0) as u8;
        pixels.extend_from_slice(&[c.r, c.g, c.b, a]);
    }
    ImageData {
        data: Blob::from(pixels),
        format: ImageFormat::Rgba8,
        alpha_type: ImageAlphaType::Alpha,
        width: width as u32,
        height: height as u32,
    }
}

#[cfg(test)]
mod tests {
    use super::stack_blur;

    /// The original's own numbers: across a straight edge a blur of 8 lets through 1, 3, 6, 10 ...
    /// parts of 81.
    #[test]
    fn a_straight_edge_blurs_in_the_originals_steps() {
        let mut line = vec![0f32; 60];
        line[30..].fill(1.0);
        // One row: the column pass would dim it, so give it many equal rows and read the middle.
        let mut values: Vec<f32> = line.iter().copied().cycle().take(60 * 60).collect();
        stack_blur(&mut values, 60, 60, 8);
        let row = &values[30 * 60..31 * 60];
        for (i, parts) in
            [1.0, 3.0, 6.0, 10.0, 15.0, 21.0, 28.0, 36.0, 45.0, 53.0].iter().enumerate()
        {
            assert!((row[22 + i] - parts / 81.0).abs() < 1e-4, "{i}: {} {parts}/81", row[22 + i]);
        }
        assert_eq!(row[21], 0.0);
    }
}
