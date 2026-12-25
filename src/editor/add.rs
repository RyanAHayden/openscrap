//! Adding items to the page: the original's Caption (Ctrl+4) and Ribbon Text (Ctrl+5) commands,
//! on the toolbar strip above the page and from the keyboard.
//!
//! The original opens the item's Properties dialog first; OK on its defaults puts the item on
//! the page. openscrap has no such dialog yet, so the commands put the item there straight away
//! with those defaults (words, font, size, colour), selected, in the box the original gives it
//! with its default font (see `research/project-writer.md`, "New captions and ribbon text").

use super::Editor;
use crate::model::{ItemId, ItemKind, Placement, TextItem};
use crate::text_metrics;

/// The words a new caption gets in the original ("This is Caption Text").
pub const CAPTION_WORDS: &str = "This is Caption Text";

/// The words new ribbon text gets in the original ("This is ribbon text").
pub const RIBBON_WORDS: &str = "This is ribbon text";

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
    let scale =
        TextItem::ribbon("").point_size * MEASURED_DPI / 72.0 / text_metrics::MEASURE_HEIGHT;
    let high = format!("{RIBBON_WORDS}{}", text_metrics::HEIGHT_SAMPLE);
    let measured = text_metrics::measure(RIBBON_WORDS, font, 400.0)
        .zip(text_metrics::measure(&high, font, 400.0));
    let (left, top, right, bottom) = match measured {
        Some((words, high)) => {
            let length = words.advance * scale;
            let (left, top) = (length / 30.0, high.height() * scale);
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
    fn use_install_fonts(&self) {
        for root in self.images.roots() {
            text_metrics::add_fonts_for_root(root);
        }
    }

    /// Put an item on top of the page, select it and remember the page before, for Undo.
    fn add_item(&mut self, kind: ItemKind, placement: Placement) -> ItemId {
        let before = self.page.clone();
        let id = self.page.add(kind, placement);
        self.selected = Some(id);
        self.gesture = None;
        self.before_gesture = None;
        self.remember(before);
        id
    }

    /// The toolbar strip above the page: the Caption and Ribbon Text buttons, with the
    /// original's tooltips.
    pub(super) fn add_toolbar(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            let caption = ui.button("Caption").on_hover_text("Add a Caption to the page (Ctrl+4)");
            if caption.clicked() {
                self.add_caption();
            }
            let ribbon =
                ui.button("Ribbon Text").on_hover_text("Add Ribbon Text to the page (Ctrl+5)");
            if ribbon.clicked() {
                self.add_ribbon_text();
            }
        });
    }

    /// Ctrl+4 adds a caption and Ctrl+5 ribbon text, as in the original's Object menu.
    pub(super) fn add_keys(&mut self, ctx: &egui::Context) {
        let (caption, ribbon) = ctx.input_mut(|i| {
            (
                i.consume_key(egui::Modifiers::COMMAND, egui::Key::Num4),
                i.consume_key(egui::Modifiers::COMMAND, egui::Key::Num5),
            )
        });
        if caption {
            self.add_caption();
        }
        if ribbon {
            self.add_ribbon_text();
        }
    }
}
