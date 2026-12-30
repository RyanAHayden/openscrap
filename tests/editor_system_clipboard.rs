//! Copying in one window and pasting in another through the system's clipboard, whose text is the
//! original's (research/ui-inventory.md, "The clipboard's text"), and pasting into a scrapbook
//! opened after the copy. The pictures come along, whatever files the other scrapbook has.

use std::cell::{Cell, RefCell};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;

use egui::{Event, Key, Modifiers, OutputCommand, Role, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use image::{Rgb, RgbImage};
use openscrap::app::{App, edit, save};
use openscrap::editor::Editor;
use openscrap::features::Extras;
use openscrap::model::{Crop, ItemKind, Mask, Page, Placement, Size};
use openscrap::project::{
    CopiedObjects, Document, Object, ObjectBody, Picture, PictureKind, written_path,
};
use openscrap::project_model::{LoadedPage, ProjectPages};

const RED: [u8; 3] = [200, 30, 30];
const GREEN: [u8; 3] = [30, 200, 30];
const BLUE: [u8; 3] = [30, 30, 200];
const GREY: [u8; 3] = [128, 128, 128];

/// A folder of the test's own, gone when the test ends.
struct Folder(PathBuf);

impl Folder {
    fn new() -> Folder {
        static MADE: AtomicU32 = AtomicU32::new(0);
        let made = MADE.fetch_add(1, Ordering::Relaxed);
        let name = format!("openscrap-clipboard-{}-{made}", std::process::id());
        let path = std::env::temp_dir().join(name);
        fs::create_dir_all(&path).unwrap();
        Folder(path.canonicalize().unwrap())
    }

    /// A scrapbook of this name with these pictures in its `Resources`; gives its project file.
    fn scrapbook(&self, name: &str, document: &Document, pictures: &[(&str, [u8; 3])]) -> PathBuf {
        let images = self.images(name);
        fs::create_dir_all(&images).unwrap();
        for (file, colour) in pictures {
            picture(&images.join(file), *colour);
        }
        let last = name.rsplit('/').next().unwrap();
        let file = self.0.join(name).join(format!("{last}.sbm"));
        document.write(&file).unwrap();
        file
    }

    fn images(&self, name: &str) -> PathBuf {
        self.0.join(name).join("Resources/AutoPlay/Images")
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// A PNG of 60 by 40 pixels in one colour, whatever its name ends in.
fn picture(file: &Path, colour: [u8; 3]) {
    let image = RgbImage::from_pixel(60, 40, Rgb(colour));
    image.save_with_format(file, image::ImageFormat::Png).unwrap();
}

fn colour_of(file: &Path) -> [u8; 3] {
    let bytes = fs::read(file).unwrap_or_else(|e| panic!("{}: {e}", file.display()));
    image::load_from_memory(&bytes).unwrap().to_rgb8().get_pixel(5, 5).0
}

fn fixture(name: &str) -> Document {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/project");
    Document::read(&folder.join(format!("{name}.sbm"))).unwrap()
}

fn blank() -> Document {
    Document::new_blank("")
}

/// A scrapbook of one page with a photo `beach.jpg` that is cut by a shape and an eraser.
fn with_photo() -> Document {
    let mut page = Page::new(Size::new(8.0, 8.0));
    let source = "AutoPlay\\Images\\beach.jpg".to_string();
    page.add(ItemKind::Photo { source }, Placement::new(1.0, 2.0, 3.0, 2.0));
    let mut project = ProjectPages::load(&blank());
    project.pages = vec![LoadedPage::new("Beach", page)];
    let mut document = project.save().unwrap();
    let ObjectBody::Picture(photo) = &mut document.pages[0].objects[0].body else { panic!() };
    photo.image.apply_shape = true;
    photo.image.shape_file = "AutoPlay\\Images\\heart.png".to_string();
    let eraser = photo.image.eraser.as_mut().unwrap();
    (eraser.apply, eraser.file) = (true, "AutoPlay\\Images\\eraser.png".to_string());
    document
}

const PHOTO_FILES: [(&str, [u8; 3]); 3] =
    [("beach.jpg", RED), ("heart.png", GREEN), ("eraser.png", GREY)];

fn open(file: &Path) -> RefCell<App> {
    let mut app = App::new(Editor::open(file, Extras::none()).unwrap());
    // However busy the machine is, a project file is open at once.
    app.open.at_once = Duration::from_secs(60);
    RefCell::new(app)
}

fn harness(app: &RefCell<App>) -> Harness<'_> {
    let mut h =
        Harness::builder().with_size(vec2(900.0, 800.0)).build_ui(|ui| app.borrow_mut().ui(ui));
    h.run();
    h
}

/// Select all, press Ctrl+C, and give back what the system's clipboard gets.
fn copied_text(app: &RefCell<App>) -> String {
    let mut h = harness(app);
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

/// Press Ctrl+V with this text on the system's clipboard.
fn paste_text(app: &RefCell<App>, text: &str) {
    let mut h = harness(app);
    h.event(Event::Paste(text.to_string()));
    h.run();
}

/// Save the scrapbook and read its project file again.
fn saved(app: &RefCell<App>) -> Document {
    save::save(&mut app.borrow_mut());
    let file = app.borrow().editor.file().unwrap().to_path_buf();
    Document::read(&file).unwrap()
}

fn picture_in(object: &Object) -> &Picture {
    let ObjectBody::Picture(picture) = &object.body else { panic!("not a picture") };
    picture
}

/// The colours of the photo, the shape and the eraser this object names in this scrapbook.
fn colours_in(folder: &Folder, name: &str, object: &Object) -> [[u8; 3]; 3] {
    let image = &picture_in(object).image;
    let eraser = &image.eraser.as_ref().unwrap().file;
    [&image.file, &image.shape_file, eraser].map(|source| {
        let file = source.strip_prefix("AutoPlay\\Images\\").expect(source);
        colour_of(&folder.images(name).join(file))
    })
}

#[test]
fn objects_copied_in_one_window_are_pasted_in_another_with_all_they_hold() {
    let folder = Folder::new();
    let mut document = fixture("text");
    let objects = &mut document.pages[0].objects;
    objects[1].pinned = true;
    objects[1].name = "Sea & \"sand\" \u{2600}".to_string();
    let ObjectBody::Caption(caption) = &mut objects[2].body else { panic!("not a caption") };
    (caption.spacing, caption.outline.visible) = (1.5, true);
    let wanted = document.pages[0].objects.clone();
    let from = open(&folder.scrapbook("From", &document, &[]));
    let text = copied_text(&from);
    assert!(text.starts_with("<IR_CB_SBMAX_OBJECTS SourcePageName=\"Page 1\""), "{text}");

    let to = open(&folder.scrapbook("To", &blank(), &[]));
    paste_text(&to, &text);
    assert_eq!(to.borrow().editor.selection(), to.borrow().editor.page.ids());
    // On another page they keep their place, to the pixel, and their names, free there.
    assert_eq!(saved(&to).pages[0].objects, wanted);
    assert!(to.borrow_mut().editor.undo());
    assert!(to.borrow().editor.page.is_empty(), "one step to undo");
}

#[test]
fn a_group_goes_through_the_text_whole_and_the_dominant_object_stays_so() {
    let folder = Folder::new();
    let from = open(&folder.scrapbook("From", &fixture("text"), &[]));
    let ids = from.borrow().editor.page.ids();
    from.borrow_mut().editor.select(vec![ids[0], ids[1]]);
    from.borrow_mut().editor.group();
    let group = from.borrow().editor.selected.unwrap();
    from.borrow_mut().editor.select(vec![ids[2], group]);
    let text = {
        let mut h = harness(&from);
        h.event(Event::Copy);
        h.step();
        let commands = h.output().platform_output.commands.clone();
        let [OutputCommand::CopyText(text)] = &commands[..] else { panic!("{commands:?}") };
        text.clone()
    };

    let to = open(&folder.scrapbook("To", &blank(), &[]));
    paste_text(&to, &text);
    let dominant = to.borrow().editor.selected.unwrap();
    assert_eq!(to.borrow().editor.page.items_of(dominant).len(), 2);
    let objects = &saved(&to).pages[0].objects;
    assert_eq!(objects.len(), 2);
    let ObjectBody::Group(group) = &objects[0].body else { panic!("not a group") };
    assert_eq!(group.objects.len(), 2);
}

/// Written by hand from the notes: attributes, `File` relative to `Resources`, the element with the
/// files inside the object. `{files}` and `{project}` are for each test to fill in.
const ORIGINALS: &str = r#"<IR_CB_SBMAX_OBJECTS SourcePageName="Cover" SourceProjectName="{project}" DominantObjectName="Photo7">
<Object Type="3" Name="Photo7" Locked="0" Pinned="1" GlobalShadowEnabled="0">
<Shadow Enabled="1" Angle="45" Distance="12" BlurRadius="6" Color="102030bf"/>
<Image Type="0" File="AutoPlay\Images\beach.jpg" Alpha="178" ApplyShape="0" InvertShape="0" ShapeFile="" ApplyEraser="0" InvertEraser="0" EraserFile="">
<ImageTransforms FlipX="0" FlipY="0" BGColor="00000000" SourceWidth="60" SourceHeight="40">
<Preadjust Zoom="1" OffsetX="0" OffsetY="0" PatternScaleX="1" PatternScaleY="1">
<Matrix sx="1" shy="0" shx="0" sy="1" tx="0" ty="0"/>
</Preadjust>
<CropTransform ScaleX="0.5" ScaleY="1">
<Matrix sx="0.5" shy="0" shx="0" sy="1" tx="15" ty="0"/>
</CropTransform>
</ImageTransforms>
</Image>
<AdjustColor Enabled="0" Hue="0" RelativeHue="1" Saturation="0" RelativeSaturation="1" Lightness="0"/>
<InteractiveRectangle>
<Points>
<Point x="200" y="100"/>
<Point x="500" y="100"/>
<Point x="500" y="500"/>
<Point x="200" y="500"/>
</Points>
<Handles/>
<Segments/>
<RectangleSettings AspectRatio="0.75" MaintainAspectRatio="1"/>
</InteractiveRectangle>
{files}
</Object>
</IR_CB_SBMAX_OBJECTS>
"#;

#[test]
fn the_originals_text_is_read() {
    let folder = Folder::new();
    folder.scrapbook("Theirs", &blank(), &[("beach.jpg", BLUE)]);
    let beach = folder.images("Theirs").join("beach.jpg").display().to_string();
    let project = folder.0.join("Theirs/Theirs.sbm").display().to_string();
    let element = format!("<MediaFiles ImageFile=\"{beach}\" ShapeFile=\"\" EraserFile=\"\"/>");
    let by_path = ORIGINALS.replace("{files}", &element).replace("{project}", "Theirs");
    // Whichever way it says where the picture is: in the object, after it, or by the project.
    let after = by_path
        .replace(&format!("{element}\n</Object>"), &format!("</Object>\n{element}"))
        .replace('\n', "\r\n");
    let by_project = ORIGINALS.replace("{files}", "").replace("{project}", &project);
    let declared = format!("<?xml version=\"1.0\"?>\r\n{by_path}\0");
    for (n, text) in [by_path, after, by_project, declared].iter().enumerate() {
        let name = format!("Mine{n}");
        // This one's own beach is another picture.
        let app = open(&folder.scrapbook(&name, &blank(), &[("beach.jpg", RED)]));
        paste_text(&app, text);
        let objects = saved(&app).pages[0].objects.clone();
        let [photo] = &objects[..] else { panic!("{n}: {objects:?}") };
        assert_eq!((photo.name.as_str(), photo.pinned), ("Photo7", true));
        assert!(photo.extra.is_empty(), "a project file does not say where files are");
        let is = picture_in(photo);
        assert_eq!((is.image.alpha, is.shadow.distance), (178.0, 12.0));
        assert_eq!(is.image.transforms.crop_matrix.tx, 15.0);
        assert_eq!((is.rectangle.points[2].x, is.rectangle.points[2].y), (500.0, 500.0));
        assert_eq!(is.image.file, "AutoPlay\\Images\\beach_1.jpg");
        assert_eq!(colour_of(&folder.images(&name).join("beach_1.jpg")), BLUE);
        assert_eq!(colour_of(&folder.images(&name).join("beach.jpg")), RED);
    }
}

#[test]
fn the_text_says_where_the_files_of_a_picture_are() {
    let folder = Folder::new();
    let from = open(&folder.scrapbook("From", &with_photo(), &PHOTO_FILES));
    let copied = CopiedObjects::parse(&copied_text(&from)).unwrap();
    assert_eq!((copied.page_name.as_str(), copied.dominant.as_str()), ("Beach", "Photo1"));
    assert_eq!(copied.objects.len(), 1);
    for (file, _) in PHOTO_FILES {
        let there = written_path(&folder.images("From").join(file));
        assert!(there.starts_with("Z:\\") || cfg!(windows), "as Wine knows it: {there}");
        assert_eq!(copied.files[&format!("AutoPlay\\Images\\{file}")], there);
    }
}

/// The original under Wine names files as Windows does: Z: is the whole disk, C: a folder of it.
#[cfg(not(windows))]
#[test]
fn the_originals_paths_under_wine_are_found() {
    let folder = Folder::new();
    let theirs = "prefix/drive_c/Scrapbooks/Theirs";
    folder.scrapbook(theirs, &blank(), &[("beach.jpg", BLUE)]);
    let on_z = written_path(&folder.images(theirs).join("beach.jpg"));
    let in_c = r"C:\Scrapbooks\Theirs\Resources\AutoPlay\Images\beach.jpg";
    let element = |file: &str| format!("<MediaFiles ImageFile=\"{file}\"/>");
    let cases = [
        (element(&on_z), "Theirs"),
        (element(in_c), "Theirs"),
        (String::new(), r"C:\Scrapbooks\Theirs\Theirs.sbm"),
    ];
    for (n, (files, project)) in cases.iter().enumerate() {
        let name = format!("Mine{n}");
        let app = open(&folder.scrapbook(&name, &blank(), &[("beach.jpg", RED)]));
        // As with a content folder in that prefix.
        app.borrow_mut().editor.images.add_root(folder.0.join("prefix/drive_c/Program Files"));
        paste_text(&app, &ORIGINALS.replace("{files}", files).replace("{project}", project));
        assert_eq!(saved(&app).pages[0].objects.len(), 1);
        assert_eq!(colour_of(&folder.images(&name).join("beach_1.jpg")), BLUE, "{n}");
    }
}

/// How the scrapbook to paste in comes to have what was copied.
#[derive(Debug, Clone, Copy)]
enum Way {
    /// It is opened in the same window.
    Opened,
    /// It is open in another window.
    OtherWindow,
}

#[test]
fn a_photo_keeps_its_own_picture_in_a_scrapbook_that_has_another_of_that_name() {
    for way in [Way::Opened, Way::OtherWindow] {
        let folder = Folder::new();
        let from = open(&folder.scrapbook("From", &with_photo(), &PHOTO_FILES));
        let theirs = [("beach.jpg", BLUE), ("heart.png", BLUE), ("eraser.png", GREY)];
        let file = folder.scrapbook("To", &with_photo(), &theirs);
        let text = copied_text(&from);
        let app = match way {
            Way::Opened => {
                save::ask(&mut from.borrow_mut(), save::Next::Open(file.clone()));
                assert_eq!(from.borrow().editor.file(), Some(&*file));
                assert!(edit::PASTE.enabled(&from.borrow()), "Paste is still lit");
                from
            }
            Way::OtherWindow => open(&file),
        };
        paste_text(&app, &text);
        // Again: the files are there now, and are used again.
        paste_text(&app, &text);

        let objects = saved(&app).pages[0].objects.clone();
        assert_eq!(objects.len(), 3, "{way:?}");
        assert_eq!(colours_in(&folder, "To", &objects[0]), [BLUE, BLUE, GREY]);
        for pasted in &objects[1..] {
            assert_eq!(colours_in(&folder, "To", pasted), [RED, GREEN, GREY], "{way:?}");
            // The page has the same name but is another one: no shift.
            let (was, is) = (picture_in(&objects[0]), picture_in(pasted));
            assert_eq!(was.rectangle.points, is.rectangle.points);
        }
        let mut files: Vec<_> = fs::read_dir(folder.images("To")).unwrap().flatten().collect();
        files.sort_by_key(|file| file.file_name());
        let files: Vec<_> = files.iter().map(|f| f.file_name().into_string().unwrap()).collect();
        let wanted = ["beach.jpg", "beach_1.jpg", "eraser.png", "heart.png", "heart_1.png"];
        assert_eq!(files, wanted, "{way:?}");

        // Reopened, all is found.
        let again = open(&file);
        let editor = &mut again.borrow_mut().editor;
        let page = editor.page.clone();
        assert_eq!(editor.images.missing(&page), Vec::<String>::new());
        let mask = page.items()[1].look.shape.clone().unwrap();
        assert_eq!(mask, Mask { source: "AutoPlay\\Images\\heart_1.png".into(), invert: false });
        assert!(editor.images.mask(&mask).is_some());
    }
}

#[test]
fn a_picture_that_is_missing_does_not_become_the_other_scrapbooks() {
    let folder = Folder::new();
    let from = open(&folder.scrapbook("From", &with_photo(), &PHOTO_FILES[1..]));
    let file = folder.scrapbook("To", &blank(), &[("beach.jpg", BLUE)]);
    copied_text(&from);
    let other = Editor::open(&file, Extras::none()).unwrap();
    from.borrow_mut().editor.show_instead(other);
    from.borrow_mut().editor.paste();
    let editor = &mut from.borrow_mut().editor;
    let page = editor.page.clone();
    assert_eq!(editor.images.missing(&page), ["AutoPlay\\Images\\beach_1.jpg"]);
}

#[test]
fn a_photo_of_a_scrapbook_that_was_never_saved_keeps_its_crop() {
    let folder = Folder::new();
    let beach = folder.0.join("beach.png");
    picture(&beach, GREEN);
    let new =
        || RefCell::new(App::new(Editor::new(Page::new(Size::new(8.0, 8.0)), Extras::none())));
    let from = new();
    let crop = Crop { x: 0.25, y: 0.0, width: 0.5, height: 1.0 };
    {
        let editor = &mut from.borrow_mut().editor;
        let photo = editor.add_picture(PictureKind::Photo, &beach, None).unwrap();
        let mut look = editor.page.get(photo).unwrap().look.clone();
        (look.crop, look.flip_x) = (crop, true);
        editor.page.set_look(photo, look).unwrap();
    }
    let text = copied_text(&from);
    // Into another one that was never saved, and is then.
    let to = new();
    paste_text(&to, &text);
    to.borrow_mut().save.folder = Some(folder.0.clone());
    save::save_as(&mut to.borrow_mut());
    let mut h = harness(&to);
    h.get_by_role(Role::TextInput).focus();
    h.run();
    h.key_press_modifiers(Modifiers::COMMAND, Key::A);
    h.get_by_role(Role::TextInput).type_text("Mine");
    h.run();
    h.get_by_role_and_label(Role::Button, "OK").click();
    h.run();
    let made = to.borrow().editor.file().unwrap().to_path_buf();
    let look = Editor::open(&made, Extras::none()).unwrap().page.items()[0].look.clone();
    assert_eq!((look.crop, look.flip_x), (crop, true));
    assert_eq!(colour_of(&folder.images("Mine").join("beach.png")), GREEN);
}

#[test]
fn edit_paste_takes_what_another_window_copied() {
    thread_local!(static ON_CLIPBOARD: RefCell<Option<String>> = const { RefCell::new(None) });
    thread_local!(static READS: Cell<u32> = const { Cell::new(0) });
    fn read() -> Option<String> {
        READS.set(READS.get() + 1);
        ON_CLIPBOARD.with_borrow(Clone::clone)
    }
    let folder = Folder::new();
    let from = open(&folder.scrapbook("From", &with_photo(), &PHOTO_FILES));
    let to = open(&folder.scrapbook("To", &blank(), &[]));
    to.borrow_mut().editor.read_system_clipboard_with(read);
    let mut h = harness(&to);
    assert!(!edit::PASTE.enabled(&to.borrow()), "nothing was copied yet");

    let window_is_active = |h: &mut Harness<'_>, active: bool| {
        h.input_mut().focused = active;
        h.run();
    };
    window_is_active(&mut h, false);
    let text = copied_text(&from);
    ON_CLIPBOARD.set(Some(text));
    window_is_active(&mut h, true);
    assert!(edit::PASTE.enabled(&to.borrow()));
    let reads = READS.get();
    h.run_steps(5);
    assert_eq!(READS.get(), reads, "it is not read on every frame");

    h.get_by_role_and_label(Role::Button, "Edit").click();
    h.run();
    h.get_by_role_and_label(Role::MenuItem, "Paste").click();
    h.run();
    assert_eq!(to.borrow().editor.page.len(), 1);

    // Its own copy counts while no other objects are there.
    ON_CLIPBOARD.set(Some("a shopping list".to_string()));
    to.borrow_mut().editor.copy();
    to.borrow_mut().editor.paste();
    assert_eq!(to.borrow().editor.page.len(), 2);
    let items = to.borrow().editor.page.items().to_vec();
    assert_ne!(items[0].placement, items[1].placement, "on its own page, a little off");
}

#[test]
fn broken_text_pastes_nothing_and_says_so() {
    let folder = Folder::new();
    let app = open(&folder.scrapbook("Mine", &blank(), &[]));
    let mut h = harness(&app);
    let broken = "<IR_CB_SBMAX_OBJECTS SourcePageName=\"Page 1\"><Object Type=\"3\"/>";
    h.event(Event::Paste(broken.to_string()));
    h.run();
    assert!(app.borrow().editor.page.is_empty());
    assert!(!app.borrow().editor.can_undo());
    assert!(h.query_by_label_contains("The objects could not be pasted.").is_some());
}

#[test]
fn only_pictures_are_taken_from_the_disk() {
    let folder = Folder::new();
    let secret = folder.0.join("secret.txt");
    fs::write(&secret, "no picture").unwrap();
    let element = format!("<MediaFiles ImageFile=\"{}\"/>", secret.display());
    let text = ORIGINALS.replace("{files}", &element).replace("{project}", "Theirs");
    let app = open(&folder.scrapbook("Mine", &blank(), &[]));
    paste_text(&app, &text);
    assert_eq!(saved(&app).pages[0].objects.len(), 1);
    assert_eq!(fs::read_dir(folder.images("Mine")).unwrap().count(), 0);
}
