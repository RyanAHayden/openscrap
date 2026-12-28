//! Names from the internet, in letters the window can draw. A letter that the app's own font lacks is
//! looked for in the system's fonts (eframe's `system_fonts`); a name with one that is in none of
//! them is not drawn as empty boxes.

use egui::{FontId, Ui};

/// This name without the letters that no font has, or `instead` when that leaves no word.
pub(super) fn readable(ui: &Ui, name: &str, instead: &str) -> String {
    // The size does not matter for which letters there are.
    let font = FontId::proportional(12.0);
    ui.ctx().fonts_mut(|fonts| {
        if fonts.has_glyphs(&font, name) {
            return name.to_string();
        }
        let left: String = name.chars().filter(|one| fonts.has_glyph(&font, *one)).collect();
        let left = left.split_whitespace().collect::<Vec<_>>().join(" ");
        if left.contains(char::is_alphabetic) { left } else { instead.to_string() }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_keeps_the_words_that_can_be_drawn() {
        let shown = |name: &str| {
            let mut shown = String::new();
            let mut show = |ui: &mut Ui| shown = readable(ui, name, "Photo");
            let context = egui::Context::default();
            let mut drawn = context.run_ui(egui::RawInput::default(), |ui| show(ui));
            drawn.textures_delta.clear();
            shown
        };
        assert_eq!(shown("Beach 01"), "Beach 01");
        assert_eq!(shown("ひまわり Sunflower 畑 field"), "Sunflower field");
        assert_eq!(shown("ひまわり畑の-01"), "Photo");
    }
}
