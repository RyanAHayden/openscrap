//! GrabCut: parts a picture in subject and background from a rough first guess.
//!
//! Adapted from PhotoCraft (`segment/grabcut.rs`, `segment/gmm.rs` and parts of `segment.rs`),
//! MIT licence: see `LICENSE-photocraft` and `cutout.rs`.
//!
//! Implemented from C. Rother, V. Kolmogorov and A. Blake, "GrabCut: Interactive Foreground
//! Extraction using Iterated Graph Cuts", SIGGRAPH 2004: a trimap (definite / probable
//! foreground and background), 5-component full-covariance colour models per side, and iterated
//! "assign components, learn models, min cut" steps.
//!
//! The colour models are Gaussian mixtures. Fitting: k-means++ seeding (Arthur & Vassilvitskii,
//! "k-means++: The Advantages of Careful Seeding", SODA 2007), Lloyd iterations, then a few EM
//! steps (Dempster, Laird & Rubin 1977). Covariances get a small ridge so flat colour areas stay
//! well-conditioned.

use super::maxflow::{FREE, HARD_BG, HARD_FG, NB, grid_cut};
use super::{Cancel, Cancelled, Samples, check, d2};

/// Definite background.
pub const BG: u8 = 0;
/// Definite foreground.
pub const FG: u8 = 1;
/// Probable background.
pub const PR_BG: u8 = 2;
/// Probable foreground.
pub const PR_FG: u8 = 3;

/// Components per colour model.
const K: usize = 5;
/// The most samples a colour model is fitted to.
const MAX_SAMPLES: usize = 40_000;

/// Whether a trimap label is foreground, definite or probable.
pub fn is_fg(t: u8) -> bool {
    t == FG || t == PR_FG
}

/// Runs up to `iters` GrabCut iterations, updating the probable labels of `trimap` in place.
/// Returns the final (foreground, background) models, or `None` if either side has no pixels.
pub fn grabcut(
    img: &Samples,
    trimap: &mut [u8],
    iters: usize,
    cancel: &Cancel,
) -> Result<Option<(Gmm, Gmm)>, Cancelled> {
    let beta = contrast_beta(img);
    let fixed: Vec<u8> = trimap
        .iter()
        .map(|t| match *t {
            FG => HARD_FG,
            BG => HARD_BG,
            _ => FREE,
        })
        .collect();
    let mut models: Option<(Gmm, Gmm)> = None;
    for _ in 0..iters {
        check(cancel)?;
        let (mut fs, mut bs) = (Vec::new(), Vec::new());
        for (p, t) in img.px.iter().zip(trimap.iter()) {
            if is_fg(*t) { fs.push(*p) } else { bs.push(*p) }
        }
        let (fg, bg) = match &models {
            None => match (Gmm::fit(&fs), Gmm::fit(&bs)) {
                (Some(f), Some(b)) => (f, b),
                _ => return Ok(None),
            },
            Some((f, b)) => (
                f.refit(&subsample(&fs)).unwrap_or_else(|| f.clone()),
                b.refit(&subsample(&bs)).unwrap_or_else(|| b.clone()),
            ),
        };
        let cost_fg: Vec<f32> = img.px.iter().map(|p| fg.neg_log(*p)).collect();
        let cost_bg: Vec<f32> = img.px.iter().map(|p| bg.neg_log(*p)).collect();
        let cut = grid_cut(img, &cost_fg, &cost_bg, &fixed, beta, cancel)?;
        let mut changed = 0usize;
        for (t, on) in trimap.iter_mut().zip(&cut) {
            if *t == PR_BG || *t == PR_FG {
                let new = if *on { PR_FG } else { PR_BG };
                changed += usize::from(new != *t);
                *t = new;
            }
        }
        models = Some((fg, bg));
        if changed * 2000 < trimap.len() {
            break;
        }
    }
    Ok(models)
}

/// GrabCut's contrast: one over twice the mean squared colour step between neighbours.
pub fn contrast_beta(img: &Samples) -> f32 {
    let (w, h) = (img.w as i32, img.h as i32);
    let (mut sum, mut n) = (0.0f64, 0u64);
    for y in 0..h {
        for x in 0..w {
            let a = img.px[(y * w + x) as usize];
            for (dx, dy, _) in NB {
                let (nx, ny) = (x + dx, y + dy);
                if nx >= 0 && nx < w && ny < h {
                    sum += f64::from(d2(a, img.px[(ny * w + nx) as usize]));
                    n += 1;
                }
            }
        }
    }
    if n == 0 || sum <= 1e-12 { 0.0 } else { (n as f64 / (2.0 * sum)) as f32 }
}

