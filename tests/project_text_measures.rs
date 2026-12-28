//! What a saved caption says of its words' size (`Baseheight`, `yFontAdjustment`, `TextWidth`)
//! after its words, its font or its letters were changed: the same as a new caption with them. The
//! rules are in research/project-writer.md.

use std::path::Path;
use std::sync::Once;

use openscrap::editor::{Editor, TextProperties};
use openscrap::features::Extras;
use openscrap::model::{ItemId, ItemKind, Page, Shadow, Size, TextItem};
use openscrap::project::{Caption, Document, ObjectBody};
use openscrap::project_model::ProjectPages;
use openscrap::text_metrics;

/// Use the built-in fonts, so that every machine measures the same ones.
fn use_built_in_fonts() {
    static ONCE: Once = Once::new();
    let fonts = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/Fonts");
    ONCE.call_once(|| text_metrics::add_font_folder(&fonts));
}

fn caption(words: &str, font: &str) -> TextItem {
    TextItem { font: font.to_string(), ..TextItem::caption(words) }
}

fn given(text: TextItem) -> TextProperties {
    TextProperties { text, image: None, shadow: Shadow::default(), shadow_set: false }
}

/// The page saved and read again.
fn reopened(editor: &Editor) -> (Editor, Caption) {
    let bytes = editor.as_project().save().unwrap().to_bytes();
    let document = Document::parse(&bytes).unwrap();
    let ObjectBody::Caption(caption) = document.pages[0].objects[0].body.clone() else {
        panic!("no caption")
    };
    let editor = Editor::from_project(ProjectPages::load(&document), None, Extras::none());
    (editor.unwrap(), caption)
}

/// A caption put on an empty page as Caption Properties does, and saved.
fn new_one(text: TextItem) -> (Editor, Caption) {
    let mut editor = Editor::new(Page::new(Size::new(8.0, 8.0)), Extras::none());
    editor.add_text_with(given(text)).unwrap();
    reopened(&editor)
}

fn only(editor: &Editor) -> (ItemId, TextItem) {
    let item = editor.page.items().last().unwrap();
    let ItemKind::Text(text) = &item.kind else { panic!("no text") };
    (item.id, text.clone())
}

fn measures(caption: &Caption) -> (f64, f64, f64) {
    (caption.baseheight, caption.y_font_adjustment, caption.text_width)
}

/// A saved caption given this text says what a new one with it does.
fn changed_like_new(text: TextItem) {
    let (mut editor, was) = new_one(caption("Fill", "Lato"));
    let (id, _) = only(&editor);
    editor.set_text_properties(id, given(text.clone())).unwrap();
    let (_, now) = reopened(&editor);
    let (_, new) = new_one(text.clone());
    assert_eq!((&now.text, &now.font.typeface), (&text.text, &text.font));
    assert_ne!(measures(&now), measures(&was), "{text:?} takes other room");
    assert_eq!(measures(&now), measures(&new), "{text:?}");
}

#[test]
fn a_changed_caption_is_measured_again() {
    use_built_in_fonts();
    changed_like_new(caption("Ångström jumps high", "Pacifico"));
    changed_like_new(caption("Fill it up", "Lato"));
    changed_like_new(caption("Fill", "Pacifico"));
    let mut apart = caption("Fill", "Lato");
    apart.style.character_spacing = 2.0;
    changed_like_new(apart);
    let mut thin = caption("Fill", "Lato");
    thin.style.bold = false;
    changed_like_new(thin);
}

#[test]
fn a_caption_with_the_same_letters_keeps_what_its_file_says() {
    use_built_in_fonts();
    let (editor, _) = new_one(caption("Fill", "Lato"));
    let mut document = editor.as_project().save().unwrap();
    let ObjectBody::Caption(caption) = &mut document.pages[0].objects[0].body else { panic!() };
    // As another program may have measured it.
    (caption.baseheight, caption.y_font_adjustment, caption.text_width) = (97.0, 22.0, 150.0);
    let pages = ProjectPages::load(&document);
    let mut editor = Editor::from_project(pages, None, Extras::none()).unwrap();
    let (id, mut text) = only(&editor);
    text.colour.r = 200;
    text.style.underline = true;
    editor.set_text_properties(id, given(text)).unwrap();
    editor.page.move_to(id, 2.0, 3.0).unwrap();
    let (_, now) = reopened(&editor);
    assert_eq!(measures(&now), (97.0, 22.0, 150.0));
}
