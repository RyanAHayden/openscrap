//! Cut-out: finds the subject of a picture and returns a mask of it, so the background round it
//! can be hidden. No learned model and no network: the subject is what stands out from the
//! picture's frame by colour and sharpness.
//!
//! Adapted from PhotoCraft's Select Subject (<https://github.com/storytold/photocraft> at commit
//! 3f0f2be1e4a9a596791a318ee94b9f6b81182415, `crates/algo/src/segment.rs` and `segment/`), under
//! the MIT licence: see `cutout/LICENSE-photocraft`. Changed to work on [`RgbaImage`], on the
//! whole picture, with only the parts Select Subject calls.
//!
//! [`subject`] finds the subject on a small copy of the picture, with [`grabcut`] and
//! [`maxflow`]. This file has the picture types, the clean-up of a mask, and the step back to
//! full size: the outline is cut again on the full picture, in a narrow band round the small
//! copy's outline.

mod grabcut;
mod maxflow;
mod subject;

use image::{GrayImage, RgbaImage};

use grabcut::{Gmm, contrast_beta};
use maxflow::{FREE, HARD_BG, HARD_FG, grid_cut};

/// The cut-out was stopped before it was done.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cancelled;

/// Asked often while the cut-out runs: true stops it.
pub type Cancel<'a> = dyn Fn() -> bool + Sync + 'a;

/// The least and the most of a picture, in percent, that a useful mask shows. Below, it is a stray
/// leaf; above, there is no background left to hide. Good cut-outs of photos show 21 to 68.
const USEFUL_PERCENT: (usize, usize) = (2, 95);

/// A mask of the picture's subject, as big as the picture: 255 shows a pixel, 0 hides it, and
/// the outline is one pixel soft. `None` when the picture has no clear subject.
///
/// A heuristic: it works well for a distinct object on a fairly plain or blurred background. A
/// flat picture or plain noise gives `None`, and so does a mask that would show under 2% or over
/// 95% of the picture, so a tiny subject is refused. But a landscape gives a mask of some part
/// of it, so let the user see the result and undo it.
/// See-through pixels count as mid grey, so the mask can cover them: keep the picture's own
/// see-through part as well. It can take a second on a big photo, so run it off the UI thread.
pub fn cut_out_subject(
    picture: &RgbaImage,
    cancel: &Cancel,
) -> Result<Option<GrayImage>, Cancelled> {
    check(cancel)?;
    let mask = subject::select_subject(picture, cancel)?;
    let mask = mask.filter(|m| is_useful(m));
    Ok(mask.and_then(|m| GrayImage::from_raw(picture.width(), picture.height(), m)))
}

/// Whether the mask shows neither almost nothing nor almost everything.
fn is_useful(mask: &[u8]) -> bool {
    let shown = mask.iter().filter(|v| **v > 127).count() * 100;
    let (least, most) = USEFUL_PERCENT;
    (mask.len() * least..=mask.len() * most).contains(&shown)
}

fn check(cancel: &Cancel) -> Result<(), Cancelled> {
    if cancel() { Err(Cancelled) } else { Ok(()) }
}

/// Colours in `0..=1`, row by row.
#[derive(Clone)]
struct Samples {
    w: usize,
    h: usize,
    px: Vec<[f32; 3]>,
}

impl Samples {
    fn at(&self, x: usize, y: usize) -> [f32; 3] {
        self.px[y * self.w + x]
    }

    /// The part `area` of the picture at full size.
    fn read(picture: &RgbaImage, area: Area) -> Samples {
        let (w, h) = (area.x1 - area.x0, area.y1 - area.y0);
        let mut px = Vec::with_capacity(w * h);
        for y in area.y0..area.y1 {
            px.extend((area.x0..area.x1).map(|x| colour(picture, x, y)));
        }
        Samples { w, h, px }
    }

    /// The whole picture, each `step` x `step` block averaged to one sample.
    fn read_scaled(picture: &RgbaImage, step: usize) -> Samples {
        let (pw, ph) = (picture.width() as usize, picture.height() as usize);
        let (w, h) = (pw.div_ceil(step), ph.div_ceil(step));
        let mut px = Vec::with_capacity(w * h);
        for oy in 0..h {
            for ox in 0..w {
                let (mut sum, mut n) = ([0.0f32; 3], 0.0);
                for y in oy * step..((oy + 1) * step).min(ph) {
                    for x in ox * step..((ox + 1) * step).min(pw) {
                        let p = colour(picture, x, y);
                        for (s, v) in sum.iter_mut().zip(p) {
                            *s += v;
                        }
                        n += 1.0;
                    }
                }
                px.push(sum.map(|v| v / n));
            }
        }
        Samples { w, h, px }
    }
}

/// A pixel laid on mid grey, so see-through is a colour the models can tell apart.
fn colour(picture: &RgbaImage, x: usize, y: usize) -> [f32; 3] {
    let [r, g, b, a] = picture.get_pixel(x as u32, y as u32).0;
    let a = f32::from(a) / 255.0;
    [r, g, b].map(|v| f32::from(v) / 255.0 * a + 0.5 * (1.0 - a))
}

