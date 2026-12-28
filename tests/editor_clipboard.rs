//! Cut, Copy, Paste, Delete, Arrange and the arrow keys, by key and by menu, each with its Undo,
//! and what a pasted item saves. What is expected was seen in the original
//! (research/ui-inventory.md, "Cut, Copy, Paste, Delete, Arrange and the arrow keys").

use std::cell::RefCell;
use std::path::Path;

use egui::{Event, Key, Modifiers, OutputCommand, Role, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use openscrap::app::commands::Command;
use openscrap::app::{App, edit};
use openscrap::editor::Editor;
use openscrap::features::{Extra, Extras};
use openscrap::model::{ItemId, ItemKind, Page, Placement, Size, TextKind};
use openscrap::project::{Document, HexColour, Object, ObjectBody};
use openscrap::project_model::ProjectPages;

const NONE: Modifiers = Modifiers::NONE;
const SHIFT: Modifiers = Modifiers::SHIFT;
const CTRL: Modifiers = Modifiers::COMMAND;

/// One page pixel on a page of 200 pixels per inch, in inches.
const PIXEL: f64 = 1.0 / 200.0;

/// How a command is given.
#[derive(Debug, Clone, Copy, PartialEq)]
enum By {
    Key,
    Menu,
}

fn frame() -> ItemKind {
    ItemKind::Photo { source: String::new() }
}

/// The app on a lone page of four frames, A to D, bottom first.
fn four() -> (RefCell<App>, [ItemId; 4]) {
    let mut page = Page::new(Size::new(12.0, 12.0));
    let ids = [1.0, 4.0, 7.0, 9.5].map(|x| page.add(frame(), Placement::new(x, x, 2.0, 1.5)));
    (RefCell::new(App::new(Editor::new(page, Extras::none()))), ids)
}

fn fixture(name: &str) -> Document {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/project");
    Document::read(&folder.join(format!("{name}.sbm"))).unwrap()
}

/// A project of two pages: the fixture's paper scrap, photo and caption, and an empty page of half
/// the pixels per inch with another global shadow. The objects have properties of which the page
/// model shows nothing.
fn two_pages() -> Document {
    let mut document = fixture("text");
    let mut second = document.pages[0].clone();
    second.name = "Page 2".to_string();
    second.objects.clear();
    second.size.resolution = 100.0;
    second.shadow.distance = 30.0;
    second.shadow.color = HexColour("ff0000ff".into());
    let objects = &mut document.pages[0].objects;
    objects[1].pinned = true;
    objects[1].name = "Beach".to_string();
    objects[1].global_shadow_enabled = false;
    let ObjectBody::Caption(caption) = &mut objects[2].body else { panic!("not a caption") };
    caption.outline.visible = true;
    caption.outline.thickness = 0.25;
    caption.spacing = 1.5;
    caption.shadow.enabled = true;
    document.pages.push(second);
    document
}

fn app_on(document: &Document) -> RefCell<App> {
    let pages = ProjectPages::load(document);
    RefCell::new(App::new(Editor::from_project(pages, None, Extras::none()).unwrap()))
}

fn harness(app: &RefCell<App>) -> Harness<'_> {
    let mut h =
        Harness::builder().with_size(vec2(900.0, 800.0)).build_ui(|ui| app.borrow_mut().ui(ui));
    h.run();
    h
}

/// Give a command by its shortcut, as egui tells of it, or by its row in the Edit menu.
fn give(h: &mut Harness<'_>, by: By, command: &'static Command) {
    if by == By::Menu {
        h.get_by_role_and_label(Role::Button, "Edit").click();
        h.run();
        if edit::ARRANGE.iter().any(
            |e| matches!(e, openscrap::app::commands::Entry::Command(c) if c.name == command.name),
        ) {
            h.get_by_role_and_label(Role::MenuItem, "Arrange").hover();
            h.run_steps(8);
        }
        // Undo and Redo have the name of the step after their own.
        let named = command.step.is_some().then(|| format!("{} ", command.name));
        let row = h.query_all_by_role(Role::MenuItem).find(|row| {
            let label = row.accesskit_node().label().unwrap_or_default();
            label == command.name || named.as_ref().is_some_and(|name| label.starts_with(name))
        });
        row.unwrap_or_else(|| panic!("no row for {}", command.name)).click();
    } else {
        // egui turns these three into events of their own.
        match command.name {
            "Cut" => h.event(Event::Cut),
            "Copy" => h.event(Event::Copy),
            "Paste" => h.event(Event::Paste("anything".to_string())),
            _ => {
                let keys = command.shortcut.unwrap();
                h.key_press_modifiers(keys.modifiers, keys.logical_key);
            }
        }
    }
    h.run();
}

