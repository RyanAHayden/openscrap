//! Moved objects snap to the lines of the other objects and of the page: which lines, how close,
//! the guide lines that show it, and what stops it. The rules are in research/snapping.md,
//! "Snapping to objects and middles".

use std::cell::RefCell;
use std::path::Path;
use std::time::{Duration, Instant};

use eframe::egui_wgpu;
use egui::{Event, Modifiers, PointerButton, Pos2, pos2, vec2};
use egui_kittest::Harness;
use openscrap::editor::{Editor, SNAP_GUIDE, SNAP_REACH, SnapGuide, bounds};
use openscrap::features::Extras;
use openscrap::model::{ItemId, ItemKind, Page, Placement, Size, TextItem};
use openscrap::page_render::{Gpu, Images, render_page, text_ink};

const NONE: Modifiers = Modifiers::NONE;
const SHIFT: Modifiers = Modifiers::SHIFT;
const CTRL: Modifiers = Modifiers::COMMAND;

const PAGE: Size = Size { width: 10.0, height: 8.0 };
/// What is moved. With one of its lines on one of `OTHER`'s, its other lines are on none.
const MOVED: Placement =
    Placement { x: 0.5, y: 5.6, size: Size { width: 1.3, height: 0.9 }, rotation: 0.0 };
const OTHER: Placement =
    Placement { x: 4.0, y: 3.0, size: Size { width: 3.0, height: 1.6 }, rotation: 0.0 };

fn photo() -> ItemKind {
    ItemKind::Photo { source: String::new() }
}

/// An editor at 60 points per inch on a page of these photos.
fn editor(photos: &[Placement]) -> (RefCell<Editor>, Vec<ItemId>) {
    let mut page = Page::new(PAGE);
    let ids = photos.iter().map(|at| page.add(photo(), *at)).collect();
    let mut editor = Editor::new(page, Extras::none());
    editor.points_per_inch = 60.0;
    (RefCell::new(editor), ids)
}

/// The editor in a window, with a pointer that drags on it.
struct Window<'a> {
    harness: Harness<'a>,
    editor: &'a RefCell<Editor>,
    at: Pos2,
}

