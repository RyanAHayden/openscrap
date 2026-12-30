//! OK in Photo Properties with a large new picture and a large shape of the same file, or of files with
//! the same name: the window's thread reads neither of them again to compare them. The rules for names
//! are in research/adding-pictures.md.

use std::cell::RefCell;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};

use egui::{Key, Modifiers, Role, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use openscrap::app::recent::Recent;
use openscrap::app::{App, save};
use openscrap::builtin_content::{Content, ContentRoot};
use openscrap::editor::Editor;
use openscrap::features::Extras;
use openscrap::model::{ItemKind, Page, Placement, Size};

/// A folder of the test's own, gone when the test ends.
struct Folder(PathBuf);

impl Folder {
    fn new() -> Folder {
        static MADE: AtomicU32 = AtomicU32::new(0);
        let made = MADE.fetch_add(1, Ordering::Relaxed);
        let name = format!("openscrap-shape-and-picture-{}-{made}", std::process::id());
        let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
        fs::create_dir_all(path.join("pictures")).unwrap();
        let folder = Folder(path.canonicalize().unwrap());
        fs::create_dir_all(folder.shapes()).unwrap();
        folder
    }

    fn shapes(&self) -> PathBuf {
        self.0.join("content/Gallery/Images/Shapes/Plain")
    }

    /// The folder of the scrapbook's pictures.
    fn images(&self) -> PathBuf {
        self.0.join("scrapbooks/Mine/Resources/AutoPlay/Images")
    }

    /// The names of the files in it, half copies too.
    fn copied(&self) -> Vec<String> {
        let files = fs::read_dir(self.images()).into_iter().flatten().flatten();
        let mut names: Vec<_> = files.map(|file| file.file_name().into_string().unwrap()).collect();
        names.sort();
        names
    }

    /// The app on this page, with the user's pictures in that folder.
    fn app(&self, page: Page, pictures: PathBuf) -> App {
        let mut app = App::new(Editor::new(page, Extras::none()));
        app.save.folder = Some(self.0.join("scrapbooks"));
        app.recent = Recent::kept_in(self.0.join("config/recent"));
        app.pictures.pictures = Some(pictures.clone());
        app.pictures.documents = Some(pictures);
        let user = Some(ContentRoot::new(self.0.join("content")));
        app.use_content(Content { builtin: None, user });
        app
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn harness(app: &RefCell<App>) -> Harness<'_> {
    let builder = Harness::builder().with_size(vec2(1000.0, 720.0)).with_max_steps(200);
    let mut h = builder.with_step_dt(1.0 / 60.0).build_ui(|ui| app.borrow_mut().ui(ui));
    h.run();
    h
}

/// Save the scrapbook as `Mine`.
fn save_it(app: &RefCell<App>) {
    let mut h = harness(app);
    save::save_as(&mut app.borrow_mut());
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
}

/// Press the button that is on top, without waiting for what it does.
fn press(h: &mut Harness<'_>, button: &str) {
    h.query_all_by_role_and_label(Role::Button, button).last().unwrap().click();
}

/// Pick this one in the window that shows files, and wait until Properties has read it.
fn pick(h: &mut Harness<'_>, name: &str, reading: Duration) {
    h.get_by_role_and_label(Role::ListBoxOption, name).click();
    h.run();
    press(h, "OK");
    let ready = Instant::now() + reading * 2 + Duration::from_millis(300);
    while Instant::now() < ready {
        std::thread::sleep(Duration::from_millis(5));
        h.step();
    }
}

/// How many bytes this thread has read from files; `None` where that is not told.
fn bytes_read() -> Option<u64> {
    let told = fs::read_to_string("/proc/thread-self/io").ok()?;
    told.lines().find_map(|line| line.strip_prefix("rchar:"))?.trim().parse().ok()
}

/// A photo of 2 MB, which is too long to be compared at once. Most of that is after the picture in
/// it, which is quick to read but not read at once.
fn photo() -> Vec<u8> {
    let mut bytes = Vec::new();
    let photo = image::RgbImage::from_pixel(900, 600, image::Rgb([200, 30, 30]));
    image::codecs::jpeg::JpegEncoder::new(&mut bytes).encode_image(&photo).unwrap();
    bytes.resize(2 * 1024 * 1024, 0);
    bytes
}

/// Write this photo with another last byte.
fn write_ending(file: &Path, bytes: &[u8], end: u8) {
    let mut bytes = bytes.to_vec();
    *bytes.last_mut().unwrap() = end;
    fs::write(file, bytes).unwrap();
}

/// What the shape is, beside the picture `pictures/large.jpg`.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Shape {
    /// The very same file.
    Same,
    /// Another file with its name and its contents.
    Copy,
    /// Another file with its name and length, but not its contents. The scrapbook has a third
    /// such file, with the name the second one to come would get.
    Another,
}

/// From OK until the page has both, the window's thread reads less than one of the files.
#[test]
fn ok_with_a_large_picture_and_a_shape_of_its_name_does_not_compare_them_in_a_frame() {
    let kept = Folder::new();
    let large = kept.0.join("large.jpg");
    let bytes = photo();
    fs::write(&large, &bytes).unwrap();
    let long = bytes.len() as u64;
    let start = Instant::now();
    drop(openscrap::page_render::read_picture(&large).unwrap());
    let reading = start.elapsed();

    let mut slow = Vec::new();
    for shape in [Shape::Same, Shape::Copy, Shape::Another] {
        // A new photo gets its shape first, one that is on the page its picture.
        for (new, saved) in [(true, true), (false, true), (true, false), (false, false)] {
            let case = format!("{shape:?}, new: {new}, saved: {saved}");
            let folder = Folder::new();
            let own = folder.shapes().join("large.jpg");
            write_ending(&own, &bytes, if shape == Shape::Another { 1 } else { 0 });
            let pictures = if shape == Shape::Same {
                folder.shapes()
            } else {
                write_ending(&folder.0.join("pictures/large.jpg"), &bytes, 0);
                folder.0.join("pictures")
            };
            let mut page = Page::new(Size::new(8.0, 8.0));
            if !new {
                let source = String::new();
                page.add(ItemKind::Photo { source }, Placement::new(1.0, 1.0, 3.0, 2.0));
            }
            let app = RefCell::new(folder.app(page, pictures));
            if saved {
                save_it(&app);
                if shape == Shape::Another {
                    fs::create_dir_all(folder.images()).unwrap();
                    write_ending(&folder.images().join("large_1.jpg"), &bytes, 2);
                }
            }
            let mut h = harness(&app);
            if new {
                h.key_press_modifiers(Modifiers::COMMAND, Key::Num1);
            } else {
                let id = app.borrow().editor.page.ids()[0];
                app.borrow_mut().editor.select(vec![id]);
                h.key_press_modifiers(Modifiers::COMMAND, Key::Enter);
            }
            h.run();
            if !new {
                press(&mut h, "Change Picture...");
                h.run();
            }
            pick(&mut h, "large.jpg", reading);
            press(&mut h, "Select...");
            h.run();
            pick(&mut h, "large", reading);

            press(&mut h, "OK");
            let before = bytes_read();
            let until = Instant::now() + Duration::from_secs(60);
            let is_open = |h: &Harness<'_>| {
                h.query_by_role_and_label(Role::Button, "Change Picture...").is_some()
            };
            while is_open(&h) {
                assert!(Instant::now() < until, "{case}: OK is never done");
                std::thread::sleep(Duration::from_millis(2));
                h.step();
            }
            let read = before.zip(bytes_read()).map(|(before, after)| after - before);
            println!("{case}: read {read:?} bytes in the frames; a file has {long}");
            if read.is_some_and(|read| read >= long) {
                slow.push(case.clone());
            }

            let editor = &app.borrow().editor;
            let item = &editor.page.items()[0];
            let ItemKind::Photo { source } = &item.kind else { panic!("{case}: no photo") };
            let cut = &item.look.shape.as_ref().unwrap().source;
            assert_eq!(source == cut, shape != Shape::Another, "{case}: {source}, {cut}");
            let ends = [source, cut].map(|name| {
                let file = editor.images.resolve(name).unwrap();
                *fs::read(file).unwrap().last().unwrap()
            });
            assert_eq!(ends, [0, u8::from(shape == Shape::Another)], "{case}");
            if saved {
                let all = ["large.jpg", "large_1.jpg", "large_2.jpg"];
                let count = if shape == Shape::Another { 3 } else { 1 };
                assert_eq!(folder.copied(), all[..count], "{case}");
            }
        }
    }
    assert!(slow.is_empty(), "the window's thread read the files to compare them: {slow:#?}");
}
