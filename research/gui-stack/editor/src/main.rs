//! Editor prototype (T4): the R5 checks that were skipped.
//!
//! One page model, one vello renderer for it. The same renderer draws the canvas (a wgpu texture that egui
//! shows) and the PNG/JPEG export; the PDF export walks the same model with the same parley text layout.
//! A scripted egui_kittest session drags, rotates and resizes items and undoes it all, headless.
//!
//! Run: `cargo run --release` (needs a Vulkan GPU). Writes shots/*.png, export.png, export.jpg, export.pdf.

use std::f64::consts::FRAC_PI_2;
use std::time::Instant;

use egui_kittest::kittest::Queryable;
use egui::{Color32, Key, Modifiers, Pos2, Rect, Sense, Stroke, Vec2, pos2, vec2};
use parley::{FontContext, Layout, LayoutContext, PositionedLayoutItem, StyleProperty};
use vello::kurbo::{Affine, Rect as KRect};
use vello::peniko::{Blob, Color, Fill, ImageAlphaType, ImageBrush, ImageData, ImageFormat};
use vello::wgpu;
use vello::{AaConfig, Glyph as VGlyph, RenderParams, Renderer, RendererOptions, Scene};

const PAGE_W: f64 = 400.0;
const PAGE_H: f64 = 280.0;
const PANEL_W: f32 = 200.0;
const HANDLE_R: f32 = 6.0;
const ROT_HANDLE_GAP: f64 = 22.0;

// ---------------------------------------------------------------- page model

#[derive(Clone, Debug, PartialEq)]
enum Kind {
    Photo,
    Text { text: String, font_size: f32 },
}

#[derive(Clone, Debug, PartialEq)]
struct Item {
    kind: Kind,
    center: (f64, f64),
    /// Width and height in page units. For text it is the laid-out size (kept in sync by `sync_text`).
    size: (f64, f64),
    /// Radians, clockwise on screen (y down).
    angle: f64,
}

impl Item {
    fn transform(&self) -> Affine {
        Affine::translate(self.center) * Affine::rotate(self.angle)
    }
    /// Page point to the item's local frame (origin at its centre, unrotated).
    fn to_local(&self, p: (f64, f64)) -> (f64, f64) {
        let l = self.transform().inverse() * vello::kurbo::Point::new(p.0, p.1);
        (l.x, l.y)
    }
    fn to_page(&self, l: (f64, f64)) -> (f64, f64) {
        let p = self.transform() * vello::kurbo::Point::new(l.0, l.1);
        (p.x, p.y)
    }
    fn contains(&self, p: (f64, f64)) -> bool {
        let (x, y) = self.to_local(p);
        x.abs() <= self.size.0 / 2.0 && y.abs() <= self.size.1 / 2.0
    }
    fn rotate_handle(&self) -> (f64, f64) {
        self.to_page((0.0, -self.size.1 / 2.0 - ROT_HANDLE_GAP))
    }
    fn resize_handle(&self) -> (f64, f64) {
        self.to_page((self.size.0 / 2.0, self.size.1 / 2.0))
    }
}

#[derive(Clone, Debug, PartialEq)]
struct Page {
    items: Vec<Item>,
}

fn sample_page() -> Page {
    Page {
        items: vec![
            Item { kind: Kind::Photo, center: (150.0, 140.0), size: (160.0, 100.0), angle: 0.0 },
            Item {
                kind: Kind::Text { text: "Summer at the lake\nAugust 2026".into(), font_size: 22.0 },
                center: (290.0, 210.0),
                size: (0.0, 0.0),
                angle: (-12f64).to_radians(),
            },
        ],
    }
}

fn photo_pixels() -> (Vec<u8>, u32, u32) {
    let (w, h) = (160u32, 100u32);
    let mut px = Vec::with_capacity((w * h * 4) as usize);
    for y in 0..h {
        for x in 0..w {
            let edge = x < 3 || y < 3 || x >= w - 3 || y >= h - 3;
            let c: [u8; 4] = if edge {
                [0, 0, 0, 255]
            } else if ((x / 20) + (y / 20)) % 2 == 0 {
                [220, 60, 60, 255]
            } else {
                [250, 230, 120, 255]
            };
            px.extend_from_slice(&c);
        }
    }
    (px, w, h)
}