/// Every `k`-th sample, so that at most [`MAX_SAMPLES`] remain.
fn subsample(v: &[[f32; 3]]) -> Vec<[f32; 3]> {
    v.iter().step_by(v.len().div_ceil(MAX_SAMPLES).max(1)).copied().collect()
}

/// Repeatable pseudo-random numbers (xorshift), so a picture always gives the same mask.
struct Rng(u64);

impl Rng {
    fn new(seed: u64) -> Self {
        Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }

    fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }

    /// Uniform in `[0, 1)`.
    fn f32(&mut self) -> f32 {
        (self.next_u64() >> 40) as f32 / (1u64 << 24) as f32
    }
}

/// Added to the diagonal of each covariance: about one 8-bit level of standard deviation.
const RIDGE: f64 = 2e-5;

/// One Gaussian component.
#[derive(Clone)]
struct Component {
    mean: [f32; 3],
    inv: [[f64; 3]; 3],
    /// `ln(weight) - 1/2 ln det cov - 3/2 ln 2 pi`.
    log_norm: f64,
}

impl Component {
    fn new(weight: f64, mean: [f64; 3], mut c: [[f64; 3]; 3]) -> Option<Self> {
        for (i, row) in c.iter_mut().enumerate() {
            row[i] += RIDGE;
        }
        // The inverse is these cofactors over the determinant.
        let cof = |a: usize, b: usize, i: usize, j: usize| c[a][i] * c[b][j] - c[a][j] * c[b][i];
        let adj = [
            [cof(1, 2, 1, 2), -cof(0, 2, 1, 2), cof(0, 1, 1, 2)],
            [-cof(1, 2, 0, 2), cof(0, 2, 0, 2), -cof(0, 1, 0, 2)],
            [cof(1, 2, 0, 1), -cof(0, 2, 0, 1), cof(0, 1, 0, 1)],
        ];
        let det = c[0][0] * adj[0][0] + c[0][1] * adj[1][0] + c[0][2] * adj[2][0];
        if det <= 1e-30 || weight <= 0.0 {
            return None;
        }
        let inv = adj.map(|r| r.map(|v| v / det));
        let log_norm = weight.ln() - 0.5 * det.ln() - 1.5 * std::f64::consts::TAU.ln();
        Some(Component { mean: mean.map(|v| v as f32), inv, log_norm })
    }

    /// `ln(weight * N(z; mean, cov))`.
    fn log_weighted(&self, z: [f32; 3]) -> f64 {
        let d = [0, 1, 2].map(|k| f64::from(z[k] - self.mean[k]));
        let m = &self.inv;
        let q = d[0] * (m[0][0] * d[0] + m[0][1] * d[1] + m[0][2] * d[2])
            + d[1] * (m[1][0] * d[0] + m[1][1] * d[1] + m[1][2] * d[2])
            + d[2] * (m[2][0] * d[0] + m[2][1] * d[1] + m[2][2] * d[2]);
        self.log_norm - 0.5 * q
    }
}

/// The weighted sums a component is worked out from.
#[derive(Default, Clone, Copy)]
struct Acc {
    n: f64,
    s: [f64; 3],
    ss: [[f64; 3]; 3],
}

impl Acc {
    fn add(&mut self, z: [f32; 3], w: f64) {
        let z = z.map(f64::from);
        self.n += w;
        for i in 0..3 {
            self.s[i] += w * z[i];
            for j in 0..3 {
                self.ss[i][j] += w * z[i] * z[j];
            }
        }
    }

    fn component(&self, total: f64) -> Option<Component> {
        if self.n <= 0.0 {
            return None;
        }
        let m = self.s.map(|v| v / self.n);
        let mut c = self.ss;
        for (i, row) in c.iter_mut().enumerate() {
            for (j, v) in row.iter_mut().enumerate() {
                *v = *v / self.n - m[i] * m[j];
            }
        }
        Component::new(self.n / total, m, c)
    }
}

/// A colour model: a Gaussian mixture over colours in `0..=1`.
#[derive(Clone)]
pub struct Gmm {
    comps: Vec<Component>,
}

impl Gmm {
    /// Fits a model to `samples`, or to an even part of them when there are very many. Fewer
    /// than [`K`] components if there are not enough distinct samples; `None` without samples.
    pub fn fit(samples: &[[f32; 3]]) -> Option<Gmm> {
        if samples.is_empty() {
            return None;
        }
        let samples = &subsample(samples);
        let centers = kmeans(samples, K.min(samples.len()), 10);
        let labels: Vec<usize> = samples.iter().map(|z| nearest(&centers, *z)).collect();
        let mut g = Self::from_labels(samples, &labels, centers.len())?;
        for _ in 0..3 {
            g = g.em_step(samples).unwrap_or(g);
        }
        Some(g)
    }

