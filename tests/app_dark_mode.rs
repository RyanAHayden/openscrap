//! View > Dark Mode, an extra, driven in the app's window: when it is shown, what it makes dark,
//! that it is kept for the next start, and that the page, saved files and the light look stay as
//! they are. What was decided is in research/ui-colours.md, "Dark mode".

use std::cell::RefCell;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

use egui::accesskit::Toggled;
use egui::{Color32, Rect, Role, Theme, Visuals, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use image::RgbaImage;
use openscrap::app::{App, colours, preferences};
use openscrap::editor::Editor;
use openscrap::features::{ACCENT, Extras};
use openscrap::model::{ItemKind, Page, Paper, Placement, Rgba, Size, TextItem};

const NAME: &str = "Dark Mode";

/// A folder with the settings file, gone when the test ends.
struct Folder(PathBuf);

impl Folder {
    fn new() -> Folder {
        static MADE: AtomicU32 = AtomicU32::new(0);
        let made = MADE.fetch_add(1, Ordering::Relaxed);
        let name = format!("openscrap-dark-mode-{}-{made}", std::process::id());
        let folder = Folder(std::env::temp_dir().join(name));
        fs::create_dir_all(&folder.0).unwrap();
        folder
    }

    fn settings(&self) -> PathBuf {
        self.0.join("settings")
    }

    /// The app as it starts, with what the settings file says and one red paper on the page.
    fn start(&self) -> RefCell<App> {
        let mut page = Page::new(Size::new(8.0, 8.0));
        let red = Paper::Solid(Rgba { r: 200, g: 30, b: 30, a: 255 });
        page.add(ItemKind::Paper { paper: red }, Placement::new(3.0, 3.5, 1.5, 1.0));
        let extras = Extras::from_file_and_env(Some(&self.settings()), None);
        let mut app = App::new(Editor::new(page, extras));
        app.settings = Some(self.settings());
        assert_eq!(preferences::load(&mut app), Vec::<String>::new());
        RefCell::new(app)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn harness(app: &RefCell<App>) -> Harness<'_> {
    let mut h =
        Harness::builder().with_size(vec2(1000.0, 720.0)).build_ui(|ui| app.borrow_mut().ui(ui));
    h.run();
    h
}

fn open_view(h: &mut Harness<'_>) {
    h.get_by_role_and_label(Role::Button, "View").click();
    h.run();
}

fn pick(h: &mut Harness<'_>) {
    open_view(h);
    h.get_by_role_and_label(Role::MenuItem, NAME).click();
    h.run();
}

/// Whether its row in the open View menu is ticked; `None` when it has no row.
fn ticked(h: &Harness<'_>) -> Option<bool> {
    let row = h.query_by_role_and_label(Role::MenuItem, NAME)?;
    Some(row.accesskit_node().toggled() == Some(Toggled::True))
}

/// The colour that is drawn over the whole window, behind everything.
fn background(h: &Harness<'_>) -> Color32 {
    // The harness leaves a margin round the window.
    let whole = h.ctx.content_rect().shrink(10.0);
    let mut shapes = h.output().shapes.iter();
    let found = shapes.find_map(|clipped| match &clipped.shape {
        egui::Shape::Rect(one) if one.rect.contains_rect(whole) => Some(one.fill),
        _ => None,
    });
    found.expect("the window has a background")
}

fn looks_light(h: &Harness<'_>) {
    assert_eq!(background(h), Color32::WHITE);
    assert_eq!(h.ctx.theme(), Theme::Light);
    let mut egui_own = Visuals::light();
    // The harness turns this off.
    egui_own.text_cursor.blink = false;
    assert!(h.ctx.global_style().visuals == egui_own, "egui's own look is not its light one");
}

fn looks_dark(h: &Harness<'_>) {
    assert_eq!(background(h), colours::DARK.window);
    let visuals = &h.ctx.global_style().visuals;
    assert!(visuals.dark_mode);
    assert_eq!(visuals.panel_fill, colours::DARK.window);
}

fn contrast(one: Color32, other: Color32) -> f32 {
    let light = |c: Color32| {
        let [r, g, b, _] = egui::Rgba::from(c).to_array();
        0.2126 * r + 0.7152 * g + 0.0722 * b + 0.05
    };
    let (one, other) = (light(one), light(other));
    one.max(other) / one.min(other)
}

#[test]
fn it_is_turned_on_from_view_and_kept() {
    let folder = Folder::new();
    fs::write(folder.settings(), "# mine\nextras = dark-mode\n").unwrap();
    let app = folder.start();
    let mut h = harness(&app);
    looks_light(&h);
    open_view(&mut h);
    assert_eq!(ticked(&h), Some(false));
    h.get_by_role_and_label(Role::MenuItem, NAME).click();
    h.run();
    looks_dark(&h);
    open_view(&mut h);
    assert_eq!(ticked(&h), Some(true));
    drop(h);
    let kept = fs::read_to_string(folder.settings()).unwrap();
    assert_eq!(kept, "# mine\nextras = dark-mode\ndark mode = yes\n");

    // The next start.
    let app = folder.start();
    let mut h = harness(&app);
    looks_dark(&h);
    pick(&mut h);
    looks_light(&h);
    let kept = fs::read_to_string(folder.settings()).unwrap();
    assert_eq!(kept, "# mine\nextras = dark-mode\n");
    looks_light(&harness(&folder.start()));
}

#[test]
fn without_the_extra_all_is_light() {
    let folder = Folder::new();
    // It was ticked when the extra was last on.
    for text in ["", "dark mode = yes\n"] {
        fs::write(folder.settings(), text).unwrap();
        let app = folder.start();
        let mut h = harness(&app);
        looks_light(&h);
        open_view(&mut h);
        assert_eq!(ticked(&h), None);
        assert!(!openscrap::app::view::DARK_MODE.run(&mut app.borrow_mut()));
        assert_eq!(fs::read_to_string(folder.settings()).unwrap(), text);
    }
}

#[test]
fn the_first_frame_is_in_the_right_look() {
    let folder = Folder::new();
    for (text, wanted) in [("", Theme::Light), ("extras = dark-mode\ndark mode = yes", Theme::Dark)]
    {
        fs::write(folder.settings(), text).unwrap();
        let app = folder.start();
        let seen = RefCell::new(Vec::new());
        let mut h = Harness::builder().with_size(vec2(1000.0, 720.0)).build_ui(|ui| {
            app.borrow_mut().ui(ui);
            seen.borrow_mut().push(ui.visuals().dark_mode);
        });
        h.run();
        drop(h);
        let dark = wanted == Theme::Dark;
        assert!(seen.borrow().iter().all(|one| *one == dark), "{:?}", seen.borrow());
    }
}

#[test]
fn a_saved_scrapbook_is_the_same() {
    let folder = Folder::new();
    fs::write(folder.settings(), "extras = dark-mode\n").unwrap();
    let app = folder.start();
    {
        let page = &mut app.borrow_mut().editor.page;
        // A scrapbook can keep no plain colour as an object.
        *page = Page::new(Size::new(8.0, 8.0));
        page.set_background(Rgba { r: 250, g: 240, b: 200, a: 255 }, None, true);
        let text = ItemKind::Text(TextItem::new("Summer", "Ubuntu", 36.0));
        page.add(text, Placement::new(1.0, 1.0, 4.0, 1.0));
    }
    let mut h = harness(&app);
    let saved = || app.borrow().editor.as_project().save_in(&folder.0).unwrap().to_bytes();
    let light = saved();
    pick(&mut h);
    looks_dark(&h);
    assert!(saved() == light);
}

#[test]
fn words_are_easy_to_read_on_the_background() {
    for set in [colours::LIGHT, colours::DARK] {
        assert!(contrast(set.words, set.window) >= 4.5, "{set:?}");
    }
}

/// Pictures to look at: `target/tmp/dark-mode-shots`.
#[test]
fn the_page_keeps_its_colours() {
    let made = std::panic::catch_unwind(|| {
        egui_kittest::wgpu::create_render_state(
            egui_kittest::wgpu::default_wgpu_setup(),
            egui_wgpu::RendererOptions::PREDICTABLE,
        )
    });
    let Ok(made) = made else {
        assert!(std::env::var_os("OPENSCRAP_REQUIRE_GPU").is_none(), "no wgpu adapter");
        eprintln!("skipped: no wgpu adapter on this machine");
        return;
    };
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("dark-mode-shots");
    fs::create_dir_all(&dir).unwrap();
    let folder = Folder::new();
    fs::write(folder.settings(), "extras = dark-mode\n").unwrap();
    let app = folder.start();
    app.borrow_mut().editor.attach_gpu(&made).unwrap();
    let mut h = Harness::builder()
        .with_size(vec2(1000.0, 720.0))
        .renderer(egui_kittest::wgpu::WgpuTestRenderer::from_render_state(made))
        .build_ui(|ui| app.borrow_mut().ui(ui));
    h.run();
    let shot = |h: &mut Harness<'_>, name: &str| -> RgbaImage {
        let shot = h.render().unwrap();
        shot.save(dir.join(name)).unwrap();
        shot
    };
    let light = shot(&mut h, "light.png");
    open_view(&mut h);
    let row = h.get_by_role_and_label(Role::MenuItem, NAME).rect();
    let menu = shot(&mut h, "menu.png");
    let edge = menu.get_pixel(row.left() as u32 + 1, row.center().y as u32);
    assert_eq!(edge.0, ACCENT, "it is marked as an extra");
    h.get_by_role_and_label(Role::MenuItem, NAME).click();
    h.run();
    h.remove_cursor();
    h.run();
    let dark = shot(&mut h, "dark.png");
    open_view(&mut h);
    shot(&mut h, "dark-menu.png");

    assert_ne!(light, dark);
    let place = {
        let editor = &app.borrow().editor;
        Rect::from_min_max(editor.to_screen((0.0, 0.0)), editor.to_screen((8.0, 8.0)))
    };
    for y in place.top().ceil() as u32..place.bottom() as u32 {
        for x in place.left().ceil() as u32..place.right() as u32 {
            assert_eq!(light.get_pixel(x, y), dark.get_pixel(x, y), "at {x}, {y}");
        }
    }
}
