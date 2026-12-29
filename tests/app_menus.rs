//! The app window's menus: every item in the original's order with its shortcut, and the commands
//! that work so far, by menu and by key.

use std::cell::RefCell;
use std::collections::HashSet;

use egui::{Key, Modifiers, Role, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use openscrap::app::commands::{Action, Command, Entry, MENUS, all};
use openscrap::app::{App, edit, icons, object, view};
use openscrap::editor::Editor;
use openscrap::features::Extras;
use openscrap::model::{ItemKind, TextKind};
use openscrap::project::Document;
use openscrap::project_model::ProjectPages;

/// The original's menus (research/ui-inventory.md, section 2), top to bottom: "-" is a line,
/// ">" opens a submenu, whose items follow indented. After "|" is the shortcut.
const FILE: &str = "\
New|Ctrl+N
Open...|Ctrl+O
Save|Ctrl+S
Save As...
-
>Publish To
  Print...
  -
  Images...
  -
  PDF...
  HTML...
-
Print Setup...
Print Preview
Print...
-
Export Template...
Import Template...
-
Exit|Ctrl+Q";
const EDIT: &str = "\
Undo|Ctrl+Z
Redo|Ctrl+Y
-
Cut|Ctrl+X
Copy|Ctrl+C
Paste|Ctrl+V
Delete|Del
-
>Select
  All|Ctrl+A
  Deselect|Ctrl+Shift+A
  Inverse
  -
  Next Object Below|Tab
  Next Object Above|Shift+Tab
>Arrange
  Bring to Front|Ctrl+Shift+Up Arrow
  Bring Forward|Ctrl+Up Arrow
  Send Backward|Ctrl+Down Arrow
  Send to Back|Ctrl+Shift+Down Arrow
-
Group|Ctrl+G
Ungroup|Ctrl+Shift+G
-
Lock|Ctrl+L
Unlock All|Ctrl+Shift+L
-
Pin|Ctrl+P
Unpin|Ctrl+Shift+P
-
Preferences...";
const ALIGN: &str = "\
Left|Ctrl+Alt+1
Center Horizontal|Ctrl+Alt+2
Right|Ctrl+Alt+3
-
Top|Ctrl+Alt+4
Center Vertical|Ctrl+Alt+5
Bottom|Ctrl+Alt+6
-
Distribute Vertical|Ctrl+Alt+7
Distribute Horizontal|Ctrl+Alt+8
-
Make Same Width
Make Same Height
Make Same Size
-
To Page|Ctrl+Alt+9";
const PAGE: &str = "\
Add|Ins
Remove|Ctrl+Del
Rename...
-
Import...
Duplicate|Ctrl+Shift+D
Organize...
Save As Image...
-
Settings...";
const OBJECT: &str = "\
Photo|Ctrl+1
Embellishment|Ctrl+2
Paper Scrap|Ctrl+3
-
Caption|Ctrl+4
Ribbon Text|Ctrl+5
Journal Text|Ctrl+6
-
Properties|Ctrl+Enter";
const EFFECTS: &str = "\
Red Eye Removal...
Remove Scratches
Eraser|E
-
Flip Horizontal
Flip Vertical
-
Adjust Color
Grayscale
Sepia
-
Blur
Sharpen
-
Crackle
Emboss
Gauze
Mosaic
Oil Painting
Solarize
Watercolor
-
Advanced...";
const VIEW: &str = "\
Zoom In
Zoom Out
>Zoom Level
  Fit All|Ctrl+0
  10%
  20%
  25%
  50%
  75%
  100%
  150%
  200%
  300%
  400%
-
>Toolbars
  Standard
  Common
  Align
Status Bar
Ruler
Reset Menu|Ctrl+Alt+R
-
Previous Page|Page Up
Next Page|Page Down";
/// The help and About items name openscrap where the original's name itself. The original's
/// Ordering Information, Buy Online and Check for Update... are left out (F63), and its User's
/// Guide (C6b). File > Publish To has no Movie, Slideshow, Photo CD, Slideshow CD or Screensaver
/// (C6b). Email..., Order Prints Online..., Home Page and Online Community are left out too (C8).
const HELP: &str = "\
openscrap Help|F1
-
About openscrap|F12";
const EXPECTED: [(&str, &str); 8] = [
    ("File", FILE),
    ("Edit", EDIT),
    ("Align", ALIGN),
    ("Page", PAGE),
    ("Object", OBJECT),
    ("Effects", EFFECTS),
    ("View", VIEW),
    ("Help", HELP),
];

/// An app on an empty page.
fn blank() -> RefCell<App> {
    RefCell::new(App::blank(Extras::none()))
}

/// An app on a project of two pages, the fixture's page twice.
fn two_pages() -> RefCell<App> {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/project/blank.sbm");
    let mut pages = ProjectPages::load(&Document::read(path.as_ref()).unwrap());
    pages.pages.push(pages.pages[0].clone());
    RefCell::new(App::new(Editor::from_project(pages, None, Extras::none()).unwrap()))
}

fn harness(app: &RefCell<App>) -> Harness<'_> {
    let mut h =
        Harness::builder().with_size(vec2(900.0, 640.0)).build_ui(|ui| app.borrow_mut().ui(ui));
    h.run();
    h
}

