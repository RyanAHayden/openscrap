//! The page editor: selecting, moving, and the outlines drawn round the selected item and round an
//! item that uses an extra. The last test renders the editor headless and checks the screenshot.

use egui::{Pos2, vec2};
use openscrap::editor::{Editor, OutlineKind, Pointer, SELECTED_OUTLINE, STAGE, contains, corners};
use openscrap::features::{ACCENT, Extra, Extras};
use openscrap::model::{ItemKind, Page, Placement, Size};

fn extras_on(list: &str) -> Extras {
    Extras::from_sources(None, Some(list))
}

fn close(a: (f64, f64), b: (f64, f64)) -> bool {
    (a.0 - b.0).abs() < 1e-9 && (a.1 - b.1).abs() < 1e-9
}

#[test]
fn corners_turn_clockwise_about_the_centre() {
    let p = Placement::new(1.0, 1.0, 2.0, 2.0).rotated(90.0);
    let c = corners(&p);
    // Turned a quarter clockwise (y down), the top-left corner goes to the top-right.
    assert!(close(c[0], (3.0, 1.0)), "{c:?}");
    assert!(close(c[1], (3.0, 3.0)), "{c:?}");
}

#[test]
fn a_click_on_a_turned_corner_hits_the_item() {
    let p = Placement::new(0.0, 0.0, 4.0, 1.0).rotated(45.0);
    // Inside the turned frame but outside the unturned box.
    assert!(contains(&p, (3.2, 1.7)));
    // Inside the unturned box but outside the turned frame.
    assert!(!contains(&p, (0.1, 0.1)));
}

#[test]
fn click_selects_the_topmost_item_and_bare_paper_deselects() {
    let mut page = Page::new(Size::new(12.0, 12.0));
    let below =
        page.add(ItemKind::Photo { source: "a.jpg".into() }, Placement::new(1.0, 1.0, 4.0, 4.0));
    let above =
        page.add(ItemKind::Photo { source: "b.jpg".into() }, Placement::new(3.0, 3.0, 4.0, 4.0));
    let mut ed = Editor::new(page, Extras::none());
    ed.click((4.0, 4.0));
    assert_eq!(ed.selected, Some(above));
    ed.click((1.5, 1.5));
    assert_eq!(ed.selected, Some(below));
    ed.click((11.0, 11.0));
    assert_eq!(ed.selected, None);
}

#[test]
fn selected_item_gets_the_originals_outline_on_top() {
    let mut ed = Editor::sample(extras_on("remove-background"));
    let selected = ed.selected.expect("the sample selects a photo");
    let outlines = ed.outlines();
    let last = outlines.last().expect("outlines");
    assert_eq!(last.item, selected);
    assert_eq!(last.kind, OutlineKind::Selected);
    ed.selected = None;
    assert!(ed.outlines().iter().all(|o| o.kind != OutlineKind::Selected));
}

#[test]
fn an_item_using_an_extra_is_highlighted_only_while_the_extra_is_on() {
    let on = Editor::sample(extras_on("remove-background"));
    let extra: Vec<_> = on
        .outlines()
        .into_iter()
        .filter_map(|o| match o.kind {
            OutlineKind::Extra(h) => Some((o.item, h)),
            OutlineKind::Selected => None,
        })
        .collect();
    assert_eq!(extra.len(), 1);
    let (item, h) = extra[0];
    assert_eq!(on.uses(item), vec![Extra::RemoveBackground]);
    assert_eq!(Some(h), on.extras.highlight(Extra::RemoveBackground));
    assert_ne!(Some(item), on.selected, "the sample shows the extra beside the selection");

    for off in [Extras::none(), extras_on("clipart-search")] {
        let ed = Editor::sample(off);
        assert!(ed.outlines().iter().all(|o| matches!(o.kind, OutlineKind::Selected)));
    }
}

#[test]
fn dragging_moves_by_the_page_distance() {
    let mut page = Page::new(Size::new(12.0, 12.0));
    let id =
        page.add(ItemKind::Photo { source: "a.jpg".into() }, Placement::new(1.0, 1.0, 2.0, 2.0));
    let mut ed = Editor::new(page, Extras::none());
    ed.move_by(id, 0.5, -0.25);
    let p = ed.page.get(id).unwrap().placement;
    assert!(close((p.x, p.y), (1.5, 0.75)));
}

