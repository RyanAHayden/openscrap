//! Picture effects: plain functions from a picture and an effect's settings to a new picture,
//! with the original's settings, limits, defaults and results.
//!
//! The original writes the result of an effect into a new picture file, so an effect is run once
//! and its settings are not kept (see `research/effects.md`). Nothing here reads or writes files.
//!
//! [`basic`] and [`more`] have the effects of Image Effects, [`red_eye`] Red Eye Removal. This file has the steps several of them share.
//!
//! See-through pictures: some effects work on the colours and leave the see-through part alone.
//! Others first lay the picture on white ([`on_white`]), as the original does, so the colours of
//! half see-through pixels get lighter. Two effects, Oil Painting and Watercolor, are not for
//! see-through pictures: the original says "This effect cannot be applied to images containing
//! transparency." and does nothing, so the caller must ask first. Given one all the same, the
//! functions here return an opaque picture on white.

pub mod basic;
pub mod more;
pub mod red_eye;

use image::{Rgba, RgbaImage};

/// One byte per pixel: a picture's brightness, row by row.
struct Gray {
    width: usize,
    height: usize,
    data: Vec<u8>,
}

impl Gray {
    /// The brightness of each pixel, as the original weighs the colours.
    fn of(picture: &RgbaImage) -> Gray {
        let data = picture.pixels().map(|p| luma(p.0)).collect();
        Gray { width: picture.width() as usize, height: picture.height() as usize, data }
    }

    fn map(&self, f: impl Fn(u8) -> u8) -> Gray {
        Gray { data: self.data.iter().map(|&v| f(v)).collect(), ..*self }
    }

    fn at(&self, x: usize, y: usize) -> u8 {
        self.data[y * self.width + x]
    }
}

fn luma([r, g, b, _]: [u8; 4]) -> u8 {
    ((u32::from(g) * 601 + u32::from(r) * 306 + u32::from(b) * 117) >> 10) as u8
}

/// A number cut to a whole one (towards zero) and held in 0 to 255.
fn byte(v: f64) -> u8 {
    v as u8
}

/// The picture laid on white, fully opaque.
fn on_white(picture: &RgbaImage) -> RgbaImage {
    let mut out = picture.clone();
    for p in out.pixels_mut() {
        let a = u32::from(p[3]);
        for c in &mut p.0[..3] {
            *c = ((u32::from(*c) * a + 255 * (255 - a)) / 255) as u8;
        }
        p[3] = 255;
    }
    out
}

/// Gives `picture` the see-through part of `from`.
fn with_alpha_of(mut picture: RgbaImage, from: &RgbaImage) -> RgbaImage {
    for (p, f) in picture.pixels_mut().zip(from.pixels()) {
        p[3] = f[3];
    }
    picture
}

/// Runs `f` on each colour of the picture as a plane of its own; the see-through part stays.
fn per_colour(picture: &RgbaImage, f: impl Fn(&Gray) -> Gray) -> RgbaImage {
    let mut out = picture.clone();
    for c in 0..3 {
        let plane = Gray {
            width: picture.width() as usize,
            height: picture.height() as usize,
            data: picture.pixels().map(|p| p[c]).collect(),
        };
        for (p, v) in out.pixels_mut().zip(f(&plane).data) {
            p[c] = v;
        }
    }
    out
}

/// Runs `f` on each colour value; the see-through part stays.
fn each_value(picture: &RgbaImage, f: impl Fn(u8) -> u8) -> RgbaImage {
    let table: Vec<u8> = (0..=255).map(f).collect();
    let mut out = picture.clone();
    for p in out.pixels_mut() {
        for c in &mut p.0[..3] {
            *c = table[usize::from(*c)];
        }
    }
    out
}

/// The sum of the square of `size` x `size` pixels round each pixel (an even size is made one
/// bigger). Past an edge, the edge pixel counts again. Returns the sums and the size used.
fn window_sums(plane: &Gray, size: u32) -> (Vec<i64>, i64) {
    let half = (size | 1) as isize / 2;
    let (w, h) = (plane.width, plane.height);
    let clamp = |v: isize, n: usize| v.clamp(0, n as isize - 1) as usize;
    let mut across = vec![0i64; w * h];
    for y in 0..h {
        let v = |x: isize| i64::from(plane.at(clamp(x, w), y));
        let mut sum: i64 = (-half..=half).map(v).sum();
        for x in 0..w {
            across[y * w + x] = sum;
            sum += v(x as isize + half + 1) - v(x as isize - half);
        }
    }
    let mut sums = vec![0i64; w * h];
    for x in 0..w {
        let v = |y: isize| across[clamp(y, h) * w + x];
        let mut sum: i64 = (-half..=half).map(v).sum();
        for y in 0..h {
            sums[y * w + x] = sum;
            sum += v(y as isize + half + 1) - v(y as isize - half);
        }
    }
    (sums, i64::from(size | 1))
}