    /// The model of samples that each belong to one component.
    fn from_labels(samples: &[[f32; 3]], labels: &[usize], k: usize) -> Option<Gmm> {
        let mut acc = vec![Acc::default(); k];
        for (z, l) in samples.iter().zip(labels) {
            acc[*l].add(*z, 1.0);
        }
        Self::from_sums(&acc, samples.len())
    }

    fn from_sums(acc: &[Acc], total: usize) -> Option<Gmm> {
        let comps: Vec<Component> = acc.iter().filter_map(|a| a.component(total as f64)).collect();
        (!comps.is_empty()).then_some(Gmm { comps })
    }

    /// One EM step: a sample counts for each component by how well that explains it.
    fn em_step(&self, samples: &[[f32; 3]]) -> Option<Gmm> {
        let k = self.comps.len();
        let mut acc = vec![Acc::default(); k];
        let mut lw = vec![0.0f64; k];
        for z in samples {
            let mut mx = f64::MIN;
            for (c, l) in self.comps.iter().zip(lw.iter_mut()) {
                *l = c.log_weighted(*z);
                mx = mx.max(*l);
            }
            let mut sum = 0.0;
            for l in lw.iter_mut() {
                *l = (*l - mx).exp();
                sum += *l;
            }
            for (a, l) in acc.iter_mut().zip(&lw) {
                let r = l / sum;
                if r > 1e-6 {
                    a.add(*z, r);
                }
            }
        }
        Self::from_sums(&acc, samples.len())
    }

    /// GrabCut's update: gives each sample to its most likely component and works them out again.
    fn refit(&self, samples: &[[f32; 3]]) -> Option<Gmm> {
        let labels: Vec<usize> = samples.iter().map(|z| self.component_of(*z)).collect();
        Self::from_labels(samples, &labels, self.comps.len())
    }

    /// The most likely component for `z`.
    fn component_of(&self, z: [f32; 3]) -> usize {
        let (mut best, mut bv) = (0, f64::MIN);
        for (i, c) in self.comps.iter().enumerate() {
            let v = c.log_weighted(z);
            if v > bv {
                (best, bv) = (i, v);
            }
        }
        best
    }

    /// How badly the model explains `z`: minus the log of its likelihood, held in a finite range.
    pub fn neg_log(&self, z: [f32; 3]) -> f32 {
        let mut vals = [f64::MIN; K];
        for (v, c) in vals.iter_mut().zip(&self.comps) {
            *v = c.log_weighted(z);
        }
        let mx = vals.iter().copied().fold(f64::MIN, f64::max);
        let s: f64 = vals[..self.comps.len()].iter().map(|v| (v - mx).exp()).sum();
        (-(mx + s.ln())).clamp(-50.0, 200.0) as f32
    }
}

fn nearest(centers: &[[f32; 3]], z: [f32; 3]) -> usize {
    let (mut best, mut bd) = (0, f32::MAX);
    for (i, c) in centers.iter().enumerate() {
        let d = d2(*c, z);
        if d < bd {
            (best, bd) = (i, d);
        }
    }
    best
}

/// k-means with k-means++ seeding (deterministic seed). Drops empty clusters.
fn kmeans(samples: &[[f32; 3]], k: usize, iters: usize) -> Vec<[f32; 3]> {
    let mut rng = Rng::new(0x5EED + samples.len() as u64);
    let mut centers = vec![samples[(rng.next_u64() % samples.len() as u64) as usize]];
    let mut dist: Vec<f32> = samples.iter().map(|z| d2(*z, centers[0])).collect();
    while centers.len() < k {
        let total: f64 = dist.iter().map(|d| *d as f64).sum();
        if total <= 1e-12 {
            break;
        }
        let mut t = rng.f32() as f64 * total;
        let mut pick = samples.len() - 1;
        for (i, d) in dist.iter().enumerate() {
            t -= *d as f64;
            if t <= 0.0 {
                pick = i;
                break;
            }
        }
        let c = samples[pick];
        centers.push(c);
        for (d, z) in dist.iter_mut().zip(samples) {
            *d = d.min(d2(*z, c));
        }
    }
    for _ in 0..iters {
        let mut sums = vec![([0.0f64; 3], 0usize); centers.len()];
        for z in samples {
            let i = nearest(&centers, *z);
            for (acc, v) in sums[i].0.iter_mut().zip(z) {
                *acc += *v as f64;
            }
            sums[i].1 += 1;
        }
        let new: Vec<[f32; 3]> = sums
            .iter()
            .filter(|s| s.1 > 0)
            .map(|(s, n)| s.map(|v| (v / *n as f64) as f32))
            .collect();
        let done = new == centers;
        centers = new;
        if done {
            break;
        }
    }
    centers
}
