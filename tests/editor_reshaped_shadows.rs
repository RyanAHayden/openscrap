//! While an object is resized, turned or bent with the mouse, its shadow is the one made before,
//! stretched and turned with it, or a soft copy of a bent text's letters: no frame waits for a sharp
//! one. Once the object is let go the sharp one comes by itself, and the page is as an editor has it
//! that never had the object otherwise.

use eframe::egui_wgpu::{RenderState, RendererOptions};
use egui::{
    CentralPanel, Context, Event, Frame, Modifiers, PointerButton, Pos2, RawInput, Rect, Vec2,
    ViewportId, ViewportInfo, vec2,
};
use image::{Rgba, RgbaImage};
use openscrap::app::device;
use openscrap::editor::{Editor, Handle};
use openscrap::features::Extras;
use openscrap::model::{
    ItemId, ItemKind, Mask, Page, PictureLook, Placement, Resolution, Shadow, ShadowStyle, Size,
    TextItem,
};
use openscrap::page_render::{Images, picture_from_rgba};
use vello::wgpu;

const WINDOW: (u32, u32) = (900, 700);

/// A graphics card, or `None` when this machine has none. Set `OPENSCRAP_REQUIRE_GPU=1` to make that
/// a failure instead of a skip.
fn card() -> Option<RenderState> {
    let instance =
        wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle_from_env());
    let configuration = device::configuration();
    let made = RenderState::create(&configuration, &instance, None, RendererOptions::default());
    match pollster::block_on(made) {
        Ok(card) => Some(card),
        Err(e) if std::env::var_os("OPENSCRAP_REQUIRE_GPU").is_none() => {
            eprintln!("skipped: no wgpu adapter: {e} (set OPENSCRAP_REQUIRE_GPU=1 to fail)");
            None
        }
        Err(e) => panic!("{e}"),
    }
}

/// A white page with one object that has a strong shadow.
fn page(kind: ItemKind, placement: Placement) -> (Page, ItemId, Images) {
    let mut images = Images::new();
    let photo = RgbaImage::from_fn(600, 450, |x, y| {
        Rgba([120 + (x / 6) as u8, 200 - (y / 5) as u8, 90, 255])
    });
    images.picture_added("photo", None, picture_from_rgba(photo));
    let mut page = Page::new(Size::new(8.0, 6.0));
    page.resolution = Resolution::per_inch(200.0);
    let id = page.add(kind, placement);
    let style = ShadowStyle { distance: 0.3, blur: 0.12, ..Shadow::default().style };
    let shadow = Shadow { enabled: true, global: false, style };
    page.set_look(id, PictureLook { shadow, ..PictureLook::default() }).unwrap();
    (page, id, images)
}

/// The editor in a window that is on no screen.
struct Window {
    editor: Editor,
    ctx: Context,
    card: RenderState,
    time: f64,
}

impl Window {
    fn new(card: RenderState, page: Page, images: &Images) -> Window {
        let mut editor = Editor::new(page, Extras::none());
        editor.images = images.clone();
        editor.attach_gpu(&card).unwrap();
        editor.fit_all();
        Window { editor, ctx: Context::default(), card, time: 0.0 }
    }

    fn frame(&mut self, events: Vec<Event>) {
        self.time += 1.0 / 60.0;
        let viewport =
            ViewportInfo { native_pixels_per_point: Some(1.0), ..ViewportInfo::default() };
        let size = vec2(WINDOW.0 as f32, WINDOW.1 as f32);
        let input = RawInput {
            viewports: [(ViewportId::ROOT, viewport)].into_iter().collect(),
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
            time: Some(self.time),
            events,
            ..RawInput::default()
        };
        let editor = &mut self.editor;
        let mut output = self.ctx.run_ui(input, |ui| {
            CentralPanel::default().frame(Frame::NONE).show(ui, |ui| editor.ui(ui));
        });
        // Only the page is looked at.
        output.textures_delta.clear();
        self.card.device.poll(wgpu::PollType::wait_indefinitely()).unwrap();
    }

    /// Frames in which nothing happens, until the page waits for nothing more.
    fn rest(&mut self) {
        for _ in 0..5 {
            self.frame(Vec::new());
        }
        while self.editor.page_loads() {
            std::thread::sleep(std::time::Duration::from_millis(2));
            self.frame(Vec::new());
        }
    }

    fn button(&mut self, pos: Pos2, pressed: bool) {
        let (button, modifiers) = (PointerButton::Primary, Modifiers::NONE);
        self.frame(vec![Event::PointerButton { pos, button, pressed, modifiers }]);
    }

    /// The page in view, as the window has it.
    fn shown(&self) -> RgbaImage {
        self.editor.page_on_screen().unwrap().unwrap()
    }
}