impl<'a> Window<'a> {
    fn new(editor: &'a RefCell<Editor>) -> Window<'a> {
        Window::with(editor, Harness::builder())
    }

    fn with(editor: &'a RefCell<Editor>, builder: egui_kittest::HarnessBuilder<()>) -> Window<'a> {
        let harness =
            builder.with_size(vec2(1000.0, 800.0)).build_ui(|ui| editor.borrow_mut().ui(ui));
        let mut window = Window { harness, editor, at: Pos2::ZERO };
        window.harness.run();
        window
    }

    fn move_to(&mut self, at: Pos2) {
        self.at = at;
        self.harness.event(Event::PointerMoved(at));
        self.harness.step();
    }

    fn button(&mut self, pressed: bool) {
        self.harness.event(Event::PointerButton {
            pos: self.at,
            button: PointerButton::Primary,
            pressed,
            modifiers: NONE,
        });
        self.harness.step();
    }

    /// Press on this page point.
    fn grab(&mut self, point: (f64, f64)) {
        let at = self.editor.borrow().to_screen(point);
        self.move_to(at);
        self.button(true);
    }

    /// Move the pointer by this many inches with these keys held, in a few steps.
    fn carry(&mut self, by: (f64, f64), held: Modifiers) {
        self.harness.event(Event::ModifiersChanged(held));
        let from = self.at;
        let by = vec2(by.0 as f32, by.1 as f32) * self.editor.borrow().points_per_inch;
        for part in 1..=4 {
            self.move_to(from + by * (part as f32 / 4.0));
        }
    }

    fn placement(&self, id: ItemId) -> Placement {
        self.editor.borrow().page.placement(id).unwrap()
    }

    fn guides(&self) -> Vec<SnapGuide> {
        self.editor.borrow().snap_guides()
    }
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-5
}

#[track_caller]
fn assert_at(p: Placement, x: f64, y: f64, what: &str) {
    assert!(near(p.x, x) && near(p.y, y), "{what}: at {}, {}, not {x}, {y}", p.x, p.y);
}

/// Where the upright guide lines are, and the level ones.
fn places(guides: &[SnapGuide]) -> (Vec<f64>, Vec<f64>) {
    let (upright, level): (Vec<SnapGuide>, Vec<SnapGuide>) =
        guides.iter().copied().partition(|g| g.from.0 == g.to.0);
    (upright.iter().map(|g| g.from.0).collect(), level.iter().map(|g| g.from.1).collect())
}

/// Move the last of these photos so that its left, middle or right comes 2 screen points from the
/// line at `line`, and the same for its top, middle and bottom.
fn each_line(photos: &[Placement], across: [f64; 3], down: [f64; 3]) {
    let start = *photos.last().unwrap();
    let gap = 2.0 / 60.0;
    for (line, own, off) in (0..18).map(|i| (i / 6, i / 2 % 3, [gap, -gap][i % 2])) {
        let part = own as f64 / 2.0;
        let (x, y) =
            (across[line] - part * start.size.width, down[line] - part * start.size.height);
        for (to, sideways) in [((x, start.y), true), ((start.x, y), false)] {
            let what = format!("line {line}, own {own}, off {off}, sideways {sideways}");
            let (editor, ids) = editor(photos);
            let mut window = Window::new(&editor);
            window.grab(start.centre());
            let free = if sideways { (to.0 + off, to.1) } else { (to.0, to.1 + off) };
            window.carry((free.0 - start.x, free.1 - start.y), NONE);
            assert_at(window.placement(*ids.last().unwrap()), to.0, to.1, &what);
            let (upright, level) = places(&window.guides());
            let (shown, none) = if sideways { (upright, level) } else { (level, upright) };
            let wanted = if sideways { across[line] } else { down[line] };
            assert!(shown.len() == 1 && near(shown[0], wanted), "{what}: {shown:?}");
            assert!(none.is_empty(), "{what}: {none:?}");
        }
    }
}

#[test]
fn each_line_of_what_is_moved_snaps_to_each_line_of_another_object() {
    each_line(&[OTHER, MOVED], [4.0, 5.5, 7.0], [3.0, 3.8, 4.6]);
}

#[test]
fn each_line_of_what_is_moved_snaps_to_the_pages_edges_and_middle() {
    each_line(&[MOVED], [0.0, 5.0, 10.0], [0.0, 4.0, 8.0]);
}

#[test]
fn the_reach_is_8_screen_points_at_every_zoom() {
    assert_eq!(SNAP_REACH, 8.0);
    for zoom in [40.0, 80.0] {
        for (gap, snaps) in [(7.5, true), (-7.5, true), (8.5, false), (-8.5, false)] {
            let (editor, ids) = editor(&[OTHER, MOVED]);
            editor.borrow_mut().points_per_inch = zoom;
            let mut window = Window::new(&editor);
            window.grab(MOVED.centre());
            // The right side to the other's left, with no other line near.
            let on = OTHER.x - MOVED.size.width;
            let free = on + gap / f64::from(zoom);
            window.carry((free - MOVED.x, 0.0), NONE);
            let what = format!("{gap} points at {zoom} points per inch");
            let x = if snaps { on } else { free };
            assert_at(window.placement(ids[1]), x, MOVED.y, &what);
            assert_eq!(window.guides().len(), usize::from(snaps), "{what}");
        }
    }
}

#[test]
fn the_nearest_line_wins_and_each_direction_goes_by_itself() {
    // Two lefts 6 screen points apart; the pointer brings the moved one 2 from the second.
    let first = Placement::new(4.0, 0.7, 2.2, 1.0);
    let second = Placement::new(4.1, 2.2, 2.7, 1.1);
    let (editor, ids) = editor(&[first, second, MOVED]);
    let mut window = Window::new(&editor);
    window.grab(MOVED.centre());
    let free = (4.1 - 2.0 / 60.0, 4.0 - 0.45 + 5.0 / 60.0);
    window.carry((free.0 - MOVED.x, free.1 - MOVED.y), NONE);
    // Across it is on the second photo's left, and down its middle is on the page's.
    assert_at(window.placement(ids[2]), 4.1, 3.55, "both ways");
    let (upright, level) = places(&window.guides());
    assert!(upright.len() == 1 && near(upright[0], 4.1), "{upright:?}");
    assert!(level.len() == 1 && near(level[0], 4.0), "{level:?}");
    // Past the reach it is back under the pointer.
    window.carry((0.0, 0.2), NONE);
    assert_at(window.placement(ids[2]), 4.1, free.1 + 0.2, "only across");
}

#[test]
fn guide_lines_go_along_both_objects_and_only_while_the_button_is_held() {
    let (editor, ids) = editor(&[OTHER, Placement { x: 1.0, y: 5.6, ..OTHER }]);
    let mut window = Window::new(&editor);
    window.grab((2.5, 6.35));
    assert_eq!(window.guides(), [], "pressed, not moved");
    window.carry((3.0 + 0.05, 0.0), NONE);
    // As wide as the other: all three lines meet, each with its guide.
    let guides = window.guides();
    assert_eq!(guides.len(), 3, "{guides:?}");
    for (guide, x) in guides.iter().zip([4.0, 5.5, 7.0]) {
        assert!(near(guide.from.0, x) && near(guide.to.0, x), "{guide:?}");
        assert!(near(guide.from.1, 3.0) && near(guide.to.1, 7.2), "{guide:?}");
    }
    // Held still, they stay.
    window.harness.run();
    assert_eq!(window.guides(), guides);
    window.button(false);
    assert_eq!(window.guides(), []);
    assert_at(window.placement(ids[1]), 4.0, 5.6, "let go");
    assert!(editor.borrow_mut().undo());
    assert_at(editor.borrow().page.placement(ids[1]).unwrap(), 1.0, 5.6, "one Undo");
}

#[test]
fn ctrl_stops_it_while_it_is_held() {
    let (editor, ids) = editor(&[OTHER, MOVED]);
    let mut window = Window::new(&editor);
    window.grab(MOVED.centre());
    window.carry((3.5 + 0.05, 0.0), CTRL);
    assert_at(window.placement(ids[1]), 4.05, 5.6, "with Ctrl");
    assert_eq!(window.guides(), []);
    window.carry((-0.02, 0.0), NONE);
    assert_at(window.placement(ids[1]), 4.0, 5.6, "Ctrl let go");
    window.carry((0.01, 0.0), CTRL);
    assert_at(window.placement(ids[1]), 4.04, 5.6, "Ctrl pressed again");
    assert_eq!(window.guides(), []);
}

#[test]
fn the_switch_is_on_at_first_and_off_stops_every_snap() {
    for by in [(3.55, 0.0), (-0.45, 0.0), (0.0, -1.05), (0.0, 1.45)] {
        let (editor, ids) = editor(&[OTHER, MOVED]);
        assert!(editor.borrow().snap);
        editor.borrow_mut().snap = false;
        let mut window = Window::new(&editor);
        window.grab(MOVED.centre());
        window.carry(by, NONE);
        assert_at(window.placement(ids[1]), MOVED.x + by.0, MOVED.y + by.1, "off");
        assert_eq!(window.guides(), []);
        // The same place, reached with it on, snaps.
        editor.borrow_mut().snap = true;
        window.carry((0.001, 0.001), NONE);
        assert_eq!(window.guides().len(), 1, "on, moved by {by:?}");
    }
}

#[test]
fn a_move_kept_sideways_snaps_only_sideways() {
    // Its top is 3 screen points from the other's bottom.
    let start = Placement { y: 4.65, ..MOVED };
    let (editor, ids) = editor(&[OTHER, start]);
    let mut window = Window::new(&editor);
    window.grab(start.centre());
    window.carry((3.55, 0.0), SHIFT);
    assert_at(window.placement(ids[1]), 4.0, 4.65, "with Shift");
    let (upright, level) = places(&window.guides());
    assert_eq!((upright.len(), level.len()), (1, 0));
}

#[test]
fn ctrl_and_the_switch_also_free_the_direction_shift_keeps_still() {
    for by_switch in [false, true] {
        let (editor, ids) = editor(&[OTHER, MOVED]);
        let mut window = Window::new(&editor);
        window.grab(MOVED.centre());
        // Its top on the other's bottom, then sideways.
        window.carry((0.0, 4.65 - MOVED.y), NONE);
        window.carry((0.3, 0.0), SHIFT);
        assert_at(window.placement(ids[1]), 0.8, 4.6, "Shift keeps the snap");
        assert_eq!(window.guides().len(), 1);
        editor.borrow_mut().snap = !by_switch;
        window.carry((0.3, 0.0), if by_switch { SHIFT } else { SHIFT | CTRL });
        assert_at(window.placement(ids[1]), 1.1, 4.65, "free");
        assert_eq!(window.guides(), []);
    }
}

#[test]
fn several_objects_and_a_group_are_one_box_and_no_targets() {
    // The box round them is 0.5 to 3.5 across: neither has its middle, 2.0, or both its sides.
    let (a, b) = (Placement::new(0.5, 5.0, 0.8, 0.9), Placement::new(2.4, 6.1, 1.1, 0.7));
    for grouped in [false, true] {
        let (editor, ids) = editor(&[OTHER, a, b]);
        let mut moved = vec![ids[1], ids[2]];
        if grouped {
            moved = vec![editor.borrow_mut().page.group_objects(&moved).unwrap()];
        }
        editor.borrow_mut().select(moved);
        let mut window = Window::new(&editor);
        window.grab(b.centre());
        // A little: they stay where they are but for this, not caught by their own lines.
        window.carry((0.05, 0.0), NONE);
        assert_at(window.placement(ids[1]), 0.55, 5.0, "a small move");
        // The box's middle to 4, the other's left.
        window.carry((1.98, 0.0), NONE);
        assert_at(window.placement(ids[1]), 2.5, 5.0, "the first");
        assert_at(window.placement(ids[2]), 4.4, 6.1, "the second");
        let (upright, _) = places(&window.guides());
        // Its right is on the other's middle too, as wide as they are.
        assert!(near(upright[0], 4.0) && near(upright[1], 5.5), "{upright:?}");
    }
}

#[test]
fn a_group_is_one_target_and_a_pinned_or_locked_object_is_one_too() {
    let (a, b) = (Placement::new(4.0, 1.0, 0.9, 0.9), Placement::new(6.1, 2.4, 0.9, 0.9));
    // Its left near the middle of the box round both, 5.5, and its right near the first's alone, 4.9.
    for (free, x) in [(5.53, 5.5), (4.54, 4.54)] {
        let start = Placement { size: Size::new(0.31, 0.9), ..MOVED };
        let (editor, ids) = editor(&[a, b, start]);
        editor.borrow_mut().page.group_objects(&ids[..2]).unwrap();
        let mut window = Window::new(&editor);
        window.grab(start.centre());
        window.carry((free - start.x, 0.0), NONE);
        assert_at(window.placement(ids[2]), x, start.y, &format!("from {free}"));
    }
    for pinned in [true, false] {
        let (editor, ids) = editor(&[OTHER, MOVED]);
        match pinned {
            true => editor.borrow_mut().page.set_pinned(ids[0], true),
            false => editor.borrow_mut().page.set_locked(ids[0], true),
        }
        let mut window = Window::new(&editor);
        window.grab(MOVED.centre());
        window.carry((3.55, 0.0), NONE);
        assert_at(window.placement(ids[1]), 4.0, 5.6, "to one that cannot be moved");
    }
}

#[test]
fn a_turned_object_is_a_target_by_its_corners_and_a_text_by_its_letters() {
    let text = TextItem::ribbon("Ribbon");
    let letters = text_ink(&OTHER, &text, &Images::new()).unwrap();
    let turned = OTHER.rotated(30.0);
    for (kind, place, left) in
        [(photo(), turned, bounds(&turned)[0].0), (ItemKind::Text(text), OTHER, letters[0].0)]
    {
        let mut page = Page::new(PAGE);
        page.add(kind, place);
        let id = page.add(photo(), MOVED);
        let mut made = Editor::new(page, Extras::none());
        made.points_per_inch = 60.0;
        let editor = RefCell::new(made);
        let mut window = Window::new(&editor);
        window.grab(MOVED.centre());
        // Its right side to the target's left.
        window.carry((left - 1.3 + 0.03 - MOVED.x, 0.0), NONE);
        assert_at(window.placement(id), left - 1.3, MOVED.y, "to its left");
    }
}

/// egui's wgpu device, for the editor and egui_kittest's renderer to share, or `None` when this
/// machine has none. Set `OPENSCRAP_REQUIRE_GPU=1` to make that a failure instead of a skip.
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

/// How many pixels of a picture have the guide lines' colour.
fn guide_pixels(picture: &image::RgbaImage) -> usize {
    let near = |p: &image::Rgba<u8>| (0..3).all(|c| p[c].abs_diff(SNAP_GUIDE[c]) < 12);
    picture.pixels().filter(|p| near(p)).count()
}

#[test]
fn the_window_shows_the_guide_lines_and_an_export_does_not() {
    let Some(rs) = render_state() else { return };
    let (editor, _) = editor(&[OTHER, MOVED]);
    editor.borrow_mut().attach_gpu(&rs).unwrap();
    let renderer = egui_kittest::wgpu::WgpuTestRenderer::from_render_state(rs.clone());
    let mut window = Window::with(&editor, Harness::builder().renderer(renderer));
    window.grab(MOVED.centre());
    window.carry((3.55, 2.0 * 0.45), NONE);
    window.harness.run();
    let shown = window.harness.render().unwrap();
    shown.save(Path::new(env!("CARGO_TARGET_TMPDIR")).join("snap-guides.png")).unwrap();
    // One from the other's top to the moved one's bottom, 3 to 6.5 or more at 60 pixels an inch.
    let pixels = guide_pixels(&shown);
    assert!((200..1500).contains(&pixels), "{pixels} pixels: thin lines, that are there");

    let page = editor.borrow().page.clone();
    let mut images = editor.borrow().images.clone();
    let mut gpu = Gpu::new(rs.device.clone(), rs.queue.clone()).unwrap();
    let exported = render_page(&mut gpu, &page, &mut images, 60.0).unwrap();
    assert_eq!(guide_pixels(&exported), 0, "an export during the drag");

    window.button(false);
    window.harness.run();
    assert_eq!(guide_pixels(&window.harness.render().unwrap()), 0, "let go");
}

/// How long the first frame of a drag takes, when the lines are measured, and the quickest of the
/// frames after it.
fn drag_times(snap: bool) -> (Duration, Duration) {
    let mut page = Page::new(PAGE);
    for i in 0..60 {
        let place = Placement::new(f64::from(i % 10) * 0.97, f64::from(i / 10) * 1.27, 0.8, 0.9);
        let text = ItemKind::Text(TextItem::caption("Summer by the sea"));
        page.add(if i % 3 == 0 { text } else { photo() }, place.rotated(f64::from(i % 7)));
    }
    let id = page.add(photo(), MOVED);
    let mut made = Editor::new(page, Extras::none());
    made.points_per_inch = 60.0;
    made.snap = snap;
    let editor = RefCell::new(made);
    let mut window = Window::new(&editor);
    window.grab(MOVED.centre());
    let mut times = (0..60).map(|i| {
        let to = window.at + vec2(7.0, if i % 2 == 0 { 3.0 } else { -5.0 });
        let start = Instant::now();
        window.move_to(to);
        start.elapsed()
    });
    let first = times.next().unwrap();
    let rest = times.min().unwrap();
    assert!(window.placement(id).x > 5.0, "it moved");
    (first, rest)
}

#[test]
fn a_drag_on_a_page_of_60_objects_stays_quick() {
    // The best of a few: what else the machine does only ever makes a frame slower.
    let best = |snap| {
        let runs: Vec<_> = (0..5).map(|_| drag_times(snap)).collect();
        (runs.iter().map(|r| r.0).min().unwrap(), runs.iter().map(|r| r.1).min().unwrap())
    };
    let (on, off) = (best(true), best(false));
    println!("first frame {:?}, then {:?}; without snapping {:?}, {:?}", on.0, on.1, off.0, off.1);
    // A frame at 60 a second is 16 ms.
    assert!(on.0 < Duration::from_millis(16), "the first frame of a drag: {:?}", on.0);
    assert!(on.1 < off.1 + Duration::from_millis(2), "a frame: {:?}, not {:?}", on.1, off.1);
}

#[test]
fn the_pointer_is_free_of_what_is_off_the_drag() {
    // A drag that began far from every line and stays there moves with the pointer.
    let (editor, ids) = editor(&[OTHER, MOVED]);
    let mut window = Window::new(&editor);
    window.grab(MOVED.centre());
    window.carry((0.7, 0.3), NONE);
    assert_at(window.placement(ids[1]), 1.2, 5.9, "no line near");
    assert_eq!(window.guides(), []);
    window.move_to(pos2(window.at.x + 6.0, window.at.y));
    assert_at(window.placement(ids[1]), 1.3, 5.9, "one more step");
}
