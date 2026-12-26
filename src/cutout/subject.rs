//! Finds the subject of a picture: what stands out from the picture's frame.
//!
//! Adapted from PhotoCraft (`segment/subject.rs`, `segment/slic.rs`, the sharpness map of
//! `segment/focus.rs` and the box mean of `matting.rs`), MIT licence: see `LICENSE-photocraft`
//! and `cutout.rs`.
//!
//! 1. SLIC superpixels on a small copy of the picture (R. Achanta et al., "SLIC Superpixels
//!    Compared to State-of-the-Art Superpixel Methods", IEEE PAMI 34(11), 2012).
//! 2. Per-superpixel saliency from "Saliency Optimization from Robust Background Detection"
//!    (W. Zhu, S. Liang, Y. Wei and J. Sun, CVPR 2014): boundary connectivity
//!    `BndCon(p) = Len_bnd(p) / sqrt(Area(p))` over geodesic colour distances gives a background
//!    probability; background-weighted contrast gives foreground cues; a least-squares
//!    optimisation with smoothness between neighbours combines them.
//! 3. Blended with frequency-tuned saliency (R. Achanta, S. Hemami, F. Estrada and
//!    S. Süsstrunk, "Frequency-tuned Salient Region Detection", CVPR 2009): distance of the
//!    lightly blurred CIELAB image from its mean colour.
//!    When the local sharpness map splits the picture into a sharp part and a blurred part, it
//!    joins the colour terms with up to an equal share, so a sharp subject stands out from a
//!    blurred backdrop of the same colours. A map with no such split (a landscape, a scan, flat
//!    shapes) changes nothing.
//! 4. Otsu's threshold on the saliency map seeds a GrabCut trimap (low-saliency border pixels
//!    are definite background); the result is cleaned: small islands are dropped unless they lie
//!    next to the main part (a head cut off by a neck too thin for the small copy).
//! 5. A second GrabCut whose background model only knows the backdrop: a colour model fitted
//!    to the picture's frame marks every pixel it explains as probable background, and the rest
//!    (the blob, plus whatever the backdrop cannot account for) starts as probable foreground.
//!    Parts of the subject whose colour is close to the backdrop (a cream shirt on a near-white
//!    wall) have low saliency and in step 4 land in the background model, which then explains
//!    them away; here they start as foreground and the cut keeps them. Only components touching
//!    the first pass's result survive, but attached clutter can survive with them.
//!    Where the subject runs out of the picture (a torso cut off by the bottom edge), the frame
//!    pixels the rest of the frame cannot explain are left out of the backdrop model and left to
//!    the cut; otherwise they would teach it the shirt's colour and be fixed as background.
//! 6. Holes are filled only when their colour fits the foreground model better than the
//!    background's, so a patch of backdrop enclosed by the subject (between an arm and the
//!    torso) stays open; specks still fill. Then the mask is re-cut at full size and softened by
//!    one pixel, except along straight sides where the picture has a hard edge.
//!
//! It does not know what things are: nearby clutter and detached subject parts of the same shape
//! cannot be told apart.

use std::cmp::Ordering;
use std::collections::BinaryHeap;

use image::RgbaImage;

use super::grabcut::{BG, Gmm, PR_BG, PR_FG, grabcut, is_fg};
use super::{
    Area, Cancel, Cancelled, Samples, Small, check, components, d2, fill_holes_by_model, full_size,
    keep_seeded, scale_for,
};

/// About how many samples the small copy has.
const WORK_PX: usize = 110_000;
const SIGMA_CLR: f32 = 10.0;
const SIGMA_SPA: f32 = 0.25;

/// The mask of the picture's subject, 0 to 255 per pixel, or `None` without a clear one.
pub fn select_subject(picture: &RgbaImage, cancel: &Cancel) -> Result<Option<Vec<u8>>, Cancelled> {
    let (pw, ph) = (picture.width() as usize, picture.height() as usize);
    if pw < 4 || ph < 4 {
        return Ok(None);
    }
    let step = scale_for(pw, ph, WORK_PX);
    let img = Samples::read_scaled(picture, step);
    let (w, h) = (img.w, img.h);
    check(cancel)?;
    let sal = saliency(&img, cancel)?;
    check(cancel)?;
    let t = otsu(&sal).clamp(0.15, 0.85);
    if !sal.iter().any(|s| *s >= t) {
        return Ok(None);
    }
    let mut trimap: Vec<u8> = sal
        .iter()
        .enumerate()
        .map(|(i, s)| {
            let (x, y) = (i % w, i / w);
            let border = x == 0 || y == 0 || x + 1 == w || y + 1 == h;
            if *s >= t {
                PR_FG
            } else if border || *s < 0.4 * t {
                BG
            } else {
                PR_BG
            }
        })
        .collect();
    let Some((fg, bg)) = grabcut(&img, &mut trimap, 6, cancel)? else { return Ok(None) };
    let low: Vec<bool> = trimap.iter().map(|v| is_fg(*v)).collect();
    let low = keep_main_and_nearby(&low, w, h);
    if !low.iter().any(|v| *v) {
        return Ok(None);
    }
    let (low, fg, bg) = backdrop_pass(&img, &low, cancel)?.unwrap_or((low, fg, bg));
    check(cancel)?;
    let low = fill_holes_by_model(&low, &img, (&fg, &bg), 0.002, 0.05);
    let small = Small { on: &low, w, h, step };
    let mut mask = full_size(picture, &small, (&fg, &bg), cancel)?;
    if !mask.iter().any(|v| *v > 127) {
        return Ok(None);
    }
    crisp_straight_edges(picture, &mut mask);
    Ok(Some(mask))
}