/// How far apart two drawings are: the largest difference of a colour, and the mean one.
fn apart(a: &RgbaImage, b: &RgbaImage) -> (u8, f64) {
    assert_eq!(a.dimensions(), b.dimensions());
    let off = a.pixels().zip(b.pixels()).map(|(a, b)| {
        let off = (0..3).map(|c| a[c].abs_diff(b[c])).max().unwrap();
        (off, f64::from(off))
    });
    let (most, sum) = off.fold((0, 0.0), |(most, sum), (off, more)| (most.max(off), sum + more));
    (most, sum / f64::from(a.width() * a.height()))
}

/// Keep what is shown to be looked at.
fn keep(what: &str, when: &str, shown: &RgbaImage) {
    let folder = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("reshaped-shadows");
    std::fs::create_dir_all(&folder).unwrap();
    shown.save(folder.join(format!("{} {when}.png", what.replace(' ', "-")))).unwrap();
}

/// Where to press for each of the drags.
fn corner(editor: &Editor) -> Pos2 {
    let corner = |(handle, _): &(Handle, Pos2)| *handle == Handle::Corner(2);
    editor.handles().into_iter().find(corner).unwrap().1
}

fn turning(editor: &Editor) -> Pos2 {
    let out = (0..60).map(|i| corner(editor) + Vec2::splat(i as f32));
    out.into_iter().find(|at| editor.handle_at(*at) == Some(Handle::Rotate)).unwrap()
}

fn dot(editor: &Editor) -> Pos2 {
    editor.control_dots()[1].1
}

#[test]
fn a_shadow_follows_its_object_and_gets_sharp_after_it() {
    let photo = || ItemKind::Photo { source: "photo".into() };
    let caption = || ItemKind::Text(TextItem::caption("Summer by the sea"));
    let ribbon = || ItemKind::Text(TextItem::ribbon("The best days of the year"));
    let place = Placement::new(1.5, 1.5, 3.0, 2.0);
    let wide = Placement::new(1.0, 1.5, 4.5, 1.2);
    type Press = fn(&Editor) -> Pos2;
    let drags: [(&str, ItemKind, Placement, Press, Vec2); 6] = [
        ("resize a photo", photo(), place, corner, vec2(12.0, 9.0)),
        ("resize a turned photo", photo(), place.rotated(25.0), corner, vec2(5.0, 9.0)),
        ("turn a photo", photo(), place, turning, vec2(-14.0, 6.0)),
        ("resize a caption", caption(), wide, corner, vec2(8.0, 10.0)),
        ("turn a caption", caption(), wide, turning, vec2(-8.0, 9.0)),
        ("bend a ribbon text", ribbon(), wide, dot, vec2(4.0, -9.0)),
    ];
    for (what, kind, placement, press, step) in drags {
        let Some(theirs) = card() else { return };
        let (page, id, images) = page(kind, placement);
        let mut window = Window::new(theirs, page, &images);
        window.rest();
        window.editor.select(vec![id]);
        window.rest();
        keep(what, "0 before", &window.shown());
        let from = press(&window.editor);
        window.frame(vec![Event::PointerMoved(from)]);
        window.button(from, true);
        for i in 1..=10 {
            window.frame(vec![Event::PointerMoved(from + step * i as f32)]);
            assert!(window.editor.page_loads(), "{what}: a sharp shadow was waited for");
        }
        let meanwhile = window.shown();
        // Held still, it gets sharp too.
        window.rest();
        let held = window.shown();
        window.frame(vec![Event::PointerMoved(from + step * 11.0)]);
        window.frame(vec![Event::PointerMoved(from + step * 10.0)]);
        window.button(from + step * 10.0, false);
        window.rest();
        let shown = window.shown();

        let mut fresh = Window::new(card().unwrap(), window.editor.page.clone(), &images);
        fresh.rest();
        let anew = fresh.shown();
        keep(what, "1 meanwhile", &meanwhile);
        keep(what, "2 after", &shown);
        let (most, _) = apart(&shown, &anew);
        assert!(most <= 1, "{what}: {most} from the page drawn anew");
        let (most, _) = apart(&held, &anew);
        assert!(most <= 1, "{what}, held still: {most} from the page drawn anew");
        // While it was changed the shadow was there and in its place, only less sharp: much nearer to
        // the sharp one than none is.
        fresh.editor.page.set_look(id, PictureLook::default()).unwrap();
        fresh.rest();
        let (_, without) = apart(&fresh.shown(), &anew);
        let (_, off) = apart(&meanwhile, &anew);
        println!("{what}: {off:.2} off meanwhile, {without:.2} without a shadow");
        assert!(off < without / 4.0, "{what}: {off} off meanwhile, {without} without a shadow");
    }
}