#[test]
fn a_drag_on_the_screen_selects_and_moves_the_photo() {
    // No renderer: egui runs the frames and the pointer events, nothing is drawn to pixels.
    let ed = std::cell::RefCell::new(Editor::sample(Extras::none()));
    let mut h = egui_kittest::Harness::builder()
        .with_size(vec2(560.0, 520.0))
        .build_ui(|ui| ed.borrow_mut().ui(ui));
    h.run();
    let (id, before, from) = {
        let e = ed.borrow();
        let it = e.page.items().iter().find(|it| !e.uses(it.id).is_empty()).unwrap();
        let p = it.placement;
        (it.id, p, e.to_screen((p.x + p.size.width / 2.0, p.y + p.size.height / 2.0)))
    };
    let to = from + vec2(40.0, 20.0); // one inch right, half an inch down at 40 points per inch
    h.hover_at(from);
    h.run();
    h.drag_at(from);
    h.run();
    for k in 1..=4 {
        h.hover_at(from + (to - from) * (k as f32 / 4.0));
        h.run();
    }
    h.drop_at(to);
    h.run();
    drop(h);
    let e = ed.into_inner();
    assert_eq!(e.selected, Some(id));
    let after = e.page.get(id).unwrap().placement;
    assert!((after.x - before.x - 1.0).abs() < 0.01, "dx {}", after.x - before.x);
    assert!((after.y - before.y - 0.5).abs() < 0.01, "dy {}", after.y - before.y);
}

// ------------------------------------------------------------------ headless screenshot

/// A wgpu device for egui's renderer, or `None` when this machine has none (no GPU and no software
/// Vulkan). Set `OPENSCRAP_REQUIRE_GPU=1` to make that a failure instead of a skip.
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
            eprintln!(
                "skipped: no wgpu adapter on this machine (set OPENSCRAP_REQUIRE_GPU=1 to fail)"
            );
            None
        }
        Err(e) => std::panic::resume_unwind(e),
    }
}

/// Pixels of exactly this colour within `pad` points of an item's turned frame.
fn count_near(
    img: &image::RgbaImage,
    ed: &Editor,
    item: openscrap::model::ItemId,
    rgb: [u8; 3],
    pad: f32,
) -> usize {
    count_like(img, ed, item, rgb, pad, 0)
}

/// Pixels within `tolerance` of this colour on each channel, within `pad` points of an item's
/// turned frame (a one-pixel line on a turned item is smoothed into its neighbours).
fn count_like(
    img: &image::RgbaImage,
    ed: &Editor,
    item: openscrap::model::ItemId,
    rgb: [u8; 3],
    pad: f32,
    tolerance: u8,
) -> usize {
    let corners: Vec<Pos2> =
        corners(&ed.page.get(item).unwrap().placement).iter().map(|c| ed.to_screen(*c)).collect();
    let min = corners.iter().fold(Pos2::new(f32::MAX, f32::MAX), |m, p| m.min(*p)) - vec2(pad, pad);
    let max = corners.iter().fold(Pos2::new(f32::MIN, f32::MIN), |m, p| m.max(*p)) + vec2(pad, pad);
    let mut n = 0;
    for y in (min.y.max(0.0) as u32)..(max.y.min(img.height() as f32) as u32) {
        for x in (min.x.max(0.0) as u32)..(max.x.min(img.width() as f32) as u32) {
            let p = img.get_pixel(x, y);
            if (0..3).all(|i| p[i].abs_diff(rgb[i]) <= tolerance) {
                n += 1;
            }
        }
    }
    n
}

fn count_all(img: &image::RgbaImage, rgb: [u8; 3]) -> usize {
    img.pixels().filter(|p| p[0] == rgb[0] && p[1] == rgb[1] && p[2] == rgb[2]).count()
}