/// A menu's title in the menu bar ("Page" and "Align" are also names elsewhere). The Help toolbar
/// button has a menu's name too: the menu bar is above it.
fn open_menu(h: &mut Harness<'_>, name: &str) {
    let named = h.query_all_by_role_and_label(Role::Button, name);
    named.min_by(|a, b| a.rect().top().total_cmp(&b.rect().top())).unwrap().click();
    h.run();
}

fn pick(h: &mut Harness<'_>, menu: &str, item: &str) {
    open_menu(h, menu);
    h.get_by_role_and_label(Role::MenuItem, item).click();
    h.run();
}

/// The menu rows on screen, as "name|shortcut", each with its place and whether it is lit.
fn rows(h: &Harness<'_>) -> Vec<(String, egui::Rect, bool)> {
    h.query_all_by_role(Role::MenuItem)
        .map(|row| {
            let node = row.accesskit_node();
            let name = node.label().unwrap_or_default().to_string();
            let text = match node.data().keyboard_shortcut() {
                Some(shortcut) => format!("{name}|{shortcut}"),
                None => name,
            };
            (text, row.rect(), !node.is_disabled())
        })
        .collect()
}

/// These rows stand under each other in this order, a line's gap wherever one is expected.
fn assert_rows(rows: &[(String, egui::Rect, bool)], expected: &[&str], menu: &str) {
    let names: Vec<&str> = rows.iter().map(|r| r.0.as_str()).collect();
    let wanted: Vec<&str> =
        expected.iter().filter(|e| **e != "-").map(|e| e.trim_start_matches('>')).collect();
    assert_eq!(names, wanted, "{menu}");
    let mut above: Option<egui::Rect> = None;
    let mut line = false;
    let mut left = rows.iter();
    for entry in expected {
        if *entry == "-" {
            line = true;
            continue;
        }
        let (name, rect, _) = left.next().unwrap();
        if let Some(above) = above {
            let gap = rect.top() - above.bottom();
            assert_eq!(gap > 4.0, line, "{menu}: {name} is {gap} under the row above it");
            assert!(gap >= 0.0, "{menu}: {name} is out of order");
        }
        above = Some(*rect);
        line = false;
    }
}