/// Drag an object with the strongest blur there is, 50 pixels, by a handle to so many times its size.
/// How far the picture during the drag is from the one with the sharp shadow, at most; `None` without a
/// graphics card.
fn off_while_resized(
    what: &str,
    (mut page, id, images): (Page, ItemId, Images),
    shape: Option<Mask>,
    handle: Handle,
    times: f32,
) -> Option<u8> {
    let theirs = card()?;
    let style = ShadowStyle { distance: 0.15, blur: 0.25, ..Shadow::default().style };
    let shadow = Shadow { enabled: true, global: false, style };
    page.set_look(id, PictureLook { shadow, shape, ..PictureLook::default() }).unwrap();
    let width = page.items()[0].placement.size.width;
    let mut window = Window::new(theirs, page, &images);
    window.rest();
    window.editor.select(vec![id]);
    window.rest();
    let place = |handle| window.editor.handles().into_iter().find(|(h, _)| *h == handle).unwrap().1;
    let side = handle == Handle::Side(1);
    let opposite = if side { Handle::Side(3) } else { Handle::Corner(0) };
    let way = (place(handle) - place(opposite)) * (times - 1.0);
    // Just outside a side it would be turned.
    let from = place(handle) - if side { vec2(2.0, 0.0) } else { Vec2::ZERO };
    window.frame(vec![Event::PointerMoved(from)]);
    window.button(from, true);
    for i in 1..=20 {
        window.frame(vec![Event::PointerMoved(from + way * (i as f32 / 20.0))]);
        assert!(window.editor.page_loads(), "{what}: a sharp shadow was waited for");
    }
    let meanwhile = window.shown();
    window.rest();
    let held = window.shown();
    window.button(from + way, false);
    let now = window.editor.page.items()[0].placement.size.width;
    let wanted = width * f64::from(times);
    assert!((now / wanted - 1.0).abs() < 0.05, "{what}: {now} in wide, not {wanted}");
    keep(what, "1 meanwhile", &meanwhile);
    keep(what, "2 held", &held);
    let (most, mean) = apart(&meanwhile, &held);
    println!("{what}: {most} at most, {mean:.2} in the mean, from the sharp shadow");
    Some(most)
}

/// A shadow's blur is as wide on a large photo as on a small one: also while the photo is dragged to
/// another size.
#[test]
fn a_blur_keeps_its_width_while_a_photo_is_resized() {
    let small = Placement::new(0.8, 0.8, 2.4, 1.8);
    let large = Placement::new(0.8, 0.8, 4.8, 3.6);
    let oval = Mask { source: "oval".into(), invert: false };
    let white = RgbaImage::from_fn(300, 200, |x, y| {
        let (x, y) = (f64::from(x) / 150.0 - 1.0, f64::from(y) / 100.0 - 1.0);
        let grey = if x.hypot(y) < 1.0 { 255 } else { 0 };
        Rgba([grey, grey, grey, 255])
    });
    let (whole, corner, side) = (None, Handle::Corner(2), Handle::Side(1));
    let drags = [
        ("twice the size", small, whole.clone(), corner, 2.0),
        ("half the size", large, whole.clone(), corner, 0.5),
        ("turned, twice the size", small.rotated(20.0), whole.clone(), corner, 2.0),
        ("an oval, twice the size", small, Some(oval.clone()), corner, 2.0),
        ("twice as wide", small, whole, side, 2.0),
    ];
    let mut far = Vec::new();
    for (what, placement, shape, handle, times) in drags {
        let (page, id, mut images) = page(ItemKind::Photo { source: "photo".into() }, placement);
        images.mask_added(&oval, None, picture_from_rgba(white.clone()));
        let made = (page, id, images);
        let Some(most) = off_while_resized(what, made, shape, handle, times) else { return };
        if most > 12 {
            far.push(format!("{what}: {most}"));
        }
    }
    assert!(far.is_empty(), "too far from the sharp shadow: {far:?}");
}

/// So it is on a caption, and on journal and ribbon text.
#[test]
fn a_blur_keeps_its_width_while_a_caption_is_resized() {
    let small = Placement::new(0.8, 0.8, 2.6, 0.9);
    let large = Placement::new(0.8, 0.8, 5.2, 1.8);
    let plain = TextItem::caption("Summer by the sea");
    let mut outlined = plain.clone();
    outlined.style.outline.visible = true;
    outlined.style.outline.thickness = 0.04;
    let journal = TextItem::new("The best days of the year were by the sea", "", 24.0);
    let ribbon = TextItem::ribbon("The best days of the year");
    let (corner, side) = (Handle::Corner(2), Handle::Side(1));
    let drags = [
        ("a caption, twice the size", small, &plain, corner, 2.0),
        ("a caption, half the size", large, &plain, corner, 0.5),
        ("a turned caption, twice the size", small.rotated(20.0), &plain, corner, 2.0),
        ("an outlined caption, twice the size", small, &outlined, corner, 2.0),
        ("a caption, twice as wide", small, &plain, side, 2.0),
        // The letters of these are set anew at each step.
        ("journal text, twice the size", small, &journal, corner, 2.0),
        ("ribbon text, twice the size", small, &ribbon, corner, 2.0),
    ];
    let mut far = Vec::new();
    for (what, placement, text, handle, times) in drags {
        let made = page(ItemKind::Text(text.clone()), placement);
        let Some(most) = off_while_resized(what, made, None, handle, times) else { return };
        if most > 5 {
            far.push(format!("{what}: {most}"));
        }
    }
    assert!(far.is_empty(), "too far from the sharp shadow: {far:?}");
}
