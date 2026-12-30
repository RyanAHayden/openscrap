//! Pasting a large photo from another scrapbook: its file is compared with the one of that name that
//! is there, or copied, and no frame may wait for that. What a paste takes along is in
//! research/ui-inventory.md, "The clipboard's text".

use std::cell::RefCell;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};

use egui::{Event, OutputCommand, vec2};
use egui_kittest::Harness;
use openscrap::app::recent::Recent;
use openscrap::app::{App, save};
use openscrap::builtin_content::Content;
use openscrap::editor::Editor;
use openscrap::features::Extras;
use openscrap::model::{ItemKind, Page, Placement, Size};
use openscrap::project::Document;
use openscrap::project_model::{LoadedPage, ProjectPages};
use took::Took;

mod took;

/// A folder of the test's own, gone when the test ends.
struct Folder(PathBuf);

impl Folder {
    fn new() -> Folder {
        static MADE: AtomicU32 = AtomicU32::new(0);
        let made = MADE.fetch_add(1, Ordering::Relaxed);
        let name = format!("openscrap-paste-large-{}-{made}", std::process::id());
        // On a disk, as a scrapbook is: files in memory are compared twice as fast.
        let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
        fs::create_dir_all(&path).unwrap();
        Folder(path.canonicalize().unwrap())
    }

    /// A saved scrapbook of one page of 8 by 8 inches with the photo `large.jpg` on it, whose file
    /// has these bytes; without them, an empty page. Gives the app with it open.
    fn scrapbook(&self, name: &str, photo: Option<&[u8]>) -> RefCell<App> {
        let mut page = Page::new(Size::new(8.0, 8.0));
        let images = self.images(name);
        fs::create_dir_all(&images).unwrap();
        if let Some(bytes) = photo {
            fs::write(images.join("large.jpg"), bytes).unwrap();
            let source = "AutoPlay\\Images\\large.jpg".to_string();
            page.add(ItemKind::Photo { source }, Placement::new(1.0, 2.0, 3.0, 2.0));
        }
        let mut project = ProjectPages::load(&Document::new_blank(""));
        project.pages = vec![LoadedPage::new(name, page)];
        let file = self.0.join(name).join(format!("{name}.sbm"));
        project.save().unwrap().write(&file).unwrap();
        let mut app = App::new(Editor::open(&file, Extras::none()).unwrap());
        app.recent = Recent::kept_in(self.0.join("config/recent"));
        app.use_content(Content { builtin: None, user: None });
        RefCell::new(app)
    }

    fn images(&self, name: &str) -> PathBuf {
        self.0.join(name).join("Resources/AutoPlay/Images")
    }