/// Shortest straight side [`crisp_straight_edges`] looks at, and the length the outline must go
/// on for past both its ends. A sloped or curved outline steps by one or two pixels at a time.
const MIN_SIDE: usize = 4;

/// A straight piece of a mask's outline: it runs between the lines of pixels `across - 1` and
/// `across`, over `start..end`.
struct Side {
    horizontal: bool,
    across: usize,
    start: usize,
    end: usize,
}

/// Takes the one-pixel softening of the mask back along straight horizontal and vertical sides
/// where the picture itself steps from one colour to the other without a pixel in between, so
/// the mask ends exactly at the object. Soft, sloped and curved outlines keep the softening.
fn crisp_straight_edges(picture: &RgbaImage, mask: &mut [u8]) {
    let (w, h) = (picture.width() as usize, picture.height() as usize);
    let mut sides = straight_sides(mask, w, h);
    sides.retain(|s| is_hard_step(picture, s));
    if sides.is_empty() {
        return;
    }
    // Per pixel: whether its top (1) and left (2) border lies on one of the sides.
    let mut hard = vec![0u8; w * h];
    for s in &sides {
        for a in s.start..s.end {
            if s.horizontal {
                hard[s.across * w + a] |= 1;
            } else {
                hard[a * w + s.across] |= 2;
            }
        }
    }
    let selected = |mask: &[u8], x: usize, y: usize| mask[y * w + x] > 127;
    // The softening mixed a pixel with its 3 x 3 neighbours: it goes where all of the outline
    // among them lies on hard sides.
    let only_hard = |mask: &[u8], x: usize, y: usize| {
        let (x0, y0) = (x.saturating_sub(1), y.saturating_sub(1));
        let (x1, y1) = ((x + 1).min(w - 1), (y + 1).min(h - 1));
        (y0..=y1).all(|ny| {
            (x0..=x1).all(|nx| {
                let v = selected(mask, nx, ny);
                let border = hard[ny * w + nx];
                (ny == y0 || selected(mask, nx, ny - 1) == v || border & 1 != 0)
                    && (nx == x0 || selected(mask, nx - 1, ny) == v || border & 2 != 0)
            })
        })
    };
    for s in &sides {
        let len = if s.horizontal { w } else { h };
        for a in s.start.saturating_sub(1)..(s.end + 1).min(len) {
            for b in [s.across - 1, s.across] {
                let (x, y) = if s.horizontal { (a, b) } else { (b, a) };
                if only_hard(mask, x, y) {
                    // Stays on its side of the middle, so later pixels see the same outline.
                    mask[y * w + x] = if selected(mask, x, y) { 255 } else { 0 };
                }
            }
        }
    }
}

/// Whether the picture changes colour at once all along `side`: the step from the last pixel
/// outside to the first inside is at least ten times what the next pixel on either side adds.
fn is_hard_step(picture: &RgbaImage, side: &Side) -> bool {
    let lines = if side.horizontal { picture.height() } else { picture.width() } as usize;
    // Two lines of pixels on either side; past the picture's edge the last line counts again.
    let (first, last) = (side.across.saturating_sub(2), (side.across + 2).min(lines));
    let strip = if side.horizontal {
        Area { x0: side.start, y0: first, x1: side.end, y1: last }
    } else {
        Area { x0: first, y0: side.start, x1: last, y1: side.end }
    };
    let img = Samples::read(picture, strip);
    let px = |along: usize, line: usize| {
        let l = line.clamp(first, last - 1) - first;
        if side.horizontal { img.at(along, l) } else { img.at(l, along) }
    };
    let diff = |a: [f32; 3], b: [f32; 3]| {
        a.iter().zip(&b).map(|(a, b)| (a - b).abs()).fold(0.0f32, f32::max)
    };
    let at = side.across;
    (0..side.end - side.start).all(|a| {
        let edge = diff(px(a, at - 1), px(a, at));
        let before = diff(px(a, at.saturating_sub(2)), px(a, at - 1));
        let beside = before.max(diff(px(a, at), px(a, at + 1)));
        edge > 0.0 && beside * 10.0 <= edge
    })
}

/// Step 5: GrabCut again with a background model that only knows the backdrop. A colour model
/// is fitted to the picture's frame (the outer pixels, minus a margin around `blob` in case the
/// subject runs out of the picture, and minus what [`subject_at_edge`] finds of the subject
/// there); the rest of the frame is definite background, every other pixel it explains well is
/// probable background, and the rest starts as probable foreground. `Ok(None)` when the frame
/// cannot be modelled or the cut keeps nothing that touches the blob.
fn backdrop_pass(
    img: &Samples,
    blob: &[bool],
    cancel: &Cancel,
) -> Result<Option<(Vec<bool>, Gmm, Gmm)>, Cancelled> {
    let (w, h) = (img.w, img.h);
    let Some(near) = margin_box(blob, w, h) else { return Ok(None) };
    let (bx0, by0, bx1, by1) = near;
    let frame = ((w.min(h) as f32 * 0.06).round() as usize).max(2);
    let edge = |i: usize| {
        let (x, y) = (i % w, i / w);
        let in_frame = x < frame || y < frame || x + frame >= w || y + frame >= h;
        in_frame && !((bx0..=bx1).contains(&x) && (by0..=by1).contains(&y))
    };
    // The subject running out of the picture is neither backdrop to learn nor fixed background.
    let released = subject_at_edge(img, blob, frame, near, &edge);
    check(cancel)?;
    let samples: Vec<[f32; 3]> =
        (0..w * h).filter(|i| edge(*i) && !released[*i]).map(|i| img.px[i]).collect();
    let Some((backdrop, limit)) = fit_backdrop(&samples) else { return Ok(None) };
    let mut trimap: Vec<u8> = (0..w * h)
        .map(|i| {
            if edge(i) && !released[i] {
                BG
            } else if blob[i] || backdrop.neg_log(img.px[i]) > limit {
                PR_FG
            } else {
                PR_BG
            }
        })
        .collect();
    let Some((fg, bg)) = grabcut(img, &mut trimap, 4, cancel)? else { return Ok(None) };
    let cut: Vec<bool> = trimap.iter().map(|v| is_fg(*v)).collect();
    let low = keep_seeded(&cut, blob, w, h);
    Ok(low.iter().any(|v| *v).then_some((low, fg, bg)))
}