#[test]
fn every_menu_shows_the_originals_items_in_order_with_their_shortcuts() {
    let app = blank();
    let mut h = harness(&app);
    for (menu, text) in EXPECTED {
        open_menu(&mut h, menu);
        let top: Vec<&str> = text.lines().filter(|l| !l.starts_with(' ')).collect();
        assert_rows(&rows(&h), &top, menu);

        // Each submenu opens beside its row.
        let lines: Vec<&str> = text.lines().collect();
        for (at, line) in lines.iter().enumerate() {
            let Some(name) = line.strip_prefix('>') else { continue };
            let inside: Vec<&str> = lines[at + 1..]
                .iter()
                .take_while(|l| l.starts_with(' '))
                .map(|l| l.trim_start())
                .collect();
            h.get_by_role_and_label(Role::MenuItem, name).hover();
            // The pointer may rest between two rows on its way: give the menu time to change.
            h.run_steps(8);
            let edge = h.get_by_role_and_label(Role::MenuItem, name).rect().right();
            let beside: Vec<_> = rows(&h).into_iter().filter(|r| r.1.left() >= edge).collect();
            assert_rows(&beside, &inside, &format!("{menu} > {name}"));
        }
        h.key_press(Key::Escape);
        h.run();
        h.key_press(Key::Escape);
        h.run();
        assert!(rows(&h).is_empty(), "{menu} closes");
    }
}

#[test]
fn only_the_commands_built_so_far_are_ever_lit() {
    let app = two_pages();
    app.borrow_mut().editor.add_caption();
    app.borrow_mut().editor.add_caption();
    app.borrow_mut().editor.undo();
    let app = app.borrow();
    let lit: Vec<&str> = all().iter().filter(|c| c.enabled(&app)).map(|c| c.name).collect();
    let mut built = vec!["New", "Open...", "Save", "Save As..."];
    built.extend(["Print...", "Images...", "PDF...", "HTML..."]);
    built.extend(["Print Setup...", "Print Preview", "Print..."]);
    built.extend(["Export Template...", "Import Template...", "Exit"]);
    built.extend(["Undo", "Redo", "All", "Inverse", "Next Object Below", "Next Object Above"]);
    built.extend(["Unlock All", "Preferences..."]);
    built.push("To Page");
    built.extend(["Add", "Remove", "Rename...", "Import...", "Duplicate", "Organize..."]);
    built.extend(["Save As Image...", "Settings..."]);
    built.extend(["Photo", "Embellishment", "Paper Scrap", "Caption", "Ribbon Text"]);
    built.push("Journal Text");
    built.extend(["Zoom In", "Zoom Out", "Fit All"]);
    built.extend(["10%", "20%", "25%", "50%", "75%", "100%", "150%", "200%", "300%", "400%"]);
    built.extend(["Standard", "Common", "Align"]);
    built.extend(["Status Bar", "Ruler", "Previous Page", "Next Page"]);
    built.extend(["openscrap Help", "About openscrap"]);
    assert_eq!(lit, built);
}

#[test]
fn a_greyed_item_does_nothing_and_leaves_the_menu_open() {
    let app = blank();
    let mut h = harness(&app);
    open_menu(&mut h, "Edit");
    let built = ["Select", "Arrange", "Unlock All", "Preferences"];
    let lit = |name: &str| built.iter().any(|n| name.starts_with(n));
    assert!(rows(&h).iter().all(|r| r.2 == lit(r.0.as_str())));
    h.get_by_role_and_label(Role::MenuItem, "Undo").click();
    h.run();
    assert_eq!(rows(&h).len(), 15, "still open");
}

/// OK in the window that a new text opens.
fn ok(h: &mut Harness<'_>) {
    h.get_by_role_and_label(Role::Button, "OK").click();
    h.run();
}

#[test]
fn undo_and_redo_by_menu_and_by_key() {
    let app = blank();
    let mut h = harness(&app);
    let items = || app.borrow().editor.page.items().len();

    pick(&mut h, "Object", "Caption");
    assert!(rows(&h).is_empty(), "picking an item closes the menu");
    ok(&mut h);
    assert_eq!(items(), 1);
    pick(&mut h, "Edit", "Undo add caption");
    assert_eq!(items(), 0);
    pick(&mut h, "Edit", "Redo add caption");
    assert_eq!(items(), 1);

    h.key_press_modifiers(Modifiers::COMMAND, Key::Z);
    h.run();
    assert_eq!(items(), 0);
    h.key_press_modifiers(Modifiers::COMMAND, Key::Y);
    h.run();
    assert_eq!(items(), 1);
    h.key_press_modifiers(Modifiers::COMMAND, Key::Z);
    h.run();
    h.key_press_modifiers(Modifiers::COMMAND | Modifiers::SHIFT, Key::Z);
    h.run();
    assert_eq!(items(), 1, "Ctrl+Shift+Z also redoes");
}