// ---------------------------------------------------------------- text layout (shared by screen and PDF)

struct TextCx {
    fonts: FontContext,
    layouts: LayoutContext<()>,
}

impl TextCx {
    fn layout(&mut self, text: &str, size: f32) -> Layout<()> {
        let mut b = self.layouts.ranged_builder(&mut self.fonts, text, 1.0, true);
        b.push_default(StyleProperty::FontSize(size));
        b.push_default(StyleProperty::FontFamily("Noto Sans, DejaVu Sans, sans-serif".into()));
        let mut l: Layout<()> = b.build(text);
        l.break_all_lines(None);
        l.align(parley::Alignment::Center, parley::AlignmentOptions::default());
        l
    }
}

/// Text items get their size from their layout.
fn sync_text(page: &mut Page, tcx: &mut TextCx) {
    for it in &mut page.items {
        if let Kind::Text { text, font_size } = &it.kind {
            let l = tcx.layout(text, *font_size);
            it.size = (l.width() as f64, l.height() as f64);
        }
    }
}

// ---------------------------------------------------------------- vello page renderer

fn build_scene(page: &Page, tcx: &mut TextCx, photo: &ImageData, scale: f64) -> Scene {
    let mut s = Scene::new();
    let root = Affine::scale(scale);
    s.fill(Fill::NonZero, root, Color::from_rgb8(240, 235, 220), None, &KRect::new(0.0, 0.0, PAGE_W, PAGE_H));
    for it in &page.items {
        let t = root * it.transform() * Affine::translate((-it.size.0 / 2.0, -it.size.1 / 2.0));
        match &it.kind {
            Kind::Photo => {
                let sx = it.size.0 / photo.width as f64;
                let sy = it.size.1 / photo.height as f64;
                s.draw_image(&ImageBrush::new(photo.clone()), t * Affine::scale_non_uniform(sx, sy));
            }
            Kind::Text { text, font_size } => {
                let l = tcx.layout(text, *font_size);
                for line in l.lines() {
                    for item in line.items() {
                        let PositionedLayoutItem::GlyphRun(gr) = item else { continue };
                        let run = gr.run();
                        let coords: Vec<i16> = run.normalized_coords().iter().map(|c| c.to_bits()).collect();
                        s.draw_glyphs(run.font())
                            .font_size(run.font_size())
                            .transform(t)
                            .normalized_coords(&coords)
                            .brush(Color::from_rgb8(40, 60, 120))
                            .draw(
                                Fill::NonZero,
                                gr.positioned_glyphs().map(|g| VGlyph { id: g.id, x: g.x, y: g.y }),
                            );
                    }
                }
            }
        }
    }
    s
}

struct Gpu {
    device: wgpu::Device,
    queue: wgpu::Queue,
    renderer: Renderer,
}

impl Gpu {
    fn new(device: wgpu::Device, queue: wgpu::Queue) -> Self {
        let renderer = Renderer::new(
            &device,
            RendererOptions { antialiasing_support: vello::AaSupport::area_only(), ..Default::default() },
        )
        .expect("vello renderer");
        Self { device, queue, renderer }
    }

    /// Rgba8Unorm storage texture: vello writes it, egui samples it through a plain Unorm view.
    /// The sRGB view format is allowed only to show the wrong-colour case (PAGE_VIEW=srgb).
    fn page_texture(&self, w: u32, h: u32) -> wgpu::Texture {
        self.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("page"),
            size: wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::STORAGE_BINDING
                | wgpu::TextureUsages::TEXTURE_BINDING
                | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[wgpu::TextureFormat::Rgba8UnormSrgb],
        })
    }

    fn render(&mut self, scene: &Scene, tex: &wgpu::Texture) {
        let view = tex.create_view(&Default::default());
        let sz = tex.size();
        self.renderer
            .render_to_texture(&self.device, &self.queue, scene, &view, &RenderParams {
                base_color: Color::WHITE,
                width: sz.width,
                height: sz.height,
                antialiasing_method: AaConfig::Area,
            })
            .expect("vello render");
    }

    fn read_back(&self, tex: &wgpu::Texture) -> image::RgbaImage {
        let wgpu::Extent3d { width: w, height: h, .. } = tex.size();
        let bpr = (w * 4).next_multiple_of(256);
        let buf = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: (bpr * h) as u64,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut enc = self.device.create_command_encoder(&Default::default());
        enc.copy_texture_to_buffer(
            tex.as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &buf,
                layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(bpr), rows_per_image: Some(h) },
            },
            tex.size(),
        );
        self.queue.submit([enc.finish()]);
        let slice = buf.slice(..);
        slice.map_async(wgpu::MapMode::Read, |r| r.unwrap());
        self.device.poll(wgpu::PollType::wait_indefinitely()).unwrap();
        let data = slice.get_mapped_range().unwrap();
        let mut out = Vec::with_capacity((w * h * 4) as usize);
        for row in 0..h as usize {
            out.extend_from_slice(&data[row * bpr as usize..row * bpr as usize + (w * 4) as usize]);
        }
        image::RgbaImage::from_raw(w, h, out).unwrap()
    }
}