/// A colour model of `samples` and the cost above which a pixel is not explained by it: what
/// the samples themselves cost under it (99th percentile), plus a margin. `None` without samples.
fn fit_backdrop(samples: &[[f32; 3]]) -> Option<(Gmm, f32)> {
    let model = Gmm::fit(samples)?;
    let mut costs: Vec<f32> = samples.iter().map(|p| model.neg_log(*p)).collect();
    costs.sort_by(|a, b| a.total_cmp(b));
    let limit = costs.get(costs.len() * 99 / 100)? + 4.0;
    Some((model, limit))
}

/// How sharp the picture is round each pixel, `0..=1`: local Laplacian energy (Nayar & Nakagawa,
/// "Shape from Focus", PAMI 1994), against its 99th percentile.
fn sharpness(img: &Samples) -> Vec<f32> {
    let (w, h) = (img.w, img.h);
    let y: Vec<f32> = img.px.iter().map(|p| 0.299 * p[0] + 0.587 * p[1] + 0.114 * p[2]).collect();
    let at = |x: usize, yy: usize| y[yy * w + x];
    let mut lap = vec![0.0f32; w * h];
    for yy in 0..h {
        for x in 0..w {
            let c = at(x, yy);
            let across = 2.0 * c - at(x.saturating_sub(1), yy) - at((x + 1).min(w - 1), yy);
            let down = 2.0 * c - at(x, yy.saturating_sub(1)) - at(x, (yy + 1).min(h - 1));
            lap[yy * w + x] = across.abs() + down.abs();
        }
    }
    let e = box_mean(&lap, w, h, (w.min(h) / 60).max(3));
    let mut sorted = e.clone();
    let k = ((sorted.len() as f32 * 0.99) as usize).min(sorted.len().saturating_sub(1));
    let p99 = *sorted.select_nth_unstable_by(k, |a, b| a.total_cmp(b)).1;
    e.iter().map(|v| (v / p99.max(1e-6)).min(1.0)).collect()
}

/// Box mean with radius `r` (window clipped to the image, divided by the pixel count).
fn box_mean(src: &[f32], w: usize, h: usize, r: usize) -> Vec<f32> {
    let mut tmp = vec![0.0f32; w * h];
    let mut pre = vec![0.0f64; w.max(h) + 1];
    for y in 0..h {
        let row = &src[y * w..(y + 1) * w];
        for x in 0..w {
            pre[x + 1] = pre[x] + row[x] as f64;
        }
        for x in 0..w {
            let (lo, hi) = (x.saturating_sub(r), (x + r + 1).min(w));
            tmp[y * w + x] = ((pre[hi] - pre[lo]) / (hi - lo) as f64) as f32;
        }
    }
    let mut out = vec![0.0f32; w * h];
    let mut col = vec![0.0f64; (h + 1) * w];
    for y in 0..h {
        for x in 0..w {
            col[(y + 1) * w + x] = col[y * w + x] + tmp[y * w + x] as f64;
        }
    }
    for y in 0..h {
        let (lo, hi) = (y.saturating_sub(r), (y + r + 1).min(h));
        let n = (hi - lo) as f64;
        for x in 0..w {
            out[y * w + x] = ((col[hi * w + x] - col[lo * w + x]) / n) as f32;
        }
    }
    out
}

/// The outline of `mask` (selected: above the middle) in horizontal and vertical sides of at
/// least [`MIN_SIDE`] pixels that end at the box or at a corner whose other side is as long.
fn straight_sides(mask: &[u8], w: usize, h: usize) -> Vec<Side> {
    // The outline between a pixel and the one before it across the side: 0 for none, else which
    // of the two is selected.
    let step = |horizontal: bool, across: usize, along: usize| -> i8 {
        let (x, y) = if horizontal { (along, across) } else { (across, along) };
        let before = if horizontal { (y - 1) * w + x } else { y * w + x - 1 };
        i8::from(mask[y * w + x] > 127) - i8::from(mask[before] > 127)
    };
    let mut sides = Vec::new();
    for horizontal in [true, false] {
        let (len, lines) = if horizontal { (w, h) } else { (h, w) };
        // At `along`, an end of a side on line `across`: the outline goes on for MIN_SIDE pixels
        // to one side of the line.
        let corner = |across: usize, along: usize| {
            if along == 0 || along == len {
                return true;
            }
            let runs = |mut cells: std::ops::Range<usize>, first: usize| {
                let d = step(!horizontal, along, first);
                d != 0 && cells.all(|c| step(!horizontal, along, c) == d)
            };
            let after = across + MIN_SIDE <= lines && runs(across..across + MIN_SIDE, across);
            let before = across >= MIN_SIDE && runs(across - MIN_SIDE..across, across - 1);
            after != before
        };
        for across in 1..lines {
            let mut start = 0;
            while start < len {
                let d = step(horizontal, across, start);
                let mut end = start + 1;
                while end < len && step(horizontal, across, end) == d {
                    end += 1;
                }
                if d != 0 && end - start >= MIN_SIDE && corner(across, start) && corner(across, end)
                {
                    sides.push(Side { horizontal, across, start, end });
                }
                start = end;
            }
        }
    }
    sides
}

