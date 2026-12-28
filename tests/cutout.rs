//! The cut-out: a mask of a picture's subject, on pictures this file makes.

use std::sync::atomic::{AtomicUsize, Ordering};

use image::{GrayImage, Rgba, RgbaImage};
use openscrap::cutout::{Cancelled, cut_out_subject};

/// Whether the disc of the test pictures covers a pixel.
fn in_disc(w: u32, h: u32, x: u32, y: u32) -> bool {
    let (dx, dy) = (f64::from(x) - f64::from(w) / 2.0, f64::from(y) - f64::from(h) / 2.0);
    dx.hypot(dy) < f64::from(w.min(h)) * 0.27
}

/// The same noise each run, -20 to 20.
fn noise(x: u32, y: u32, channel: u32) -> i32 {
    let mut v = x.wrapping_mul(0x9E37_79B1) ^ y.wrapping_mul(0x85EB_CA77) ^ channel << 13;
    v = (v ^ v >> 15).wrapping_mul(0x2C1B_3C6D);
    v = (v ^ v >> 12).wrapping_mul(0x297A_2D39);
    ((v ^ v >> 15) % 41) as i32 - 20
}

/// A picture of `colour(x, y)` with noise on it.
fn noisy(w: u32, h: u32, colour: impl Fn(u32, u32) -> [i32; 3]) -> RgbaImage {
    RgbaImage::from_fn(w, h, |x, y| {
        let c = colour(x, y);
        let [r, g, b] = [0, 1, 2].map(|k| (c[k] + noise(x, y, k as u32)).clamp(0, 255) as u8);
        Rgba([r, g, b, 255])
    })
}

/// An orange disc in the middle of a noisy blue-green background.
fn disc(w: u32, h: u32) -> RgbaImage {
    noisy(w, h, |x, y| if in_disc(w, h, x, y) { [210, 120, 50] } else { [70, 120, 130] })
}

/// How well the mask matches the disc: the pixels in both over the pixels in either.
fn overlap(mask: &GrayImage) -> f64 {
    let (w, h) = mask.dimensions();
    let (mut both, mut either) = (0u32, 0u32);
    for (x, y, p) in mask.enumerate_pixels() {
        let (shown, disc) = (p[0] > 127, in_disc(w, h, x, y));
        both += u32::from(shown && disc);
        either += u32::from(shown || disc);
    }
    f64::from(both) / f64::from(either)
}

fn check_disc(w: u32, h: u32) {
    let mask = cut_out_subject(&disc(w, h), &|| false).unwrap().expect("a subject");
    assert_eq!(mask.dimensions(), (w, h));
    let overlap = overlap(&mask);
    assert!(overlap >= 0.75, "overlap {overlap} at {w} x {h}");
    assert_eq!(mask.get_pixel(0, 0)[0], 0, "the corner is hidden");
    assert_eq!(mask.get_pixel(w / 2, h / 2)[0], 255, "the centre is shown");
}

#[test]
fn cuts_a_disc_from_a_noisy_background() {
    check_disc(240, 180);
}

/// Bigger than the small copy the subject is found on, so the outline is cut again at full size.
#[test]
fn cuts_a_disc_from_a_big_picture() {
    check_disc(900, 700);
}

#[test]
fn finds_nothing_in_a_flat_picture() {
    for colour in [[255, 255, 255, 255], [90, 140, 60, 255], [0, 0, 0, 0]] {
        let flat = RgbaImage::from_pixel(200, 150, Rgba(colour));
        assert_eq!(cut_out_subject(&flat, &|| false), Ok(None), "{colour:?}");
    }
}

#[test]
fn finds_nothing_in_plain_noise() {
    let picture = noisy(400, 300, |_, _| [120, 120, 120]);
    assert_eq!(cut_out_subject(&picture, &|| false), Ok(None));
}

/// How much of the picture the mask shows, in percent.
fn shown(mask: &GrayImage) -> f64 {
    let shown = mask.pixels().filter(|p| p[0] > 127).count();
    100.0 * shown as f64 / f64::from(mask.width() * mask.height())
}

