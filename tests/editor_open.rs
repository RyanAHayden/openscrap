//! The page editor opens a project file: `tests/fixtures/project`'s samples show their first
//! page's items, and the page tabs and Page Up / Page Down switch between pages.

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::process::Command;

use egui::vec2;
use openscrap::editor::Editor;
use openscrap::features::Extras;
use openscrap::model::{ItemKind, Page, Placement, Size};
use openscrap::project::Document;
use openscrap::project_model::{LoadedPage, ProjectPages};

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/project").join(format!("{name}.sbm"))
}

fn centre(p: &Placement) -> (f64, f64) {
    (p.x + p.size.width / 2.0, p.y + p.size.height / 2.0)
}

#[test]
fn a_project_files_first_page_is_shown_with_its_items() {
    let path = fixture("photo");
    let ed = Editor::open(&path, Extras::none()).unwrap();
    let want = ProjectPages::load(&Document::read(&path).unwrap());
    assert_eq!(ed.page, want.pages[0].page);
    assert_eq!(ed.page.size, Size::new(8.0, 8.0));
    assert_eq!(ed.folder(), path.parent());
    assert_eq!(ed.page_count(), 1);
    assert_eq!(ed.page_name(0).as_deref(), Some("Page 1"));

    // Its photo is on the page and a click on it finds it.
    let photo = ed
        .page
        .items()
        .iter()
        .find(
            |it| matches!(&it.kind, ItemKind::Photo { source } if source.contains("beach day.jpg")),
        )
        .expect("the sample's photo");
    assert_eq!(ed.hit_test(centre(&photo.placement)), Some(photo.id));
}

#[test]
fn every_sample_opens_and_its_items_are_on_the_page() {
    for name in ["blank", "paper", "photo", "text", "embel", "template"] {
        let path = fixture(name);
        let ed = Editor::open(&path, Extras::none()).unwrap_or_else(|e| panic!("{name}: {e}"));
        let want = ProjectPages::load(&Document::read(&path).unwrap());
        assert_eq!(ed.page.len(), want.pages[0].page.len(), "{name}");
        // Each item the project file holds is on the page, the same and in the same order, and a
        // click on its centre finds it (or the group it is in) or one above it, unless it is locked.
        let objects = ed.page.objects();
        for (got, want) in ed.page.items().iter().zip(want.pages[0].page.items()) {
            assert_eq!(got, want, "{name}");
            let object = ed.page.object_of(got.id).unwrap();
            if ed.page.is_locked(object) {
                continue;
            }
            let hit = ed.hit_test(centre(&got.placement)).expect("an item under the centre");
            let layer = |id| objects.iter().position(|object| *object == id);
            assert!(layer(hit) >= layer(object), "{name}");
        }
    }
    // The template sample has an embellishment and text among its items.
    let ed = Editor::open(&fixture("template"), Extras::none()).unwrap();
    let kinds: Vec<_> = ed.page.items().iter().map(|it| &it.kind).collect();
    assert!(kinds.iter().any(|k| matches!(k, ItemKind::Embellishment { .. })), "{kinds:?}");
    assert!(kinds.iter().any(|k| matches!(k, ItemKind::Text(_))), "{kinds:?}");
}

#[test]
fn a_missing_file_says_which_file() {
    let err = Editor::open(Path::new("/no/such/folder/x.sbm"), Extras::none()).unwrap_err();
    assert!(err.contains("x.sbm"), "{err}");
}

/// The photo sample with a second page that holds one photo at (1, 1).
fn two_pages() -> (Editor, Page) {
    let mut pages = ProjectPages::load(&Document::read(&fixture("photo")).unwrap());
    let mut second = Page::new(Size::new(8.0, 8.0));
    second.add(ItemKind::Photo { source: "two.jpg".into() }, Placement::new(1.0, 1.0, 2.0, 2.0));
    pages.pages.push(LoadedPage::new("Page 2", second.clone()));
    (Editor::from_project(pages, None, Extras::none()).unwrap(), second)
}

