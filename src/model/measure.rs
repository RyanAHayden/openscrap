//! What a page is measured in, and its lengths made larger or smaller all together.

use super::{Item, ItemKind, Page, Placement, ShadowStyle, Size};

/// Centimetres in an inch.
pub const CM_PER_INCH: f64 = 2.54;

/// What a page's width and height are given in (Page Settings, Size units).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SizeUnit {
    Pixels,
    #[default]
    Inches,
    Centimeters,
}

impl SizeUnit {
    /// How many of a page's pixels are one of this unit.
    pub fn pixels(self, resolution: Resolution) -> f64 {
        match self {
            SizeUnit::Pixels => 1.0,
            SizeUnit::Inches => resolution.dpi(),
            // Not by way of inches when it is given per centimetre: that would lose a little.
            SizeUnit::Centimeters if resolution.per_cm => resolution.pixels,
            SizeUnit::Centimeters => resolution.pixels / CM_PER_INCH,
        }
    }
}

/// How fine a page's pixels are: this many to an inch, or to a centimetre.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Resolution {
    pub pixels: f64,
    pub per_cm: bool,
}

impl Resolution {
    /// This many pixels per inch.
    pub const fn per_inch(pixels: f64) -> Resolution {
        Resolution { pixels, per_cm: false }
    }

    /// Pixels per inch.
    pub fn dpi(self) -> f64 {
        if self.per_cm { self.pixels * CM_PER_INCH } else { self.pixels }
    }
}

impl Default for Resolution {
    /// The original's: 200 pixels per inch.
    fn default() -> Resolution {
        Resolution::per_inch(200.0)
    }
}

/// Every length made `by` times as long, measured from the page's corner.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Scale {
    pub by: f64,
}

impl Scale {
    pub fn placement(self, p: Placement) -> Placement {
        let size = Size::new(p.size.width * self.by, p.size.height * self.by);
        Placement { x: p.x * self.by, y: p.y * self.by, size, ..p }
    }

    pub fn shadow(self, style: &mut ShadowStyle) {
        style.distance *= self.by;
        style.blur *= self.by;
    }

    pub fn kind(self, kind: &mut ItemKind) {
        if let ItemKind::Text(text) = kind {
            text.point_size *= self.by;
            text.style.outline.thickness *= self.by;
            text.style.below_curve *= self.by;
            text.style.fill_place = text.style.fill_place.map(|v| v * self.by);
        }
    }

    pub fn item(self, item: &mut Item) {
        item.placement = self.placement(item.placement);
        self.kind(&mut item.kind);
        self.shadow(&mut item.look.shadow.style);
    }
}

impl Page {
    /// The page's pixels per inch.
    pub fn dpi(&self) -> f64 {
        self.resolution.dpi()
    }

    /// Make all that is on the page `by` times as large, its place on the page too, measured from
    /// the page's corner. The page itself stays as large as it is.
    pub fn scale_contents(&mut self, by: f64) {
        let scale = Scale { by };
        self.items.iter_mut().for_each(|item| scale.item(item));
        for group in &mut self.groups {
            group.placement = scale.placement(group.placement);
        }
        scale.shadow(&mut self.global_shadow);
    }

    /// Put this in place of the item with its id, as it is: its shadow is not made the page's.
    pub(crate) fn put_item(&mut self, item: Item) {
        if let Some(there) = self.items.iter_mut().find(|there| there.id == item.id) {
            *there = item;
        }
    }

    /// Move all that is on the page, pinned and locked objects too, by this much (inches).
    pub fn shift_contents(&mut self, dx: f64, dy: f64) {
        let moved = |p: Placement| Placement { x: p.x + dx, y: p.y + dy, ..p };
        self.items.iter_mut().for_each(|item| item.placement = moved(item.placement));
        self.groups.iter_mut().for_each(|group| group.placement = moved(group.placement));
    }

    /// Give the page this size in pixels and this resolution. What is on it keeps its size and
    /// place in pixels, as in the original; with `fit` it is made as large as fits the new page, in
    /// its middle, as large a part of it as it was of the old one.
    pub fn set_pixels(&mut self, width: f64, height: f64, resolution: Resolution, fit: bool) {
        let (old, new) = (self.dpi(), resolution.dpi());
        let was = (self.size.width * old, self.size.height * old);
        // Told apart from no change by less than a pixel, which rounding can make.
        let same = (was.0 - width).abs() < 0.5 && (was.1 - height).abs() < 0.5;
        self.size = Size::new(width / new, height / new);
        self.resolution = resolution;
        let larger = if fit && !same { (width / was.0).min(height / was.1) } else { 1.0 };
        let by = larger * old / new;
        // The same size in inches at a finer resolution fits as it is: no rounding then.
        if (by - 1.0).abs() > 1e-12 {
            self.scale_contents(by);
        }
        if fit && !same {
            let room = |now: f64, was: f64| (now - was * larger) / 2.0 / new;
            let (dx, dy) = (room(width, was.0), room(height, was.1));
            if dx.abs() > 1e-9 || dy.abs() > 1e-9 {
                self.shift_contents(dx, dy);
            }
        }
    }
}

/// A length of this many pixels in a unit of `per_unit` pixels, with no more decimals than it takes
/// to tell it from a length of a pixel more or less: 2362 pixels at 78.74 to the centimetre are 30.
pub fn stated_length(pixels: f64, per_unit: f64) -> f64 {
    let exact = pixels / per_unit;
    let short = (0..=5).map(|decimals| 10f64.powi(decimals)).map(|to| (exact * to).round() / to);
    let same = |short: &f64| (short * per_unit).round() == pixels.round();
    short.into_iter().find(same).unwrap_or(exact)
}
