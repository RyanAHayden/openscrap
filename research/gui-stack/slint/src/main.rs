//! slint prototype: draw a procedural image rotated 30 degrees (rotation-angle in .slint),
//! render with slint's software renderer into a buffer and save out.png.
use slint::platform::software_renderer::{MinimalSoftwareWindow, PremultipliedRgbaColor, RepaintBufferType};
use slint::{Image, PhysicalSize, Rgba8Pixel, SharedPixelBuffer};
use std::rc::Rc;

slint::include_modules!();

fn test_image() -> Image {
    let (w, h) = (160u32, 100u32);
    let mut buf = SharedPixelBuffer::<Rgba8Pixel>::new(w, h);
    let px = buf.make_mut_slice();
    for y in 0..h {
        for x in 0..w {
            let edge = x < 3 || y < 3 || x >= w - 3 || y >= h - 3;
            let c = if edge {
                (0, 0, 0)
            } else if ((x / 20) + (y / 20)) % 2 == 0 {
                (220, 60, 60)
            } else {
                (250, 230, 120)
            };
            px[(y * w + x) as usize] = Rgba8Pixel { r: c.0, g: c.1, b: c.2, a: 255 };
        }
    }
    Image::from_rgba8(buf)
}

struct Platform(Rc<MinimalSoftwareWindow>);
impl slint::platform::Platform for Platform {
    fn create_window_adapter(&self) -> Result<Rc<dyn slint::platform::WindowAdapter>, slint::PlatformError> {
        Ok(self.0.clone())
    }
}

fn main() {
    let window = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
    slint::platform::set_platform(Box::new(Platform(window.clone()))).unwrap();
    let ui = Page::new().unwrap();
    ui.set_photo(test_image());
    window.set_size(PhysicalSize::new(400, 280));
    ui.show().unwrap();
    let mut buf = vec![PremultipliedRgbaColor { red: 0, green: 0, blue: 0, alpha: 0 }; 400 * 280];
    window.draw_if_needed(|r| {
        r.render(&mut buf, 400);
    });
    let bytes: Vec<u8> = buf.iter().flat_map(|p| [p.red, p.green, p.blue, p.alpha]).collect();
    image::RgbaImage::from_raw(400, 280, bytes).unwrap().save("out.png").unwrap();
    println!("wrote out.png 400x280");
}