// ---------------------------------------------------------------- PDF export (krilla), same model and layout

fn export_pdf(page: &Page, tcx: &mut TextCx, photo_rgba: &[u8], pw: u32, ph: u32) -> Vec<u8> {
    use krilla::geom::{PathBuilder, Point, Rect as PRect, Size, Transform};
    use krilla::paint::Fill as PFill;
    use krilla::text::{Font, GlyphId, KrillaGlyph};

    let mut doc = krilla::Document::new();
    let mut pg = doc.start_page_with(krilla::page::PageSettings::new(Size::from_wh(PAGE_W as f32, PAGE_H as f32).unwrap()));
    let mut surf = pg.surface();

    let rgb = |r, g, b| PFill { paint: krilla::color::rgb::Color::new(r, g, b).into(), ..Default::default() };
    surf.set_fill(Some(rgb(240, 235, 220)));
    let mut pb = PathBuilder::new();
    pb.push_rect(PRect::from_xywh(0.0, 0.0, PAGE_W as f32, PAGE_H as f32).unwrap());
    surf.draw_path(&pb.finish().unwrap());

    let photo = krilla::image::Image::from_rgba8(photo_rgba.to_vec(), pw, ph);
    for it in &page.items {
        let a = (it.transform() * Affine::translate((-it.size.0 / 2.0, -it.size.1 / 2.0))).as_coeffs();
        surf.push_transform(&Transform::from_row(
            a[0] as f32, a[1] as f32, a[2] as f32, a[3] as f32, a[4] as f32, a[5] as f32,
        ));
        match &it.kind {
            Kind::Photo => {
                surf.draw_image(photo.clone(), Size::from_wh(it.size.0 as f32, it.size.1 as f32).unwrap());
            }
            Kind::Text { text, font_size } => {
                surf.set_fill(Some(rgb(40, 60, 120)));
                let l = tcx.layout(text, *font_size);
                for line in l.lines() {
                    for item in line.items() {
                        let PositionedLayoutItem::GlyphRun(gr) = item else { continue };
                        let run = gr.run();
                        let fd = run.font();
                        let font = Font::new(fd.data.data().to_vec().into(), fd.index).expect("font");
                        let size = run.font_size();
                        let mut glyphs = Vec::new();
                        for cl in run.clusters() {
                            let range = cl.text_range();
                            for g in cl.glyphs() {
                                glyphs.push(KrillaGlyph::new(
                                    GlyphId::new(g.id),
                                    g.advance / size,
                                    g.x / size,
                                    // parley's y is down; krilla subtracts y_offset (y up, as HarfBuzz)
                                    -g.y / size,
                                    0.0,
                                    range.clone(),
                                    None,
                                ));
                            }
                        }
                        surf.draw_glyphs(Point::from_xy(gr.offset(), gr.baseline()), &glyphs, font, text, size, false);
                    }
                }
            }
        }
        surf.pop();
    }
    surf.finish();
    pg.finish();
    doc.finish().expect("pdf")
}

// ---------------------------------------------------------------- the editor (egui)

#[derive(Clone, Copy, Debug)]
enum Grab {
    Move,
    Rotate,
    Resize,
}

struct Drag {
    item: usize,
    grab: Grab,
    press: (f64, f64),
    start: Item,
}