#[test]
fn switching_pages_keeps_each_pages_edits_and_one_undo_for_the_project() {
    let (mut ed, second) = two_pages();
    let first = ed.page.clone();
    assert_eq!(ed.page_count(), 2);
    assert_eq!(ed.page_name(1).as_deref(), Some("Page 2"));

    // Move an item on the first page, then show the second.
    let id = first.items()[0].id;
    let before = ed.page.clone();
    ed.move_by(id, 1.0, 0.0);
    ed.remember(before);
    let moved = ed.page.clone();
    ed.selected = Some(id);
    assert!(ed.next_page());
    assert_eq!(ed.page_index(), 1);
    assert_eq!(ed.page, second);
    assert_eq!(ed.selected, None, "the selection belongs to the page left");
    assert!(ed.can_undo(), "Undo is one history for the project: the first page's move is on it");
    assert!(!ed.next_page(), "no page after the last");

    // The project has the first page's edit in it.
    let project = ed.project().unwrap();
    assert_eq!(project.pages[0].page, moved);
    assert_eq!(project.pages[1].page, second);

    // Back on the first page: the move is there, still selected, and can be undone.
    assert!(ed.previous_page());
    assert_eq!(ed.page, moved);
    assert_eq!(ed.selected, Some(id), "each page keeps its own selection");
    assert!(ed.undo());
    assert_eq!(ed.page, first);
    assert!(!ed.previous_page(), "no page before the first");
    assert!(!ed.show_page(5));
}

/// As the original does it (research/page-tabs.md, Undo across pages): after an Undo on Page 2
/// takes back a move on Page 1, showing Page 1 selects the item that moved back, the last of
/// the page's items here, even though nothing was selected when Page 1 was left. It stays the
/// page's selection: leaving and coming back keeps it (T25, checked in the original).
#[test]
fn going_back_to_the_page_an_undo_changed_selects_the_restored_item() {
    let (mut ed, _) = two_pages();
    let first = ed.page.clone();
    let moved = first.items().last().unwrap().id;
    let before = ed.page.clone();
    ed.move_by(moved, 0.5, 0.5);
    ed.remember(before);
    ed.selected = None;
    assert!(ed.show_page(1));
    assert!(ed.undo());
    assert_eq!(ed.selected, None, "Page 2 shows no selection of Page 1's item");
    assert!(ed.show_page(0));
    assert_eq!(ed.page, first);
    assert_eq!(ed.selected, Some(moved));
    assert!(ed.show_page(1));
    assert!(ed.show_page(0));
    assert_eq!(ed.selected, Some(moved), "the page keeps its selection");
}

/// As the original does it (T25): each page keeps its own selection while another is shown, and
/// a Redo made on another page selects the item it moved, as an Undo does.
#[test]
fn each_page_keeps_its_selection_and_a_redo_elsewhere_selects_its_item() {
    let (mut ed, second) = two_pages();
    let one = ed.page.items()[0].id;
    let two = second.items()[0].id;

    // Nothing selected on Page 1 stays so; Page 2's selection comes back with Page 2.
    assert!(ed.show_page(1));
    ed.selected = Some(two);
    assert!(ed.show_page(0));
    assert_eq!(ed.selected, None);
    assert!(ed.show_page(1));
    assert_eq!(ed.selected, Some(two));

    // A move on Page 1, undone there, then redone from Page 2: back on Page 1 it is selected.
    assert!(ed.show_page(0));
    let before = ed.page.clone();
    ed.move_by(one, 1.0, 0.0);
    ed.remember(before);
    let moved = ed.page.clone();
    assert!(ed.undo());
    ed.selected = None;
    assert!(ed.show_page(1));
    assert!(ed.redo());
    assert_eq!(ed.selected, Some(two), "Page 2 keeps its own selection");
    assert!(ed.show_page(0));
    assert_eq!(ed.page, moved);
    assert_eq!(ed.selected, Some(one), "the item the Redo moved is selected");
}

/// As the original does it (research/page-tabs.md, Selection across pages; checked on Windows in
/// T33): a frame moved, the stage clicked so nothing is selected, Undo puts the frame back on the
/// page shown and selects it; Redo after another deselect moves it again and selects it.
#[test]
fn undo_and_redo_on_the_page_shown_select_the_item_they_put_back() {
    let (mut ed, _) = two_pages();
    let first = ed.page.clone();
    let id = first.items()[0].id;
    let before = ed.page.clone();
    ed.move_by(id, 1.0, 0.0);
    ed.remember(before);
    let moved = ed.page.clone();

    ed.selected = None;
    assert!(ed.undo());
    assert_eq!(ed.page, first);
    assert_eq!(ed.selected, Some(id), "the item the Undo put back is selected");

    ed.selected = None;
    assert!(ed.redo());
    assert_eq!(ed.page, moved);
    assert_eq!(ed.selected, Some(id), "the item the Redo moved is selected");
}