/// The box around the pixels `blob` marks in a `w` × `h` image, grown on every side by 15% of
/// its longer side (at least four pixels) and clipped to the image, as (x0, y0, x1, y1)
/// inclusive. `None` when `blob` marks nothing.
fn margin_box(blob: &[bool], w: usize, h: usize) -> Option<(usize, usize, usize, usize)> {
    let (mut x0, mut y0, mut x1, mut y1) = (w, h, 0usize, 0usize);
    for (i, on) in blob.iter().enumerate() {
        if *on {
            let (x, y) = (i % w, i / w);
            (x0, y0, x1, y1) = (x0.min(x), y0.min(y), x1.max(x), y1.max(y));
        }
    }
    if x1 < x0 || y1 < y0 {
        return None;
    }
    let margin = (((x1 - x0 + 1).max(y1 - y0 + 1) as f32 * 0.15).ceil() as usize).max(4);
    Some((
        x0.saturating_sub(margin),
        y0.saturating_sub(margin),
        (x1 + margin).min(w - 1),
        (y1 + margin).min(h - 1),
    ))
}

/// The connected parts of `mask` that make up the subject: those at least a fifth the size of
/// the largest, and smaller ones (not specks) with pixels close to it. A part of the subject the
/// cut separated from the rest, such as a head whose thin neck the working resolution lost, a
/// tail or something held, would otherwise go missing; clutter further away is still dropped.
fn keep_main_and_nearby(mask: &[bool], w: usize, h: usize) -> Vec<bool> {
    let (lab, sizes) = components(mask, w, h, true);
    let Some((main, largest)) = sizes.iter().copied().enumerate().skip(1).max_by_key(|(_, n)| *n)
    else {
        return vec![false; w * h];
    };
    // Bounding boxes per component: (x0, y0, x1, y1).
    let mut bbox = vec![(usize::MAX, usize::MAX, 0usize, 0usize); sizes.len()];
    for (i, l) in lab.iter().enumerate() {
        if let Some(b) = bbox.get_mut(*l as usize) {
            let (x, y) = (i % w, i / w);
            *b = (b.0.min(x), b.1.min(y), b.2.max(x), b.3.max(y));
        }
    }
    let Some(&(mx0, my0, mx1, my1)) = bbox.get(main) else { return vec![false; w * h] };
    let margin = ((mx1 - mx0 + 1).max(my1 - my0 + 1) as f32 * 0.15).ceil() as usize;
    let (nx0, ny0, nx1, ny1) =
        (mx0.saturating_sub(margin), my0.saturating_sub(margin), mx1 + margin, my1 + margin);
    // A part is near when some of its pixels lie within the margin, not merely its box: a thin
    // diagonal streak from a corner (a cable, a rail) can have a box that reaches the margin.
    let mut near = vec![false; sizes.len()];
    for y in ny0..=ny1.min(h - 1) {
        for x in nx0..=nx1.min(w - 1) {
            let label = lab.get(y * w + x).copied().unwrap_or(0) as usize;
            if let Some(n) = near.get_mut(label) {
                *n = true;
            }
        }
    }
    let (big, speck) =
        ((largest as f32 * 0.2).ceil() as usize, ((largest as f32 * 0.005).ceil() as usize).max(4));
    // Only small, nearby components can be vetoed as edge clutter. A strip must be
    // narrow relative to the canvas and at least twice as long as it is wide.
    let keep: Vec<bool> = sizes
        .iter()
        .zip(&bbox)
        .enumerate()
        .map(|(label, (&size, &(x0, y0, x1, y1)))| {
            if label == 0 {
                return false;
            }
            if label == main || size >= big {
                return true;
            }
            let (width, height) = (x1 - x0 + 1, y1 - y0 + 1);
            let nearby = near.get(label).copied().unwrap_or(false);
            let horizontal_strip =
                (x0 == 0 || x1 + 1 == w) && height < h * 12 / 100 && width >= height * 2;
            let vertical_strip =
                (y0 == 0 || y1 + 1 == h) && width < w * 12 / 100 && height >= width * 2;
            let thin_edge = horizontal_strip || vertical_strip;
            size >= speck && nearby && !thin_edge
        })
        .collect();
    lab.iter().map(|l| keep.get(*l as usize).copied().unwrap_or(false)).collect()
}