struct Editor {
    page: Page,
    selected: Option<usize>,
    drag: Option<Drag>,
    undo: Vec<Page>,
    rendered: Option<Page>,
    tex: wgpu::Texture,
    tex_id: egui::TextureId,
    gpu: Gpu,
    tcx: TextCx,
    photo: ImageData,
    renders: u32,
    origin: Pos2,
}

fn dist(a: (f64, f64), b: (f64, f64)) -> f64 {
    ((a.0 - b.0).powi(2) + (a.1 - b.1).powi(2)).sqrt()
}

impl Editor {
    fn hit(&self, p: (f64, f64)) -> Option<(usize, Grab)> {
        if let Some(i) = self.selected {
            let it = &self.page.items[i];
            if dist(p, it.rotate_handle()) <= HANDLE_R as f64 + 2.0 {
                return Some((i, Grab::Rotate));
            }
            if dist(p, it.resize_handle()) <= HANDLE_R as f64 + 2.0 {
                return Some((i, Grab::Resize));
            }
        }
        // top-most first
        (0..self.page.items.len()).rev().find(|&i| self.page.items[i].contains(p)).map(|i| (i, Grab::Move))
    }

    fn apply_drag(&mut self, p: (f64, f64)) {
        let Some(d) = &self.drag else { return };
        let s = &d.start;
        let it = &mut self.page.items[d.item];
        match d.grab {
            Grab::Move => it.center = (s.center.0 + p.0 - d.press.0, s.center.1 + p.1 - d.press.1),
            Grab::Rotate => it.angle = (p.1 - s.center.1).atan2(p.0 - s.center.0) + FRAC_PI_2,
            Grab::Resize => {
                let (lx, ly) = s.to_local(p);
                let (w, h) = ((2.0 * lx.abs()).max(10.0), (2.0 * ly.abs()).max(10.0));
                match &mut it.kind {
                    Kind::Photo => it.size = (w, h),
                    // text scales its font with the box height; width follows the layout
                    Kind::Text { font_size, .. } => {
                        if let Kind::Text { font_size: f0, .. } = &s.kind {
                            *font_size = (*f0 as f64 * h / s.size.1).max(4.0) as f32;
                        }
                    }
                }
            }
        }
    }

    fn undo(&mut self) {
        if let Some(p) = self.undo.pop() {
            self.page = p;
            self.drag = None;
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui) {
        if ui.input(|i| i.modifiers.command && i.key_pressed(Key::Z)) {
            self.undo();
        }
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing = Vec2::ZERO;
            self.canvas(ui);
            ui.vertical(|ui| {
                ui.set_width(PANEL_W);
                ui.heading("openscrap");
                if ui.button("Undo").clicked() {
                    self.undo();
                }
                ui.label(format!("undo steps: {}", self.undo.len()));
                if let Some(i) = self.selected {
                    let it = &self.page.items[i];
                    ui.label(format!("angle {:.0} deg", it.angle.to_degrees()));
                    ui.label(format!("size {:.0} x {:.0}", it.size.0, it.size.1));
                }
                // egui's own rotated text, for comparison with the vello text on the page
                let (r, painter) = ui.allocate_painter(vec2(PANEL_W, 120.0), Sense::hover());
                let galley = painter.layout_no_wrap("egui text, -12 deg".into(), egui::FontId::proportional(18.0), Color32::from_rgb(40, 60, 120));
                painter.add(egui::epaint::TextShape::new(r.rect.min +vec2(10.0, 40.0), galley, Color32::BLACK).with_angle((-12f32).to_radians()));
            });
        });
    }

    fn canvas(&mut self, ui: &mut egui::Ui) {
        let (resp, painter) = ui.allocate_painter(vec2(PAGE_W as f32, PAGE_H as f32), Sense::click_and_drag());
        let o = resp.rect.min;
        self.origin = o;
        let to_page = |p: Pos2| ((p.x - o.x) as f64, (p.y - o.y) as f64);
        let to_screen = |p: (f64, f64)| pos2(o.x + p.0 as f32, o.y + p.1 as f32);

        if resp.drag_started() {
            let press = ui.input(|i| i.pointer.press_origin()).map(to_page).unwrap();
            self.drag = self.hit(press).map(|(item, grab)| {
                self.undo.push(self.page.clone());
                Drag { item, grab, press, start: self.page.items[item].clone() }
            });
            self.selected = self.drag.as_ref().map(|d| d.item);
        }
        if resp.dragged() {
            if let Some(p) = resp.interact_pointer_pos() {
                self.apply_drag(to_page(p));
            }
        }
        if resp.drag_stopped() {
            self.drag = None;
        }
        if resp.clicked() {
            let p = resp.interact_pointer_pos().map(to_page).unwrap();
            self.selected = self.hit(p).map(|(i, _)| i);
        }

        sync_text(&mut self.page, &mut self.tcx);
        if self.rendered.as_ref() != Some(&self.page) {
            let scene = build_scene(&self.page, &mut self.tcx, &self.photo, 1.0);
            self.gpu.render(&scene, &self.tex);
            self.rendered = Some(self.page.clone());
            self.renders += 1;
        }
        painter.image(self.tex_id, resp.rect, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);

        // selection: rotated outline and handles, drawn by egui over the vello texture
        if let Some(i) = self.selected {
            let it = &self.page.items[i];
            let (w, h) = (it.size.0 / 2.0, it.size.1 / 2.0);
            let corners: Vec<Pos2> =
                [(-w, -h), (w, -h), (w, h), (-w, h)].into_iter().map(|c| to_screen(it.to_page(c))).collect();
            let blue = Color32::from_rgb(30, 120, 255);
            painter.add(egui::Shape::closed_line(corners, Stroke::new(1.5, blue)));
            painter.line_segment([to_screen(it.to_page((0.0, -h))), to_screen(it.rotate_handle())], Stroke::new(1.5, blue));
            painter.circle(to_screen(it.rotate_handle()), HANDLE_R, Color32::WHITE, Stroke::new(1.5, blue));
            painter.rect(
                Rect::from_center_size(to_screen(it.resize_handle()), Vec2::splat(HANDLE_R * 2.0)),
                0.0,
                Color32::WHITE,
                Stroke::new(1.5, blue),
                egui::StrokeKind::Middle,
            );
        }
    }
}