/// The same on a lone page, with no project open.
#[test]
fn undo_and_redo_on_a_lone_page_select_the_item_they_put_back() {
    let mut page = Page::new(Size::new(8.0, 8.0));
    let id =
        page.add(ItemKind::Photo { source: "one.jpg".into() }, Placement::new(1.0, 1.0, 2.0, 2.0));
    let mut ed = Editor::new(page, Extras::none());
    let before = ed.page.clone();
    ed.move_by(id, 1.0, 0.0);
    ed.remember(before);
    ed.selected = None;
    assert!(ed.undo());
    assert_eq!(ed.selected, Some(id), "the item the Undo put back is selected");
    ed.selected = None;
    assert!(ed.redo());
    assert_eq!(ed.selected, Some(id), "the item the Redo moved is selected");
}

/// The same on screen, as T33 did it in the original: drag a frame, click the stage so nothing
/// is selected, Ctrl+Z; click the stage again, Ctrl+Y.
#[test]
fn ctrl_z_and_ctrl_y_on_screen_select_the_item_they_put_back() {
    let mut page = Page::new(Size::new(8.0, 8.0));
    let id =
        page.add(ItemKind::Photo { source: "one.jpg".into() }, Placement::new(1.0, 1.0, 2.0, 2.0));
    let start = page.clone();
    let ed = RefCell::new(Editor::new(page, Extras::none()));
    let mut h = egui_kittest::Harness::builder()
        .with_size(vec2(560.0, 560.0))
        .build_ui(|ui| ed.borrow_mut().ui(ui));
    h.run();
    let click = |h: &mut egui_kittest::Harness<'_>, at: egui::Pos2| {
        h.hover_at(at);
        h.run();
        h.drag_at(at);
        h.run();
        h.drop_at(at);
        h.run();
    };

    // Drag the photo by one inch.
    let (from, to, stage) = {
        let e = ed.borrow();
        (e.to_screen((2.0, 2.0)), e.to_screen((3.0, 2.0)), e.to_screen((6.0, 6.0)))
    };
    h.hover_at(from);
    h.run();
    h.drag_at(from);
    h.run();
    h.hover_at(to);
    h.run();
    h.drop_at(to);
    h.run();
    let moved = ed.borrow().page.clone();
    assert_ne!(moved, start, "the drag moved the photo");

    click(&mut h, stage);
    assert_eq!(ed.borrow().selected, None, "a click on the empty page selects nothing");
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
    h.run();
    assert_eq!(ed.borrow().page, start);
    assert_eq!(ed.borrow().selected, Some(id), "Ctrl+Z selects the photo it put back");

    click(&mut h, stage);
    assert_eq!(ed.borrow().selected, None);
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Y);
    h.run();
    assert_eq!(ed.borrow().page, moved);
    assert_eq!(ed.borrow().selected, Some(id), "Ctrl+Y selects the photo it moved");
}