/// The pixels of the frame (those `edge` accepts, `frame` wide) that belong to the subject
/// running out of the picture, such as a torso cut off by the bottom edge: pixels of a side
/// (its corners included) that the colours of the frame off that side cannot explain. Without
/// this, such a part trains the backdrop model and is fixed as background, so a cream shirt on a
/// near-white wall is lost. A floor or a table runs up the sides too, so the frame off the
/// bottom knows its colour and it stays backdrop; only a band confined to one side's strip is
/// released (and is then left to the cut). Small patches stay backdrop. Narrow patches are
/// released only if their colour is also explained by the retained subject; wide ones whatever
/// their colour, but only where they run alongside `near` (the blob's box with its margin, as
/// [`margin_box`] gives it): a pole or a door frame along a side next to the subject's shoulder
/// stays backdrop, while a torso the first pass lost still lies below the head.
fn subject_at_edge(
    img: &Samples,
    blob: &[bool],
    frame: usize,
    near: (usize, usize, usize, usize),
    edge: &dyn Fn(usize) -> bool,
) -> Vec<bool> {
    let (w, h) = (img.w, img.h);
    // Top, bottom, left, right.
    let on = |i: usize, s: usize| {
        let (x, y) = (i % w, i / w);
        [y < frame, y + frame >= h, x < frame, x + frame >= w].get(s).copied().unwrap_or(false)
    };
    let subject_samples: Vec<[f32; 3]> =
        img.px.iter().zip(blob).filter_map(|(pixel, on)| on.then_some(*pixel)).collect();
    let subject_model = fit_backdrop(&subject_samples);
    let mut odd = vec![false; w * h];
    for s in 0..4 {
        let others: Vec<[f32; 3]> =
            (0..w * h).filter(|i| edge(*i) && !on(*i, s)).map(|i| img.px[i]).collect();
        let Some((model, limit)) = fit_backdrop(&others) else { continue };
        for (i, o) in odd.iter_mut().enumerate() {
            if !*o && edge(i) && on(i, s) && model.neg_log(img.px[i]) > limit {
                *o = true;
            }
        }
    }
    // A stray pixel (noise, a dead pixel) is not a subject: only patches of some size count.
    let (lab, sizes) = components(&odd, w, h, true);
    let min = (frame * frame / 2).max(4);
    let mut bounds = vec![(w, h, 0usize, 0usize); sizes.len()];
    for (i, &label) in lab.iter().enumerate() {
        if label != 0
            && let Some(b) = bounds.get_mut(label as usize)
        {
            let (x, y) = (i % w, i / w);
            *b = (b.0.min(x), b.1.min(y), b.2.max(x), b.3.max(y));
        }
    }
    // Count matching pixels per component so a single coincidental pixel cannot release it.
    let mut matching = vec![0usize; sizes.len()];
    if let Some((model, limit)) = subject_model {
        for (i, &label) in lab.iter().enumerate() {
            if label != 0
                && model.neg_log(img.px[i]) <= limit
                && let Some(count) = matching.get_mut(label as usize)
            {
                *count += 1;
            }
        }
    }
    lab.iter()
        .map(|l| {
            let i = *l as usize;
            let Some((&size, &(x0, y0, x1, y1))) = sizes.get(i).zip(bounds.get(i)) else {
                return false;
            };
            if *l == 0 || size < min {
                return false;
            }
            // Along the edge, a wide patch must overlap the blob's box: beside the subject, `edge`
            // leaves out that box, so a pole along a side shows up only above or below it.
            let (nx0, ny0, nx1, ny1) = near;
            let wide_on_horizontal_edge =
                (y0 == 0 || y1 + 1 == h) && x1 - x0 + 1 >= 2 * frame && x0 <= nx1 && x1 >= nx0;
            let wide_on_vertical_edge =
                (x0 == 0 || x1 + 1 == w) && y1 - y0 + 1 >= 2 * frame && y0 <= ny1 && y1 >= ny0;
            let matches_subject = matching.get(i).is_some_and(|count| *count >= size.div_ceil(2));
            wide_on_horizontal_edge || wide_on_vertical_edge || matches_subject
        })
        .collect()
}

/// Per-pixel saliency in `0..=1` (see the module docs).
fn saliency(img: &Samples, cancel: &Cancel) -> Result<Vec<f32>, Cancelled> {
    let (w, h) = (img.w, img.h);
    let lab: Vec<[f32; 3]> = img.px.iter().map(|p| rgb_to_lab(*p)).collect();
    let target = ((w * h) / 150).clamp(16, 400);
    let (labels, n) = slic(&lab, w, h, target);
    // Region statistics.
    let mut mean = vec![[0.0f64; 3]; n];
    let mut pos = vec![[0.0f64; 2]; n];
    let mut cnt = vec![0.0f64; n];
    let mut on_border = vec![false; n];
    for y in 0..h {
        for x in 0..w {
            let l = labels[y * w + x] as usize;
            let c = lab[y * w + x];
            for k in 0..3 {
                mean[l][k] += c[k] as f64;
            }
            pos[l][0] += x as f64 / w as f64;
            pos[l][1] += y as f64 / h as f64;
            cnt[l] += 1.0;
            if x == 0 || y == 0 || x + 1 == w || y + 1 == h {
                on_border[l] = true;
            }
        }
    }
    let mean: Vec<[f32; 3]> =
        mean.iter().zip(&cnt).map(|(m, c)| m.map(|v| (v / c.max(1.0)) as f32)).collect();
    let pos: Vec<[f32; 2]> =
        pos.iter().zip(&cnt).map(|(p, c)| p.map(|v| (v / c.max(1.0)) as f32)).collect();
    let dapp = |a: usize, b: usize| d2(mean[a], mean[b]).sqrt();
    // Adjacency.
    let mut adj: Vec<Vec<usize>> = vec![Vec::new(); n];
    let mut link = |a: usize, b: usize| {
        if a != b && !adj[a].contains(&b) {
            adj[a].push(b);
            adj[b].push(a);
        }
    };
    for y in 0..h {
        for x in 0..w {
            let l = labels[y * w + x] as usize;
            if x + 1 < w {
                link(l, labels[y * w + x + 1] as usize);
            }
            if y + 1 < h {
                link(l, labels[(y + 1) * w + x] as usize);
            }
        }
    }
    // Boundary connectivity from all-pairs geodesic distances (Dijkstra per region).
    let mut wbg = vec![0.0f32; n];
    let mut geo = vec![f32::INFINITY; n];
    for (p, wb) in wbg.iter_mut().enumerate() {
        check(cancel)?;
        dijkstra(p, &adj, &dapp, &mut geo);
        let (mut area, mut len) = (0.0f32, 0.0f32);
        for q in 0..n {
            let s = (-geo[q] * geo[q] / (2.0 * SIGMA_CLR * SIGMA_CLR)).exp();
            area += s;
            if on_border[q] {
                len += s;
            }
        }
        let bnd = len / area.max(1e-6).sqrt();
        *wb = 1.0 - (-bnd * bnd / 2.0).exp();
    }
    // Background-weighted contrast.
    let mut wctr = vec![0.0f32; n];
    for p in 0..n {
        let mut s = 0.0;
        for q in 0..n {
            let (dx, dy) = (pos[p][0] - pos[q][0], pos[p][1] - pos[q][1]);
            let wspa = (-(dx * dx + dy * dy) / (2.0 * SIGMA_SPA * SIGMA_SPA)).exp();
            s += dapp(p, q) * wspa * wbg[q];
        }
        wctr[p] = s;
    }
    let mx = wctr.iter().copied().fold(0.0f32, f32::max).max(1e-6);
    let wfg: Vec<f32> = wctr.iter().map(|v| v / mx).collect();
    // Saliency optimisation: min Σ wbg s² + Σ wfg (s−1)² + Σ_{i~j} w_ij (s_i − s_j)² (Gauss–Seidel).
    let wij: Vec<Vec<f32>> = (0..n)
        .map(|p| {
            adj[p]
                .iter()
                .map(|&q| (-dapp(p, q).powi(2) / (2.0 * SIGMA_CLR * SIGMA_CLR)).exp() + 0.1)
                .collect()
        })
        .collect();
    let mut s = wfg.clone();
    for _ in 0..200 {
        for p in 0..n {
            let (mut num, mut den) = (wfg[p], wbg[p] + wfg[p]);
            for (q, wq) in adj[p].iter().zip(&wij[p]) {
                num += wq * s[*q];
                den += wq;
            }
            s[p] = num / den.max(1e-6);
        }
    }
    // Frequency-tuned saliency.
    let mut mean_all = [0.0f64; 3];
    for c in &lab {
        for k in 0..3 {
            mean_all[k] += c[k] as f64;
        }
    }
    let mean_all = mean_all.map(|v| (v / lab.len() as f64) as f32);
    let blurred = Samples { w, h, px: lab.clone() };
    let blurred = blur_lab(&blurred);
    let ft: Vec<f32> = blurred.px.iter().map(|c| d2(*c, mean_all).sqrt()).collect();
    let ftmax = ft.iter().copied().fold(0.0f32, f32::max).max(1e-6);
    let smin = s.iter().copied().fold(f32::MAX, f32::min);
    let smax = s.iter().copied().fold(f32::MIN, f32::max);
    let srange = (smax - smin).max(1e-6);
    let mut out: Vec<f32> = labels
        .iter()
        .zip(&ft)
        .map(|(l, f)| 0.75 * (s[*l as usize] - smin) / srange + 0.25 * f / ftmax)
        .collect();
    blend_sharpness(&mut out, img, &labels, &wbg);
    let (lo, hi) = out.iter().fold((f32::MAX, f32::MIN), |(a, b), v| (a.min(*v), b.max(*v)));
    let r = (hi - lo).max(1e-6);
    for v in &mut out {
        *v = (*v - lo) / r;
    }
    Ok(out)
}