/// A rectangle of the picture's pixels; `x1` and `y1` are just past it.
#[derive(Clone, Copy)]
struct Area {
    x0: usize,
    y0: usize,
    x1: usize,
    y1: usize,
}

/// The block size that brings a `w` x `h` picture down to about `max_px` samples.
fn scale_for(w: usize, h: usize, max_px: usize) -> usize {
    ((w as f64 * h as f64 / max_px as f64).sqrt().ceil() as usize).max(1)
}

/// The square of the distance between two colours.
fn d2(a: [f32; 3], b: [f32; 3]) -> f32 {
    let (x, y, z) = (a[0] - b[0], a[1] - b[1], a[2] - b[2]);
    x * x + y * y + z * z
}

/// The connected parts of `mask`, corners touching when `diagonal`: a label per pixel (0 is
/// outside the mask) and the size of each label.
fn components(mask: &[bool], w: usize, h: usize, diagonal: bool) -> (Vec<u32>, Vec<usize>) {
    let mut lab = vec![0u32; w * h];
    let mut sizes = vec![0usize];
    let mut stack = Vec::new();
    for s in 0..w * h {
        if !mask[s] || lab[s] != 0 {
            continue;
        }
        let l = sizes.len() as u32;
        sizes.push(0);
        lab[s] = l;
        stack.push(s);
        while let Some(i) = stack.pop() {
            sizes[l as usize] += 1;
            let (x, y) = (i % w, i / w);
            for ny in y.saturating_sub(1)..(y + 2).min(h) {
                for nx in x.saturating_sub(1)..(x + 2).min(w) {
                    let j = ny * w + nx;
                    if (diagonal || nx == x || ny == y) && mask[j] && lab[j] == 0 {
                        lab[j] = l;
                        stack.push(j);
                    }
                }
            }
        }
    }
    (lab, sizes)
}

/// The connected parts of `mask` that hold a pixel of `seeds`.
fn keep_seeded(mask: &[bool], seeds: &[bool], w: usize, h: usize) -> Vec<bool> {
    let (lab, sizes) = components(mask, w, h, true);
    let mut keep = vec![false; sizes.len()];
    for (l, s) in lab.iter().zip(seeds) {
        if *s && *l != 0 {
            keep[*l as usize] = true;
        }
    }
    lab.iter().map(|l| keep[*l as usize]).collect()
}

/// Fills holes in `mask` by what they look like: a hole up to `speck_frac` of the mask's area
/// always fills. A larger one, up to `hole_frac`, fills only when its pixels fit the subject's
/// colours `fg` better than the background's `bg`, so background seen through a gap stays out.
fn fill_holes_by_model(
    mask: &[bool],
    img: &Samples,
    (fg, bg): (&Gmm, &Gmm),
    speck_frac: f32,
    hole_frac: f32,
) -> Vec<bool> {
    let (w, h) = (img.w, img.h);
    let mut out = mask.to_vec();
    let area = out.iter().filter(|v| **v).count();
    let max_speck = (area as f32 * speck_frac) as usize;
    let max_hole = (area as f32 * hole_frac) as usize;
    let inv: Vec<bool> = out.iter().map(|v| !v).collect();
    let (hl, hs) = components(&inv, w, h, false);
    let mut touches = vec![false; hs.len()];
    for x in 0..w {
        touches[hl[x] as usize] = true;
        touches[hl[(h - 1) * w + x] as usize] = true;
    }
    for y in 0..h {
        touches[hl[y * w] as usize] = true;
        touches[hl[y * w + w - 1] as usize] = true;
    }
    // What each hole costs under both models; only holes that may fill are worked out.
    let mut cost = vec![(0.0f64, 0.0f64); hs.len()];
    for (p, l) in img.px.iter().zip(&hl) {
        let l = *l as usize;
        if l == 0 || touches[l] || hs[l] > max_hole || hs[l] <= max_speck {
            continue;
        }
        cost[l].0 += f64::from(fg.neg_log(*p));
        cost[l].1 += f64::from(bg.neg_log(*p));
    }
    for (o, l) in out.iter_mut().zip(&hl) {
        let l = *l as usize;
        if l == 0 || touches[l] || hs[l] > max_hole {
            continue;
        }
        if hs[l] <= max_speck || cost[l].0 <= cost[l].1 {
            *o = true;
        }
    }
    out
}

