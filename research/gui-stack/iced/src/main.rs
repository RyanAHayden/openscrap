//! iced prototype: draw a procedural image rotated 30 degrees on a paper-coloured page,
//! render headless through iced's tiny-skia renderer (iced_test) and write snapshots/out-*.png.
use iced::widget::{container, image};
use iced::{Background, Color, ContentFit, Element, Length, Radians, Rotation, Theme};

fn test_image() -> image::Handle {
    let (w, h) = (160u32, 100u32);
    let mut px = Vec::new();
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
    image::Handle::from_rgba(w, h, px)
}

#[derive(Debug, Clone)]
enum Msg {}

fn view<'a>() -> Element<'a, Msg> {
    let img = image(test_image())
        .width(160)
        .height(100)
        .content_fit(ContentFit::Fill)
        .rotation(Rotation::Floating(Radians(30f32.to_radians())));
    container(img)
        .center(Length::Fill)
        .style(|_| container::Style::default().background(Background::Color(Color::from_rgb8(240, 235, 220))))
        .into()
}

fn main() {
    let mut sim = iced_test::simulator(view());
    // the simulator renders at a default 1024x768 viewport; fine for the check
    let snap = sim.snapshot(&Theme::Light).expect("snapshot");
    let ok = snap.matches_image("snapshots/out").expect("write png");
    println!("wrote snapshots/ (matches/created: {ok}) renderer: see file name");
}