fn press(h: &mut Harness<'_>, key: Key, held: Modifiers) {
    h.key_press_modifiers(held, key);
    h.run();
}

fn page(app: &RefCell<App>) -> Page {
    app.borrow().editor.page.clone()
}

fn selection(app: &RefCell<App>) -> Vec<ItemId> {
    app.borrow().editor.selection()
}

fn select(app: &RefCell<App>, items: &[ItemId]) {
    app.borrow_mut().editor.select(items.to_vec());
}

/// Whether the second placement is the first, this many inches right and down.
fn is_shifted(from: Placement, to: Placement, dx: f64, dy: f64) -> bool {
    let near = |a: f64, b: f64| (a - b).abs() < 1e-9;
    near(from.x + dx, to.x)
        && near(from.y + dy, to.y)
        && near(from.size.width, to.size.width)
        && near(from.size.height, to.size.height)
        && near(from.rotation, to.rotation)
}

/// The project as it is saved and read again.
fn reloaded(app: &RefCell<App>) -> Document {
    let saved = app.borrow().editor.project().unwrap().save().unwrap();
    Document::parse(&saved.to_bytes()).unwrap()
}

fn names(objects: &[Object]) -> Vec<&str> {
    objects.iter().map(|object| object.name.as_str()).collect()
}

#[test]
fn copies_are_pasted_on_top_a_little_off_and_selected() {
    for by in [By::Key, By::Menu] {
        let (app, [a, b, c, d]) = four();
        let mut h = harness(&app);
        // C before A: the paste goes by the layers' order, A stays the dominant one.
        select(&app, &[c, a]);
        let before = page(&app);
        give(&mut h, by, &edit::COPY);
        assert_eq!(page(&app), before);
        assert!(!app.borrow().editor.can_undo(), "a copy changes nothing");

        give(&mut h, by, &edit::PASTE);
        let after = page(&app);
        assert_eq!(after.ids()[..4], [a, b, c, d]);
        let [a2, c2] = after.ids()[4..] else { panic!("{:?}", after.ids()) };
        for (from, to) in [(a, a2), (c, c2)] {
            let (from, to) = (after.get(from).unwrap(), after.get(to).unwrap());
            assert!(is_shifted(from.placement, to.placement, 10.0 * PIXEL, 10.0 * PIXEL));
            assert_eq!(from.kind, to.kind);
        }
        assert_eq!(selection(&app), [c2, a2]);

        give(&mut h, by, &edit::UNDO);
        assert_eq!(page(&app), before);
        give(&mut h, by, &edit::REDO);
        assert_eq!(page(&app), after);
        assert_eq!(selection(&app), [c2, a2]);
        // Another paste lands on the first one.
        give(&mut h, by, &edit::PASTE);
        let third = page(&app);
        let last = third.items().last().unwrap();
        assert_eq!(last.placement, after.get(c2).unwrap().placement);
    }
}

#[test]
fn cut_items_come_back_with_paste_or_undo() {
    for by in [By::Key, By::Menu] {
        let (app, [a, b, c, d]) = four();
        let mut h = harness(&app);
        select(&app, &[b, d]);
        let before = page(&app);
        give(&mut h, by, &edit::CUT);
        assert_eq!(page(&app).ids(), [a, c]);
        assert_eq!(selection(&app), []);
        give(&mut h, by, &edit::UNDO);
        assert_eq!(page(&app), before);
        assert_eq!(selection(&app), [b, d]);

        give(&mut h, by, &edit::REDO);
        give(&mut h, by, &edit::PASTE);
        let after = page(&app);
        assert_eq!(after.len(), 4);
        let pasted = after.items()[2].placement;
        assert!(is_shifted(before.get(b).unwrap().placement, pasted, 0.05, 0.05));
    }
}

#[test]
fn delete_takes_the_selection_off_and_undo_brings_it_back() {
    for by in [By::Key, By::Menu] {
        let (app, [a, b, c, d]) = four();
        let mut h = harness(&app);
        select(&app, &[d, a]);
        let before = page(&app);
        give(&mut h, by, &edit::DELETE);
        assert_eq!(page(&app).ids(), [b, c]);
        assert_eq!(selection(&app), []);
        assert!(!edit::PASTE.enabled(&app.borrow()), "Delete puts nothing on the clipboard");
        give(&mut h, by, &edit::UNDO);
        assert_eq!(page(&app), before);
        assert_eq!(selection(&app), [d, a]);
        assert!(!app.borrow().editor.can_undo(), "one step");
    }
}