#[test]
fn the_edit_menu_names_the_step_to_undo_or_redo() {
    let app = blank();
    let mut h = harness(&app);
    // The first two rows of the Edit menu, without their shortcuts.
    let steps = |h: &mut Harness<'_>| {
        open_menu(h, "Edit");
        let names = rows(h).into_iter().take(2).map(|r| r.0.split('|').next().unwrap().to_string());
        let names: Vec<String> = names.collect();
        h.key_press(Key::Escape);
        h.run();
        names
    };
    assert_eq!(steps(&mut h), ["Undo", "Redo"], "nothing to name");

    app.borrow_mut().editor.add_caption();
    app.borrow_mut().editor.add_caption();
    h.run();
    assert_eq!(steps(&mut h), ["Undo add caption", "Redo"]);

    // Drag the caption by its middle.
    let from = {
        let editor = &app.borrow().editor;
        let place = editor.page.placement(editor.selected.unwrap()).unwrap();
        editor.to_screen((place.x + place.size.width / 2.0, place.y + place.size.height / 2.0))
    };
    let drag = |h: &mut Harness<'_>, from: egui::Pos2| {
        h.drag_at(from);
        h.run();
        h.hover_at(from + vec2(40.0, 60.0));
        h.run();
        h.drop_at(from + vec2(40.0, 60.0));
        h.run();
    };
    drag(&mut h, from);
    assert_eq!(steps(&mut h), ["Undo object move", "Redo"]);

    pick(&mut h, "Edit", "Undo object move");
    assert_eq!(steps(&mut h), ["Undo add caption", "Redo object move"]);
    pick(&mut h, "Edit", "Redo object move");

    let corner = || app.borrow().editor.handles()[2].1;
    drag(&mut h, corner());
    assert_eq!(steps(&mut h), ["Undo object resize", "Redo"]);
    drag(&mut h, corner() + vec2(8.0, 8.0));
    assert_eq!(steps(&mut h), ["Undo object rotate", "Redo"]);

    h.key_press_modifiers(Modifiers::COMMAND, Key::A);
    h.run();
    pick(&mut h, "Edit", "Group");
    assert_eq!(steps(&mut h), ["Undo group objects", "Redo"]);
    pick(&mut h, "Edit", "Pin");
    assert_eq!(steps(&mut h), ["Undo pin object(s)", "Redo"]);
    pick(&mut h, "Edit", "Cut");
    assert_eq!(steps(&mut h), ["Undo cut object(s)", "Redo"]);
    pick(&mut h, "Edit", "Paste");
    assert_eq!(steps(&mut h), ["Undo paste object(s)", "Redo"]);
    pick(&mut h, "Edit", "Lock");
    assert_eq!(steps(&mut h), ["Undo lock object(s)", "Redo"]);
    pick(&mut h, "Edit", "Unlock All");
    assert_eq!(steps(&mut h), ["Undo unlock object(s)", "Redo"]);
    h.key_press_modifiers(Modifiers::COMMAND, Key::A);
    h.run();
    pick(&mut h, "Edit", "Delete");
    assert_eq!(steps(&mut h), ["Undo delete object(s)", "Redo"]);
    pick(&mut h, "Edit", "Undo delete object(s)");
    assert_eq!(steps(&mut h), ["Undo unlock object(s)", "Redo delete object(s)"]);

    pick(&mut h, "Page", "Duplicate");
    assert_eq!(steps(&mut h), ["Undo duplicate page", "Redo"]);
    pick(&mut h, "Edit", "Undo duplicate page");
    assert_eq!(steps(&mut h), ["Undo unlock object(s)", "Redo duplicate page"]);
}

