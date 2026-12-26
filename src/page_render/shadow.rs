//! A picture's drop shadow: the picture's own see-through-ness (its transparency, shape and
//! eraser with it) in one colour, blurred and moved aside, drawn under the picture.
//!
//! The blur is the original's: triangle weights over the blur's radius on each side, along the
//! page's rows and then its columns, whatever way the picture is turned (`research/picture-look.md`).

use vello::Scene;
use vello::kurbo::Affine;
use vello::peniko::{Blob, ImageAlphaType, ImageBrush, ImageData, ImageFormat, ImageQuality};

use super::pictures::{Content, Images, Picture};
use crate::model::{PictureLook, Placement, Rgba, ShadowStyle};

/// The longest side a shadow is worked out at, in pixels; a bigger one is made smaller and
/// stretched, to stay inside the GPU's image limits.
const MAX_SHADOW_SIDE: f64 = 4096.0;
/// How many shadows [`Images`] keeps before it starts afresh.
pub(super) const KEPT_SHADOWS: usize = 64;

/// A shadow made for one picture at one size: its pixels, and where its middle is in them.
#[derive(Debug, Clone)]
pub(super) struct ShadowPicture {
    image: ImageData,
    centre: (f64, f64),
    /// Shadow pixels per target pixel (1, or less for a very big one).
    scale: f64,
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
    // its straight edges stay sharp. Moving the picture about then uses the same shadow again.
    let half = |v: f64| ((v - v.floor()) * 2.0).round() / 2.0 % 1.0;
    let phase = (half(centre.0), half(centre.1));
    let key = format!(
        "{source}|{:?}|{:?}|{:?}|{:?}|{:?}|{w} {h} {} {ppi} {} {:?} {phase:?}",
        content.kind(),
        look.crop,
        (look.flip_x, look.flip_y),
        look.shape,
        look.eraser,
        p.rotation,
        style.blur,
        style.colour,
    );
    let made = match images.kept_shadow(&key) {
        Some(made) => made,
        None => {
            let made = make_shadow(p, ppi, look, content, images, phase);
            images.keep_shadow(key, made.clone());
            made
        }
    };
    let (dx, dy) = shadow_offset(&style);
    let brush = ImageBrush::new(made.image).with_quality(ImageQuality::Medium).with_alpha(opacity);
    let place = Affine::translate((centre.0 + dx * ppi, centre.1 + dy * ppi))
        * Affine::scale(1.0 / made.scale)
        * Affine::translate((-made.centre.0, -made.centre.1));
    s.draw_image(&brush, place);
}

fn make_shadow(
    p: &Placement,
    ppi: f64,
    look: &PictureLook,
    content: &Content,
    images: &mut Images,
    phase: (f64, f64),
) -> ShadowPicture {
    let (w, h) = (p.size.width, p.size.height);
    let (sin, cos) = p.rotation.to_radians().sin_cos();
    let blur = look.shadow.style.blur.max(0.0);
    let half_w = (w * cos.abs() + h * sin.abs()) / 2.0;
    let half_h = (w * sin.abs() + h * cos.abs()) / 2.0;
    let longest = (half_w.max(half_h) + blur) * 2.0 * ppi + 8.0;
    let scale = (MAX_SHADOW_SIDE / longest).min(1.0);
    let ppi = ppi * scale;
    let radius = (blur * ppi).round() as usize;
    let side = |half: f64| (half * ppi).ceil() as usize + radius + 2;
    let (left, top) = (side(half_w), side(half_h));
    let (bw, bh) = (left * 2 + 1, top * 2 + 1);
    let centre = (left as f64 + phase.0, top as f64 + phase.1);

    let eraser = look.eraser.as_ref().and_then(|m| images.mask(m));
    let shape = look.shape.as_ref().and_then(|m| images.mask(m));
    let picture = content.picture().filter(|pic| see_through(pic));
    // From the frame (inches) to each picture's pixels.
    let from_frame = |pic: &Picture| content.to_frame(look, w, h, pic).inverse();
    let samplers = [
        picture.map(|pic| Sampler::new(pic, from_frame(pic), 3, content.tiled(), ppi)),
        eraser.as_ref().map(|m| Sampler::new(m, from_frame(m), 0, false, ppi)),
        shape.as_ref().map(|m| {
            let fit = Affine::scale_non_uniform(f64::from(m.width) / w, f64::from(m.height) / h);
            Sampler::new(m, fit, 0, false, ppi)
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
    ShadowPicture { image: coloured(&alpha, bw, bh, look.shadow.style.colour), centre, scale }
}

/// Whether any pixel of the picture lets the page through.
fn see_through(pic: &Picture) -> bool {
    pic.data.data.data().as_chunks::<4>().0.iter().any(|px| px[3] < 255)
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
        ppi: f64,
    ) -> Sampler<'a> {
        let c = from_frame.as_coeffs();
        let shrink = c[0].abs().max(c[3].abs()) / ppi;
        let steps = shrink.ceil().clamp(1.0, 4.0) as usize;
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
