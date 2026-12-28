//! Adding items to the page: what a new caption, ribbon text and journal text start with, and the
//! box each gets.
//!
//! The Object menu's commands open the item's Properties window first, and its OK adds the text
//! ([`super::text_properties`]). [`Editor::add_caption`] and [`Editor::add_ribbon_text`] add one
//! straight away, as OK on the window's defaults does (see `research/project-writer.md`, "New
//! captions and ribbon text").

use super::Editor;
use crate::model::{ItemId, ItemKind, Placement, TextItem, TextKind};
use crate::text_metrics;

/// The words a new caption gets in the original ("This is Caption Text").
pub const CAPTION_WORDS: &str = "This is Caption Text";

/// The words new ribbon text gets in the original ("This is ribbon text").
pub const RIBBON_WORDS: &str = "This is ribbon text";

/// The words new journal text gets.
pub const JOURNAL_WORDS: &str = "This is journal text";

/// Pixels per inch of the page the original's default boxes were measured on.
const MEASURED_DPI: f64 = 200.0;

/// Where the original puts a new caption with the default words and font: at the page's
/// top-left corner, 954 by 96 pixels on a 200 dpi page (its measured text), in inches.
pub fn new_caption_box() -> Placement {
    Placement::new(0.0, 0.0, 953.9999999999999 / MEASURED_DPI, 96.0 / MEASURED_DPI)
}

/// Where the original puts new ribbon text with the default words and font: the box round its
/// arch, near the page's top-left corner, in inches.
pub fn new_ribbon_box() -> Placement {
    new_ribbon_box_in("")
}

/// Where the original puts new ribbon text with the default words in font `font` (empty: the
/// default font), in inches. Its arch is as long as the words (measured as the original
/// measures them, see [`text_metrics`]), a tenth of that high, a thirtieth of that in from the
/// page's left edge, and as far down as the words with the original's `|y` are high. Where the
/// font is not on this machine, the default font's box (measured in the original under Wine).
pub fn new_ribbon_box_in(font: &str) -> Placement {
    ribbon_box(&TextItem { font: font.to_string(), ..TextItem::ribbon(RIBBON_WORDS) })
}

/// The box of a new ribbon text, by the same rule for any words, font, size and spacing.
pub(super) fn ribbon_box(text: &TextItem) -> Placement {
    let (left, top, right, bottom) = match measured(text) {
        Some((length, height)) => {
            let (length, height) = (length * MEASURED_DPI, height * MEASURED_DPI);
            let (left, top) = (length / 30.0, height);
            (left, top, left + length, top + length / 10.0)
        }
        None => (17.57777777777778, 63.33333333333334, 544.9111111111112, 116.0666666666667),
    };
    Placement::new(
        left / MEASURED_DPI,
        top / MEASURED_DPI,
        (right - left) / MEASURED_DPI,
        (bottom - top) / MEASURED_DPI,
    )
}

/// How long a text's words are on one line, and how high with the original's `|y`, in inches, as the
/// original measures them. `None` where the font is not on this machine.
pub(super) fn measured(text: &TextItem) -> Option<(f64, f64)> {
    let weight = if text.style.bold { 700.0 } else { 400.0 };
    let spacing = text.style.character_spacing;
    let long = text_metrics::line_length(&text.text, &text.font, weight, spacing)?;
    let words = format!("{}{}", text.text, text_metrics::HEIGHT_SAMPLE);
    let high = text_metrics::measure(&words, &text.font, weight)?;
    let scale = text.point_size * MEASURED_DPI / 72.0 / text_metrics::MEASURE_HEIGHT / MEASURED_DPI;
    Some((long * scale, high.height() * scale))
}

impl Editor {
    /// Caption (toolbar, Ctrl+4): put a new caption with the original's default words on the
    /// page and select it. Undo takes it off again.
    pub fn add_caption(&mut self) -> ItemId {
        self.use_install_fonts();
        self.add_item(ItemKind::Text(TextItem::caption(CAPTION_WORDS)), new_caption_box())
    }

    /// Ribbon Text (toolbar, Ctrl+5): put new ribbon text with the original's default words on
    /// the page and select it. Undo takes it off again.
    pub fn add_ribbon_text(&mut self) -> ItemId {
        self.use_install_fonts();
        let ribbon = TextItem::ribbon(RIBBON_WORDS);
        let placement = new_ribbon_box_in(&ribbon.font);
        self.add_item(ItemKind::Text(ribbon), placement)
    }

    /// Use the fonts of the folders pictures are found in (the user's install) for measuring
    /// text from now on.
    pub(super) fn use_install_fonts(&self) {
        for root in self.images.roots() {
            text_metrics::add_fonts_for_root(root);
        }
    }

    /// Put an item on top of the page, select it and remember the page before, for Undo.
    pub(super) fn add_item(&mut self, kind: ItemKind, placement: Placement) -> ItemId {
        let name = match &kind {
            ItemKind::Photo { .. } => "add photo",
            ItemKind::Embellishment { .. } => "add embellishment",
            ItemKind::Paper { .. } => "add paper scrap",
            ItemKind::Text(text) => match text.kind {
                TextKind::Caption => "add caption",
                TextKind::Ribbon => "add ribbon text",
                TextKind::Journal => "add journal text",
            },
        };
        let before = self.page.clone();
        let id = self.page.add(kind, placement);
        self.selected = Some(id);
        self.gesture = None;
        self.before_gesture = None;
        self.remember_as(name, before);
        id
    }
}
