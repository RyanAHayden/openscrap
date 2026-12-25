//! egui prototype: draw a procedural image rotated 30 degrees on a paper-coloured page,
//! render it offscreen with egui's wgpu renderer and save out.png.
use egui::{Color32, ColorImage, Image, Rect, TextureOptions, pos2, vec2};

fn test_image() -> ColorImage {
    let (w, h) = (160usize, 100usize);
    let mut px = Vec::with_capacity(w * h);
    for y in 0..h {
        for x in 0..w {
            let check = ((x / 20) + (y / 20)) % 2 == 0;
            let c = if check { Color32::from_rgb(220, 60, 60) } else { Color32::from_rgb(250, 230, 120) };
            // dark border so the rotation is obvious
            let edge = x < 3 || y < 3 || x >= w - 3 || y >= h - 3;
            px.push(if edge { Color32::BLACK } else { c });
        }
    }
    ColorImage::new([w, h], px)
}

fn main() {
    let mut tex = None;
    let app = |ui: &mut egui::Ui| {
        let ctx = ui.ctx().clone();
        let t = tex.get_or_insert_with(|| ctx.load_texture("t", test_image(), TextureOptions::LINEAR)).clone();
        egui::Frame::new().fill(Color32::from_rgb(240, 235, 220)).show(ui, |ui| {
            ui.set_min_size(vec2(400.0, 280.0));
            {
                let r = Rect::from_min_size(pos2(120.0, 90.0), vec2(160.0, 100.0));
                // rotate about the image centre
                Image::new((t.id(), vec2(160.0, 100.0)))
                    .rotate(30f32.to_radians(), vec2(0.5, 0.5))
                    .paint_at(ui, r);
            }
        });
    };
    let mut h = egui_kittest::Harness::builder()
        .with_size(vec2(400.0, 280.0))
        .wgpu()
        .build_ui(app);
    h.run();
    let img = h.render().expect("render");
    img.save("out.png").unwrap();
    println!("wrote out.png {}x{}", img.width(), img.height());
}
