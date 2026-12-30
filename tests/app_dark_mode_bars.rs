//! The colours of the menus, the toolbars, the status bar, the rulers and the plain windows'
//! frame: dark with light words in Dark Mode, and else the ones they always had. What was
//! decided is in research/ui-colours.md, "Dark mode".

use std::cell::RefCell;
use std::fs;
use std::path::{Path, PathBuf};

use egui::epaint::{ClippedShape, TextShape};
use egui::{Color32, Pos2, Rect, Role, Shape, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use openscrap::app::toolbars::{CUSTOMIZE, Tool};
use openscrap::app::{App, colours, commands, customize, edit, preferences, view};
use openscrap::features::Extras;

const BLACK: Color32 = Color32::BLACK;
const WHITE: Color32 = Color32::WHITE;
const BLUE: Color32 = Color32::from_rgb(48, 150, 250);
/// The greys of the light look.
const FACE: Color32 = Color32::from_gray(245);
const GREYED: Color32 = Color32::from_gray(120);
const SIZE: egui::Vec2 = vec2(1100.0, 760.0);

/// The app as it starts with Dark Mode ticked or not, a caption selected and the rulers shown.
fn app(dark: bool) -> RefCell<App> {
    let name = format!("openscrap-dark-mode-bars-{}-{dark}", std::process::id());
    let folder: PathBuf = std::env::temp_dir().join(name);
    fs::create_dir_all(&folder).unwrap();
    let file = folder.join("settings");
    let ticked = if dark { "dark mode = yes\n" } else { "" };
    // And a menu of one's own.
    let own = "menus = menu File, menu Edit, menu Align, menu Page, menu Object, menu Effects, \
               menu View, menu Own, menu Help\nmenu Own = Edit > Cut\n";
    fs::write(&file, format!("extras = dark-mode\n{ticked}{own}")).unwrap();
    let mut app = App::blank(Extras::from_file_and_env(Some(&file), None));
    app.settings = Some(file);
    assert_eq!(preferences::load(&mut app), Vec::<String>::new());
    assert_eq!(customize::load(&mut app), Vec::<String>::new());
    // Nothing is to be kept from here on.
    app.settings = None;
    fs::remove_dir_all(&folder).unwrap();
    app.rulers = true;
    app.editor.add_caption();
    // A button with no icon, on a toolbar of one's own.
    app.toolbars.add("Mine");
    app.toolbars.place(3, 0, Tool::for_command(&view::ZOOM_IN));
    RefCell::new(app)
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

/// Words on screen: what they say, where, in which colour and on which. `faded`: how much of them
/// shows, less than 1 for what cannot be used now.
#[derive(Debug, Clone)]
struct Words {
    text: String,
    at: Pos2,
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
        let face = all[..index].iter().rev().find_map(|(shape, clip)| match shape {
            Shape::Rect(one)
                if one.fill.is_opaque() && one.rect.contains(at) && clip.contains(at) =>
            {
                Some(one.fill)
            }
            _ => None,
        });
        let face = face.expect("there is something behind all words");
        let (text_shown, faded) = (text.galley.text().to_string(), text.opacity_factor);
        found.push(Words { text: text_shown, at, ink: ink(text), face, faded });
    }
    found
}

fn light(c: Color32) -> f32 {
    let [r, g, b, _] = egui::Rgba::from(c).to_array();
    0.2126 * r + 0.7152 * g + 0.0722 * b
}

fn contrast(one: Color32, other: Color32) -> f32 {
    let (one, other) = (light(one) + 0.05, light(other) + 0.05);
    one.max(other) / one.min(other)
}

/// One look of the app on its way through all the parts.
struct Tour<'a> {
    h: Harness<'a>,
    dark: bool,
    /// Whether pictures can be drawn here.
    shots: Option<PathBuf>,
}

