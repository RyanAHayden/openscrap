//! Dictionaries with the slips that LibreOffice's have, used in the app's window. They are small
//! ones of our own. The rules are in research/spelling.md.

use std::cell::RefCell;
use std::fs;
use std::path::PathBuf;

use egui::{Color32, Key, Modifiers, Role, Shape, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use openscrap::app::{App, object};
use openscrap::editor::Editor;
use openscrap::features::Extras;
use openscrap::model::{Page, Size};

/// The wave under a wrong word.
const RED: Color32 = Color32::from_rgb(214, 30, 30);

/// A folder of the test's own, gone when the test ends.
struct Folder(PathBuf);

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn waves(h: &Harness<'_>) -> usize {
    fn count(shape: &Shape) -> usize {
        match shape {
            Shape::Vec(all) => all.iter().map(count).sum(),
            Shape::Path(path) => {
                usize::from(path.stroke.color == egui::epaint::ColorMode::Solid(RED))
            }
            _ => 0,
        }
    }
    h.output().shapes.iter().map(|one| count(&one.shape)).sum()
}

/// With this dictionary, type `walks wolks ` in a Caption and press Spelling: only the second word
/// is wrong.
fn spells(name: &str, rules: &str, words: &str) {
    let folder = format!("openscrap-slips-{}-{name}", std::process::id());
    let folder = Folder(std::env::temp_dir().join(folder));
    fs::create_dir_all(&folder.0).unwrap();
    fs::write(folder.0.join(name).with_extension("aff"), rules).unwrap();
    fs::write(folder.0.join(name).with_extension("dic"), words).unwrap();

    let mut app = App::new(Editor::new(Page::new(Size::new(8.0, 8.0)), Extras::none()));
    app.spelling.folders = vec![folder.0.clone()];
    app.spelling.language = Some(name.to_string());
    let app = RefCell::new(app);
    let mut h = Harness::builder()
        .with_size(vec2(1000.0, 720.0))
        .with_max_steps(200)
        .with_step_dt(1.0 / 60.0)
        .build_ui(|ui| app.borrow_mut().ui(ui));
    h.run();
    assert!(object::CAPTION.run(&mut app.borrow_mut()));
    h.run();
    h.key_press_modifiers(Modifiers::COMMAND, Key::A);
    h.run();
    for letter in "walks wolks ".chars() {
        h.event(egui::Event::Text(letter.to_string()));
        h.run();
    }
    assert_eq!(waves(&h), 1, "{name}: words marked");
    h.query_all_by_role_and_label(Role::Button, "Spelling").last().unwrap().click();
    h.run();
    assert!(h.query_by_label_contains("Not in dictionary:").is_some(), "{name}: no window");
    let change = h.get_by_role_and_label(Role::TextInput, "Change to:");
    assert_eq!(change.value().as_deref(), Some("walks"), "{name}");
}

#[test]
fn bengali_a_number_of_rows_with_a_sign_after_it() {
    spells("bn_BD", "SET UTF-8\nSFX X Y 1$\nSFX X 0 s .\n", "1\nwalk/X\n");
}

#[test]
fn breton_half_a_flag() {
    let rules = "SET UTF-8\nFLAG long\nSFX m0 Y 1\nSFX m0 0 s .\n";
    spells("br_FR", rules, "1\nwalk/m01 po:v st:walk\n");
}

#[test]
fn danish_a_slash_in_a_word() {
    let rules = "SET UTF-8\nFLAG num\nSFX 1 Y 1\nSFX 1 0 s .\n";
    spells("da_DK", rules, "2\n\"A/S\"\nwalk/1\n");
}

#[test]
fn spanish_a_row_too_few() {
    let rules = "SET UTF-8\nFLAG UTF-8\nSFX \u{f5} Y 2\nSFX \u{f5} 0 s .\nSFX \u{f6} Y 1\n\
                 SFX \u{f6} 0 ed .\n";
    spells("es_UY", rules, "1\nwalk/\u{f5}\u{f6}\n");
}

#[test]
fn mongolian_a_choice_in_a_compound_rule() {
    let rules = "SET UTF-8\nFLAG long\nCOMPOUNDRULE 1\nCOMPOUNDRULE (nn)*[a0,a1]\nSFX a0 Y 1\n\
                 SFX a0 0 s .\n";
    spells("mn_MN", rules, "2\n1/nn\nwalk/a0\n");
}

#[test]
fn nepali_a_letter_after_a_number() {
    let rules = "SET UTF-8\nFLAG num\nSFX 1 Y 1\nSFX 1 0 s/17X .\n";
    spells("ne_NP", rules, "1\nwalk/1\n");
}

#[test]
fn tamil_a_row_too_many() {
    let rules = "SET UTF-8\nSFX D Y 1\nSFX D 0 ed .\nSFX D 0 s .\n\nSFX E Y 1\nSFX E 0 er .\n";
    spells("ta_IN", rules, "1\nwalk/DE\n");
}

#[test]
fn turkish_flag_zero() {
    let rules = "LANG tr_TR\nSET UTF-8\nFLAG num\nSFX 0 N 1\nSFX 0 0 s .\n";
    spells("tr_TR", rules, "1\nwalk/0\n");
}
