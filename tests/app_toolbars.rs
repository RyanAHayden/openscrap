//! The app window's toolbars: every button in the original's order by its tooltip, what the
//! buttons do, and showing and hiding each toolbar.

use std::cell::RefCell;

use egui::accesskit::Toggled;
use egui::{Key, Rect, Role, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use openscrap::app::App;
use openscrap::app::status_bar::IDLE;
use openscrap::app::toolbars::{ALIGN as ALIGN_TOOLS, COMMON as COMMON_TOOLS, STANDARD, Tool};
use openscrap::features::Extras;
use openscrap::model::{ItemKind, TextKind};

/// The original's toolbars (research/ui-inventory.md, section 3), left to right, by tooltip.
const STANDARD_TIPS: [&str; 10] = [
    "New",
    "Open",
    "Save",
    "Publish",
    "Undo",
    "Redo",
    "Bring To Front",
    "Bring Forward",
    "Send Backward",
    "Send To Back",
];
const COMMON_TIPS: [&str; 12] = [
    "Add a Photo to the page",
    "Add an Embellishment to the page",
    "Add a Paper Scrap to the page",
    "Add a Caption to the page",
    "Add Ribbon Text to the page",
    "Add Journal Text to the page",
    "View the selected object's properties",
    "Erase portions of the selected object's image",
    "Add Page",
    "Remove Page",
    "Page Settings",
    "Help",
];
const ALIGN_TIPS: [&str; 12] = [
    "Align Left",
    "Align Center Horizontal",
    "Align Right",
    "Align Top",
    "Align Center Vertical",
    "Align Bottom",
    "Distribute Vertical",
    "Distribute Horizontal",
    "Make Same Width",
    "Make Same Height",
    "Make Same Size",
    "To Page",
];

fn blank() -> RefCell<App> {
    RefCell::new(App::blank(Extras::none()))
}

fn harness(app: &RefCell<App>, width: f32) -> Harness<'_> {
    let mut h =
        Harness::builder().with_size(vec2(width, 640.0)).build_ui(|ui| app.borrow_mut().ui(ui));
    h.run();
    h
}

/// The toolbar buttons on screen, left to right and row by row: name and place. The menu bar's
/// titles are buttons too, above them.
fn buttons(h: &Harness<'_>) -> Vec<(String, Rect)> {
    let mut found: Vec<(String, Rect)> = h
        .query_all_by_role(Role::Button)
        .map(|b| (b.accesskit_node().label().unwrap_or_default().to_string(), b.rect()))
        .filter(|(_, rect)| rect.width() == 30.0 && rect.height() == 30.0)
        .collect();
    found.sort_by(|a, b| (a.1.top(), a.1.left()).partial_cmp(&(b.1.top(), b.1.left())).unwrap());
    found
}

fn names(h: &Harness<'_>) -> Vec<String> {
    buttons(h).into_iter().map(|b| b.0).collect()
}

fn place(h: &Harness<'_>, tip: &str) -> Rect {
    buttons(h).into_iter().find(|b| b.0 == tip).unwrap_or_else(|| panic!("no button {tip}")).1
}

fn right_click(h: &mut Harness<'_>, at: egui::Pos2) {
    h.hover_at(at);
    h.run();
    for pressed in [true, false] {
        h.event(egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Secondary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        });
        h.run();
    }
}

/// The open menu's rows: name, tick (when it can have one) and whether it is lit.
fn rows(h: &Harness<'_>) -> Vec<(String, Option<bool>, bool)> {
    h.query_all_by_role(Role::MenuItem)
        .map(|row| {
            let node = row.accesskit_node();
            let ticked = node.toggled().map(|t| t == Toggled::True);
            (node.label().unwrap_or_default().to_string(), ticked, !node.is_disabled())
        })
        .collect()
}

fn pick(h: &mut Harness<'_>, item: &str) {
    h.get_by_role_and_label(Role::MenuItem, item).click();
    h.run();
}

#[test]
fn every_button_shows_its_tooltip_in_the_originals_order() {
    let app = blank();
    app.borrow_mut().toolbars.align = true;
    let mut h = harness(&app, 1000.0);
    let shown = buttons(&h);
    let wanted: Vec<&str> = [&STANDARD_TIPS[..], &COMMON_TIPS, &ALIGN_TIPS].concat();
    assert_eq!(names(&h), wanted);
    // Some tooltips say the same as the status bar, so look above it.
    let tooltip = |h: &Harness<'_>, tip: &str| {
        h.query_all_by_role_and_label(Role::Label, tip).any(|l| l.rect().bottom() < 600.0)
    };
    for (tip, at) in shown {
        assert!(!tooltip(&h, &tip), "{tip} shows too early");
        h.hover_at(at.center());
        h.run_steps(60);
        assert!(tooltip(&h, &tip), "{tip} has a tooltip");
    }
}