impl Tour<'_> {
    /// Take a picture. Then all words in this area are light on dark when that is the look, and
    /// these have these colours when it is not.
    fn see(&mut self, name: &str, area: Rect, wanted: &[(&str, Color32, Color32)]) {
        if let Some(dir) = &self.shots {
            let look = if self.dark { "dark" } else { "light" };
            let picture = self.h.render().unwrap();
            picture.save(dir.join(format!("{name}-{look}.png"))).unwrap();
        }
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

    /// The menu bar's title with this name.
    fn title(&self, name: &str) -> Rect {
        let named = self.h.query_all_by_role_and_label(Role::Button, name);
        named.map(|b| b.rect()).min_by(|a, b| a.top().total_cmp(&b.top())).expect(name)
    }

    fn row(&self, name: &str) -> Rect {
        self.h.get_by_role_and_label(Role::MenuItem, name).rect()
    }

    /// Where the open menus' rows are.
    fn rows(&self) -> Rect {
        let rows = self.h.query_all_by_role(Role::MenuItem);
        rows.fold(Rect::NOTHING, |all, row| all.union(row.rect()))
    }

    fn hover(&mut self, at: Pos2) {
        self.h.hover_at(at);
        self.h.run();
        // Long enough for a tooltip and for the menu beside a row.
        self.h.run_steps(60);
    }

    fn click_at(&mut self, at: Pos2) {
        self.h.hover_at(at);
        self.h.run();
        self.h.drag_at(at);
        self.h.run();
        self.h.drop_at(at);
        self.h.run();
    }

    /// Drag from here to there, and do not let go.
    fn hold(&mut self, from: Pos2, to: Pos2) {
        self.h.hover_at(from);
        self.h.run();
        self.h.drag_at(from);
        self.h.run();
        for part in [0.3, 0.7, 1.0] {
            self.h.hover_at(from + (to - from) * part);
            self.h.run();
        }
    }

    fn close(&mut self) {
        for _ in 0..3 {
            self.h.key_press(egui::Key::Escape);
            self.h.run();
        }
    }

    /// The fill of the last box drawn that is just this place.
    fn fill_of(&self, place: Rect) -> Option<Color32> {
        let all = drawn(&self.h.output().shapes);
        all.iter().rev().find_map(|(shape, _)| match shape {
            Shape::Rect(one) if one.rect == place && one.fill.a() > 0 => Some(one.fill),
            _ => None,
        })
    }
}