// ---------------------------------------------------------------- scripted session

fn mean_abs_diff(a: &image::RgbaImage, b: &image::RgbaImage) -> f64 {
    assert_eq!(a.dimensions(), b.dimensions());
    let mut sum = 0u64;
    for (pa, pb) in a.pixels().zip(b.pixels()) {
        for c in 0..3 {
            sum += (pa[c] as i32 - pb[c] as i32).unsigned_abs() as u64;
        }
    }
    sum as f64 / (a.width() * a.height() * 3) as f64
}

fn drag(h: &mut egui_kittest::Harness<'_>, from: Pos2, to: Pos2) {
    h.hover_at(from);
    h.run();
    h.drag_at(from);
    h.run();
    // several moves, as a real pointer would
    for k in 1..=5 {
        let t = k as f32 / 5.0;
        h.hover_at(from + (to - from) * t);
        h.run();
    }
    h.drop_at(to);
    h.run();
}

fn click(h: &mut egui_kittest::Harness<'_>, at: Pos2) {
    h.hover_at(at);
    h.run();
    for pressed in [true, false] {
        h.event(egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed, modifiers: Modifiers::NONE });
        h.run();
    }
}

fn save(h: &mut egui_kittest::Harness<'_>, name: &str) -> image::RgbaImage {
    let img = h.render().expect("render");
    img.save(format!("shots/{name}.png")).unwrap();
    println!("shots/{name}.png");
    img
}