/// A 400 x 300 picture with an orange dot of this radius on plain blue-green.
fn dot(radius: f64) -> RgbaImage {
    RgbaImage::from_fn(400, 300, |x, y| {
        let inside = (f64::from(x) - 200.0).hypot(f64::from(y) - 150.0) < radius;
        Rgba(if inside { [210, 120, 50, 255] } else { [70, 120, 130, 255] })
    })
}

/// The dot is 0.7% of the picture: under 2%, a mask is no use.
#[test]
fn finds_nothing_when_almost_nothing_would_show() {
    let mask = cut_out_subject(&dot(17.0), &|| false).unwrap();
    assert_eq!(mask.as_ref().map(shown), None);
}

/// The dot is 3% of the picture, just over the limit.
#[test]
fn keeps_a_small_subject() {
    let mask = cut_out_subject(&dot(34.0), &|| false).unwrap().expect("a subject");
    let shown = shown(&mask);
    assert!((2.5..3.5).contains(&shown), "shows {shown}%");
}

/// A smooth blend of colours: the mask would show about 98% of it.
#[test]
fn finds_nothing_when_almost_everything_would_show() {
    let blend = RgbaImage::from_fn(400, 300, |x, y| {
        Rgba([(x * 255 / 400) as u8, (y * 255 / 300) as u8, 128, 255])
    });
    let mask = cut_out_subject(&blend, &|| false).unwrap();
    assert_eq!(mask.as_ref().map(shown), None);
}

#[test]
fn finds_nothing_in_a_tiny_picture() {
    for (w, h) in [(0, 0), (3, 40), (40, 3)] {
        assert_eq!(cut_out_subject(&RgbaImage::new(w, h), &|| false), Ok(None), "{w} x {h}");
    }
}

#[test]
fn stops_when_cancelled() {
    let picture = disc(900, 700);
    let asked = AtomicUsize::new(0);
    let run = |stop_at: usize| {
        asked.store(0, Ordering::Relaxed);
        cut_out_subject(&picture, &|| asked.fetch_add(1, Ordering::Relaxed) + 1 >= stop_at)
    };
    assert!(run(usize::MAX).unwrap().is_some());
    let all = asked.load(Ordering::Relaxed);
    assert!(all > 20, "asked only {all} times");
    // At the start, half way and at the last ask: it stops at once and does not ask again.
    for stop_at in [1, all / 2, all] {
        assert_eq!(run(stop_at), Err(Cancelled), "stopped at ask {stop_at} of {all}");
        assert_eq!(asked.load(Ordering::Relaxed), stop_at);
    }
}

/// Cuts out the original's sample photos for a look by eye: each on magenta, with its mask, in
/// `context/dumps/f64a`. Run it with `cargo test --release --test cutout -- --ignored --nocapture`.
#[test]
#[ignore = "writes pictures of the user's own install, to look at"]
fn cut_out_the_sample_photos() {
    let context = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("context");
    let photos = context
        .join("wine-full/drive_c/Program Files (x86)/Scrapbook MAX! 2.0/Gallery/Images/Photos");
    let out = context.join("dumps/f64a");
    std::fs::create_dir_all(&out).unwrap();
    for entry in std::fs::read_dir(photos).unwrap() {
        let path = entry.unwrap().path();
        let name = path.file_stem().unwrap().to_string_lossy().into_owned();
        let mut picture = image::open(&path).unwrap().into_rgba8();
        let started = std::time::Instant::now();
        let mask = cut_out_subject(&picture, &|| false).unwrap();
        println!("{name}: {:?}, {:?}", picture.dimensions(), started.elapsed());
        let Some(mask) = mask else {
            println!("{name}: no subject");
            continue;
        };
        println!("{name}: shows {:.1}%", shown(&mask));
        for (p, m) in picture.pixels_mut().zip(mask.pixels()) {
            let shown = u32::from(m[0]);
            for (c, back) in p.0.iter_mut().zip([255, 0, 255, 255]) {
                *c = ((u32::from(*c) * shown + back * (255 - shown)) / 255) as u8;
            }
        }
        picture.save(out.join(format!("{name}-cut.png"))).unwrap();
        mask.save(out.join(format!("{name}-mask.png"))).unwrap();
    }
}