/// Pictures to look at: `target/tmp/dark-mode-bars-shots`.
fn tour(dark: bool) {
    let made = std::panic::catch_unwind(|| {
        egui_kittest::wgpu::create_render_state(
            egui_kittest::wgpu::default_wgpu_setup(),
            egui_wgpu::RendererOptions::PREDICTABLE,
        )
    });
    let made = made.ok();
    assert!(made.is_some() || std::env::var_os("OPENSCRAP_REQUIRE_GPU").is_none(), "no adapter");
    let app = app(dark);
    let mut builder =
        Harness::builder().with_size(SIZE).with_max_steps(200).with_step_dt(1.0 / 60.0);
    let mut shots = None;
    if let Some(made) = made {
        app.borrow_mut().editor.attach_gpu(&made).unwrap();
        builder = builder.renderer(egui_kittest::wgpu::WgpuTestRenderer::from_render_state(made));
        let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("dark-mode-bars-shots");
        fs::create_dir_all(&dir).unwrap();
        shots = Some(dir);
    }
    let h = builder.build_ui(|ui| app.borrow_mut().ui(ui));
    let mut t = Tour { h, dark, shots };
    t.h.run();

    // The menu bar, the toolbars, the rulers and the status bar.
    let whole = t.h.ctx.content_rect();
    let stage = app.borrow().editor.stage();
    let above = whole.with_max_y(stage.top());
    let below = whole.with_min_y(whole.bottom() - openscrap::app::status_bar::HEIGHT);
    let bars = [("File", BLACK, WHITE), ("Help", BLACK, WHITE), ("Zoom In", BLACK, WHITE)];
    t.see("bars", above, &bars);
    t.see("rulers", above.with_min_y(stage.top() - 17.0), &[("0", BLACK, WHITE)]);
    t.see("ruler-down", whole.with_max_x(stage.left()).with_min_y(stage.top()), &[]);
    let help = openscrap::app::status_bar::IDLE;
    t.see("status-bar", below, &[(help, BLACK, FACE)]);
    let reach = if dark { colours::DARK } else { colours::LIGHT }.bars.reach;
    let all = drawn(&t.h.output().shapes);
    let bands = all.iter().filter(|(shape, _)| match shape {
        Shape::Rect(one) => one.fill == reach,
        _ => false,
    });
    assert_eq!(bands.count(), 2, "the caption's reach is on both rulers");

    // Buttons under the pointer, held down, and their tooltips.
    let new = t.h.query_all_by_role_and_label(Role::Button, "New").last().unwrap().rect();
    t.hover(new.center());
    assert_eq!(t.fill_of(new), Some(if dark { colours::DARK.window } else { WHITE }));
    let around = new.expand2(vec2(60.0, 60.0));
    let tip = [("New", BLACK, WHITE)];
    t.see("tooltip", around.with_min_y(new.top()), &tip);
    t.h.drag_at(new.center());
    t.h.run();
    let held = if dark { colours::DARK.bars.pressed } else { Color32::from_rgb(222, 238, 254) };
    assert_eq!(t.fill_of(new), Some(held));
    t.h.hover_at(whole.center());
    t.h.drop_at(whole.center());
    t.h.run();

    // Each menu, with a row under the pointer.
    for menu in &commands::MENUS {
        t.click_at(t.title(menu.name).center());
        t.see(&format!("menu-{}", menu.name), t.rows(), &[]);
        t.close();
    }
    t.click_at(t.title("Own").center());
    t.see("menu-Own", t.rows(), &[("Cut", BLACK, FACE)]);
    t.close();
    t.click_at(t.title("Edit").center());
    t.hover(t.row("Cut").center());
    let rows = [("Cut", BLACK, BLUE), ("Redo", GREYED, FACE), ("Select", BLACK, FACE)];
    t.see("menu-greyed", t.rows(), &rows);
    t.hover(t.row("Arrange").center());
    t.see("menu-beside", t.rows(), &[("Arrange", BLACK, BLUE)]);
    t.close();
    t.click_at(t.title("View").center());
    t.hover(t.row("Ruler").center());
    t.see("menu-ticks", t.rows(), &[("Ruler", BLACK, BLUE), ("Dark Mode", BLACK, FACE)]);
    t.close();

    // The list at a toolbar's end, and the one over the zoom.
    let ends = t.h.query_all_by_role_and_label(Role::Button, "Add or Remove Buttons");
    let end = ends.map(|end| end.rect()).min_by(|a, b| a.left().total_cmp(&b.left())).unwrap();
    t.click_at(end.center());
    t.hover(t.row("Standard").center());
    t.see("add-or-remove", t.rows(), &[("Standard", BLACK, BLUE), ("Reset Toolbar", BLACK, FACE)]);
    t.close();
    let zoom = openscrap::app::status_bar::cells(&app.borrow().editor).zoom;
    t.click_at(t.h.get_by_role_and_label(Role::Button, &zoom).rect().center());
    t.see("zoom-list", t.rows(), &[("Fit All", BLACK, FACE)]);
    t.close();

    // The menus while they are changed, and what is dragged.
    assert!(CUSTOMIZE.run(&mut app.borrow_mut()));
    t.h.run();
    t.click_at(t.title("Edit").center());
    t.see("changing", t.rows(), &[("Copy", BLACK, FACE)]);
    // A toolbar can have Arrange too, and draws it with nothing behind it. It cannot have Own.
    let to = t.title("Page").left_center() + vec2(3.0, 0.0);
    let carried = Rect::from_min_size(to + vec2(5.0, 5.0), vec2(80.0, 24.0));
    t.hold(t.row("Arrange").center(), to);
    t.see("dragging-a-command", carried, &[("Arrange", BLACK, FACE)]);
    t.h.drop_at(whole.center_bottom() - vec2(0.0, 100.0));
    t.h.run();
    let to = t.title("Help").left_center() + vec2(3.0, 0.0);
    let carried = Rect::from_min_size(to + vec2(5.0, 5.0), vec2(80.0, 24.0));
    t.hold(t.title("Own").center(), to);
    t.see("dragging-a-menu", carried, &[("Own", BLACK, WHITE)]);
    t.h.drop_at(to);
    t.h.run();
    app.borrow_mut().customize = Default::default();
    t.h.run();

    // A plain window: its title bar, and a button in it. The rest is the window's own.
    assert!(edit::PREFERENCES.run(&mut app.borrow_mut()));
    t.h.run();
    let ok = t.h.get_by_role_and_label(Role::Button, "OK").rect();
    t.see("window-button", ok, &[("OK", Color32::from_gray(60), Color32::from_gray(230))]);
    let title = words(&t.h, whole).into_iter().find(|one| one.text == "Preferences");
    let title = Rect::from_center_size(title.expect("it has a title").at, vec2(4.0, 4.0));
    t.see("window", title, &[("Preferences", BLACK, Color32::from_gray(225))]);
    let all = drawn(&t.h.output().shapes);
    let frame = all.iter().find_map(|(shape, _)| match shape {
        Shape::Rect(one) if one.rect.contains(ok.center()) && one.rect.width() < 1000.0 => {
            Some((one.fill, one.stroke.color))
        }
        _ => None,
    });
    let dark_frame = (colours::DARK.bars.face, colours::DARK.bars.window_edge);
    assert_eq!(frame, Some(if dark { dark_frame } else { (FACE, GREYED) }));
}

#[test]
fn the_bars_are_dark_with_light_words_in_dark_mode() {
    tour(true);
}

#[test]
fn the_bars_look_as_they_always_did_without_it() {
    tour(false);
}

/// Lines, edges and arrows too, which have no words on them.
#[test]
fn the_light_bars_have_the_colours_they_always_had() {
    let bars = colours::LIGHT.bars;
    let greys = [
        (bars.face, 245),
        (bars.line, 174),
        (bars.toolbar_edge, 189),
        (bars.greyed, 120),
        (bars.toolbar_arrow, 90),
        (bars.zoom_arrow, 100),
        (bars.window_edge, 120),
        (bars.title_bar, 225),
        (bars.field_edge, 160),
    ];
    for (index, (colour, grey)) in greys.into_iter().enumerate() {
        assert_eq!(colour, Color32::from_gray(grey), "grey {index}");
    }
    assert_eq!((bars.picked, bars.ring), (BLUE, BLUE));
    assert_eq!(bars.pressed, Color32::from_rgb(222, 238, 254));
    assert_eq!(bars.open_title, Color32::from_rgb(41, 121, 255));
    assert_eq!(bars.reach, Color32::from_rgb(239, 213, 226));
}