/// How much of the saliency the sharpness map may take (an equal share with the colour terms).
const SHARPNESS_SHARE: f32 = 0.5;

/// How strongly `sharp` (`0..=1`) splits the picture into a sharp and a blurred part: `0` for a
/// map with no such split, up to `1`. The split is Otsu's: the share of the map's variance the
/// two classes explain, counted only while neither class is a sliver of the picture (an edge ring
/// around a flat shape is not a sharp subject).
fn focus_split(sharp: &[f32]) -> f32 {
    let n = sharp.len() as f64;
    if sharp.is_empty() {
        return 0.0;
    }
    let t = otsu(sharp);
    let (mut hi, mut sum_hi, mut sum, mut sum_sq) = (0.0f64, 0.0f64, 0.0f64, 0.0f64);
    for &v in sharp {
        let v = f64::from(v.clamp(0.0, 1.0));
        sum += v;
        sum_sq += v * v;
        if v >= f64::from(t) {
            hi += 1.0;
            sum_hi += v;
        }
    }
    let lo = n - hi;
    let frac = hi / n;
    if !(0.12..=0.75).contains(&frac) || lo <= 0.0 {
        return 0.0;
    }
    let (mean, mean_hi, mean_lo) = (sum / n, sum_hi / hi, (sum - sum_hi) / lo);
    let variance = (sum_sq / n - mean * mean).max(1e-9);
    let between = (hi * (mean_hi - mean).powi(2) + lo * (mean_lo - mean).powi(2)) / n;
    let eta = (between / variance) as f32;
    // Two classes explain at most 0.64 of a bell-shaped map's variance and 0.75 of a flat one's;
    // a real sharp subject on a blurred backdrop explains about 0.9.
    ((eta - 0.8) / 0.12).clamp(0.0, 1.0)
}

/// How far the sharp class's mean background weight must lie below the blurred class's for the
/// sharp class to count fully as the subject.
const SUBJECT_WBG_GAP: f32 = 0.25;

/// `0..=1`: how clearly the sharp class of `sharp` (above Otsu's threshold) is less connected to
/// the frame than the blurred class, by the mean background weight `wbg` of their pixels.
fn sharp_class_is_subject(sharp: &[f32], labels: &[u32], wbg: &[f32]) -> f32 {
    let t = otsu(sharp);
    let (mut hi, mut lo) = ((0.0f64, 0.0f64), (0.0f64, 0.0f64));
    for (l, v) in labels.iter().zip(sharp) {
        let w = f64::from(wbg.get(*l as usize).copied().unwrap_or(0.0));
        let class = if *v >= t { &mut hi } else { &mut lo };
        class.0 += w;
        class.1 += 1.0;
    }
    if hi.1 <= 0.0 || lo.1 <= 0.0 {
        return 0.0;
    }
    let gap = (lo.0 / lo.1 - hi.0 / hi.1) as f32;
    (gap / SUBJECT_WBG_GAP).clamp(0.0, 1.0)
}