/// Save a screenshot under the tests' temp folder.
fn save(img: &image::RgbaImage, name: &str) {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("editor-shots");
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join(format!("{name}.png"));
    img.save(&path).unwrap();
    eprintln!("screenshot: {}", path.display());
}

#[test]
fn screenshot_shows_the_extra_outline_beside_the_selected_one() {
    let Some(rs) = render_state() else { return };
    let rgb = |c: [u8; 4]| [c[0], c[1], c[2]];

    let ed = std::cell::RefCell::new(Editor::sample(extras_on("remove-background")));
    let mut h = egui_kittest::Harness::builder()
        .with_size(vec2(560.0, 520.0))
        .renderer(egui_kittest::wgpu::WgpuTestRenderer::from_render_state(rs))
        .build_ui(|ui| ed.borrow_mut().ui(ui));
    h.run();
    let img = h.render().expect("render");
    save(&img, "extra-beside-selected");

    let (selected, marked) = {
        let ed = ed.borrow();
        let marked = ed.page.items().iter().find(|it| !ed.uses(it.id).is_empty()).unwrap().id;
        (ed.selected.unwrap(), marked)
    };
    let selected_near_selected = {
        let ed = ed.borrow();
        // The stage is the original's grey.
        let stage = ed.to_screen((-0.2, 6.0));
        assert_eq!(&img.get_pixel(stage.x as u32, stage.y as u32).0[..3], &STAGE[..3]);
        // The accent outline and badge round the item using the extra, the original's selected
        // outline and handles round the selected one, each drawn in its own exact colour.
        let accent = count_near(&img, &ed, marked, rgb(ACCENT), 24.0);
        let sel = count_like(&img, &ed, selected, rgb(SELECTED_OUTLINE), 6.0, 24);
        assert!(accent > 300, "accent pixels round the marked photo: {accent}");
        assert!(sel > 300, "selected-outline pixels: {sel}");
        // The accent stays off the selected item: the two looks stay apart.
        assert_eq!(count_near(&img, &ed, selected, rgb(ACCENT), 0.0), 0);
        assert_eq!(count_all(&img, rgb(ACCENT)), accent);
        sel
    };

    // With the extra off, no accent anywhere; the selected outline is unchanged.
    ed.borrow_mut().extras = Extras::none();
    h.run();
    let off = h.render().expect("render");
    save(&off, "extra-off");
    assert_eq!(count_all(&off, rgb(ACCENT)), 0);
    let ed_ref = ed.borrow();
    assert_eq!(
        count_like(&off, &ed_ref, selected, rgb(SELECTED_OUTLINE), 6.0, 24),
        selected_near_selected
    );
}

#[test]
fn screenshot_shows_the_rotate_pointer_outside_a_corner() {
    let Some(rs) = render_state() else { return };
    let ed = std::cell::RefCell::new(Editor::sample(Extras::none()));
    let mut h = egui_kittest::Harness::builder()
        .with_size(vec2(560.0, 520.0))
        .renderer(egui_kittest::wgpu::WgpuTestRenderer::from_render_state(rs))
        .build_ui(|ui| ed.borrow_mut().ui(ui));
    h.run();
    // Just outside the selected item's bottom-right corner, out along its diagonal.
    let at = {
        let ed = ed.borrow();
        let p = ed.page.get(ed.selected.unwrap()).unwrap().placement;
        let c = corners(&p).map(|c| ed.to_screen(c));
        let centre = c[0] + (c[2] - c[0]) / 2.0;
        c[2] + (c[2] - centre).normalized() * 10.0
    };
    assert_eq!(ed.borrow().pointer_at(at), Pointer::Rotate);
    h.hover_at(at);
    h.run();
    let img = h.render().expect("render");
    save(&img, "rotate-pointer");
    // The drawn curved arrow: black pixels round the pointer, none there before.
    let black = (at.y as u32 - 12..at.y as u32 + 12)
        .flat_map(|y| (at.x as u32 - 12..at.x as u32 + 12).map(move |x| (x, y)))
        .filter(|&(x, y)| img.get_pixel(x, y).0[..3] == [0, 0, 0])
        .count();
    assert!(black > 10, "black pixels of the rotate pointer: {black}");
}