#[test]
fn the_status_bar_explains_the_button_under_the_pointer() {
    let app = blank();
    app.borrow_mut().toolbars.align = true;
    let mut h = harness(&app, 1000.0);
    // What the left end of the bar along the bottom says.
    let status = |h: &Harness<'_>| -> String {
        h.query_all_by_role(Role::Label)
            .filter(|l| l.rect().top() > 600.0)
            .min_by(|a, b| a.rect().left().total_cmp(&b.rect().left()))
            .and_then(|l| l.accesskit_node().value().map(|text| text.to_string()))
            .expect("the status bar")
    };
    assert_eq!(status(&h), IDLE);
    // Lit and greyed buttons, and Publish, which opens a list.
    for tool in [STANDARD, COMMON_TOOLS, ALIGN_TOOLS].concat() {
        if let Tool::Button(command, tip) | Tool::Menu(command, tip, _) = tool {
            let at = place(&h, tip).center();
            h.hover_at(at);
            h.run_steps(3);
            assert_eq!(status(&h), command.help, "on {tip}");
        }
    }
    h.hover_at(egui::pos2(500.0, 400.0));
    h.run_steps(3);
    assert_eq!(status(&h), IDLE, "off the toolbars");
}

#[test]
fn every_button_has_an_icon() {
    for tool in [STANDARD, COMMON_TOOLS, ALIGN_TOOLS].concat() {
        if let Tool::Button(command, tip) | Tool::Menu(command, tip, _) = tool {
            assert!(command.icon.is_some(), "{tip} has no icon");
        }
    }
}

#[test]
fn caption_ribbon_text_undo_and_redo_by_their_buttons() {
    let app = blank();
    let mut h = harness(&app, 1000.0);
    let kinds = || -> Vec<TextKind> {
        let app = app.borrow();
        let items = app.editor.page.items().iter();
        items
            .map(|item| match &item.kind {
                ItemKind::Text(text) => text.kind,
                other => panic!("{other:?}"),
            })
            .collect()
    };
    let lit = |h: &Harness<'_>, tip: &str| {
        !h.get_by_role_and_label(Role::Button, tip).accesskit_node().is_disabled()
    };
    assert!(!lit(&h, "Undo") && !lit(&h, "Redo") && !lit(&h, "Save"));

    h.get_by_role_and_label(Role::Button, "Add a Caption to the page").click();
    h.run();
    h.get_by_role_and_label(Role::Button, "Add Ribbon Text to the page").click();
    h.run();
    assert_eq!(kinds(), [TextKind::Caption, TextKind::Ribbon]);
    assert!(lit(&h, "Undo") && !lit(&h, "Redo") && lit(&h, "Save"));
    h.get_by_role_and_label(Role::Button, "Undo").click();
    h.run();
    assert_eq!(kinds(), [TextKind::Caption]);
    h.get_by_role_and_label(Role::Button, "Redo").click();
    h.run();
    assert_eq!(kinds(), [TextKind::Caption, TextKind::Ribbon]);
}

#[test]
fn publish_opens_its_list_by_button_and_by_key() {
    let app = blank();
    let mut h = harness(&app, 1000.0);
    let list = [
        "Print...",
        "Order Prints Online...",
        "Images...",
        "Movie...",
        "Slideshow...",
        "Photo CD...",
        "Slideshow CD...",
        "PDF...",
        "HTML...",
        "Screensaver...",
    ];
    let open = |h: &Harness<'_>| rows(h).into_iter().map(|r| r.0).collect::<Vec<_>>();
    h.get_by_role_and_label(Role::Button, "Publish").click();
    h.run();
    assert_eq!(open(&h), list);
    h.key_press(Key::Escape);
    h.run();
    assert!(open(&h).is_empty());
    h.key_press(Key::F7);
    h.run();
    assert_eq!(open(&h), list);
    h.key_press(Key::Escape);
    h.run();

    // The key works with the button hidden, with and without another toolbar shown.
    app.borrow_mut().toolbars.standard = false;
    for common in [true, false] {
        app.borrow_mut().toolbars.common = common;
        h.run();
        h.key_press(Key::F7);
        h.run();
        assert_eq!(open(&h), list, "Common shown: {common}");
        h.key_press(Key::F7);
        h.run();
        assert!(open(&h).is_empty(), "F7 closes it too");
    }
}