#[test]
fn each_kind_of_text_by_menu_and_by_key() {
    let app = blank();
    let mut h = harness(&app);
    for name in ["Caption", "Ribbon Text", "Journal Text"] {
        pick(&mut h, "Object", name);
        ok(&mut h);
    }
    for key in [Key::Num4, Key::Num5, Key::Num6] {
        h.key_press_modifiers(Modifiers::COMMAND, key);
        h.run();
        ok(&mut h);
    }
    // Ctrl+Alt+4 is Align > Top, not Caption.
    h.key_press_modifiers(Modifiers::COMMAND | Modifiers::ALT, Key::Num4);
    h.run();
    let app = app.borrow();
    let kinds: Vec<TextKind> = app
        .editor
        .page
        .items()
        .iter()
        .map(|item| match &item.kind {
            ItemKind::Text(text) => text.kind,
            other => panic!("{other:?}"),
        })
        .collect();
    use TextKind::{Caption, Journal, Ribbon};
    assert_eq!(kinds, [Caption, Ribbon, Journal, Caption, Ribbon, Journal]);
}

#[test]
fn previous_and_next_page_by_menu_and_by_key() {
    let app = two_pages();
    let mut h = harness(&app);
    let shown = || app.borrow().editor.page_index();
    pick(&mut h, "View", "Next Page");
    assert_eq!(shown(), 1);
    pick(&mut h, "View", "Previous Page");
    assert_eq!(shown(), 0);
    h.key_press(Key::PageDown);
    h.run();
    assert_eq!(shown(), 1);
    h.key_press(Key::PageUp);
    h.run();
    assert_eq!(shown(), 0);
    assert!(!view::NEXT_PAGE.enabled(&blank().borrow()), "greyed on a one-page project");
}

#[test]
fn the_table_describes_every_command_once() {
    let mut keys = HashSet::new();
    let mut seen: Vec<*const Command> = Vec::new();
    for command in all() {
        assert!(!command.help.is_empty(), "{} has no help", command.name);
        if seen.contains(&std::ptr::from_ref(command)) {
            continue; // Print is in two menus.
        }
        seen.push(command);
        for key in [command.shortcut, command.also].into_iter().flatten() {
            assert!(keys.insert(key), "{} shares {key:?}", command.name);
        }
    }
    assert!(MENUS.iter().all(|m| !matches!(m.entries.last(), Some(Entry::Line))));
}

/// The Customize window lists the menus' commands, so they are gone from it too.
#[test]
fn no_menu_has_a_command_that_can_never_be_used() {
    for command in all() {
        assert!(!matches!(command.action, Action::NotBuilt), "{} does nothing", command.name);
        for gone in ["Email...", "Order Prints Online...", "Home Page", "Online Community"] {
            assert_ne!(command.name, gone);
        }
    }
}

#[test]
fn a_command_on_the_app_runs_only_while_it_is_lit() {
    static TWICE: Command = Command::new("Twice", "Add two captions").on_app(
        |app| {
            app.editor.add_caption();
            app.editor.add_caption();
        },
        |app| app.editor.page.items().is_empty(),
    );
    let mut app = App::blank(Extras::none());
    assert!(TWICE.run(&mut app) && !TWICE.run(&mut app));
    assert_eq!(app.editor.page.items().len(), 2);
    assert!(edit::UNDO.run(&mut app) && object::CAPTION.run(&mut app));
    static NOT_BUILT: Command = Command::new("Nothing", "Do nothing");
    assert!(matches!(NOT_BUILT.action, Action::NotBuilt) && !NOT_BUILT.run(&mut app));
}