/// Blends the per-superpixel mean sharpness into `out` (`0..=1`, re-normalised after), weighted by
/// [`focus_split`]. Regions that touch the frame keep their background penalty (`wbg`).
fn blend_sharpness(out: &mut [f32], img: &Samples, labels: &[u32], wbg: &[f32]) {
    let sharp = sharpness(img);
    let split = focus_split(&sharp);
    if split <= 0.0 || sharp.len() != out.len() || labels.len() != out.len() {
        return;
    }
    // The sharp class only is the subject when it is clearly less connected to the frame than the
    // blurred class; an in-focus backdrop around a smooth subject is the other way round.
    let share = SHARPNESS_SHARE * split * sharp_class_is_subject(&sharp, labels, wbg);
    if share <= 0.0 {
        return;
    }
    let n = wbg.len();
    let (mut sum, mut cnt) = (vec![0.0f32; n], vec![0.0f32; n]);
    for (l, v) in labels.iter().zip(&sharp) {
        if let (Some(s), Some(c)) = (sum.get_mut(*l as usize), cnt.get_mut(*l as usize)) {
            *s += v;
            *c += 1.0;
        }
    }
    for (o, l) in out.iter_mut().zip(labels) {
        let l = *l as usize;
        let mean = sum.get(l).zip(cnt.get(l)).map_or(0.0, |(s, c)| s / c.max(1.0));
        let penalty = 1.0 - 0.5 * wbg.get(l).copied().unwrap_or(0.0);
        *o = (1.0 - share) * *o + share * mean * penalty;
    }
    let (lo, hi) = out.iter().fold((f32::MAX, f32::MIN), |(a, b), v| (a.min(*v), b.max(*v)));
    let r = (hi - lo).max(1e-6);
    for v in out.iter_mut() {
        *v = (*v - lo) / r;
    }
}

fn blur_lab(img: &Samples) -> Samples {
    let (w, h) = (img.w, img.h);
    let mut cur = img.clone();
    for _ in 0..2 {
        let mut tmp = cur.clone();
        for y in 0..h {
            for x in 0..w {
                let (l, c, r) =
                    (cur.at(x.saturating_sub(1), y), cur.at(x, y), cur.at((x + 1).min(w - 1), y));
                tmp.px[y * w + x] = [0, 1, 2].map(|k| (l[k] + 2.0 * c[k] + r[k]) / 4.0);
            }
        }
        for y in 0..h {
            for x in 0..w {
                let (u, c, d) =
                    (tmp.at(x, y.saturating_sub(1)), tmp.at(x, y), tmp.at(x, (y + 1).min(h - 1)));
                cur.px[y * w + x] = [0, 1, 2].map(|k| (u[k] + 2.0 * c[k] + d[k]) / 4.0);
            }
        }
    }
    cur
}

#[derive(PartialEq)]
struct Item(f32, usize);
impl Eq for Item {}
impl Ord for Item {
    fn cmp(&self, o: &Self) -> Ordering {
        o.0.total_cmp(&self.0)
    }
}
impl PartialOrd for Item {
    fn partial_cmp(&self, o: &Self) -> Option<Ordering> {
        Some(self.cmp(o))
    }
}

fn dijkstra(src: usize, adj: &[Vec<usize>], wt: &dyn Fn(usize, usize) -> f32, dist: &mut [f32]) {
    dist.fill(f32::INFINITY);
    dist[src] = 0.0;
    let mut heap = BinaryHeap::new();
    heap.push(Item(0.0, src));
    while let Some(Item(d, u)) = heap.pop() {
        if d > dist[u] {
            continue;
        }
        for &v in &adj[u] {
            let nd = d + wt(u, v);
            if nd < dist[v] {
                dist[v] = nd;
                heap.push(Item(nd, v));
            }
        }
    }
}

/// Otsu's threshold of values in `0..=1` (256 bins).
fn otsu(v: &[f32]) -> f32 {
    let mut hist = [0u64; 256];
    for x in v {
        hist[(x.clamp(0.0, 1.0) * 255.0).round() as usize] += 1;
    }
    let total = v.len() as f64;
    let sum: f64 = hist.iter().enumerate().map(|(i, c)| i as f64 * *c as f64).sum();
    let (mut wb, mut sb, mut best, mut bt) = (0.0f64, 0.0f64, -1.0f64, 0usize);
    for (t, c) in hist.iter().enumerate() {
        wb += *c as f64;
        if wb == 0.0 {
            continue;
        }
        let wf = total - wb;
        if wf == 0.0 {
            break;
        }
        sb += t as f64 * *c as f64;
        let (mb, mf) = (sb / wb, (sum - sb) / wf);
        let between = wb * wf * (mb - mf) * (mb - mf);
        if between > best {
            best = between;
            bt = t;
        }
    }
    (bt as f32 + 0.5) / 255.0
}

/// sRGB (`0..=1`) to CIELAB (D65), L in `0..=100`.
fn rgb_to_lab(c: [f32; 3]) -> [f32; 3] {
    let lin = |v: f32| if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) };
    let (r, g, b) = (lin(c[0]), lin(c[1]), lin(c[2]));
    let x = (0.412_456_4 * r + 0.357_576_1 * g + 0.180_437_5 * b) / 0.950_47;
    let y = 0.212_672_9 * r + 0.715_152_2 * g + 0.072_175 * b;
    let z = (0.019_333_9 * r + 0.119_192 * g + 0.950_304_1 * b) / 1.088_83;
    let f = |t: f32| if t > 0.008_856 { t.cbrt() } else { 7.787 * t + 16.0 / 116.0 };
    let (fx, fy, fz) = (f(x), f(y), f(z));
    [116.0 * fy - 16.0, 500.0 * (fx - fy), 200.0 * (fy - fz)]
}