#[test]
fn the_four_arrange_commands_move_the_selection_through_the_layers() {
    let (_, [a, b, c, d]) = four();
    let cases: [(&'static Command, &[ItemId], [ItemId; 4]); 10] = [
        (&edit::BRING_TO_FRONT, &[a], [b, c, d, a]),
        (&edit::BRING_TO_FRONT, &[c, a], [b, d, a, c]),
        (&edit::BRING_FORWARD, &[a], [b, a, c, d]),
        (&edit::BRING_FORWARD, &[b, a], [c, a, b, d]),
        // D is on top already: only A moves.
        (&edit::BRING_FORWARD, &[a, d], [b, a, c, d]),
        (&edit::SEND_BACKWARD, &[d], [a, b, d, c]),
        (&edit::SEND_BACKWARD, &[c, d], [a, c, d, b]),
        (&edit::SEND_BACKWARD, &[a, c], [a, c, b, d]),
        (&edit::SEND_TO_BACK, &[c], [c, a, b, d]),
        (&edit::SEND_TO_BACK, &[d, b], [b, d, a, c]),
    ];
    for by in [By::Key, By::Menu] {
        for (command, selected, wanted) in cases {
            let (app, _) = four();
            let mut h = harness(&app);
            select(&app, selected);
            let before = page(&app);
            give(&mut h, by, command);
            assert_eq!(page(&app).ids(), wanted, "{} {selected:?} by {by:?}", command.name);
            assert_eq!(selection(&app), selected);
            app.borrow_mut().editor.deselect();
            give(&mut h, by, &edit::UNDO);
            assert_eq!(page(&app), before);
            assert_eq!(selection(&app), selected, "Undo selects them again");
            assert!(!app.borrow().editor.can_undo(), "one step");
        }
    }
}

#[test]
fn commands_are_greyed_when_there_is_nothing_for_them_to_do() {
    let (app, [a, b, _, d]) = four();
    let lit = |command: &Command| command.enabled(&app.borrow());
    let up = [&edit::BRING_TO_FRONT, &edit::BRING_FORWARD];
    let down = [&edit::SEND_TO_BACK, &edit::SEND_BACKWARD];
    let on_selection = [&edit::CUT, &edit::COPY, &edit::DELETE];
    for command in up.iter().chain(&down).chain(&on_selection).chain(&[&edit::PASTE]) {
        assert!(!lit(command), "{} with nothing selected", command.name);
    }
    select(&app, &[b]);
    for command in up.iter().chain(&down).chain(&on_selection) {
        assert!(lit(command), "{}", command.name);
    }
    assert!(!lit(&edit::PASTE));
    app.borrow_mut().editor.copy();
    app.borrow_mut().editor.deselect();
    assert!(lit(&edit::PASTE));

    for (selected, lit_up, lit_down) in
        [(&[d][..], false, true), (&[b, a], true, false), (&[a, d], true, true)]
    {
        select(&app, selected);
        assert!(up.iter().all(|command| lit(command) == lit_up), "{selected:?}");
        assert!(down.iter().all(|command| lit(command) == lit_down), "{selected:?}");
    }
}

#[test]
fn an_arrow_key_moves_the_selection_a_pixel_and_with_shift_ten() {
    let (app, [a, b, c, _]) = four();
    let mut h = harness(&app);
    let before = page(&app);
    press(&mut h, Key::ArrowRight, NONE);
    assert_eq!(page(&app), before, "nothing is selected");

    select(&app, &[b, a]);
    let steps = [
        (Key::ArrowRight, NONE, 1.0, 0.0),
        (Key::ArrowDown, NONE, 0.0, 1.0),
        (Key::ArrowLeft, SHIFT, -10.0, 0.0),
        (Key::ArrowUp, SHIFT, 0.0, -10.0),
    ];
    for (key, held, dx, dy) in steps {
        let from = page(&app);
        press(&mut h, key, held);
        let to = page(&app);
        for id in [a, b] {
            let (from, to) = (from.get(id).unwrap().placement, to.get(id).unwrap().placement);
            assert!(is_shifted(from, to, dx * PIXEL, dy * PIXEL), "{key:?}: {from:?} {to:?}");
        }
        assert_eq!(to.get(c), before.get(c));
        assert!(app.borrow_mut().editor.undo());
        assert_eq!(page(&app), from, "each press is a step to undo");
        assert_eq!(selection(&app), [b, a]);
        assert!(app.borrow_mut().editor.redo());
    }
    let last = page(&app);
    press(&mut h, Key::ArrowRight, CTRL);
    press(&mut h, Key::ArrowRight, Modifiers::ALT);
    assert_eq!(page(&app), last);
}

#[test]
fn an_arrow_key_moves_by_the_pages_own_pixels() {
    let mut document = fixture("photo");
    document.pages[0].size.resolution = 100.0;
    let app = app_on(&document);
    let mut h = harness(&app);
    let photo = page(&app).ids()[1];
    select(&app, &[photo]);
    let from = page(&app).get(photo).unwrap().placement;
    press(&mut h, Key::ArrowRight, NONE);
    let to = page(&app).get(photo).unwrap().placement;
    assert!(is_shifted(from, to, 0.01, 0.0));
}

#[test]
fn a_pasted_item_keeps_what_the_page_does_not_show_after_save_and_reload() {
    for by in [By::Key, By::Menu] {
        let document = two_pages();
        let app = app_on(&document);
        let mut h = harness(&app);
        let ids = page(&app).ids();
        select(&app, &ids[1..]);
        give(&mut h, by, &edit::COPY);
        give(&mut h, by, &edit::PASTE);

        let saved = reloaded(&app);
        let objects = &saved.pages[0].objects;
        assert_eq!(objects[..3], document.pages[0].objects[..]);
        assert_eq!(names(&objects[3..]), ["Photo1", "Caption2"], "new names, free on the page");
        assert!(objects[3].pinned);
        let (ObjectBody::Picture(was), ObjectBody::Picture(is)) =
            (&objects[1].body, &objects[3].body)
        else {
            panic!("not pictures")
        };
        assert_eq!((&was.shadow, &was.image), (&is.shadow, &is.image));
        for (was, is) in was.rectangle.points.iter().zip(&is.rectangle.points) {
            assert_eq!((was.x + 10.0, was.y + 10.0), (is.x, is.y));
        }
        let (ObjectBody::Caption(was), ObjectBody::Caption(is)) =
            (&objects[2].body, &objects[4].body)
        else {
            panic!("not captions")
        };
        assert_eq!(
            (&was.outline, was.spacing, &was.font, &was.fill, &was.text),
            (&is.outline, is.spacing, &is.font, &is.fill, &is.text)
        );

        // What is reloaded is what was on the page.
        let shown = page(&app);
        let again = ProjectPages::load(&saved).pages[0].page.clone();
        for (shown, again) in shown.items().iter().zip(again.items()) {
            assert_eq!(shown.kind, again.kind);
            assert!(is_shifted(shown.placement, again.placement, 0.0, 0.0));
        }
    }
}

#[test]
fn a_changed_item_is_copied_as_it_is_now() {
    let app = app_on(&two_pages());
    let mut h = harness(&app);
    let caption = page(&app).ids()[2];
    {
        let editor = &mut app.borrow_mut().editor;
        let Some(ItemKind::Text(text)) = editor.page.kind_mut(caption) else { panic!() };
        text.text = "Changed".to_string();
        editor.move_by(caption, 1.0, 0.0);
        editor.select(vec![caption]);
    }
    give(&mut h, By::Key, &edit::COPY);
    give(&mut h, By::Key, &edit::PASTE);
    let shown = page(&app);
    let (was, is) = (shown.get(caption).unwrap(), shown.items().last().unwrap());
    assert_eq!(was.kind, is.kind);
    assert!(is_shifted(was.placement, is.placement, 0.05, 0.05));
    let saved = reloaded(&app);
    let ObjectBody::Caption(caption) = &saved.pages[0].objects[3].body else { panic!() };
    assert_eq!((caption.text.as_str(), caption.spacing), ("Changed", 1.5));
}

#[test]
fn items_are_pasted_on_another_page_in_the_same_place() {
    for by in [By::Key, By::Menu] {
        let document = two_pages();
        let app = app_on(&document);
        let mut h = harness(&app);
        let ids = page(&app).ids();
        select(&app, &ids);
        give(&mut h, by, &edit::CUT);
        press(&mut h, Key::PageDown, NONE);
        assert_eq!(app.borrow().editor.page_index(), 1);
        give(&mut h, by, &edit::PASTE);
        assert_eq!(selection(&app), page(&app).ids());

        let saved = reloaded(&app);
        assert!(saved.pages[0].objects.is_empty());
        let (was, is) = (&document.pages[0].objects, &saved.pages[1].objects);
        assert_eq!(names(is), ["Paper Scrap1", "Beach", "Caption1"], "names free there");
        // In page pixels, as the original pastes them. The scrap's shadow is the page's but off,
        // and the photo's is its own: both stay as they were.
        assert_eq!(was[..2], is[..2]);
        // The caption's shadow is the page's and on, so it takes the new page's settings.
        let ObjectBody::Caption(caption) = &is[2].body else { panic!("not a caption") };
        assert_eq!(caption.shadow.distance, 30.0);
        assert_eq!(caption.shadow.color, HexColour("ff0000ff".into()));
        let ObjectBody::Caption(before) = &was[2].body else { panic!("not a caption") };
        assert!(caption.shadow.enabled);
        assert_eq!(caption.top, before.top);

        // One Undo for each page, the last change first.
        give(&mut h, by, &edit::UNDO);
        assert!(page(&app).is_empty());
        give(&mut h, by, &edit::UNDO);
        assert_eq!(reloaded(&app), document);
    }
}

#[test]
fn an_item_added_after_an_undone_paste_is_not_mixed_up_with_it() {
    let app = app_on(&two_pages());
    let mut h = harness(&app);
    let caption = page(&app).ids()[2];
    select(&app, &[caption]);
    give(&mut h, By::Key, &edit::COPY);
    give(&mut h, By::Key, &edit::PASTE);
    let pasted = selection(&app);
    give(&mut h, By::Key, &edit::UNDO);
    let added = app.borrow_mut().editor.add_caption();
    assert_ne!(pasted, [added]);
    let saved = reloaded(&app);
    let objects = &saved.pages[0].objects;
    assert_eq!(objects.len(), 4);
    let ObjectBody::Caption(new) = &objects[3].body else { panic!("not a caption") };
    assert_eq!((new.spacing, new.outline.visible), (1.0, false), "a new caption's own defaults");
}

#[test]
fn a_new_item_not_saved_yet_can_be_copied_and_saved() {
    let app = app_on(&two_pages());
    let mut h = harness(&app);
    app.borrow_mut().editor.add_ribbon_text();
    give(&mut h, By::Key, &edit::COPY);
    give(&mut h, By::Key, &edit::PASTE);
    let saved = reloaded(&app);
    let objects = &saved.pages[0].objects;
    assert_eq!(objects.len(), 5);
    assert_ne!(objects[3].name, objects[4].name);
    let again = ProjectPages::load(&saved).pages[0].page.clone();
    let ribbons = again.items()[3..].iter();
    assert!(
        ribbons.clone().all(|r| matches!(&r.kind, ItemKind::Text(t) if t.kind == TextKind::Ribbon))
    );
    let [a, b] = &again.items()[3..] else { panic!() };
    assert!(is_shifted(a.placement, b.placement, 0.05, 0.05));
}

#[test]
fn a_copy_keeps_the_extras_its_item_uses() {
    let app = RefCell::new(App::new(Editor::sample(Extras::none())));
    let mut h = harness(&app);
    let ids = page(&app).ids();
    select(&app, &ids);
    give(&mut h, By::Key, &edit::COPY);
    give(&mut h, By::Key, &edit::PASTE);
    let copies = page(&app).ids()[ids.len()..].to_vec();
    assert_eq!(copies.len(), ids.len());
    assert_eq!(app.borrow().editor.uses(copies[1]), [Extra::RemoveBackground]);
    assert_eq!(app.borrow().editor.uses(copies[2]), []);
}

#[test]
fn a_copy_puts_text_on_the_systems_clipboard_so_that_ctrl_v_is_told() {
    let (app, [a, b, ..]) = four();
    let mut h = harness(&app);
    select(&app, &[a, b]);
    h.event(Event::Copy);
    h.step();
    let told = |h: &Harness<'_>| {
        let commands = &h.output().platform_output.commands;
        commands.iter().any(|c| matches!(c, OutputCommand::CopyText(text) if !text.is_empty()))
    };
    assert!(told(&h));
    h.step();
    assert!(!told(&h), "once");
}

#[test]
fn a_delete_during_a_drag_keeps_the_drag_as_a_step_of_its_own() {
    let (app, [a, ..]) = four();
    let mut h = harness(&app);
    let before = page(&app);
    let from = app.borrow().editor.to_screen((2.0, 2.0));
    h.hover_at(from);
    h.run();
    h.drag_at(from);
    h.run();
    h.hover_at(from + vec2(60.0, 0.0));
    h.run();
    let dragged = page(&app);
    assert_ne!(dragged, before);
    press(&mut h, Key::Delete, NONE);
    h.drop_at(from + vec2(90.0, 0.0));
    h.run();
    assert!(page(&app).get(a).is_none());
    assert!(app.borrow_mut().editor.undo());
    assert_eq!(page(&app), dragged);
    assert!(app.borrow_mut().editor.undo());
    assert_eq!(page(&app), before);
}