    /// The names of the pictures in this scrapbook.
    fn pictures(&self, name: &str) -> Vec<String> {
        let files = fs::read_dir(self.images(name)).unwrap().flatten();
        let mut names: Vec<_> = files.map(|f| f.file_name().into_string().unwrap()).collect();
        names.sort();
        names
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

/// Select all, press Ctrl+C, and give back what the system's clipboard gets.
fn copied_text(app: &RefCell<App>) -> String {
    let mut h = builder().build_ui(|ui| app.borrow_mut().ui(ui));
    h.step();
    app.borrow_mut().editor.select_all();
    h.event(Event::Copy);
    h.step();
    let commands = &h.output().platform_output.commands;
    let text = commands.iter().find_map(|command| match command {
        OutputCommand::CopyText(text) => Some(text.clone()),
        _ => None,
    });
    text.expect("nothing was put on the clipboard")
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
/// the photo: half of it more than the `usual` frame of a paste that has nothing to compare, which
/// takes about that half itself. Where the own work is not known, all of its real time: that says
/// little about so short a work on a busy machine. A debug build's frames take longer than comparing
/// does, so nothing can be told there.
fn compared(frame: Took, usual: Took, comparing: Took) -> bool {
    let all = frame.own.zip(usual.own).zip(comparing.own);
    let worked = all.map(|((own, usual), comparing)| own >= usual + comparing / 2);
    !cfg!(debug_assertions) && worked.unwrap_or(frame.real >= comparing.real)
}

/// How many bytes this thread has read from files, those it had the system copy too; `None` where
/// that is not told. A copy can take no time to speak of, where the disk lets two files share their
/// bytes, and long on another, so its time tells nothing.
fn bytes_read() -> Option<u64> {
    let told = fs::read_to_string("/proc/thread-self/io").ok()?;
    told.lines().find_map(|line| line.strip_prefix("rchar: "))?.parse().ok()
}

/// What the scrapbook that is pasted into has under the photo's name.
#[derive(Debug, Clone, Copy, PartialEq)]
enum There {
    Same,
    /// Another photo, whose file is as long.
    Another,
    Nothing,
}

/// The file of a photo of this many pixels.
fn photo(width: u32, height: u32) -> Vec<u8> {
    // Noise, so that the file is as long as a camera's: about 12 MB for the large one.
    let grain = |x: u32, y: u32| {
        let mixed = (x ^ (y << 13)).wrapping_mul(0x9e37_79b1).rotate_left(13);
        let noise = (mixed.wrapping_mul(0x85eb_ca6b) >> 26) as u8;
        image::Rgb([160 + noise, 10 + noise, 10 + noise])
    };
    let photo = image::RgbImage::from_fn(width, height, grain);
    let mut bytes = Vec::new();
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut bytes, 92)
        .encode_image(&photo)
        .unwrap();
    assert!(bytes.len() > (width * height) as usize * 2 / 5, "too short: {} bytes", bytes.len());
    bytes
}

/// Paste where the right-click menu was opened puts large photos there too, once their files are
/// here, and two pastes in a row keep their order and are two changes to undo.
#[test]
fn large_photos_are_pasted_where_they_were_asked_for_and_in_order() {
    let bytes = photo(2400, 1600);
    let folder = Folder::new();
    let app = folder.scrapbook("From", Some(&bytes));
    copied_text(&app);
    drop(folder.scrapbook("To", None));
    let to = folder.0.join("To/To.sbm");
    save::ask(&mut app.borrow_mut(), save::Next::Open(to.clone()));
    assert_eq!(app.borrow().editor.file(), Some(&*to));
    let mut h = builder().build_ui(|ui| app.borrow_mut().ui(ui));
    h.step();
    let places = [(4.0, 1.0), (0.5, 5.0)];
    places.iter().for_each(|at| app.borrow_mut().editor.paste_at(*at));
    assert_eq!(app.borrow().editor.page.len(), 0, "a long file is not copied at once");
    let until = Instant::now() + Duration::from_secs(120);
    while app.borrow().editor.page.len() < places.len() {
        assert!(Instant::now() < until, "the photos are never on the page");
        h.step();
        std::thread::sleep(Duration::from_millis(2));
    }
    drop(h);
    let editor = &mut app.borrow_mut().editor;
    for (item, at) in editor.page.items().iter().zip(places) {
        let corner = (item.placement.x, item.placement.y);
        assert!((corner.0 - at.0).abs() < 0.01 && (corner.1 - at.1).abs() < 0.01, "{corner:?}");
    }
    assert_eq!(folder.pictures("To"), ["large.jpg"], "the second uses the first one's file");
    for left in [1, 0] {
        assert!(editor.undo());
        assert_eq!(editor.page.len(), left);
    }
}

/// What is done while a paste waits for its pictures finds the objects on the page they were pasted on.
#[test]
fn a_paste_that_waits_is_finished_before_the_page_changes_or_is_saved() {
    let bytes = photo(2400, 1600);
    // Before a thread has begun with the file, and while one may be at it.
    for steps in [0, 1] {
        for what in ["another page", "save", "undo"] {
            let folder = Folder::new();
            let text = copied_text(&folder.scrapbook("From", Some(&bytes)));
            let app = folder.scrapbook("To", None);
            let mut h = builder().build_ui(|ui| app.borrow_mut().ui(ui));
            h.step();
            app.borrow_mut().editor.paste_text(&text);
            (0..steps).for_each(|_| h.step());
            drop(h);
            assert_eq!(app.borrow().editor.page.len(), 0, "{what}: it does not wait");
            assert!(app.borrow().editor.changed(), "{what}: closing would lose it");
            match what {
                "another page" => {
                    assert!(app.borrow_mut().editor.add_blank_page("Second"));
                    assert!(app.borrow_mut().editor.show_page(0));
                }
                "save" => save::save(&mut app.borrow_mut()),
                _ => assert!(app.borrow_mut().editor.undo()),
            }
            let left = usize::from(what != "undo");
            assert_eq!(app.borrow().editor.page.len(), left, "{what}");
            if what == "save" {
                let saved = Document::read(&folder.0.join("To/To.sbm")).unwrap();
                assert_eq!(saved.pages[0].objects.len(), 1);
                assert!(!app.borrow().editor.changed());
            }
            assert!(fs::read(folder.images("To").join("large.jpg")).unwrap() == bytes, "{what}");
            // Half a copy, if there was one, goes when its thread is done.
            let until = Instant::now() + Duration::from_secs(60);
            while folder.pictures("To").len() > 1 {
                assert!(Instant::now() < until, "{what}: {:?}", folder.pictures("To"));
                std::thread::sleep(Duration::from_millis(5));
            }
        }
    }
}

/// From Ctrl+V until the page has the photo and was drawn with it, no frame waits.
#[test]
fn pasting_a_large_photo_from_another_scrapbook_does_not_hold_the_window_up() {
    let (width, height) = if cfg!(debug_assertions) { (2400, 1600) } else { (6000, 4000) };
    let bytes = photo(width, height);
    // Another only near its end, so that comparing them takes as long as it can.
    let mut another = bytes.clone();
    let near_end = another.len() - 100;
    another[near_end] ^= 1;
    let kept = Folder::new();
    fs::write(kept.0.join("large.jpg"), &bytes).unwrap();
    fs::write(kept.0.join("another.jpg"), &another).unwrap();
    let [large, other] = ["large.jpg", "another.jpg"].map(|name| kept.0.join(name));
    let reading = Took::time_of(|| drop(openscrap::page_render::read_picture(&large).unwrap()));
    let comparing =
        Took::time_of(|| assert!(fs::read(&large).unwrap() != fs::read(&other).unwrap()));
    if let Some(before) = bytes_read() {
        fs::copy(&large, kept.0.join("copy.jpg")).unwrap();
        let read = bytes_read().unwrap() - before;
        assert!(read >= bytes.len() as u64, "a copy is not counted: {read} bytes");
    }
    let (mut slow, mut usual) = (Vec::new(), None);
    println!("{} bytes; reading {reading:?}, comparing {comparing:?}", bytes.len());
    // The one with nothing to compare is first: its frames are the usual ones.
    for there in [There::Nothing, There::Same, There::Another] {
        let mut longest = Vec::new();
        for _ in 0..TRIES {
            let Some(made) = graphics() else { return };
            let folder = Folder::new();
            let text = copied_text(&folder.scrapbook("From", Some(&bytes)));
            let app = folder.scrapbook(
                "To",
                match there {
                    There::Same => Some(&bytes),
                    There::Another => Some(&another),
                    There::Nothing => None,
                },
            );
            app.borrow_mut().editor.attach_gpu(&made).unwrap();
            let mut h = builder()
                .renderer(egui_kittest::wgpu::WgpuTestRenderer::from_render_state(made))
                .build_ui(|ui| app.borrow_mut().ui(ui));
            // Long enough to have read the photo that is there and to show it.
            let ready = Instant::now() + reading.real * 2 + Duration::from_millis(500);
            while Instant::now() < ready {
                std::thread::sleep(Duration::from_millis(5));
                h.step();
            }
            h.render().unwrap();
            let had = app.borrow().editor.page.len();
            h.event(Event::Paste(text));
            // A frame that reads half the file's bytes, over those it may, compares or copies it itself.
            let frame = |h: &mut Harness<'_>, may: usize| {
                let before = bytes_read();
                let took = Took::time_of(|| h.step());
                let read = before.zip(bytes_read()).map_or(0, |(before, after)| after - before);
                let most = (may + bytes.len() / 2) as u64;
                assert!(read < most, "{there:?}: a frame read {read} bytes itself");
                took
            };
            // The one that takes the paste reads the file once, to see that it is a picture.
            let mut most_of_all = frame(&mut h, bytes.len());
            // It leaves it to another thread to compare and copy the files.
            let on_page = app.borrow().editor.page.len();
            assert_eq!(on_page, had, "{there:?}: that frame did it all itself");
            let until = Instant::now() + Duration::from_secs(120);
            let mut after = 0;
            // Until the page was drawn a few times with all of it.
            while after < 5 {
                most_of_all = most_of_all.longer(frame(&mut h, 0));
                let there_now = app.borrow().editor.page.len() == had + 1;
                if there_now && !app.borrow().editor.page_loads() {
                    after += 1;
                    h.render().unwrap();
                }
                assert!(Instant::now() < until, "{there:?}: the photo is never on the page");
                std::thread::sleep(Duration::from_millis(2));
            }
            longest.push(most_of_all);

            let app = app.borrow();
            let ItemKind::Photo { source } = &app.editor.page.items().last().unwrap().kind else {
                panic!("no photo")
            };
            let (name, pictures) = match there {
                There::Another => ("large_1.jpg", vec!["large.jpg", "large_1.jpg"]),
                _ => ("large.jpg", vec!["large.jpg"]),
            };
            assert_eq!(*source, format!("AutoPlay\\Images\\{name}"), "{there:?}");
            assert_eq!(folder.pictures("To"), pictures, "{there:?}");
            assert!(fs::read(folder.images("To").join(name)).unwrap() == bytes, "{there:?}");
        }
        let best = longest.iter().copied().reduce(Took::shorter).unwrap();
        println!("{there:?}: longest frame {best:?} of {longest:?}");
        let compares = usual.is_some_and(|usual| compared(best, usual, comparing));
        if best.holds_up(reading) || compares {
            slow.push((there, best));
        }
        usual = usual.or(Some(best));
    }
    let beside = format!("reading takes {reading:?}, comparing {comparing:?}, usual {usual:?}");
    assert!(slow.is_empty(), "{beside}, too long beside it: {slow:?}");
}