#[test]
fn align_is_off_until_turned_on_by_a_right_click() {
    let app = blank();
    let mut h = harness(&app, 1000.0);
    assert_eq!(names(&h), [&STANDARD_TIPS[..], &COMMON_TIPS].concat());
    // Right of the last button, on a lit button and on a greyed one: the same menu.
    let undo = place(&h, "Undo").center();
    let caption = place(&h, "Add a Caption to the page").center();
    let empty = place(&h, "Help").right_center() + vec2(80.0, 0.0);
    for at in [undo, caption, empty] {
        right_click(&mut h, at);
        let row = |name: &str, tick, lit| (name.to_string(), tick, lit);
        assert_eq!(
            rows(&h),
            [
                row("Standard", Some(true), true),
                row("Common", Some(true), true),
                row("Align", Some(false), true),
                row("Customize...", None, false),
            ]
        );
        h.key_press(Key::Escape);
        h.run();
        assert!(rows(&h).is_empty());
    }
    assert!(app.borrow().editor.page.items().is_empty(), "a right-click adds no caption");

    right_click(&mut h, empty);
    pick(&mut h, "Align");
    assert!(app.borrow().toolbars.align && rows(&h).is_empty());
    assert_eq!(names(&h), [&STANDARD_TIPS[..], &COMMON_TIPS, &ALIGN_TIPS].concat());
    let (new, left) = (place(&h, "New"), place(&h, "Align Left"));
    assert_eq!(left.left(), new.left());
    assert!(left.top() > new.bottom(), "a second row under Standard");

    right_click(&mut h, empty);
    pick(&mut h, "Standard");
    assert_eq!(names(&h), [&COMMON_TIPS[..], &ALIGN_TIPS].concat());
}

#[test]
fn view_toolbars_brings_back_a_hidden_toolbar() {
    let app = blank();
    app.borrow_mut().toolbars.standard = false;
    app.borrow_mut().toolbars.common = false;
    let mut h = harness(&app, 1000.0);
    assert!(buttons(&h).is_empty());
    h.get_by_role_and_label(Role::Button, "View").click();
    h.run();
    h.get_by_role_and_label(Role::MenuItem, "Toolbars").hover();
    h.run_steps(8);
    // Status Bar and Ruler, in the View menu beside this one, are ticked or not too.
    let toolbar = |name: &str| ["Standard", "Common", "Align"].contains(&name);
    let ticks: Vec<_> = rows(&h).into_iter().filter(|r| toolbar(&r.0)).collect();
    assert!(ticks.len() == 3 && ticks.iter().all(|r| r.1 == Some(false)), "{ticks:?}");
    pick(&mut h, "Common");
    assert_eq!(names(&h), COMMON_TIPS);
}

#[test]
fn common_goes_under_standard_in_a_narrow_window() {
    let app = blank();
    app.borrow_mut().toolbars.align = true;
    let h = harness(&app, 500.0);
    let tops = ["New", "Add a Photo to the page", "Align Left"].map(|tip| place(&h, tip).top());
    assert!(tops[0] < tops[1] && tops[1] < tops[2], "{tops:?}");
    let right = buttons(&h).iter().map(|b| b.1.right()).fold(0.0, f32::max);
    assert!(right <= 500.0, "every button is in the window: {right}");
}

/// Pictures to compare with the original's by eye: `target/tmp/toolbar-shots`.
#[test]
fn the_toolbars_are_drawn() {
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
            return;
        }
    };
    let app = blank();
    let mut h = Harness::builder()
        .with_size(vec2(900.0, 300.0))
        .renderer(egui_kittest::wgpu::WgpuTestRenderer::from_render_state(rs))
        .build_ui(|ui| app.borrow_mut().ui(ui));
    h.run();
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("toolbar-shots");
    std::fs::create_dir_all(&dir).unwrap();
    let shot = |h: &mut Harness<'_>, name: &str| {
        let picture = h.render().unwrap();
        picture.save(dir.join(format!("{name}.png"))).unwrap();
        picture
    };
    let start = shot(&mut h, "start");
    // The photo button's icon is in colour, the greyed Undo's is not.
    let coloured = |at: Rect| {
        (at.top() as u32..at.bottom() as u32).any(|y| {
            (at.left() as u32..at.right() as u32).any(|x| {
                let p = start.get_pixel(x, y).0;
                p[0].abs_diff(p[1]).max(p[1].abs_diff(p[2])) > 20
            })
        })
    };
    assert!(coloured(place(&h, "Add a Caption to the page")) && !coloured(place(&h, "Undo")));

    h.hover_at(place(&h, "Add a Caption to the page").center());
    h.run_steps(60);
    shot(&mut h, "tooltip");
    app.borrow_mut().toolbars.align = true;
    for _ in 0..2 {
        app.borrow_mut().editor.add_caption();
    }
    app.borrow_mut().editor.undo();
    h.run();
    let empty = place(&h, "Help").right_center() + vec2(40.0, 0.0);
    right_click(&mut h, empty);
    assert_ne!(shot(&mut h, "align-and-menu"), start);
}