/// The editor on egui's wgpu device: vello renders into a texture registered with egui's renderer.
fn new_editor(rs: &egui_wgpu::RenderState) -> (Editor, Vec<u8>, u32, u32) {
    println!("adapter: {:?}", rs.adapter.get_info().name);
    let gpu = Gpu::new(rs.device.clone(), rs.queue.clone());
    let tex = gpu.page_texture(PAGE_W as u32, PAGE_H as u32);
    // egui samples native textures as gamma-encoded values: give it the plain Unorm view of vello's
    // output. An Rgba8UnormSrgb view (set PAGE_VIEW=srgb) decodes once too often and darkens the page
    // (paper 240,235,220 shows as 222,212,182).
    let srgb = std::env::var("PAGE_VIEW").is_ok_and(|v| v == "srgb");
    let view = tex.create_view(&wgpu::TextureViewDescriptor {
        format: Some(if srgb { wgpu::TextureFormat::Rgba8UnormSrgb } else { wgpu::TextureFormat::Rgba8Unorm }),
        // the sampled view; storage stays on the Unorm view vello writes
        usage: Some(wgpu::TextureUsages::TEXTURE_BINDING),
        ..Default::default()
    });
    let tex_id = rs.renderer.write().register_native_texture(&rs.device, &view, wgpu::FilterMode::Linear);

    let (prgba, pw, ph) = photo_pixels();
    let photo = ImageData {
        data: Blob::from(prgba.clone()),
        format: ImageFormat::Rgba8,
        alpha_type: ImageAlphaType::Alpha,
        width: pw,
        height: ph,
    };
    let mut ed = Editor {
        page: sample_page(),
        selected: None,
        drag: None,
        undo: Vec::new(),
        rendered: None,
        tex,
        tex_id,
        gpu,
        tcx: TextCx { fonts: FontContext::new(), layouts: LayoutContext::new() },
        photo,
        renders: 0,
        origin: Pos2::ZERO,
    };
    sync_text(&mut ed.page, &mut ed.tcx);
    (ed, prgba, pw, ph)
}

/// Window mode (`cargo run --release -- window`): the same editor in a real eframe window. It prints the
/// page state after each change, so a driver that moves the real pointer (sway's `seat cursor` commands
/// in a headless sway) can check what the clicks did.
struct WindowApp {
    ed: Editor,
    last: Option<(Page, Option<usize>)>,
}

impl eframe::App for WindowApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.ed.ui(ui);
        let now = (self.ed.page.clone(), self.ed.selected);
        if self.last.as_ref() != Some(&now) {
            let it = &now.0.items[0];
            println!(
                "state: selected {:?} photo centre ({:.1}, {:.1}) angle {:.2} size ({:.1}, {:.1}) undo {} canvas origin ({}, {})",
                now.1, it.center.0, it.center.1, it.angle.to_degrees(), it.size.0, it.size.1,
                self.ed.undo.len(), self.ed.origin.x, self.ed.origin.y
            );
            self.last = Some(now);
        }
    }
}

fn run_window() {
    let opts = eframe::NativeOptions {
        renderer: eframe::Renderer::Wgpu,
        viewport: egui::ViewportBuilder::default()
            .with_inner_size(vec2(PAGE_W as f32 + PANEL_W + 24.0, PAGE_H as f32 + 16.0))
            .with_title("openscrap editor prototype"),
        ..Default::default()
    };
    eframe::run_native(
        "openscrap editor prototype",
        opts,
        Box::new(|cc| {
            let rs = cc.wgpu_render_state.as_ref().expect("wgpu");
            println!("surface format: {:?}", rs.target_format);
            let (ed, ..) = new_editor(rs);
            Ok(Box::new(WindowApp { ed, last: None }))
        }),
    )
    .unwrap();
}