/// As the original does it (research/page-tabs.md, T22): Undo on Page 2 takes back a move made on
/// Page 1 without switching pages; Redo puts it back; later edits on both pages undo in reverse
/// order from either page.
#[test]
fn undo_on_page_2_takes_back_a_move_made_on_page_1() {
    let (mut ed, second) = two_pages();
    let first = ed.page.clone();

    // Move an item on Page 1, then show Page 2 and undo there.
    let one = first.items()[0].id;
    let before = ed.page.clone();
    ed.move_by(one, 1.0, 0.0);
    ed.remember(before);
    let moved_one = ed.page.clone();
    assert!(ed.show_page(1));
    assert!(ed.undo());
    assert_eq!(ed.page_index(), 1, "Undo does not switch pages");
    assert_eq!(ed.page, second, "Page 2 is unchanged");
    assert!(!ed.can_undo());
    assert!(ed.can_redo());
    assert_eq!(ed.project().unwrap().pages[0].page, first, "Page 1 is restored");

    // Back on Page 1 the item is back in place and selected; Redo there moves it again.
    assert!(ed.show_page(0));
    assert_eq!(ed.page, first);
    assert_eq!(ed.selected, Some(one), "the item the Undo put back is selected");
    assert!(ed.redo());
    assert_eq!(ed.page, moved_one);

    // A move on Page 2, then two Undos on Page 2 take back both moves, the last first.
    assert!(ed.show_page(1));
    let two = second.items()[0].id;
    let before = ed.page.clone();
    ed.move_by(two, 0.0, 1.0);
    ed.remember(before);
    let moved_two = ed.page.clone();
    assert!(ed.undo());
    assert_eq!(ed.page, second);
    assert_eq!(ed.project().unwrap().pages[0].page, moved_one, "only the last edit is undone");
    assert!(ed.undo());
    assert_eq!(ed.page_index(), 1);
    assert_eq!(ed.project().unwrap().pages[0].page, first);
    assert!(!ed.undo());

    // Redo from Page 1 puts back both, in order, each on its own page.
    assert!(ed.show_page(0));
    assert!(ed.redo());
    assert_eq!(ed.page, moved_one);
    assert!(ed.redo());
    assert_eq!(ed.page, moved_one, "the second Redo is Page 2's move");
    assert_eq!(ed.project().unwrap().pages[1].page, moved_two);
}

#[test]
fn the_page_tabs_and_page_down_switch_pages_on_screen() {
    let (ed, second) = two_pages();
    let first = ed.page.clone();
    let ed = RefCell::new(ed);
    let mut h = egui_kittest::Harness::builder()
        .with_size(vec2(560.0, 560.0))
        .build_ui(|ui| ed.borrow_mut().ui(ui));
    h.run();

    // The tab named as the project names the page.
    use egui_kittest::kittest::Queryable;
    h.get_by_label("Page 2").click();
    h.run();
    assert_eq!(ed.borrow().page_index(), 1);
    assert_eq!(ed.borrow().page, second);

    // A click on the second page's photo selects it.
    let at = {
        let e = ed.borrow();
        e.to_screen((2.0, 2.0))
    };
    h.hover_at(at);
    h.run();
    // Press and release in place: a click.
    h.drag_at(at);
    h.run();
    h.drop_at(at);
    h.run();
    let id = second.items()[0].id;
    assert_eq!(ed.borrow().selected, Some(id));

    h.key_press(egui::Key::PageUp);
    h.run();
    assert_eq!(ed.borrow().page_index(), 0);
    assert_eq!(ed.borrow().page, first);
    h.key_press(egui::Key::PageDown);
    h.run();
    assert_eq!(ed.borrow().page_index(), 1);
}

#[test]
fn the_command_line_names_a_missing_project() {
    let out = Command::new(env!("CARGO_BIN_EXE_openscrap"))
        .args(["--editor", "/no/such/folder/x.sbm"])
        .output()
        .unwrap();
    assert!(!out.status.success());
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("cannot open the project") && err.contains("x.sbm"), "{err}");
}

/// A wgpu device for egui's renderer, or `None` when this machine has none. Set
/// `OPENSCRAP_REQUIRE_GPU=1` to make that a failure instead of a skip.
fn render_state() -> Option<egui_wgpu::RenderState> {
    let made = std::panic::catch_unwind(|| {
        egui_kittest::wgpu::create_render_state(
            egui_kittest::wgpu::default_wgpu_setup(),
            egui_wgpu::RendererOptions::PREDICTABLE,
        )
    });
    match made {
        Ok(rs) => Some(rs),
        Err(_) if std::env::var_os("OPENSCRAP_REQUIRE_GPU").is_none() => {
            eprintln!("skipped: no wgpu adapter (set OPENSCRAP_REQUIRE_GPU=1 to fail)");
            None
        }
        Err(e) => std::panic::resume_unwind(e),
    }
}

