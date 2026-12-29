//! OK with a large photo the scrapbook already has: the file is compared with the one that is there,
//! and no frame may wait for that. The rules for names are in research/adding-pictures.md.

use std::cell::RefCell;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};

use egui::{Key, Modifiers, Role, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use openscrap::app::App;
use openscrap::app::recent::Recent;
use openscrap::builtin_content::Content;
use openscrap::editor::Editor;
use openscrap::features::Extras;
use openscrap::model::{ItemKind, Page, Size};
use took::Took;

mod took;

/// A folder of the test's own, gone when the test ends.
struct Folder(PathBuf);

impl Folder {
    fn new() -> Folder {
        static MADE: AtomicU32 = AtomicU32::new(0);
        let made = MADE.fetch_add(1, Ordering::Relaxed);
        let name = format!("openscrap-twice-{}-{made}", std::process::id());
        // On a disk, as a scrapbook is: files in memory are compared twice as fast.
        let path = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
        fs::create_dir_all(path.join("pictures")).unwrap();
        Folder(path.canonicalize().unwrap())
    }

    /// The app on an empty page of 8 by 8 inches, saved as `Mine`.
    fn app(&self) -> RefCell<App> {
        let mut app = App::new(Editor::new(Page::new(Size::new(8.0, 8.0)), Extras::none()));
        app.save.folder = Some(self.0.join("scrapbooks"));
        app.recent = Recent::kept_in(self.0.join("config/recent"));
        app.pictures.pictures = Some(self.0.join("pictures"));
        app.pictures.documents = Some(self.0.join("pictures"));
        app.use_content(Content { builtin: None, user: None });
        let app = RefCell::new(app);
        let mut h = builder().build_ui(|ui| app.borrow_mut().ui(ui));
        h.run();
        openscrap::app::save::save_as(&mut app.borrow_mut());
        h.run();
        h.get_by_role(Role::TextInput).focus();
        h.run();
        h.key_press_modifiers(Modifiers::COMMAND, Key::A);
        h.run();
        h.get_by_role(Role::TextInput).type_text("Mine");
        h.run();
        press(&mut h, "OK");
        h.run();
        drop(h);
        assert!(app.borrow().editor.file().is_some());
        app
    }

    /// How many pictures were copied into the scrapbook.
    fn copied(&self) -> usize {
        fs::read_dir(self.0.join("scrapbooks/Mine/Resources/AutoPlay/Images")).unwrap().count()
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn builder<State>() -> egui_kittest::HarnessBuilder<State> {
    Harness::builder().with_size(vec2(1000.0, 720.0)).with_max_steps(200).with_step_dt(1.0 / 60.0)
}

/// Press the button that is on top, without waiting for what it does.
fn press(h: &mut Harness<'_>, button: &str) {
    h.query_all_by_role_and_label(Role::Button, button).last().unwrap().click();
}

/// A graphics card to draw the window with; `None` on a machine without one.
fn graphics() -> Option<eframe::egui_wgpu::RenderState> {
    let made = std::panic::catch_unwind(|| {
        egui_kittest::wgpu::create_render_state(
            egui_kittest::wgpu::default_wgpu_setup(),
            eframe::egui_wgpu::RendererOptions::PREDICTABLE,
        )
    });
    match made {
        Ok(made) => Some(made),
        Err(e) if std::env::var_os("OPENSCRAP_REQUIRE_GPU").is_some() => {
            std::panic::resume_unwind(e)
        }
        Err(_) => {
            eprintln!("skipped: no wgpu adapter on this machine");
            None
        }
    }
}

/// Other programs can hold a frame up, not in each of a few tries.
const TRIES: usize = if cfg!(debug_assertions) { 2 } else { 5 };

/// Whether a frame that took this long compared the two files, which is much less work than reading
/// the photo: half of it, or all of its real time where the own work is not known. Real time says
/// little about so short a work on a busy machine. A debug build's frames take longer than comparing
/// does, so nothing can be told there.
fn compared(frame: Took, comparing: Took) -> bool {
    let worked = frame.own.zip(comparing.own).map(|(own, all)| own >= all / 2);
    !cfg!(debug_assertions) && worked.unwrap_or(frame.real >= comparing.real)
}

/// From OK until the page has the photo and was drawn with it, no frame waits: not the first time it
/// is picked, when it is copied, and not the second, when it is compared with that copy.
#[test]
fn ok_with_the_same_large_photo_twice_does_not_hold_the_window_up() {
    let kept = Folder::new();
    let large = kept.0.join("large.jpg");
    let (width, height) = if cfg!(debug_assertions) { (2400, 1600) } else { (6000, 4000) };
    // Noise, so that the file is as long as a camera's: about 12 MB for the large one.
    let grain = |x: u32, y: u32| {
        let mixed = (x ^ (y << 13)).wrapping_mul(0x9e37_79b1).rotate_left(13);
        let noise = (mixed.wrapping_mul(0x85eb_ca6b) >> 26) as u8;
        image::Rgb([160 + noise, 10 + noise, 10 + noise])
    };
    let photo = image::RgbImage::from_fn(width, height, grain);
    let file = std::io::BufWriter::new(fs::File::create(&large).unwrap());
    image::codecs::jpeg::JpegEncoder::new_with_quality(file, 92).encode_image(&photo).unwrap();
    let long = fs::metadata(&large).unwrap().len();
    assert!(long > u64::from(width * height) * 2 / 5, "too short for a photo: {long} bytes");
    let reading = Took::time_of(|| drop(openscrap::page_render::read_picture(&large).unwrap()));
    let copy = kept.0.join("copy.jpg");
    fs::copy(&large, &copy).unwrap();
    let comparing =
        Took::time_of(|| assert!(fs::read(&large).unwrap() == fs::read(&copy).unwrap()));
    let mut longest = [Vec::new(), Vec::new()];
    for _ in 0..TRIES {
        let Some(made) = graphics() else { return };
        let folder = Folder::new();
        fs::copy(&large, folder.0.join("pictures/large.jpg")).unwrap();
        let app = folder.app();
        app.borrow_mut().editor.attach_gpu(&made).unwrap();
        let mut h = builder()
            .renderer(egui_kittest::wgpu::WgpuTestRenderer::from_render_state(made))
            .build_ui(|ui| app.borrow_mut().ui(ui));
        h.run();
        for (time, longest) in longest.iter_mut().enumerate() {
            h.key_press_modifiers(Modifiers::COMMAND, Key::Num1);
            h.run();
            h.get_by_role_and_label(Role::ListBoxOption, "large.jpg").click();
            h.run();
            press(&mut h, "OK");
            let until = Instant::now() + Duration::from_secs(120);
            // Long enough for the preview to have read it and to show it.
            let ready = Instant::now() + reading.real * 2 + Duration::from_millis(500);
            while Instant::now() < ready {
                std::thread::sleep(Duration::from_millis(5));
                h.step();
            }
            press(&mut h, "OK");
            let mut most_of_all = Took::time_of(|| h.step());
            if time == 1 {
                // The frame that takes the OK leaves it to another thread to compare the files.
                assert_eq!(app.borrow().editor.page.len(), 1, "that frame compared them itself");
            }
            let mut after = 0;
            while after < 5 {
                most_of_all = most_of_all.longer(Took::time_of(|| h.step()));
                if app.borrow().editor.page.len() == time + 1 {
                    after += 1;
                    h.render().unwrap();
                }
                assert!(Instant::now() < until, "the photo is never on the page");
                std::thread::sleep(Duration::from_millis(2));
            }
            longest.push(most_of_all);
        }
        for item in app.borrow().editor.page.items() {
            let ItemKind::Photo { source } = &item.kind else { panic!("no photo") };
            assert_eq!(source, "AutoPlay\\Images\\large.jpg");
        }
        assert_eq!(folder.copied(), 1, "it is used again");
    }
    println!("{long} bytes; reading {reading:?}, comparing {comparing:?}");
    let mut slow = Vec::new();
    for (time, longest) in ["first", "second"].into_iter().zip(&longest) {
        let best = longest.iter().copied().reduce(Took::shorter).unwrap();
        println!("{time}: longest frame {best:?} of {longest:?}");
        if best.holds_up(reading) || (time == "second" && compared(best, comparing)) {
            slow.push((time, best));
        }
    }
    let beside = format!("reading takes {reading:?}, comparing {comparing:?}");
    assert!(slow.is_empty(), "{beside}, too long beside it: {slow:?}");
}
