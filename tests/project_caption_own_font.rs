//! A caption in one of openscrap's own fonts is saved with that font's `Baseheight` and
//! `yFontAdjustment`, also when no text window was opened and no text added before in the run.
//!
//! Fonts used for measuring stay for the whole process, so this file has one test only, and it
//! adds none itself before the caption is saved.

use std::path::Path;

use openscrap::editor::Editor;
use openscrap::features::Extras;
use openscrap::model::{ItemKind, Page, Placement, Size, TextItem};
use openscrap::project::{Document, ObjectBody};
use openscrap::text_metrics::{self, HEIGHT_SAMPLE};

#[test]
fn a_caption_is_saved_with_its_own_fonts_numbers_before_any_text_window() {
    let assets = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
    let words = "Ångström jumps high";
    let text = TextItem { font: "Pacifico".to_string(), ..TextItem::caption(words) };
    let mut page = Page::new(Size::new(8.0, 8.0));
    page.add(ItemKind::Text(text), Placement::new(1.0, 1.0, 5.0, 1.0));
    let mut editor = Editor::new(page, Extras::none());
    // As the app does with its built-in content.
    editor.images.add_root(assets.clone());

    let bytes = editor.as_project().save().unwrap().to_bytes();
    let document = Document::parse(&bytes).unwrap();
    let ObjectBody::Caption(caption) = &document.pages[0].objects[0].body else {
        panic!("no caption")
    };

    text_metrics::add_fonts_for_root(&assets);
    let own = text_metrics::measure(&format!("{words}{HEIGHT_SAMPLE}"), "Pacifico", 700.0).unwrap();
    // A caption's font is 100 pixels high, as the measured one is.
    assert_eq!((caption.baseheight, caption.y_font_adjustment), (own.height(), own.below));
    assert_ne!((own.height(), own.below), (96.0, 23.0), "Pacifico is not as the default font");
}