/// Softens the outline of a mask of 0 and 255: a pixel there blends with its 3 x 3 neighbours
/// but stays on its own side of the middle.
fn soften(mask: &mut [u8], w: usize, h: usize) {
    let src = mask.to_vec();
    for (i, o) in mask.iter_mut().enumerate() {
        let (x, y, v) = (i % w, i / w, src[i]);
        let (xs, ys) = (x.saturating_sub(1)..(x + 2).min(w), y.saturating_sub(1)..(y + 2).min(h));
        // Past the picture's edge, the pixel itself counts again.
        let outside = 9 - xs.len() * ys.len();
        let mut sum = outside as u32 * u32::from(v);
        let mut edge = false;
        for ny in ys {
            for n in &src[ny * w + xs.start..ny * w + xs.end] {
                edge |= *n != v;
                sum += u32::from(*n);
            }
        }
        if edge {
            let avg = sum as f32 / (9.0 * 255.0);
            let f = if v > 127 { 0.5 + 0.5 * avg } else { 0.5 * avg };
            *o = (f * 255.0).round() as u8;
        }
    }
}

/// The subject on the small copy of the picture: which samples are in it, and how many of the
/// picture's pixels a sample is wide.
struct Small<'a> {
    on: &'a [bool],
    w: usize,
    h: usize,
    step: usize,
}

impl Small<'_> {
    /// The sample that covers the picture's pixel (`x`, `y`).
    fn index(&self, x: usize, y: usize) -> usize {
        (y / self.step).min(self.h - 1) * self.w + (x / self.step).min(self.w - 1)
    }

    /// The samples next to one with the other label: the outline runs through them.
    fn band(&self) -> Vec<bool> {
        let mut band = vec![false; self.w * self.h];
        for y in 0..self.h {
            for x in 0..self.w {
                let v = self.on[y * self.w + x];
                band[y * self.w + x] = (y.saturating_sub(1)..(y + 2).min(self.h)).any(|ny| {
                    (x.saturating_sub(1)..(x + 2).min(self.w))
                        .any(|nx| self.on[ny * self.w + nx] != v)
                });
            }
        }
        band
    }
}

/// The full-size mask of `small`: when that is smaller than the picture, the outline is cut
/// again on the picture itself. One pixel soft.
fn full_size(
    picture: &RgbaImage,
    small: &Small,
    models: (&Gmm, &Gmm),
    cancel: &Cancel,
) -> Result<Vec<u8>, Cancelled> {
    let (w, h) = (picture.width() as usize, picture.height() as usize);
    let mut mask: Vec<u8> =
        (0..w * h).map(|i| if small.on[small.index(i % w, i / w)] { 255 } else { 0 }).collect();
    if small.step > 1 {
        refine_band(picture, small, models, &mut mask, cancel)?;
    }
    check(cancel)?;
    soften(&mut mask, w, h);
    Ok(mask)
}

/// Cuts the outline again at full size, tile by tile, in the band of samples it runs through.
fn refine_band(
    picture: &RgbaImage,
    small: &Small,
    (fg, bg): (&Gmm, &Gmm),
    mask: &mut [u8],
    cancel: &Cancel,
) -> Result<(), Cancelled> {
    const TILE: usize = 192;
    /// What a tile sees of its neighbours, so the cuts of two tiles meet.
    const HALO: usize = 12;
    let (w, h) = (picture.width() as usize, picture.height() as usize);
    let band = small.band();
    for y0 in (0..h).step_by(TILE) {
        for x0 in (0..w).step_by(TILE) {
            let t = Area { x0, y0, x1: (x0 + TILE).min(w), y1: (y0 + TILE).min(h) };
            let (first, last) = (small.index(t.x0, t.y0), small.index(t.x1 - 1, t.y1 - 1));
            let (columns, rows) =
                (first % small.w..=last % small.w, first / small.w..=last / small.w);
            if !rows.into_iter().any(|by| columns.clone().any(|bx| band[by * small.w + bx])) {
                continue;
            }
            check(cancel)?;
            let r = Area {
                x0: t.x0.saturating_sub(HALO),
                y0: t.y0.saturating_sub(HALO),
                x1: (t.x1 + HALO).min(w),
                y1: (t.y1 + HALO).min(h),
            };
            let img = Samples::read(picture, r);
            let n = img.px.len();
            let (mut fixed, mut cost_fg, mut cost_bg) =
                (vec![FREE; n], vec![0.0f32; n], vec![0.0f32; n]);
            for (i, p) in img.px.iter().enumerate() {
                let b = small.index(r.x0 + i % img.w, r.y0 + i / img.w);
                let on = small.on[b];
                if !band[b] {
                    fixed[i] = if on { HARD_FG } else { HARD_BG };
                    continue;
                }
                // The colours decide, with a slight lean to what the small copy says.
                cost_fg[i] = fg.neg_log(*p) + if on { 0.0 } else { 0.4 };
                cost_bg[i] = bg.neg_log(*p) + if on { 0.4 } else { 0.0 };
            }
            let beta = contrast_beta(&img);
            let cut = grid_cut(&img, &cost_fg, &cost_bg, &fixed, beta, cancel)?;
            for y in t.y0..t.y1 {
                let from = (y - r.y0) * img.w + (t.x0 - r.x0);
                let row = &cut[from..from + (t.x1 - t.x0)];
                for (m, on) in mask[y * w + t.x0..y * w + t.x1].iter_mut().zip(row) {
                    *m = if *on { 255 } else { 0 };
                }
            }
        }
    }
    Ok(())
}