fn main() {
    if std::env::args().nth(1).as_deref() == Some("window") {
        return run_window();
    }
    std::fs::create_dir_all("shots").unwrap();
    // One wgpu device for egui and vello.
    let rs = egui_kittest::wgpu::create_render_state(
        egui_kittest::wgpu::default_wgpu_setup(),
        egui_wgpu::RendererOptions::PREDICTABLE,
    );
    let (ed, prgba, pw, ph) = new_editor(&rs);
    let initial = ed.page.clone();

    let ed = std::cell::RefCell::new(ed);
    let mut h = egui_kittest::Harness::builder()
        .with_size(vec2(PAGE_W as f32 + PANEL_W + 24.0, PAGE_H as f32 + 16.0))
        .renderer(egui_kittest::wgpu::WgpuTestRenderer::from_render_state(rs))
        .build_ui(|ui| ed.borrow_mut().ui(ui));
    h.run();
    let first = save(&mut h, "0-initial");

    // page coords to screen: the canvas sits inside the panel margin
    let org = ed.borrow().origin;
    let p = |x: f64, y: f64| pos2(org.x + x as f32, org.y + y as f32);
    let check = |ok: bool, what: &str| {
        println!("{} {what}", if ok { "PASS" } else { "FAIL" });
        assert!(ok, "{what}");
    };

    // 1. move the photo by dragging its body
    drag(&mut h, p(150.0, 140.0), p(190.0, 120.0));
    {
        let e = ed.borrow();
        let c = e.page.items[0].center;
        check(e.selected == Some(0) && dist(c, (190.0, 120.0)) < 0.5, &format!("move: photo centre {c:?}"));
    }
    save(&mut h, "1-moved");

    // 2. rotate it with the rotate handle: drag the handle up and to the right of the centre (-30 deg from +x) -> 60 deg
    let (rh, c) = {
        let e = ed.borrow();
        (e.page.items[0].rotate_handle(), e.page.items[0].center)
    };
    drag(&mut h, p(rh.0, rh.1), p(c.0 + 100.0, c.1 + 100.0 * 0.0) + vec2(0.0, -57.7));
    {
        let e = ed.borrow();
        let a = e.page.items[0].angle.to_degrees();
        check((a - 60.0).abs() < 0.5, &format!("rotate: angle {a:.2} deg (want 60)"));
    }
    save(&mut h, "2-rotated");

    // 3. resize it with the corner handle, in its rotated frame
    let (rz, it0) = {
        let e = ed.borrow();
        (e.page.items[0].resize_handle(), e.page.items[0].clone())
    };
    let target = it0.to_page((100.0, 70.0)); // corner of a 200x140 box
    drag(&mut h, p(rz.0, rz.1), p(target.0, target.1));
    {
        let e = ed.borrow();
        let s = e.page.items[0].size;
        check((s.0 - 200.0).abs() < 0.5 && (s.1 - 140.0).abs() < 0.5, &format!("resize: size {s:?} (want 200x140)"));
    }
    save(&mut h, "3-resized");

    // 4. a click on empty paper deselects; a click near a corner of the rotated photo, outside its
    //    unrotated box, selects it again (hit-testing in the rotated frame).
    click(&mut h, p(10.0, 10.0));
    check(ed.borrow().selected.is_none(), "click on empty paper deselects");
    let corner = {
        let it = &ed.borrow().page.items[0];
        it.to_page((-95.0, -65.0))
    };
    let c0 = ed.borrow().page.items[0].center;
    let outside_unrotated = (corner.0 - c0.0).abs() > 100.0 || (corner.1 - c0.1).abs() > 70.0;
    click(&mut h, p(corner.0, corner.1));
    check(
        outside_unrotated && ed.borrow().selected == Some(0),
        &format!("click at {corner:?}, outside the unrotated box, selects the rotated photo"),
    );
    click(&mut h, p(10.0, 10.0));

    // 5. drag and rotate the text
    let tc = ed.borrow().page.items[1].center;
    drag(&mut h, p(tc.0, tc.1), p(tc.0 - 20.0, tc.1 - 50.0));
    check(ed.borrow().selected == Some(1), "text selected by drag");
    let (rh, c) = {
        let e = ed.borrow();
        (e.page.items[1].rotate_handle(), e.page.items[1].center)
    };
    // to 20 deg: handle direction (sin a, -cos a) * r
    let a = 20f64.to_radians();
    drag(&mut h, p(rh.0, rh.1), p(c.0 + 60.0 * a.sin(), c.1 - 60.0 * a.cos()));
    {
        let e = ed.borrow();
        let a = e.page.items[1].angle.to_degrees();
        check((a - 20.0).abs() < 0.5, &format!("text rotate: {a:.2} deg (want 20)"));
    }
    // 6. resize the text: font grows with the box
    let (rz, it1) = {
        let e = ed.borrow();
        (e.page.items[1].resize_handle(), e.page.items[1].clone())
    };
    let target = it1.to_page((it1.size.0 / 2.0 * 1.3, it1.size.1 / 2.0 * 1.3));
    drag(&mut h, p(rz.0, rz.1), p(target.0, target.1));
    {
        let e = ed.borrow();
        let Kind::Text { font_size, .. } = &e.page.items[1].kind else { unreachable!() };
        check((*font_size - 22.0 * 1.3).abs() < 0.3, &format!("text resize: font {font_size:.2} (want 28.6)"));
    }
    let edited = save(&mut h, "4-text-edited");

    // 7. undo: Ctrl+Z three times, then the Undo button for the rest; the page must equal the start
    let steps = ed.borrow().undo.len();
    check(steps == 6, &format!("6 undo steps recorded (got {steps})"));
    for _ in 0..3 {
        h.key_press_modifiers(Modifiers::COMMAND, Key::Z);
        h.run();
    }
    check(ed.borrow().undo.len() == 3, "Ctrl+Z undid 3 steps");
    for _ in 0..3 {
        h.get_by_label("Undo").click();
        h.run();
    }
    {
        let e = ed.borrow();
        check(e.page == initial, "after 6 undos the page equals the start");
    }
    // deselect and compare to the first frame
    h.hover_at(p(10.0, 10.0));
    h.run();
    h.event(egui::Event::PointerButton { pos: p(10.0, 10.0), button: egui::PointerButton::Primary, pressed: true, modifiers: Modifiers::NONE });
    h.run();
    h.event(egui::Event::PointerButton { pos: p(10.0, 10.0), button: egui::PointerButton::Primary, pressed: false, modifiers: Modifiers::NONE });
    h.run();
    let undone = save(&mut h, "5-undone");
    let d = mean_abs_diff(&first, &undone);
    check(d < 0.5, &format!("undone frame matches first frame (mean diff {d:.3})"));
    let _ = edited;
    drop(h);

    // ---- export: the same page, through the same renderer
    let mut e = ed.into_inner();
    // screen vs export on the same (unselected, initial) page: egui's canvas pixels vs a vello readback
    {
        let scene = build_scene(&initial, &mut e.tcx, &e.photo, 1.0);
        let t = e.gpu.page_texture(PAGE_W as u32, PAGE_H as u32);
        e.gpu.render(&scene, &t);
        let ex = e.gpu.read_back(&t);
        let crop = image::imageops::crop_imm(&first, org.x as u32, org.y as u32, PAGE_W as u32, PAGE_H as u32).to_image();
        let d = mean_abs_diff(&crop, &ex);
        check(d < 2.0, &format!("screen canvas matches export readback (mean diff {d:.3} of 255)"));
    }
    // export page: the start page with the photo turned 25 deg, so the exports show a rotated photo and text
    let mut page = e.page.clone();
    page.items[0].angle = 25f64.to_radians();
    sync_text(&mut page, &mut e.tcx);

    // PNG and JPEG: a 1x readback of the vello render
    e.page = page.clone();
    let scene = build_scene(&page, &mut e.tcx, &e.photo, 1.0);
    let t1 = e.gpu.page_texture(PAGE_W as u32, PAGE_H as u32);
    e.gpu.render(&scene, &t1);
    let export1 = e.gpu.read_back(&t1);
    export1.save("export.png").unwrap();
    image::DynamicImage::ImageRgba8(export1.clone()).to_rgb8().save("export.jpg").unwrap();
    println!("export.png, export.jpg {}x{}", export1.width(), export1.height());

    let pdf = export_pdf(&page, &mut e.tcx, &prgba, pw, ph);
    std::fs::write("export.pdf", &pdf).unwrap();
    println!("export.pdf {} bytes", pdf.len());

    // large page: 12x12 in at 300 dpi
    let big = 3600u32;
    let s = big as f64 / PAGE_W.max(PAGE_H);
    let scene = build_scene(&page, &mut e.tcx, &e.photo, s);
    let tb = e.gpu.page_texture(big, big);
    let t0 = Instant::now();
    e.gpu.render(&scene, &tb);
    let img = e.gpu.read_back(&tb);
    let dt = t0.elapsed();
    let t0 = Instant::now();
    // timed, kept out of git (14 MB of RGBA, ~0.8 MB as PNG)
    img.save("target/big.png").unwrap();
    println!("3600x3600 render+readback {:.0} ms, png encode {:.0} ms", dt.as_secs_f64() * 1e3, t0.elapsed().as_secs_f64() * 1e3);
    // second render (warm)
    let t0 = Instant::now();
    e.gpu.render(&scene, &tb);
    let _ = e.gpu.read_back(&tb);
    println!("3600x3600 warm render+readback {:.0} ms", t0.elapsed().as_secs_f64() * 1e3);
    println!("vello canvas renders during the session: {}", e.renders);
}