#[test]
fn screenshot_of_the_template_sample_open_in_the_editor() {
    let Some(rs) = render_state() else { return };
    let ed = RefCell::new(Editor::open(&fixture("template"), Extras::none()).unwrap());
    let mut h = egui_kittest::Harness::builder()
        .with_size(vec2(560.0, 560.0))
        .renderer(egui_kittest::wgpu::WgpuTestRenderer::from_render_state(rs))
        .build_ui(|ui| ed.borrow_mut().ui(ui));
    h.run();
    let img = h.render().expect("render");
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("editor-shots");
    std::fs::create_dir_all(&dir).unwrap();
    img.save(dir.join("template-open.png")).unwrap();
    // The page is drawn below the tab strip: the page's top-left pixel is not the stage grey.
    let e = ed.borrow();
    let tl = e.to_screen((0.1, 0.1));
    assert!(tl.y > 20.0, "the page sits below the tabs: {tl:?}");
    assert_ne!(&img.get_pixel(tl.x as u32, tl.y as u32).0[..3], &openscrap::editor::STAGE[..3]);
}

/// The page tabs of a two-page project, drawn, to compare with the original's tab strip (T22):
/// `target/tmp/editor-shots/page-tabs.png`. The shown tab is raised and joined to the page area,
/// so the strip under it is the window colour, while under the other tab runs the dark baseline.
#[test]
fn screenshot_of_the_page_tabs() {
    let Some(rs) = render_state() else { return };
    let (ed, _) = two_pages();
    let ed = RefCell::new(ed);
    let mut h = egui_kittest::Harness::builder()
        .with_size(vec2(560.0, 200.0))
        // The harness is dark otherwise.
        .with_theme(egui::Theme::Light)
        .renderer(egui_kittest::wgpu::WgpuTestRenderer::from_render_state(rs))
        .build_ui(|ui| ed.borrow_mut().ui(ui));
    h.run();
    let img = h.render().expect("render");
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("editor-shots");
    std::fs::create_dir_all(&dir).unwrap();
    img.save(dir.join("page-tabs.png")).unwrap();

    use egui_kittest::kittest::Queryable;
    let one = h.get_by_label("Page 1").rect();
    let two = h.get_by_label("Page 2").rect();
    assert!(one.right() <= two.left() + 1.0, "tabs side by side: {one:?} {two:?}");
    // The bottom rows of each tab, below its text: the shown tab is open to the page area, the
    // other sits on the dark baseline.
    let dark_at_bottom = |r: egui::Rect| {
        let bottom = r.bottom() as u32;
        (bottom.saturating_sub(4)..bottom).any(|y| {
            let p = img.get_pixel(r.center().x as u32, y).0;
            p[0] < 80 && p[1] < 80 && p[2] < 80
        })
    };
    assert!(!dark_at_bottom(one), "the shown tab is joined to the page area");
    assert!(dark_at_bottom(two), "the other tab sits on the baseline");
    // Right of the tabs, top to bottom, as measured on the original: the light strip, the black
    // baseline, a white line, light rows, a grey line, then the stage.
    let x = two.right() as u32 + 40;
    let column: Vec<[u8; 3]> = (0..img.height())
        .map(|y| {
            let p = img.get_pixel(x, y).0;
            [p[0], p[1], p[2]]
        })
        .collect();
    let mut runs: Vec<[u8; 3]> = Vec::new();
    for p in column.iter().skip_while(|p| **p != [245, 245, 245]) {
        if runs.last() != Some(p) {
            runs.push(*p);
        }
    }
    let want = [[245; 3], [0; 3], [255; 3], [245; 3], [166; 3], [220; 3]];
    assert_eq!(&runs[..want.len()], &want, "the strip's rows right of the tabs");
}

/// A two-page project saved by the original (R12), its second page renamed "A&B p". It lives in
/// the git-ignored `context/` (the original's output never enters git), so the test is skipped
/// where it is missing.
#[test]
fn a_two_page_project_saved_by_the_original_switches_pages() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("context/dumps/r12/r12-pages.sbm");
    if !path.exists() {
        eprintln!("skipped: {} is not on this machine", path.display());
        return;
    }
    let mut ed = Editor::open(&path, Extras::none()).unwrap();
    let want = ProjectPages::load(&Document::read(&path).unwrap());
    assert_eq!(ed.page_count(), 2);
    assert_eq!(ed.page_name(0).as_deref(), Some("Page 1"));
    assert_eq!(ed.page_name(1).as_deref(), Some("A&B p"));
    assert_eq!(ed.page, want.pages[0].page);
    assert!(ed.next_page());
    assert_eq!(ed.page, want.pages[1].page);
    eprintln!("page 1: {} items, page 2: {} items", want.pages[0].page.len(), ed.page.len());
}
