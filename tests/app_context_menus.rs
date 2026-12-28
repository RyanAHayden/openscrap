//! The right-click menus of the page and of an object: what is in them, what is greyed, what a
//! right-click selects, and the commands only they have (research/right-click-menus.md).

use std::cell::RefCell;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

use egui::{Pos2, Role, pos2, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use openscrap::app::{App, edit};
use openscrap::editor::{Editor, bounds, corners};
use openscrap::features::Extras;
use openscrap::model::{
    Crop, ItemId, ItemKind, Mask, Page, Paper, PictureLook, Placement, Rgba, Size, TextItem,
};
use openscrap::project::{Eraser, ObjectBody};

const PAGE_MENU: [&str; 9] = [
    "Paste",
    "Photo...",
    "Embellishment...",
    "Paper Scrap...",
    "Caption...",
    "Ribbon Text...",
    "Journal Text",
    "Save As Image...",
    "Settings...",
];
/// A photo's menu.
const OBJECT_MENU: [&str; 15] = [
    "Properties",
    "Cut",
    "Copy",
    "Delete",
    "Align",
    "Arrange",
    "Effects",
    "Group",
    "Ungroup",
    "Lock",
    "Pin",
    "Unpin",
    "Clear image",
    "Restore aspect",
    "Save As PNG...",
];
/// A bare spot of the page, in inches.
const BARE: (f64, f64) = (7.0, 7.0);

/// A folder of the test's own with a picture of 300 by 200 pixels, gone when the test ends.
struct Folder(PathBuf);

impl Folder {
    fn new() -> Folder {
        static MADE: AtomicU32 = AtomicU32::new(0);
        let made = MADE.fetch_add(1, Ordering::Relaxed);
        let name = format!("openscrap-right-click-{}-{made}", std::process::id());
        let folder = Folder(std::env::temp_dir().join(name));
        fs::create_dir_all(&folder.0).unwrap();
        let colour = image::Rgb([40, 60, 200]);
        image::RgbImage::from_pixel(300, 200, colour).save(folder.0.join("beach.png")).unwrap();
        folder
    }

    fn photo(&self) -> ItemKind {
        ItemKind::Photo { source: self.0.join("beach.png").to_str().unwrap().to_string() }
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn frame() -> ItemKind {
    ItemKind::Photo { source: String::new() }
}

/// The app on a page of 8 by 8 inches with these items, bottom first.
fn app(items: Vec<(ItemKind, Placement)>) -> (RefCell<App>, Vec<ItemId>) {
    let mut page = Page::new(Size::new(8.0, 8.0));
    let ids = items.into_iter().map(|(kind, placement)| page.add(kind, placement)).collect();
    (RefCell::new(App::new(Editor::new(page, Extras::none()))), ids)
}

/// Two empty frames apart from each other.
fn two_frames() -> (RefCell<App>, Vec<ItemId>) {
    app(vec![
        (frame(), Placement::new(1.0, 1.0, 2.0, 2.0)),
        (frame(), Placement::new(4.0, 1.0, 2.0, 2.0)),
    ])
}

fn harness(app: &RefCell<App>) -> Harness<'_> {
    let mut h = Harness::builder()
        .with_size(vec2(1000.0, 720.0))
        .with_max_steps(200)
        .with_step_dt(1.0 / 60.0)
        .build_ui(|ui| app.borrow_mut().ui(ui));
    h.run();
    h
}

fn right_click_screen(h: &mut Harness<'_>, at: Pos2) {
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

fn right_click(h: &mut Harness<'_>, app: &RefCell<App>, page: (f64, f64)) {
    let at = app.borrow().editor.to_screen(page);
    right_click_screen(h, at);
}

/// The rows of the open menu, top to bottom, and whether each is lit.
fn rows(h: &Harness<'_>) -> Vec<(String, bool)> {
    let mut rows: Vec<_> = h
        .query_all_by_role(Role::MenuItem)
        .map(|row| {
            let node = row.accesskit_node();
            (row.rect().top(), node.label().unwrap_or_default().to_string(), !node.is_disabled())
        })
        .collect();
    rows.sort_by(|a, b| a.0.total_cmp(&b.0));
    rows.into_iter().map(|(_, name, lit)| (name, lit)).collect()
}

fn names(h: &Harness<'_>) -> Vec<String> {
    rows(h).into_iter().map(|(name, _)| name).collect()
}

fn lit(h: &Harness<'_>) -> Vec<String> {
    rows(h).into_iter().filter(|(_, lit)| *lit).map(|(name, _)| name).collect()
}

fn pick(h: &mut Harness<'_>, name: &str) {
    h.get_by_role_and_label(Role::MenuItem, name).click();
    h.run();
}

fn near(a: f64, b: f64) {
    assert!((a - b).abs() < 1e-3, "{a} is not {b}");
}

#[test]
fn the_page_has_its_menu() {
    let (app, ids) = two_frames();
    app.borrow_mut().editor.select(vec![ids[0]]);
    let mut h = harness(&app);
    assert!(names(&h).is_empty());
    right_click(&mut h, &app, BARE);
    assert_eq!(names(&h), PAGE_MENU);
    // Nothing was copied, and Journal Text and Save As Image are not built.
    let greyed = ["Paste", "Journal Text", "Save As Image..."];
    assert_eq!(lit(&h), PAGE_MENU.into_iter().filter(|n| !greyed.contains(n)).collect::<Vec<_>>());
    assert_eq!(app.borrow().editor.selected, None);
    pick(&mut h, "Caption...");
    assert!(names(&h).is_empty(), "a pick closes the menu");
    assert_eq!(app.borrow().editor.page.len(), 3);
}

#[test]
fn an_object_has_its_menu_and_delete_works() {
    let (app, ids) = two_frames();
    let mut h = harness(&app);
    right_click(&mut h, &app, (2.0, 2.0));
    assert_eq!(app.borrow().editor.selection(), [ids[0]]);
    assert_eq!(names(&h), OBJECT_MENU);
    let greyed = [
        "Properties",
        "Group",
        "Ungroup",
        "Unpin",
        "Clear image",
        "Restore aspect",
        "Save As PNG...",
    ];
    assert_eq!(
        lit(&h),
        OBJECT_MENU.into_iter().filter(|n| !greyed.contains(n)).collect::<Vec<_>>()
    );
    // A click on a greyed row does nothing and leaves the menu open.
    let at = h.get_by_role_and_label(Role::MenuItem, "Ungroup").rect().center();
    h.drag_at(at);
    h.drop_at(at);
    h.run();
    assert_eq!(names(&h), OBJECT_MENU);
    pick(&mut h, "Delete");
    assert!(names(&h).is_empty());
    assert_eq!(app.borrow().editor.page.ids(), [ids[1]]);
    app.borrow_mut().editor.undo();
    assert_eq!(app.borrow().editor.page.ids(), ids);
}

#[test]
fn restore_aspect_gives_a_photo_its_shape_again() {
    let folder = Folder::new();
    let was = Placement::new(2.0, 2.0, 3.0, 3.5).rotated(30.0);
    let (app, ids) = app(vec![(folder.photo(), was)]);
    let mut h = harness(&app);
    right_click(&mut h, &app, was.centre());
    pick(&mut h, "Restore aspect");
    let now = app.borrow().editor.page.get(ids[0]).unwrap().placement;
    near(now.size.width, 3.0);
    near(now.size.height, 2.0);
    near(now.rotation, 30.0);
    let (a, b) = (corners(&was)[0], corners(&now)[0]);
    near(a.0, b.0);
    near(a.1, b.1);
    // Again changes nothing, so it is no step to undo.
    app.borrow_mut().editor.restore_aspect();
    assert!(app.borrow_mut().editor.undo());
    assert_eq!(app.borrow().editor.page.get(ids[0]).unwrap().placement, was);
    assert!(!app.borrow().editor.can_undo());
}

#[test]
fn restore_aspect_goes_by_the_part_shown_and_leaves_pinned_ones() {
    let folder = Folder::new();
    let square = Placement::new(0.0, 0.0, 2.0, 2.0);
    let (app, ids) = app(vec![(folder.photo(), square), (folder.photo(), square)]);
    let editor = &mut app.borrow_mut().editor;
    let mut look = editor.page.get(ids[0]).unwrap().look.clone();
    look.crop = Crop { x: 0.0, y: 0.0, width: 0.5, height: 1.0 };
    editor.page.set_look(ids[0], look).unwrap();
    editor.page.set_pinned(ids[1], true);
    editor.select(ids.clone());
    editor.restore_aspect();
    // 150 by 200 pixels are shown.
    near(editor.page.get(ids[0]).unwrap().placement.size.height, 2.0 * 200.0 / 150.0);
    assert_eq!(editor.page.get(ids[1]).unwrap().placement, square);
    editor.select(vec![ids[1]]);
    assert!(!editor.can_restore_aspect());
}

#[test]
fn a_locked_object_can_be_unlocked() {
    let (app, ids) = two_frames();
    app.borrow_mut().editor.page.set_locked(ids[0], true);
    let mut h = harness(&app);
    right_click(&mut h, &app, (2.0, 2.0));
    let shown = OBJECT_MENU.map(|name| if name == "Lock" { "Unlock" } else { name });
    assert_eq!(names(&h), shown);
    pick(&mut h, "Unlock");
    assert!(!app.borrow().editor.page.is_locked(ids[0]));
    assert_eq!(app.borrow().editor.selection(), [ids[0]]);
    app.borrow_mut().editor.undo();
    assert!(app.borrow().editor.page.is_locked(ids[0]));
}

#[test]
fn a_locked_backdrop_is_the_page() {
    let paper = ItemKind::Paper { paper: Paper::Solid(Rgba::BLACK) };
    let (app, ids) = app(vec![(paper, Placement::new(0.0, 0.0, 8.0, 8.0))]);
    let mut h = harness(&app);
    right_click(&mut h, &app, BARE);
    let shown: Vec<_> =
        OBJECT_MENU.into_iter().filter(|n| !["Effects", "Clear image"].contains(n)).collect();
    assert_eq!(names(&h), shown, "a paper scrap has neither Effects nor Clear image");
    pick(&mut h, "Lock");
    right_click(&mut h, &app, BARE);
    assert_eq!(names(&h), PAGE_MENU);
    // Selected (Edit > Select > Inverse), it has its own menu.
    app.borrow_mut().editor.select(ids);
    right_click(&mut h, &app, BARE);
    assert!(names(&h).contains(&"Unlock".to_string()));
}

#[test]
fn paste_puts_the_object_where_the_right_click_was() {
    let (app, ids) = two_frames();
    app.borrow_mut().editor.select(ids.clone());
    app.borrow_mut().editor.copy();
    let mut h = harness(&app);
    right_click(&mut h, &app, (1.5, 5.0));
    pick(&mut h, "Paste");
    let placed = app.borrow().editor.selected_placements();
    let left: Vec<_> = placed.iter().map(|(_, p)| bounds(p)[0]).collect();
    assert_eq!(left.len(), 2);
    // To the nearest screen point: the pair keeps its distance.
    assert!((left[0].0 - 1.5).abs() < 0.02 && (left[0].1 - 5.0).abs() < 0.02, "{left:?}");
    near(left[1].0 - left[0].0, 3.0);
    near(left[1].1, left[0].1);
    app.borrow_mut().editor.undo();
    assert_eq!(app.borrow().editor.page.ids(), ids);
    app.borrow_mut().editor.redo();
    assert_eq!(app.borrow().editor.page.len(), 4);
    // Edit > Paste goes by the copied object, not the pointer.
    assert!(edit::PASTE.run(&mut app.borrow_mut()));
    let placed = app.borrow().editor.selected_placements();
    near(placed[0].1.x, 1.0 + 10.0 / 200.0);
}

#[test]
fn a_right_click_keeps_a_selection_it_is_on() {
    let (app, ids) = two_frames();
    app.borrow_mut().editor.select(ids.clone());
    let mut h = harness(&app);
    right_click(&mut h, &app, (2.0, 2.0));
    assert_eq!(app.borrow().editor.selection(), [ids[1], ids[0]]);
    assert!(lit(&h).contains(&"Group".to_string()));
    // Another right-click moves the menu there.
    right_click(&mut h, &app, BARE);
    assert_eq!(names(&h), PAGE_MENU);
    assert!(app.borrow().editor.selection().is_empty());
    // A click beside the menu closes it, and so does the object going away.
    h.hover_at(pos2(500.0, 100.0));
    h.drag_at(pos2(500.0, 100.0));
    h.drop_at(pos2(500.0, 100.0));
    h.run();
    assert!(names(&h).is_empty());
    right_click(&mut h, &app, (2.0, 2.0));
    h.key_press(egui::Key::Delete);
    h.run();
    assert!(names(&h).is_empty());
    assert_eq!(app.borrow().editor.page.ids(), [ids[1]]);
}

#[test]
fn the_menus_open_only_on_the_page() {
    let (app, _) = two_frames();
    let mut h = harness(&app);
    // The menu bar, and the page under a window.
    right_click_screen(&mut h, pos2(700.0, 8.0));
    assert!(names(&h).is_empty());
    assert!(openscrap::app::page::SETTINGS.run(&mut app.borrow_mut()));
    h.run();
    right_click(&mut h, &app, (4.0, 4.0));
    assert!(names(&h).is_empty());
}

#[test]
fn only_a_text_has_bendable() {
    let text = ItemKind::Text(TextItem::caption("Summer"));
    let (app, _) = app(vec![(text, Placement::new(1.0, 1.0, 4.0, 1.0))]);
    let mut h = harness(&app);
    right_click(&mut h, &app, (3.0, 1.5));
    assert!(names(&h).contains(&"Bendable".to_string()));
    for name in ["Effects", "Clear image"] {
        assert!(!names(&h).contains(&name.to_string()), "a text has no {name}");
    }
    for name in ["Bendable", "Restore aspect"] {
        assert!(!lit(&h).contains(&name.to_string()), "{name} is greyed");
    }
    // Its two menus beside it open.
    h.get_by_role_and_label(Role::MenuItem, "Arrange").hover();
    h.run();
    assert!(names(&h).contains(&"Bring to Front".to_string()));
}

#[test]
fn effects_opens_the_effects_menu() {
    let folder = Folder::new();
    let (app, _) = app(vec![(folder.photo(), Placement::new(1.0, 1.0, 3.0, 2.0))]);
    let mut h = harness(&app);
    right_click(&mut h, &app, (2.0, 2.0));
    assert!(lit(&h).contains(&"Clear image".to_string()));
    h.get_by_role_and_label(Role::MenuItem, "Effects").hover();
    h.run();
    for name in ["Red Eye Removal...", "Sepia", "Advanced..."] {
        assert!(names(&h).contains(&name.to_string()), "{name}");
    }
}

#[test]
fn clear_image_leaves_an_empty_photo_frame() {
    let folder = Folder::new();
    let ItemKind::Photo { source } = folder.photo() else { unreachable!() };
    let charm = ItemKind::Embellishment { source };
    let place = Placement::new(1.0, 1.0, 3.0, 2.0).rotated(10.0);
    let (app, ids) = app(vec![(folder.photo(), place), (charm.clone(), place), (charm, place)]);
    let editor = &mut app.borrow_mut().editor;
    let mut look = editor.page.get(ids[0]).unwrap().look.clone();
    look.opacity = 0.5;
    look.shadow.enabled = true;
    look.shape = Some(Mask { source: "heart.png".to_string(), invert: true });
    let kept = look.clone();
    look.crop = Crop { x: 0.0, y: 0.0, width: 0.5, height: 1.0 };
    look.flip_x = true;
    look.adjust.enabled = true;
    look.eraser = Some(Mask { source: "eraser.png".to_string(), invert: false });
    editor.page.set_look(ids[0], look.clone()).unwrap();
    editor.page.set_look(ids[1], look).unwrap();
    editor.page.set_locked(ids[2], true);
    editor.select(ids.clone());
    let before = editor.page.clone();
    editor.clear_image();
    for id in &ids[..2] {
        assert_eq!(editor.page.get(*id).unwrap().kind, frame());
        assert_eq!(editor.page.get(*id).unwrap().placement, place);
    }
    assert_eq!(editor.page.get(ids[0]).unwrap().look, kept);
    // An embellishment's shape was never shown.
    assert_eq!(editor.page.get(ids[1]).unwrap().look, PictureLook { shape: None, ..kept });
    assert_eq!(editor.page.get(ids[2]), before.get(ids[2]), "a locked one stays");
    assert!(!editor.can_clear_image());
    editor.undo();
    assert!(editor.page == before);
}

#[test]
fn a_cleared_image_is_saved_as_an_empty_frame() {
    let folder = Folder::new();
    let ItemKind::Photo { source } = folder.photo() else { unreachable!() };
    let charm = ItemKind::Embellishment { source };
    let place = Placement::new(1.0, 1.0, 3.0, 2.0);
    let (app, _) = app(vec![(charm, place)]);
    // As a project file has it, cut by a shape and an eraser.
    let mut document = app.borrow().editor.as_project().save_in(&folder.0).unwrap();
    let ObjectBody::Picture(picture) = &mut document.pages[0].objects[0].body else { panic!() };
    picture.image.apply_shape = true;
    picture.image.shape_file = "heart.png".to_string();
    picture.image.eraser = Some(Eraser { apply: true, invert: false, file: "e.png".to_string() });
    let file = folder.0.join("book.sbm");
    fs::write(&file, document.to_bytes()).unwrap();

    let mut editor = Editor::open(&file, Extras::none()).unwrap();
    let id = editor.page.ids()[0];
    let look = &editor.page.get(id).unwrap().look;
    assert!(look.shape.is_some() && look.eraser.is_some());
    editor.select(vec![id]);
    editor.clear_image();
    let cleared = editor.page.get(id).unwrap().clone();
    fs::write(&file, editor.as_project().save_in(&folder.0).unwrap().to_bytes()).unwrap();
    let again = Editor::open(&file, Extras::none()).unwrap();
    let back = &again.page.items()[0];
    assert_eq!((&back.kind, &back.look), (&frame(), &cleared.look));
    assert!(back.look.shape.is_none() && back.look.eraser.is_none());
}

/// Pictures to look at: `target/tmp/right-click-shots`.
#[test]
fn the_menus_are_drawn() {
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
    let folder = Folder::new();
    let (app, _) = app(vec![(folder.photo(), Placement::new(1.0, 1.0, 3.0, 3.0))]);
    app.borrow_mut().editor.attach_gpu(&made).unwrap();
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("right-click-shots");
    fs::create_dir_all(&dir).unwrap();
    let mut h = Harness::builder()
        .with_size(vec2(1000.0, 720.0))
        .with_max_steps(200)
        .with_step_dt(1.0 / 60.0)
        .renderer(egui_kittest::wgpu::WgpuTestRenderer::from_render_state(made))
        .build_ui(|ui| app.borrow_mut().ui(ui));
    h.run();
    for (name, page) in [("object", (2.0, 2.0)), ("page", BARE)] {
        right_click(&mut h, &app, page);
        h.render().unwrap().save(dir.join(format!("{name}.png"))).unwrap();
        let rows = h.query_all_by_role(Role::MenuItem);
        let last = rows.map(|row| row.rect().bottom()).fold(0.0, f32::max);
        assert!(last > 0.0 && last <= 720.0, "the {name}'s menu fits in the window");
    }
}
