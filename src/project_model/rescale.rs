//! A page whose resolution was changed since it was read. Its objects' files say pixels, and the
//! page model inches: what was read is told from what changed at the resolution it was read at.

use std::borrow::Cow;

use super::LoadedPage;
use crate::model::{ItemKind, Placement, Scale, ShadowStyle};

/// Take the length as read when it differs only by rounding.
fn settle(now: &mut f64, read: f64) {
    if (*now - read).abs() <= 1e-9 * read.abs().max(1.0) {
        *now = read;
    }
}

fn settle_placement(now: &mut Placement, read: Placement) {
    settle(&mut now.x, read.x);
    settle(&mut now.y, read.y);
    settle(&mut now.size.width, read.size.width);
    settle(&mut now.size.height, read.size.height);
}

fn settle_shadow(now: &mut ShadowStyle, read: &ShadowStyle) {
    settle(&mut now.distance, read.distance);
    settle(&mut now.blur, read.blur);
}

fn settle_kind(now: &mut ItemKind, read: &ItemKind) {
    let (ItemKind::Text(now), ItemKind::Text(read)) = (now, read) else { return };
    settle(&mut now.point_size, read.point_size);
    settle(&mut now.style.outline.thickness, read.style.outline.thickness);
    settle(&mut now.style.below_curve, read.style.below_curve);
    for (now, read) in now.style.fill_place.iter_mut().zip(read.style.fill_place) {
        settle(now, read);
    }
}

/// Take off what rounding added to a length, at this many pixels per inch.
fn tidy(length: &mut f64, dpi: f64) {
    const PARTS: f64 = 1e9;
    let pixels = (*length * dpi * PARTS).round() / PARTS;
    *length = pixels / dpi;
}

impl LoadedPage {
    /// What a length on the page now is multiplied by to be as many pixels at the resolution the
    /// page was read at; `None` when that is still its resolution.
    pub(super) fn to_read_scale(&self) -> Option<Scale> {
        let by = self.page.dpi() / self.dpi;
        (by != 1.0).then_some(Scale { by })
    }

    /// The page with what is on it as many pixels large at the resolution it was read at as it is
    /// at its own.
    pub(super) fn as_read(&self) -> Cow<'_, LoadedPage> {
        let Some(scale) = self.to_read_scale() else { return Cow::Borrowed(self) };
        let mut page = self.clone();
        page.page.scale_contents(scale.by);
        settle_shadow(&mut page.page.global_shadow, &self.loaded_global_shadow);
        // New items have nothing they were read as.
        for id in self.page.ids().into_iter().filter(|id| !self.sources.contains_key(id)) {
            let Some(mut item) = page.page.get(id).cloned() else { continue };
            let (p, shadow) = (&mut item.placement, &mut item.look.shadow.style);
            for length in [&mut p.x, &mut p.y, &mut p.size.width, &mut p.size.height] {
                tidy(length, self.dpi);
            }
            tidy(&mut shadow.distance, self.dpi);
            tidy(&mut shadow.blur, self.dpi);
            page.page.put_item(item);
        }
        for (id, source) in &self.sources {
            let Some(mut item) = page.page.get(*id).cloned() else { continue };
            settle_placement(&mut item.placement, source.placement);
            settle_kind(&mut item.kind, &source.kind);
            settle_shadow(&mut item.look.shadow.style, &source.look.shadow.style);
            page.page.put_item(item);
        }
        for (id, source) in &self.group_sources {
            let Some(mut placement) = page.page.group(*id).map(|group| group.placement) else {
                continue;
            };
            settle_placement(&mut placement, source.placement);
            page.page.set_group_box(*id, placement);
        }
        Cow::Owned(page)
    }
}
