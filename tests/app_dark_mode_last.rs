//! Dark Mode in the last windows: Import Page, the page boxes, Print Preview, Shadow Settings, Red
//! Eye Removal, Eraser, the colour button's box and the crop in Photo Properties. Dark, every word
//! is easy to read on what is behind it; light, the colours are the ones from before there was a
//! Dark Mode. Pictures, their crop and the sheet of Print Preview are the same in both. What was
//! decided is in research/ui-colours.md, "Dark mode".

use std::cell::RefCell;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};

use eframe::egui_wgpu;
use egui::epaint::TextShape;
use egui::{Color32, Key, Rect, Role, Shape, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use image::RgbaImage;
use openscrap::app::commands::Command;
use openscrap::app::recent::Recent;
use openscrap::app::{App, colours, effects, file, object, page, preferences};
use openscrap::editor::Editor;
use openscrap::features::Extras;
use openscrap::model::{ItemKind, Page, Paper, Placement, Rgba, Size};
use openscrap::project::Document;
use openscrap::project_model::{LoadedPage, ProjectPages};

const BLACK: Color32 = Color32::BLACK;
const WHITE: Color32 = Color32::WHITE;
const BLUE: Color32 = Color32::from_rgb(48, 150, 250);
const FACE: Color32 = Color32::from_gray(245);
/// The picture of a page that could not be drawn, on the sheet.
const NO_PAGE: Color32 = Color32::from_gray(225);

/// A folder of the test's own, gone when the test ends.
struct Folder(PathBuf);

fn page_of(name: &str, photo: bool) -> LoadedPage {
    let mut page = Page::new(Size::new(8.0, 8.0));
    page.background = Paper::Solid(Rgba { r: 250, g: 240, b: 200, a: 255 });
    if photo {
        let photo = ItemKind::Photo { source: "AutoPlay\\Images\\beach.png".into() };
        page.add(photo, Placement::new(1.0, 1.0, 6.0, 4.0));
    }
    LoadedPage::new(name, page)
}

impl Folder {
    fn new() -> Folder {
        static MADE: AtomicU32 = AtomicU32::new(0);
        let made = MADE.fetch_add(1, Ordering::Relaxed);
        let name = format!("openscrap-dark-last-{}-{made}", std::process::id());
        let folder = Folder(std::env::temp_dir().join(name));
        fs::create_dir_all(&folder.0).unwrap();
        folder
    }

    /// Save a scrapbook of these pages among the scrapbooks.
    fn scrapbook(&self, name: &str, pages: Vec<LoadedPage>) -> PathBuf {
        let blank = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/project/blank.sbm");
        let mut project = ProjectPages::load(&Document::read(&blank).unwrap());
        project.pages = pages;
        let folder = self.0.join("scrapbooks").join(name);
        let pictures = folder.join("Resources/AutoPlay/Images");
        fs::create_dir_all(&pictures).unwrap();
        let photo = RgbaImage::from_fn(300, 200, |x, y| {
            image::Rgba([(x / 2) as u8, 160, (y / 2) as u8 + 100, 255])
        });
        photo.save(pictures.join("beach.png")).unwrap();
        let file = folder.join(format!("{name}.sbm"));
        fs::write(&file, project.save_in(&folder).unwrap().to_bytes()).unwrap();
        file
    }

    /// The app as it starts with Dark Mode ticked or not, its photo selected.
    fn app(&self, dark: bool) -> RefCell<App> {
        let settings = self.0.join("settings");
        let ticked = if dark { "dark mode = yes\n" } else { "" };
        fs::write(&settings, format!("extras = dark-mode\n{ticked}")).unwrap();
        let extras = Extras::from_file_and_env(Some(&settings), None);
        let pages = [("Beach", true), ("Sea", false), ("Wood", false)];
        let pages = pages.map(|(name, photo)| page_of(name, photo)).to_vec();
        let file = self.scrapbook("Trip", pages);
        self.scrapbook("Empty", Vec::new());
        let mut app = App::new(Editor::open(&file, extras).unwrap());
        app.save.folder = Some(self.0.join("scrapbooks"));
        app.recent = Recent::kept_in(self.0.join("recent"));
        app.settings = Some(settings);
        assert_eq!(preferences::load(&mut app), Vec::<String>::new());
        // Nothing is to be kept from here on.
        app.settings = None;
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

fn gpu() -> Option<egui_wgpu::RenderState> {
    let made = std::panic::catch_unwind(|| {
        egui_kittest::wgpu::create_render_state(
            egui_kittest::wgpu::default_wgpu_setup(),
            egui_wgpu::RendererOptions::PREDICTABLE,
        )
    });
    let made = made.ok();
    assert!(made.is_some() || std::env::var_os("OPENSCRAP_REQUIRE_GPU").is_none(), "no adapter");
    made
}

/// All that is drawn, from the back to the front, each with the place it is cut to.
fn drawn(h: &Harness<'_>) -> Vec<(Rect, Shape)> {
    fn add(clip: Rect, shape: &Shape, all: &mut Vec<(Rect, Shape)>) {
        match shape {
            Shape::Vec(shapes) => shapes.iter().for_each(|one| add(clip, one, all)),
            one => all.push((clip, one.clone())),
        }
    }
    let mut all = Vec::new();
    for one in &h.output().shapes {
        add(one.clip_rect, &one.shape, &mut all);
    }
    all
}

fn light(c: Color32) -> f32 {
    let [r, g, b, _] = egui::Rgba::from(c).to_array();
    0.2126 * r + 0.7152 * g + 0.0722 * b
}

fn contrast(one: Color32, other: Color32) -> f32 {
    let (one, other) = (light(one) + 0.05, light(other) + 0.05);
    one.max(other) / one.min(other)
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

/// Words on screen: what they say, in which colour and on which. `faded`: how much of them shows,
/// less than 1 for what cannot be used now.
#[derive(Debug, Clone)]
struct Words {
    text: String,
    ink: Color32,
    face: Color32,
    faded: f32,
}

/// The words in this area, those of the front window only.
fn words(h: &Harness<'_>, area: Rect) -> Vec<Words> {
    let all = drawn(h);
    // The window itself: all before it is under it.
    let window = all.iter().rposition(|(_, shape)| match shape {
        Shape::Rect(one) => one.fill.is_opaque() && one.rect.expand(1.0).contains_rect(area),
        _ => false,
    });
    let from = window.unwrap_or(0);
    let mut found = Vec::new();
    for (index, (clip, shape)) in all.iter().enumerate().skip(from) {
        let Shape::Text(text) = shape else { continue };
        let at = shape.visual_bounding_rect().center();
        if text.galley.text().trim().is_empty() || !clip.contains(at) || !area.contains(at) {
            continue;
        }
        let face = all[..index].iter().rev().find_map(|(clip, shape)| match shape {
            Shape::Rect(one) if one.fill.is_opaque() => {
                (one.rect.contains(at) && clip.contains(at)).then_some(one.fill)
            }
            Shape::Path(path) if path.closed && path.fill.is_opaque() => {
                (shape.visual_bounding_rect().contains(at) && clip.contains(at))
                    .then_some(path.fill)
            }
            _ => None,
        });
        let face = face.expect("there is something behind all words");
        let text_shown = text.galley.text().to_string();
        found.push(Words { text: text_shown, ink: ink(text), face, faded: text.opacity_factor });
    }
    found
}

/// One look of the app on its way through the windows.
struct Tour<'a> {
    h: Harness<'a>,
    app: &'a RefCell<App>,
    dark: bool,
    /// Where pictures go, when they can be drawn here.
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
        for _ in 0..10 {
            self.h.run();
            std::thread::sleep(Duration::from_millis(10));
        }
        while self.h.query_by_label_contains("Working...").is_some()
            || self.h.query_by_label_contains("Processing image...").is_some()
        {
            assert!(Instant::now() < until, "never done");
            std::thread::sleep(Duration::from_millis(5));
            self.h.run();
        }
    }

    fn click(&mut self, role: Role, name: &str) {
        let named = self.h.query_all_by_role_and_label(role, name).last();
        named.unwrap_or_else(|| panic!("no {name}")).click();
        self.settle();
        self.h.remove_cursor();
        self.settle();
    }

    fn escape(&mut self, times: usize) {
        for _ in 0..times {
            self.h.key_press(Key::Escape);
            self.settle();
        }
    }

    /// The front window with this in it.
    fn window(&self, known: &str) -> Rect {
        let named = self.h.query_all_by_label(known).last();
        let at = named.unwrap_or_else(|| panic!("no {known}")).rect().center();
        let all = drawn(&self.h);
        let found = all.iter().rev().find_map(|(_, shape)| match shape {
            Shape::Rect(one) if one.fill.is_opaque() && one.rect.contains(at) => {
                Some(one.rect).filter(|r| r.width() > 200.0 && r.height() > 90.0)
            }
            _ => None,
        });
        found.unwrap_or_else(|| panic!("{known} is in no window"))
    }

    fn picture(&mut self, name: &str) -> Option<RgbaImage> {
        let dir = self.shots.clone()?;
        let look = if self.dark { "dark" } else { "light" };
        let picture = self.h.render().unwrap();
        picture.save(dir.join(format!("{name}-{look}.png"))).unwrap();
        Some(picture)
    }

    /// Take a picture. Then all words in this area are easy to read, on dark when that is the look,
    /// and these have these colours when it is not.
    fn see(&mut self, name: &str, area: Rect, wanted: &[(&str, Color32, Color32)]) {
        self.picture(name);
        let words = words(&self.h, area);
        assert!(!words.is_empty(), "{name}: no words");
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
                // The sheet of Print Preview stays white.
                assert!(light(one.face) < 0.18 || one.face == NO_PAGE, "{name}: light: {one:?}");
                assert!(contrast(ink, one.face) >= least, "{name}: hard to read: {one:?}");
            }
        }
    }

    /// Keep what is drawn here, to be compared with the other look.
    fn keep(&mut self, name: &str, at: Rect) {
        let Some(picture) = self.picture(name) else { return };
        let (from, size) = (at.min.ceil(), at.size().floor());
        let (x, y) = (from.x as u32, from.y as u32);
        let part = image::imageops::crop_imm(&picture, x, y, size.x as u32, size.y as u32);
        self.same.push((name.to_string(), part.to_image()));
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
}

/// Through all the windows. Pictures to look at: `target/tmp/dark-mode-last-shots`.
fn tour(dark: bool) -> Vec<(String, RgbaImage)> {
    let folder = Folder::new();
    let app = folder.app(dark);
    let mut builder = Harness::builder().with_size(vec2(1000.0, 720.0)).with_max_steps(200);
    let mut shots = None;
    if let Some(made) = gpu() {
        app.borrow_mut().editor.attach_gpu(&made).unwrap();
        builder = builder.renderer(egui_kittest::wgpu::WgpuTestRenderer::from_render_state(made));
        let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("dark-mode-last-shots");
        fs::create_dir_all(&dir).unwrap();
        shots = Some(dir);
    }
    let h = builder.build_ui(|ui| app.borrow_mut().ui(ui));
    let mut t = Tour { h, app: &app, dark, shots, same: Vec::new() };
    t.settle();
    let all = t.h.ctx.content_rect();

    // The crop first, while the photo is as it was made, then the colour button and the shadow.
    t.run(&object::PROPERTIES);
    let window = t.window("OK");
    t.click(Role::Button, "Crop");
    // The middle of the preview, with the box's edges and handles.
    let title = t.h.query_all_by_label("Preview").last().map(|one| one.rect());
    let top = title.map_or(window.top() + 60.0, |title| title.bottom() + 12.0);
    let preview = Rect::from_min_size(egui::pos2(window.left() + 20.0, top), vec2(300.0, 120.0));
    t.wait_for_photo(preview);
    t.see("crop", window, &[]);
    t.keep("crop-picture", preview);
    t.click(Role::CheckBox, "Shadow");
    t.click(Role::Button, "Settings...");
    let window = t.window("Angle:");
    t.see("shadow-settings", window, &[("Angle:", BLACK, FACE), ("Global", BLACK, FACE)]);
    let swatch = t.h.get_by_role_and_label(Role::ColorWell, "Shadow color").rect();
    t.keep("swatch", swatch.shrink(3.0));
    t.click(Role::ColorWell, "Shadow color");
    // The three sliders under the table, with their names.
    let sliders = ["Red", "Green", "Blue"].map(|name| {
        let parts = t.h.query_all_by_label(name);
        parts.fold(Rect::NOTHING, |all, part| all.union(part.rect()))
    });
    let sliders = sliders.into_iter().fold(Rect::NOTHING, |all, one| all.union(one));
    t.see("colour-button", sliders, &[]);
    // To look at: the ring in a white swatch, and the dial under the pointer.
    t.click(Role::Button, "255, 255, 255");
    t.picture("colour-button-white");
    t.h.key_press(Key::Escape);
    t.settle();
    let dial = t.h.get_by_label("Angle dial").rect().center();
    t.h.hover_at(dial);
    t.settle();
    t.picture("dial-lit");
    t.h.remove_cursor();
    t.escape(3);

    // Red Eye Removal and Eraser.
    t.run(&effects::RED_EYE);
    let window = t.window("OK");
    let wanted = [("Preview:", BLACK, FACE), ("Color range:", BLACK, FACE)];
    t.see("red-eye", window, &wanted);
    let picture = t.h.get_by_label("Selection").rect();
    t.keep("red-eye-picture", picture.shrink(2.0));
    t.escape(1);
    t.run(&effects::ERASER);
    let window = t.window("OK");
    t.see("eraser", window, &[("Size:", BLACK, FACE), ("Preview", BLACK, FACE)]);
    let picture = t.h.get_by_label("Picture").rect();
    t.keep("eraser-picture", picture.shrink(2.0));
    let brush = t.h.get_by_label("Brush preview").rect();
    t.keep("eraser-brush", brush.shrink(2.0));
    t.escape(1);

    // The page boxes.
    t.run(&page::ORGANIZE);
    let window = t.window("Move Up");
    let wanted = [
        ("Beach", WHITE, BLUE),
        ("Sea", BLACK, WHITE),
        ("Move Down", BLACK, Color32::from_gray(230)),
    ];
    t.see("organize-pages", window, &wanted);
    t.escape(1);
    for (command, name, known) in [
        (&page::RENAME, "rename-page", "Please enter your new page name:"),
        (&page::REMOVE, "remove-page", "Are you sure you want to delete this page?"),
    ] {
        t.run(command);
        t.see(name, t.window(known), &[]);
        t.escape(1);
    }
    t.run(&page::ADD);
    t.see("add-page", t.window("OK"), &[]);
    t.escape(1);

    // Import Page: a scrapbook with pages, and one with none.
    t.run(&page::IMPORT);
    let window = t.window("OK");
    t.click(Role::ListBoxOption, "Trip");
    t.see("import-page", window, &[("Sea", BLACK, WHITE)]);
    t.click(Role::ListBoxOption, "Empty");
    let none = "This scrapbook has no pages.";
    t.see("import-page-none", window, &[(none, BLACK, WHITE)]);
    t.escape(1);

    // Print Preview, one page and two.
    t.run(&file::PRINT_PREVIEW);
    t.see("print-preview", all, &[("Close", Color32::from_gray(60), Color32::from_gray(230))]);
    let sheet = t.h.get_by_label("Sheet 1").rect();
    t.keep("print-preview-sheet", sheet.expand(4.0));
    t.click(Role::Button, "Two Page");
    t.see("print-preview-two", all, &[]);
    std::mem::take(&mut t.same)
}

#[test]
fn the_last_windows_are_easy_to_read_in_dark_and_pictures_are_the_same() {
    let (light, dark) = (tour(false), tour(true));
    assert_eq!(light.len(), dark.len());
    for ((name, light), (_, dark)) in light.iter().zip(&dark) {
        assert!(light == dark, "{name} is not the same in both looks");
    }
}

/// When the graphics card is lost a page cannot be drawn. What says so is on the sheet, which stays
/// white.
#[test]
fn what_is_said_on_the_white_sheet_is_dark_in_both_looks() {
    let Some(gpu) = gpu() else {
        return eprintln!("skipped: no wgpu adapter on this machine");
    };
    for dark in [false, true] {
        let folder = Folder::new();
        let app = folder.app(dark);
        app.borrow_mut().editor.attach_gpu(&gpu).unwrap();
        let h = Harness::builder()
            .with_size(vec2(1000.0, 720.0))
            .with_max_steps(200)
            .build_ui(|ui| app.borrow_mut().ui(ui));
        let mut t = Tour { h, app: &app, dark, shots: None, same: Vec::new() };
        t.settle();
        t.run(&file::PRINT_PREVIEW);
        // The same scrapbook, with nothing to draw it. The next page is not drawn yet.
        let file = folder.0.join("scrapbooks/Trip/Trip.sbm");
        let extras = app.borrow().editor.extras.clone();
        app.borrow_mut().editor = Editor::open(&file, extras).unwrap();
        t.click(Role::Button, "Next Page");
        let says = "This page cannot be drawn.";
        let all = t.h.ctx.content_rect();
        t.see("print-preview-none", all, &[(says, BLACK, NO_PAGE)]);
        let sheets = drawn(&t.h).into_iter().filter(|(_, shape)| match shape {
            Shape::Rect(one) => one.fill == WHITE && one.rect.height() > 300.0,
            _ => false,
        });
        assert!(sheets.count() >= 1, "the sheet is white");
    }
}

/// Lines, arrows and dots too, which have no words on them.
#[test]
fn the_light_parts_have_the_colours_they_always_had() {
    let (grey, rgb) = (Color32::from_gray, Color32::from_rgb);
    let set = &colours::parts::LIGHT;
    assert_eq!((set.ring, set.ring_inside), (BLACK, Color32::TRANSPARENT));
    assert_eq!((set.divider, set.move_off, set.arrow_off), (grey(150), grey(150), grey(165)));
    assert_eq!((set.around_sheets, set.sheet_edge), (grey(150), grey(90)));
    assert_eq!((set.arrow, set.dial_dot), (rgb(40, 120, 215), rgb(44, 104, 190)));
    assert_eq!(set.dial_edge_lit, grey(60));
}