/// SLIC superpixels: parts a CIELAB image in about `target` areas of like colour, by k-means in
/// colour and place round centres seeded on a grid. Returns a label per pixel and how many
/// labels there are.
fn slic(lab: &[[f32; 3]], w: usize, h: usize, target: usize) -> (Vec<u32>, usize) {
    /// How much place counts against colour (the paper's `m`).
    const COMPACTNESS: f32 = 10.0;
    const ITERATIONS: usize = 8;
    let n = w * h;
    let s = ((n as f32 / target.max(1) as f32).sqrt()).max(1.0);
    let grad = |x: usize, y: usize| -> f32 {
        let at = |x: usize, y: usize| lab[y.min(h - 1) * w + x.min(w - 1)];
        let (l, r) = (at(x.saturating_sub(1), y), at(x + 1, y));
        let (u, d) = (at(x, y.saturating_sub(1)), at(x, y + 1));
        d2(l, r) + d2(u, d)
    };
    // Seed centres: [L, a, b, x, y].
    let mut centers: Vec<[f32; 5]> = Vec::new();
    let mut y = s / 2.0;
    while y < h as f32 {
        let mut x = s / 2.0;
        while x < w as f32 {
            let (cx, cy) = (x as usize, y as usize);
            let (mut bx, mut by, mut bg) = (cx, cy, f32::MAX);
            for yy in cy.saturating_sub(1)..=(cy + 1).min(h - 1) {
                for xx in cx.saturating_sub(1)..=(cx + 1).min(w - 1) {
                    let g = grad(xx, yy);
                    if g < bg {
                        (bx, by, bg) = (xx, yy, g);
                    }
                }
            }
            let c = lab[by * w + bx];
            centers.push([c[0], c[1], c[2], bx as f32, by as f32]);
            x += s;
        }
        y += s;
    }
    let mut labels = vec![u32::MAX; n];
    let mut dist = vec![f32::MAX; n];
    let wxy = (COMPACTNESS / s).powi(2);
    let r = s.ceil() as i64;
    for _ in 0..ITERATIONS {
        dist.fill(f32::MAX);
        for (k, c) in centers.iter().enumerate() {
            let (cx, cy) = (c[3].round() as i64, c[4].round() as i64);
            for yy in (cy - r).max(0)..(cy + r + 1).min(h as i64) {
                for xx in (cx - r).max(0)..(cx + r + 1).min(w as i64) {
                    let i = yy as usize * w + xx as usize;
                    let p = lab[i];
                    let dc = d2(p, [c[0], c[1], c[2]]);
                    let (dx, dy) = (xx as f32 - c[3], yy as f32 - c[4]);
                    let d = dc + (dx * dx + dy * dy) * wxy;
                    if d < dist[i] {
                        dist[i] = d;
                        labels[i] = k as u32;
                    }
                }
            }
        }
        let mut sums = vec![[0.0f64; 6]; centers.len()];
        for (i, l) in labels.iter().enumerate() {
            if *l == u32::MAX {
                continue;
            }
            let p = lab[i];
            let s = &mut sums[*l as usize];
            s[0] += p[0] as f64;
            s[1] += p[1] as f64;
            s[2] += p[2] as f64;
            s[3] += (i % w) as f64;
            s[4] += (i / w) as f64;
            s[5] += 1.0;
        }
        for (c, s) in centers.iter_mut().zip(&sums) {
            if s[5] > 0.0 {
                *c = [0, 1, 2, 3, 4].map(|j| (s[j] / s[5]) as f32);
            }
        }
    }
    // Unreached pixels (possible at the far edges): nearest centre by label of a neighbour.
    for i in 0..n {
        if labels[i] == u32::MAX {
            labels[i] = if i > 0 { labels[i - 1] } else { 0 };
        }
    }
    enforce_connectivity(&labels, w, h, ((s * s) / 4.0) as usize)
}

/// Relabels 4-connected components; components smaller than `min_size` merge into the adjacent
/// component found before them (as in the SLIC paper's post-processing).
fn enforce_connectivity(labels: &[u32], w: usize, h: usize, min_size: usize) -> (Vec<u32>, usize) {
    let n = w * h;
    let mut out = vec![u32::MAX; n];
    let mut next = 0u32;
    let mut comp = Vec::new();
    for s in 0..n {
        if out[s] != u32::MAX {
            continue;
        }
        // Adjacent already-labelled component (to merge into if this one is small).
        let (sx, sy) = (s % w, s / w);
        let mut adj = None;
        for j in [(sx > 0).then(|| s - 1), (sy > 0).then(|| s - w)].into_iter().flatten() {
            if out[j] != u32::MAX {
                adj = Some(out[j]);
            }
        }
        comp.clear();
        comp.push(s);
        out[s] = next;
        let mut k = 0;
        while k < comp.len() {
            let i = comp[k];
            k += 1;
            let (x, y) = (i % w, i / w);
            for j in [
                (x > 0).then(|| i - 1),
                (x + 1 < w).then(|| i + 1),
                (y > 0).then(|| i - w),
                (y + 1 < h).then(|| i + w),
            ]
            .into_iter()
            .flatten()
            {
                if out[j] == u32::MAX && labels[j] == labels[s] {
                    out[j] = next;
                    comp.push(j);
                }
            }
        }
        match adj {
            Some(a) if comp.len() < min_size => {
                for &i in &comp {
                    out[i] = a;
                }
            }
            _ => next += 1,
        }
    }
    (out, next as usize)
}
