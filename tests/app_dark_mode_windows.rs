//! The colours in Preferences, Page Settings, the picture picker, Customize, the font list, Image
//! Effects, the Drag and Drop Assistant and Text Properties: dark with light words in Dark Mode,
//! and else the ones they always had. Swatches and previews are the same in both. What was decided
//! is in research/ui-colours.md, "Dark mode".

use std::cell::RefCell;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use egui::epaint::{ClippedShape, TextShape};
use egui::{Color32, Key, Modifiers, Rect, Role, Shape, TextureId, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use image::RgbaImage;
use openscrap::app::commands::Command;
use openscrap::app::{App, colours, edit, effects, object, page, preferences, toolbars};
use openscrap::builtin_content::{Content, ContentRoot};
use openscrap::editor::Editor;
use openscrap::features::Extras;
use openscrap::model::{ItemKind, Page, Placement, Rgba, Size};

const BLACK: Color32 = Color32::BLACK;
const WHITE: Color32 = Color32::WHITE;
const BLUE: Color32 = Color32::from_rgb(48, 150, 250);
const FACE: Color32 = Color32::from_gray(245);
const SIZE: egui::Vec2 = vec2(1000.0, 720.0);

/// A folder with a scrapbook, a gallery, pictures and fonts, gone when the test ends.
struct Folder(PathBuf);

fn picture(file: &Path, colour: [u8; 3]) {
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    image::RgbImage::from_pixel(120, 80, image::Rgb(colour)).save(file).unwrap();
}

impl Folder {
    fn new(look: &str) -> Folder {
        let name = format!("openscrap-dark-mode-windows-{}-{look}", std::process::id());
        let folder = Folder(std::env::temp_dir().join(name));
        let gallery = folder.0.join("content/Gallery/Images");
        picture(&folder.0.join("Resources/AutoPlay/Images/beach.png"), [40, 60, 200]);
        for file in ["Buttons/button-1.png", "Buttons/button-2.png", "Charms/charm-1.png"] {
            picture(&gallery.join("Embellishments").join(file), [200, 30, 30]);
        }
        picture(&folder.0.join("Pictures/beach.png"), [30, 160, 60]);
        picture(&folder.0.join("Pictures/trip/tree.png"), [30, 160, 60]);
        fs::write(folder.0.join("Pictures/broken.png"), "no picture").unwrap();
        fs::create_dir_all(folder.0.join("Pictures/empty")).unwrap();
        let fonts = folder.0.join("builtin/Fonts");
        fs::create_dir_all(&fonts).unwrap();
        let assets = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/Fonts");
        for file in ["Pacifico-Regular.ttf", "Lato-Regular.ttf"] {
            fs::copy(assets.join(file), fonts.join(file)).unwrap();
        }
        folder
    }

    /// The app as it starts with Dark Mode ticked or not, on a saved page with one photo.
    fn app(&self, dark: bool) -> RefCell<App> {
        let settings = self.0.join("settings");
        let ticked = if dark { "dark mode = yes\n" } else { "" };
        fs::write(&settings, format!("extras = dark-mode\n{ticked}")).unwrap();
        let extras = || Extras::from_file_and_env(Some(&settings), None);
        let mut page = Page::new(Size::new(8.0, 8.0));
        page.set_background(Rgba { r: 250, g: 240, b: 200, a: 255 }, None, true);
        let photo = ItemKind::Photo { source: "AutoPlay\\Images\\beach.png".into() };
        page.add(photo, Placement::new(1.0, 1.0, 3.0, 2.0));
        let file = self.0.join("Mine.sbm");
        let project = Editor::new(page, extras()).as_project().save_in(&self.0).unwrap();
        fs::write(&file, project.to_bytes()).unwrap();
        let mut app = App::new(Editor::open(&file, extras()).unwrap());
        app.settings = Some(settings.clone());
        assert_eq!(preferences::load(&mut app), Vec::<String>::new());
        // Nothing is to be kept from here on.
        app.settings = None;
        app.pictures.pictures = Some(self.0.join("Pictures"));
        // One that is not there.
        app.pictures.documents = None;
        let builtin = Some(ContentRoot::new(self.0.join("builtin")));
        let user = Some(ContentRoot::new(self.0.join("content")));
        app.use_content(Content { builtin, user });
        let id = *app.editor.page.ids().last().unwrap();
        app.editor.select(vec![id]);
        RefCell::new(app)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// A file as the window system gives a dropped one.
#[derive(Debug)]
struct File(PathBuf);

impl egui::DroppedFile for File {
    fn path(&self) -> &Path {
        &self.0
    }

    fn bytes(&self) -> Result<Vec<u8>, String> {
        fs::read(&self.0).map_err(|e| e.to_string())
    }
}

fn flat<'a>(shape: &'a Shape, clip: Rect, into: &mut Vec<(&'a Shape, Rect)>) {
    match shape {
        Shape::Vec(shapes) => shapes.iter().for_each(|shape| flat(shape, clip, into)),
        shape => into.push((shape, clip)),
    }
}

/// All that is drawn, from back to front.
fn drawn(shapes: &[ClippedShape]) -> Vec<(&Shape, Rect)> {
    let mut all = Vec::new();
    for one in shapes {
        flat(&one.shape, one.clip_rect, &mut all);
    }
    all
}

/// The colour the letters are drawn in: that of the first one. The colour asked for is not it, as
/// egui fades the letters themselves where words cannot be used now.
fn ink(text: &TextShape) -> Color32 {
    let mut letters = text.galley.rows.iter().flat_map(|row| {
        let looks = &row.visuals;
        looks.mesh.vertices[looks.glyph_vertex_range.clone()].iter().map(|one| one.color)
    });
    let own = letters.next().expect("words have letters");
    let own = if own == Color32::PLACEHOLDER { text.fallback_color } else { own };
    text.override_text_color.unwrap_or(own)
}

fn light(c: Color32) -> f32 {
    let [r, g, b, _] = egui::Rgba::from(c).to_array();
    0.2126 * r + 0.7152 * g + 0.0722 * b
}

fn contrast(one: Color32, other: Color32) -> f32 {
    let (one, other) = (light(one) + 0.05, light(other) + 0.05);
    one.max(other) / one.min(other)
}

/// What this shape puts behind words on it. Of a bar that goes from one colour to another it is the
/// lightest.
fn fill(shape: &Shape) -> Option<Color32> {
    match shape {
        Shape::Rect(one) => Some(one.fill),
        Shape::Mesh(mesh) if mesh.texture_id == TextureId::default() => {
            mesh.vertices.iter().map(|v| v.color).max_by(|a, b| light(*a).total_cmp(&light(*b)))
        }
        _ => None,
    }
}

/// Words on screen: what they say, in which colour and on which. `faded`: how much of them shows,
/// less than 1 for what cannot be used now.
#[derive(Debug, Clone)]
struct Words {
    text: String,
    ink: Color32,
    face: Color32,
    faded: f32,
}

fn words(h: &Harness<'_>, area: Rect) -> Vec<Words> {
    let all = drawn(&h.output().shapes);
    let mut found = Vec::new();
    for (index, (shape, clip)) in all.iter().enumerate() {
        let Shape::Text(text) = shape else { continue };
        let at = text.visual_bounding_rect().center();
        let empty = text.galley.text().trim().is_empty();
        if empty || !clip.contains(at) || !area.contains(at) {
            continue;
        }
        let face = all[..index].iter().rev().find_map(|(shape, clip)| {
            let there = shape.visual_bounding_rect().contains(at) && clip.contains(at);
            fill(shape).filter(|fill| there && fill.is_opaque())
        });
        let face = face.expect("there is something behind all words");
        let text_shown = text.galley.text().to_string();
        found.push(Words { text: text_shown, ink: ink(text), face, faded: text.opacity_factor });
    }
    found
}

/// One look of the app on its way through all the windows.
struct Tour<'a> {
    h: Harness<'a>,
    app: &'a RefCell<App>,
    dark: bool,
    /// Whether pictures can be drawn here.
    shots: Option<PathBuf>,
    /// The parts that are to be the same in both looks.
    same: Vec<(String, RgbaImage)>,
}

impl Tour<'_> {
    fn run(&mut self, command: &Command) {
        assert!(command.run(&mut self.app.borrow_mut()), "{} is lit", command.name);
        self.settle();
    }

    /// Until no picture is read or worked on.
    fn settle(&mut self) {
        let until = Instant::now() + Duration::from_secs(60);
        // Small pictures come when they are read, and each has the window drawn again.
        for _ in 0..10 {
            self.h.run();
            std::thread::sleep(Duration::from_millis(10));
        }
        while self.h.query_by_label("Working...").is_some() {
            assert!(Instant::now() < until, "never done");
            std::thread::sleep(Duration::from_millis(5));
            self.h.run();
        }
    }

    fn click(&mut self, role: Role, name: &str) {
        let named = self.h.query_all_by_role_and_label(role, name).last();
        named.unwrap_or_else(|| panic!("no {name}")).click();
        self.settle();
    }

    /// Leave the pointer out of the way.
    fn away(&mut self) {
        self.h.remove_cursor();
        self.settle();
    }

    fn close(&mut self) {
        for _ in 0..3 {
            self.h.key_press(Key::Escape);
            self.h.run();
        }
        self.app.borrow_mut().customize = Default::default();
        self.h.run();
    }

    /// The window that has this button.
    fn window(&self, button: &str) -> Rect {
        let button = self.h.query_all_by_role_and_label(Role::Button, button).last();
        let at = button.expect("the window's button").rect().center();
        let all = drawn(&self.h.output().shapes);
        let found = all.iter().rev().find_map(|(shape, _)| match shape {
            Shape::Rect(one) if one.fill.is_opaque() && one.rect.contains(at) => {
                Some(one.rect).filter(|r| r.width() > 280.0 && r.height() > 240.0)
            }
            _ => None,
        });
        found.expect("the button is in a window")
    }

    /// The open list's rows.
    fn rows(&self, role: Role) -> Rect {
        let rows = self.h.query_all_by_role(role);
        rows.fold(Rect::NOTHING, |all, row| all.union(row.rect()))
    }

    fn picture(&mut self, name: &str) -> Option<RgbaImage> {
        let dir = self.shots.clone()?;
        let look = if self.dark { "dark" } else { "light" };
        let picture = self.h.render().unwrap();
        picture.save(dir.join(format!("{name}-{look}.png"))).unwrap();
        Some(picture)
    }

    /// Take a picture. Then all words in this area are light on dark and easy to read when that is
    /// the look, and these have these colours when it is not.
    fn see(&mut self, name: &str, area: Rect, wanted: &[(&str, Color32, Color32)]) {
        self.picture(name);
        let words = words(&self.h, area);
        for (text, ink, face) in wanted {
            let mut same = words.iter().filter(|one| one.text == *text).peekable();
            assert!(same.peek().is_some(), "{name}: {text} is not in {words:?}");
            if !self.dark {
                let right = same.clone().any(|one| (one.ink, one.face) == (*ink, *face));
                assert!(right, "{name}: {text} is {:?}", same.collect::<Vec<_>>());
            }
        }
        if self.dark {
            for one in &words {
                let ink = one.face.lerp_to_gamma(one.face.blend(one.ink), one.faded);
                // What cannot be used now is fainter on purpose.
                let off = one.faded < 1.0 || !one.ink.is_opaque();
                let least = if off { 3.0 } else { 4.5 };
                assert!(light(one.face) < 0.18, "{name}: a light face: {one:?}");
                assert!(light(ink) > light(one.face), "{name}: dark words: {one:?}");
                assert!(contrast(ink, one.face) >= least, "{name}: hard to read: {one:?}");
            }
        }
    }

    /// Keep what is drawn here, to be compared with the other look.
    fn keep(&mut self, name: &str, at: Rect) {
        let Some(picture) = self.picture(name) else { return };
        let (from, size) = (at.min.ceil(), at.size().floor());
        let part = image::imageops::crop_imm(
            &picture,
            from.x as u32,
            from.y as u32,
            size.x as u32,
            size.y as u32,
        );
        self.same.push((name.to_string(), part.to_image()));
    }

    /// Frames until the text's preview under this title shows its words: it is drawn beside the window.
    fn wait_for_words(&mut self, title: &str) {
        if self.shots.is_none() {
            return;
        }
        let title = self.h.query_all_by_label(title).last().unwrap().rect();
        let from = title.left_bottom() + vec2(6.0, 10.0);
        let until = Instant::now() + Duration::from_secs(60);
        loop {
            let picture = self.h.render().unwrap();
            let part = image::imageops::crop_imm(&picture, from.x as u32, from.y as u32, 500, 125)
                .to_image();
            // The checkers are light.
            if part.pixels().any(|pixel| pixel.0[..3].iter().all(|&part| part < 100)) {
                return;
            }
            assert!(Instant::now() < until, "the preview never shows the words");
            std::thread::sleep(Duration::from_millis(5));
            self.h.run();
        }
    }

    /// Frames until the preview here shows its photo: it is drawn beside the window.
    fn wait_for_photo(&mut self, at: Rect) {
        if self.shots.is_none() {
            return;
        }
        let until = Instant::now() + Duration::from_secs(60);
        let (x, y) = (at.min.x as u32, at.min.y as u32);
        let (width, height) = (at.width() as u32, at.height() as u32);
        // The checkers are grey.
        let colourful = |[r, g, b, _]: [u8; 4]| r.max(g).max(b) - r.min(g).min(b) > 40;
        while !image::imageops::crop_imm(&self.h.render().unwrap(), x, y, width, height)
            .to_image()
            .pixels()
            .any(|pixel| colourful(pixel.0))
        {
            assert!(Instant::now() < until, "the preview never shows the photo");
            std::thread::sleep(Duration::from_millis(5));
            self.h.run();
        }
    }

    /// The preview under this title, less its edge.
    fn keep_preview(&mut self, name: &str, title: &str) {
        let title = self.h.query_all_by_label(title).last().unwrap().rect();
        let at = Rect::from_min_size(title.left_bottom() + vec2(6.0, 10.0), vec2(300.0, 125.0));
        self.keep(name, at);
    }
}

/// Pictures to look at: `target/tmp/dark-mode-windows-shots`.
fn tour(dark: bool) -> Vec<(String, RgbaImage)> {
    let made = std::panic::catch_unwind(|| {
        egui_kittest::wgpu::create_render_state(
            egui_kittest::wgpu::default_wgpu_setup(),
            egui_wgpu::RendererOptions::PREDICTABLE,
        )
    });
    let made = made.ok();
    assert!(made.is_some() || std::env::var_os("OPENSCRAP_REQUIRE_GPU").is_none(), "no adapter");
    let folder = Folder::new(if dark { "dark" } else { "light" });
    let app = folder.app(dark);
    let mut builder =
        Harness::builder().with_size(SIZE).with_max_steps(200).with_step_dt(1.0 / 60.0);
    let mut shots = None;
    if let Some(made) = made {
        app.borrow_mut().editor.attach_gpu(&made).unwrap();
        builder = builder.renderer(egui_kittest::wgpu::WgpuTestRenderer::from_render_state(made));
        let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("dark-mode-windows-shots");
        fs::create_dir_all(&dir).unwrap();
        shots = Some(dir);
    }
    let h = builder.build_ui(|ui| app.borrow_mut().ui(ui));
    let mut t = Tour { h, app: &app, dark, shots, same: Vec::new() };
    t.settle();

    // Preferences. Spell Checker is the Spelling window's, and is looked at with that.
    t.run(&edit::PREFERENCES);
    let window = t.window("OK");
    for (page, words) in [
        ("Document", "Enabled"),
        ("Environment", "Selected:"),
        ("Content", "Show project files"),
        ("Blank Project Defaults", "Presets:"),
        ("Display Quality", "When zoomed in:"),
    ] {
        t.click(Role::ListBoxOption, page);
        t.away();
        let wanted = [(page, WHITE, BLUE), (words, BLACK, FACE), ("Spell Checker", BLACK, WHITE)];
        t.see(&format!("preferences-{page}"), window, &wanted);
        if page == "Environment" {
            let swatch = t.h.get_by_role_and_label(Role::ColorWell, "Selected").rect();
            t.keep("swatch", swatch.shrink(3.0));
        }
    }
    t.close();

    // Page Settings, and a list in it.
    t.run(&page::SETTINGS);
    let window = t.window("OK");
    let wanted = [("Background color:", BLACK, FACE), ("Preview", BLACK, FACE)];
    t.see("page-settings", window, &wanted);
    t.keep_preview("page-settings-preview", "Preview");
    t.click(Role::Tab, "Size");
    t.away();
    t.see("page-settings-size", window, &[("Width:", BLACK, FACE)]);
    let list = t.h.query_all_by_role(Role::ComboBox).next().unwrap().rect().center();
    t.h.hover_at(list);
    t.h.drag_at(list);
    t.h.run();
    t.h.drop_at(list);
    t.settle();
    t.away();
    t.see("page-settings-list", t.h.ctx.content_rect().intersect(window), &[]);
    t.close();

    // The picture picker: the gallery, and folders with a picture that is none and an empty one.
    t.run(&object::EMBELLISHMENT);
    let window = t.window("OK");
    let first = t.h.query_all_by_role_and_label(Role::ListBoxOption, "button-1").next();
    let first = if first.is_some() { "button-1" } else { "button-1.png" };
    t.click(Role::ListBoxOption, first);
    t.away();
    let wanted = [("Category", BLACK, FACE), ("Charms", BLACK, WHITE), (first, WHITE, BLUE)];
    t.see("picker-gallery", window, &wanted);
    // The searches, before anything is asked for.
    t.click(Role::Tab, "Clipart Search");
    t.away();
    t.see("picker-clipart", window, &[("Gallery", BLACK, Color32::from_gray(232))]);
    t.close();
    t.run(&object::PHOTO);
    let window = t.window("OK");
    t.click(Role::ListBoxOption, "beach.png");
    t.away();
    let wanted = [("Look in:", BLACK, FACE), ("trip", BLACK, WHITE), ("beach.png", WHITE, BLUE)];
    t.see("picker-folders", window, &wanted);
    let list = t.h.query_all_by_role(Role::ComboBox).next().unwrap().rect().center();
    t.h.hover_at(list);
    t.h.drag_at(list);
    t.h.run();
    t.h.drop_at(list);
    t.settle();
    t.see("picker-look-in", window, &[]);
    t.h.key_press(Key::Escape);
    t.settle();
    t.click(Role::ListBoxOption, "empty");
    t.click(Role::Button, "OK");
    t.away();
    t.see("picker-empty", window, &[("There are no pictures in this folder.", BLACK, WHITE)]);
    t.click(Role::Tab, "Stock Photos");
    t.away();
    t.see("picker-stock-photos", window, &[("Folders", BLACK, Color32::from_gray(232))]);
    t.close();

    // Customize.
    t.run(&toolbars::CUSTOMIZE);
    let window = t.window("Close");
    t.see("customize-toolbars", window, &[("Standard", BLACK, WHITE)]);
    t.click(Role::Tab, "Commands");
    t.away();
    t.see("customize-commands", window, &[("Categories:", BLACK, Color32::from_gray(248))]);
    t.click(Role::Tab, "Keyboard");
    t.away();
    let hint = Color32::from_gray(110);
    let wanted = [("Pick a command first", hint, Color32::from_gray(235))];
    t.see("customize-keyboard-off", window, &wanted);
    let row = t.h.query_all_by_role(Role::ListBoxOption).next().unwrap();
    row.click();
    t.settle();
    t.away();
    t.see("customize-keyboard", window, &[("Click here, then press the keys", hint, WHITE)]);
    let field = t.h.get_by_role_and_label(Role::TextInput, "Press new shortcut key:");
    field.click();
    t.settle();
    t.see("customize-listening", window, &[("Press the keys now", hint, WHITE)]);
    t.h.key_press_modifiers(Modifiers::COMMAND, Key::J);
    t.settle();
    t.see("customize-pressed", window, &[("Ctrl+J", BLACK, WHITE)]);
    t.click(Role::Tab, "Options");
    t.away();
    t.see("customize-options", window, &[("Large icons", BLACK, Color32::from_gray(248))]);
    t.close();

    // Image Effects, with an effect that has numbers, a list and a tick, and one with none.
    t.run(&effects::ADVANCED);
    let window = t.window("OK");
    t.see("effects", window, &[("Effect:", BLACK, FACE)]);
    t.keep_preview("effects-preview", "Preview:");
    let names = t.h.query_all_by_role(Role::ListBoxOption).count();
    assert!(names > 5, "the list of effects is shown");
    t.h.get_by_role_and_label(Role::ListBoxOption, "Grayscale").scroll_to_me();
    t.settle();
    t.click(Role::ListBoxOption, "Grayscale");
    t.away();
    t.see("effects-no-settings", window, &[("Grayscale", WHITE, BLUE)]);
    t.close();

    // The Drag and Drop Assistant.
    let at = app.borrow().editor.to_screen((4.0, 4.0));
    let file = Arc::new(File(folder.0.join("Pictures/beach.png")));
    t.h.input_mut().dropped_files.push(file);
    t.h.step();
    t.h.hover_at(at);
    t.h.run();
    t.away();
    let window = t.window("OK");
    let preview = Rect::from_min_size(window.min + vec2(15.0, 45.0), vec2(270.0, 140.0));
    t.wait_for_photo(preview);
    let wanted = [("Add Image to Scrapbook As", BLACK, FACE), ("Photo", BLACK, FACE)];
    t.see("drop", window, &wanted);
    t.keep("drop-preview", preview);
    t.close();

    // The text windows and their list of fonts.
    for (command, name) in [(&object::CAPTION, "caption"), (&object::JOURNAL_TEXT, "journal")] {
        t.run(command);
        t.away();
        let window = t.window("OK");
        t.see(name, window, &[("Font", BLACK, FACE), ("i", BLACK, Color32::from_gray(230))]);
        t.wait_for_words("Preview");
        t.keep_preview(&format!("{name}-preview"), "Preview");
        t.click(Role::Tab, "Advanced");
        t.away();
        t.see(&format!("{name}-advanced"), window, &[("Script:", BLACK, FACE)]);
        t.click(Role::Tab, "Settings");
        t.click(Role::ComboBox, "Font: Default");
        t.h.key_press(Key::ArrowDown);
        t.settle();
        let rows = t.rows(Role::ListBoxOption);
        // The one under the pointer. The others are drawn as pictures, in their own letters.
        t.see(&format!("{name}-fonts"), rows, &[("Default", BLACK, Color32::from_gray(225))]);
        t.h.key_press(Key::Escape);
        t.settle();
        t.close();
    }
    std::mem::take(&mut t.same)
}

#[test]
fn the_windows_are_dark_in_dark_mode_and_previews_are_the_same() {
    let (light, dark) = (tour(false), tour(true));
    assert_eq!(light.len(), dark.len());
    for ((name, light), (_, dark)) in light.iter().zip(&dark) {
        assert!(light == dark, "{name} is not the same in both looks");
    }
}

/// Each colour of words on each face they can be on, also the ones the tour does not come by.
#[test]
fn words_are_easy_to_read_on_every_face() {
    let set = &colours::windows::DARK;
    let faces = [set.face, set.field, set.hovered, set.front, set.back, set.place_hovered];
    for face in faces {
        assert!(contrast(set.words, face) >= 4.5, "words on {face:?}");
    }
    for (ink, face) in [
        (set.picked_words, set.picked),
        (set.hint, set.field),
        (set.hint, set.field_off),
        (set.missing, set.face),
        (set.title, set.title_bar[0]),
        (set.title, set.title_bar[1]),
    ] {
        assert!(contrast(ink, face) >= 4.5, "{ink:?} on {face:?}");
    }
}

/// Edges, arrows and lines too, which have no words on them.
#[test]
fn the_light_windows_have_the_colours_they_always_had() {
    let set = &colours::windows::LIGHT;
    let greys = [
        (set.words, 0),
        (set.hint, 110),
        (set.missing, 130),
        (set.face, 245),
        (set.field, 255),
        (set.field_off, 235),
        (set.edge, 160),
        (set.edge_lit, 90),
        (set.arrow, 60),
        (set.preview_edge, 120),
        (set.picked_words, 255),
        (set.hovered, 225),
        (set.front, 255),
        (set.back, 232),
        (set.place_hovered, 235),
        (set.picture_edge, 235),
        (set.grip, 140),
        (set.grip_lit, 60),
        (set.title_bar[0], 0),
        (set.title_bar[1], 160),
        (set.title, 255),
    ];
    for (index, (colour, grey)) in greys.into_iter().enumerate() {
        assert_eq!(colour, Color32::from_gray(grey), "grey {index}");
    }
    assert_eq!((set.picked, set.active_edge), (BLUE, BLUE));
}