/// Pushes each pixel away from the sum of its neighbours: `level` times how far they are off.
fn sharpen_plane(plane: &Gray, size: u32, level: f64) -> Gray {
    let (sums, n) = window_sums(plane, size);
    let data = plane
        .data
        .iter()
        .zip(sums)
        .map(|(&v, sum)| byte(f64::from(v) - (sum - n * n * i64::from(v)) as f64 * level))
        .collect();
    Gray { data, ..*plane }
}

/// A bell-shaped blur of `sigma` pixels, black when that is 0. Past an edge nothing counts. The rounded constants and
/// the single-precision sums are the original's: with better ones some pixels come out one off.
#[allow(clippy::approx_constant)]
fn gaussian(plane: &Gray, sigma: f64) -> Gray {
    if sigma <= 0.0 {
        return Gray { data: vec![0; plane.data.len()], ..*plane };
    }
    let half = (sigma * 2.5).ceil() as isize;
    let shares: Vec<f64> = (-half..=half)
        .map(|i| {
            let fall = 2.71828f64.powf((i * i) as f64 * -0.5 / (sigma * sigma));
            fall / (6.2831853f64.sqrt() * sigma)
        })
        .collect();
    let total: f64 = shares.iter().sum();
    let kernel: Vec<f32> = shares.iter().map(|&k| (f64::from(k as f32) / total) as f32).collect();
    // One value of a row or column of `len` pixels read by `get`.
    let blur = |len: usize, at: usize, get: &dyn Fn(usize) -> f32| -> f64 {
        let from = (at as isize - half).max(0);
        let to = (at as isize + half).min(len as isize - 1);
        let (mut sum, mut weight) = (0f32, 0f32);
        for i in from..=to {
            let k = kernel[(i - at as isize + half) as usize];
            sum = (f64::from(sum) + f64::from(get(i as usize)) * f64::from(k)) as f32;
            weight += k;
        }
        let sum = f64::from(sum);
        if to - from == 2 * half { sum } else { sum / f64::from(weight) }
    };
    let (w, h) = (plane.width, plane.height);
    let mut across = vec![0f32; w * h];
    for y in 0..h {
        for x in 0..w {
            across[y * w + x] = blur(w, x, &|i| f32::from(plane.at(i, y))) as f32;
        }
    }
    let mut data = vec![0; w * h];
    for x in 0..w {
        for y in 0..h {
            data[y * w + x] = (blur(h, y, &|i| across[i * w + x]) + 0.5).round_ties_even() as u8;
        }
    }
    Gray { data, ..*plane }
}

/// How far each of the two pictures counts in a mix, and what is mixed in.
#[derive(Clone, Copy)]
enum Mix {
    /// The top value.
    Top,
    /// The lighter of the two values.
    Lighter,
    /// The darker of the two values.
    Darker,
}

/// Mixes `top` into `under` at `opacity` (0 to 1), value by value. Each share is cut to a whole
/// number before they are added, as the original does.
fn mix(under: &RgbaImage, top: &RgbaImage, opacity: f64, how: Mix) -> RgbaImage {
    let mut out = under.clone();
    for (u, t) in out.pixels_mut().zip(top.pixels()) {
        for c in 0..3 {
            let v = match how {
                Mix::Top => t[c],
                Mix::Lighter => t[c].max(u[c]),
                Mix::Darker => t[c].min(u[c]),
            };
            u[c] = byte(f64::from(v) * opacity) + byte(f64::from(u[c]) * (1.0 - opacity));
        }
    }
    out
}

/// Lights the plane as if brightness were height, from `angle` and `height` (radians). The outer
/// ring of pixels has no value (`None`).
fn relief(plane: &Gray, angle: f64, height: f64, depth: u32) -> Vec<Option<u8>> {
    const LIGHT: f64 = 255.9;
    let light_x = (angle.cos() * height.cos() * LIGHT) as i32;
    let light_y = (angle.sin() * height.cos() * LIGHT) as i32;
    let light_z = (height.sin() * LIGHT) as i32;
    let up = (1530 / depth.max(1)) as i32;
    let (w, h) = (plane.width, plane.height);
    let mut out = vec![None; w * h];
    for y in 1..h.saturating_sub(1) {
        for x in 1..w.saturating_sub(1) {
            let v = |dx: usize, dy: usize| i32::from(plane.at(x + dx - 1, y + dy - 1));
            let nx = v(0, 0) + v(0, 1) + v(0, 2) - v(2, 0) - v(2, 1) - v(2, 2);
            let ny = v(0, 2) + v(1, 2) + v(2, 2) - v(0, 0) - v(1, 0) - v(2, 0);
            let lit = nx * light_x + ny * light_y + up * light_z;
            out[y * w + x] = Some(if nx == 0 && ny == 0 {
                light_z as u8
            } else if lit < 0 {
                0
            } else {
                byte(f64::from(lit) / f64::from(nx * nx + ny * ny + up * up).sqrt())
            });
        }
    }
    out
}

/// A picture of one grey per pixel.
fn grey_picture(plane: &Gray) -> RgbaImage {
    let mut out = RgbaImage::new(plane.width as u32, plane.height as u32);
    for (p, &v) in out.pixels_mut().zip(&plane.data) {
        *p = Rgba([v, v, v, 255]);
    }
    out
}