/// Runs `ui` with a renderer of its own, or `None` when this machine has no GPU. Set
/// `OPENSCRAP_REQUIRE_GPU=1` to make that a failure instead of a skip.
fn drawn<'a>(size: egui::Vec2, ui: impl FnMut(&mut egui::Ui) + 'a) -> Option<Harness<'a>> {
    let made = std::panic::catch_unwind(|| {
        egui_kittest::wgpu::create_render_state(
            egui_kittest::wgpu::default_wgpu_setup(),
            egui_wgpu::RendererOptions::PREDICTABLE,
        )
    });
    let rs = match made {
        Ok(rs) => rs,
        Err(e) if std::env::var_os("OPENSCRAP_REQUIRE_GPU").is_some() => {
            std::panic::resume_unwind(e)
        }
        Err(_) => {
            eprintln!("skipped: no wgpu adapter on this machine");
            return None;
        }
    };
    let renderer = egui_kittest::wgpu::WgpuTestRenderer::from_render_state(rs);
    let mut h = Harness::builder().with_size(size).renderer(renderer).build_ui(ui);
    h.run();
    Some(h)
}

/// Save a picture under the tests' temp folder, to compare with the original's by eye.
fn shot(h: &mut Harness<'_>, name: &str) -> image::RgbaImage {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("menu-shots");
    std::fs::create_dir_all(&dir).unwrap();
    let picture = h.render().unwrap();
    picture.save(dir.join(format!("{name}.png"))).unwrap();
    picture
}

#[test]
fn every_menu_is_drawn() {
    let app = two_pages();
    let Some(mut h) = drawn(vec2(700.0, 480.0), |ui| app.borrow_mut().ui(ui)) else { return };
    let closed = shot(&mut h, "closed");
    for menu in &MENUS {
        open_menu(&mut h, menu.name);
        for entry in menu.entries {
            if let Entry::Menu(name, _) = entry {
                h.get_by_role_and_label(Role::MenuItem, name).hover();
                h.run_steps(8);
                shot(&mut h, &format!("{}-{name}", menu.name));
            }
        }
        assert_ne!(shot(&mut h, menu.name), closed, "{} is drawn", menu.name);
        h.key_press(Key::Escape);
        h.run();
        h.key_press(Key::Escape);
        h.run();
    }
    // With long names of steps, which the menu is made wide enough for.
    app.borrow_mut().editor.add_caption();
    app.borrow_mut().editor.bring_to_front();
    app.borrow_mut().editor.delete();
    app.borrow_mut().editor.undo();
    h.run();
    open_menu(&mut h, "Edit");
    assert_ne!(shot(&mut h, "Edit-steps"), closed);
}

#[test]
fn every_icon_is_drawn_in_colour_when_lit_and_in_grey_when_not() {
    const SIDE: f32 = 32.0;
    let icons: Vec<_> = all().iter().filter_map(|c| c.icon).collect();
    // Two rows of squares: lit above, greyed below, each with its place on the picture.
    let place = |at: usize, enabled: bool| {
        let corner = vec2(at as f32 * 40.0, if enabled { 0.0 } else { 40.0 });
        egui::Rect::from_min_size(egui::pos2(12.0, 12.0) + corner, vec2(SIDE, SIDE))
    };
    let wide = 40.0 * icons.len() as f32 + 24.0;
    let sheet = |ui: &mut egui::Ui| {
        ui.painter().rect_filled(ui.max_rect(), 0.0, egui::Color32::from_gray(245));
        for (at, icon) in icons.iter().enumerate() {
            icons::draw(ui.painter(), place(at, true), *icon, true);
            icons::draw(ui.painter(), place(at, false), *icon, false);
        }
    };
    let Some(mut h) = drawn(vec2(wide, 100.0), sheet) else { return };
    let picture = shot(&mut h, "icons");
    for at in 0..icons.len() {
        let pixels = |enabled| {
            let from = place(at, enabled).min;
            let picture = &picture;
            (0..SIDE as u32).flat_map(move |y| {
                (0..SIDE as u32)
                    .map(move |x| picture.get_pixel(from.x as u32 + x, from.y as u32 + y))
            })
        };
        let coloured = |p: &image::Rgba<u8>| p[0].abs_diff(p[1]).max(p[1].abs_diff(p[2])) > 20;
        assert!(pixels(true).any(coloured), "icon {at} is drawn in colour");
        assert!(!pixels(false).any(coloured), "icon {at} is drawn in grey");
        assert!(pixels(false).any(|p| p[0] < 220), "greyed icon {at} shows");
    }
}
