//! Export Template and Import Template, driven in the app's window, and the files they write and
//! read. What the original does is in research/templates.md.

use std::cell::RefCell;
use std::fs;
use std::io::{Cursor, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::{Sender, channel};

use eframe::egui_wgpu::wgpu::rwh::{
    DisplayHandle, HandleError, HasDisplayHandle, HasWindowHandle, WindowHandle, XlibWindowHandle,
};
use egui::accesskit::Toggled;
use egui::{Key, Modifiers, Role, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use openscrap::app::App;
use openscrap::app::file::{EXPORT_TEMPLATE, IMPORT_TEMPLATE};
use openscrap::app::open::Browsing;
use openscrap::editor::Editor;
use openscrap::features::Extras;
use openscrap::project::{Document, Object, ObjectBody, PictureKind};
use openscrap::template::export::{self, Choices};
use openscrap::template::pack::{Pack, Place};
use openscrap::template::{Template, TemplateError, resource_entry};
use zip::ZipWriter;
use zip::write::SimpleFileOptions;

thread_local! {
    /// The way to answer the file window this test opened last.
    static BROWSER: RefCell<Option<Sender<Option<PathBuf>>>> = const { RefCell::new(None) };
    /// What the last file window was made from.
    static FILE_WINDOW: RefCell<String> = const { RefCell::new(String::new()) };
}

/// A folder of the test's own, gone when the test ends.
struct Folder(PathBuf);

impl Folder {
    fn new() -> Folder {
        static MADE: AtomicU32 = AtomicU32::new(0);
        let made = MADE.fetch_add(1, Ordering::Relaxed);
        let name = format!("openscrap-templates-{}-{made}", std::process::id());
        let folder = Folder(std::env::temp_dir().join(name));
        fs::create_dir_all(&folder.0).unwrap();
        folder
    }

    fn documents(&self) -> PathBuf {
        self.0.join("documents")
    }

    fn template(&self, name: &str) -> PathBuf {
        self.documents().join("Templates").join(name)
    }

    /// A scrapbook with a photo in a shape, and a group of an embellishment that is bigger than the
    /// page shows it.
    fn scrapbook(&self) -> PathBuf {
        let folder = self.0.join("Trip");
        let images = folder.join("Resources/AutoPlay/Images");
        fs::create_dir_all(&images).unwrap();
        for (name, side) in [("beach.png", 300), ("leaf.png", 400), ("oval.png", 50)] {
            picture(&images.join(name), side);
        }
        picture(&images.join("garden bg.jpg"), 60);
        let mut document = Document::read(&fixture("template.sbm")).unwrap();
        let ObjectBody::Picture(photo) = &mut document.pages[0].objects[0].body else {
            panic!("the first object is the photo");
        };
        photo.image.file = r"AutoPlay\Images\beach.png".to_string();
        // An object of an unknown kind is not what this is about.
        document.pages[0].objects.retain(|one| one.name != "Mystery1");
        let file = folder.join("Trip.sbm");
        document.write(&file).unwrap();
        file
    }

    fn app(&self) -> RefCell<App> {
        let mut app = App::blank(Extras::none());
        app.save.folder = Some(self.documents().join("Projects"));
        app.open.originals.clear();
        app.help.open_file = |_| Ok(());
        app.templates.browse = |dialog, _| {
            FILE_WINDOW.set(format!("{dialog:?}"));
            let (tell, answer) = channel();
            BROWSER.set(Some(tell));
            Browsing::new(answer)
        };
        RefCell::new(app)
    }

    /// The app with that scrapbook open.
    fn app_with_scrapbook(&self) -> RefCell<App> {
        let app = self.app();
        app.borrow_mut().editor = Editor::open(&self.scrapbook(), Extras::none()).unwrap();
        app
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/project").join(name)
}

/// A picture that does not pack well, so that a smaller one is a smaller file.
fn picture(file: &Path, side: u32) {
    let noise = |x: u32, y: u32| (x.wrapping_mul(7919) ^ y.wrapping_mul(104_729)).to_le_bytes();
    let picture = image::RgbImage::from_fn(side, side, |x, y| {
        let [r, g, b, _] = noise(x, y);
        image::Rgb([r, g, b])
    });
    picture.save(file).unwrap();
}

fn zipped(files: &[(&str, &[u8])]) -> Vec<u8> {
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    for (name, bytes) in files {
        zip.start_file(*name, SimpleFileOptions::default()).unwrap();
        zip.write_all(bytes).unwrap();
    }
    zip.finish().unwrap().into_inner()
}

fn window(app: &RefCell<App>) -> Harness<'_> {
    let mut h =
        Harness::builder().with_size(vec2(1000.0, 720.0)).build_ui(|ui| app.borrow_mut().ui(ui));
    h.run();
    h
}

fn key(h: &mut Harness<'_>, key: Key) {
    h.key_press(key);
    h.run();
}

fn press(h: &mut Harness<'_>, button: &str) {
    h.get_by_role_and_label(Role::Button, button).click();
    h.run();
}

fn shows(h: &Harness<'_>, text: &str) -> bool {
    h.query_by_label_contains(text).is_some()
}

fn ticked(h: &Harness<'_>, name: &str) -> bool {
    let one = h.get_by_role_and_label(Role::CheckBox, name);
    one.accesskit_node().toggled() == Some(Toggled::True)
}

fn field(h: &mut Harness<'_>, name: &str, text: &str) {
    h.get_by_role_and_label(Role::TextInput, name).click();
    h.run();
    h.key_press_modifiers(Modifiers::COMMAND, Key::A);
    h.get_by_role_and_label(Role::TextInput, name).type_text(text);
    h.run();
}

fn value(h: &Harness<'_>, name: &str) -> String {
    let field = h.get_by_role_and_label(Role::TextInput, name);
    field.accesskit_node().value().unwrap_or_default()
}

fn export(app: &RefCell<App>, h: &mut Harness<'_>) {
    assert!(EXPORT_TEMPLATE.run(&mut app.borrow_mut()));
    h.run();
}

/// Import this file, picked in the file window.
fn import(app: &RefCell<App>, h: &mut Harness<'_>, file: &Path) {
    assert!(IMPORT_TEMPLATE.run(&mut app.borrow_mut()));
    h.step();
    let browser = BROWSER.take().expect("the file window is open");
    browser.send(Some(file.to_path_buf())).unwrap();
    h.run();
}

fn pages(file: &Path) -> Document {
    Template::open(file).unwrap().new_project("").unwrap()
}

fn names(objects: &[Object]) -> Vec<&str> {
    objects.iter().map(|one| one.name.as_str()).collect()
}

fn listed(h: &Harness<'_>) -> Vec<String> {
    let options = h.query_all_by_role(Role::ListBoxOption);
    options.map(|one| one.accesskit_node().label().unwrap_or_default().to_string()).collect()
}

#[test]
fn a_scrapbook_is_exported_imported_and_a_new_one_made_from_it() {
    let maker = Folder::new();
    let app = maker.app_with_scrapbook();
    let mut h = window(&app);
    export(&app, &mut h);
    assert_eq!(value(&h, "Template name:"), "Trip");
    assert_eq!(value(&h, "Tags:"), "Garden, Spring", "the scrapbook's own");
    assert!(ticked(&h, "Remove photos") && ticked(&h, "Ungroup/unpin/unlock objects"));
    assert!(!ticked(&h, "Optimize embellishment sizes"));
    field(&mut h, "Template name:", "Summer & Sea");
    field(&mut h, "Designer:", "Ann \"Lee\"");
    field(&mut h, "Copyright:", "\u{a9} 2026");
    press(&mut h, "OK");
    assert!(shows(&h, "Your template has been exported."));
    assert!(ticked(&h, "Open templates folder"));
    key(&mut h, Key::Enter);

    let made = maker.template("Summer & Sea.sm2t");
    let left: Vec<_> = fs::read_dir(made.parent().unwrap()).unwrap().flatten().collect();
    assert_eq!(left.len(), 1, "nothing else is left there: {left:?}");
    let mut template = Template::open(&made).unwrap();
    let author = template.author_info().unwrap().unwrap();
    assert_eq!(
        (author.designer.as_str(), author.copyright.as_str()),
        ("Ann \"Lee\"", "\u{a9} 2026")
    );
    let map = template.page_map().unwrap();
    assert_eq!(map[0].template_name, "Summer & Sea Page 1");
    assert_eq!(image::load_from_memory(&template.page_thumbnail(0).unwrap()).unwrap().width(), 136);
    // The photo is out, its frame and its shape stay; the group is taken apart.
    assert!(!template.has(&resource_entry(r"AutoPlay\Images\beach.png")));
    assert!(template.has(&resource_entry(r"AutoPlay\Images\oval.png")));
    let page = &pages(&made).pages[0];
    assert_eq!(names(&page.objects), ["Photo1", "Ribbon Text1", "Journal Text1", "Embellishment1"]);
    assert!(page.objects.iter().all(|one| !one.locked && !one.pinned));

    // The designer is remembered for the next one.
    export(&app, &mut h);
    assert_eq!(value(&h, "Designer:"), "Ann \"Lee\"");

    // Someone else gets the file.
    let other = Folder::new();
    let app = other.app();
    let mut h = window(&app);
    import(&app, &mut h, &made);
    assert!(shows(&h, "The template is ready for use."));
    press(&mut h, "Details...");
    assert!(shows(&h, "Template: \"Summer & Sea.sm2t\" is in"));
    key(&mut h, Key::Enter);
    assert!(shows(&h, "The template is ready for use."), "back from the details");
    key(&mut h, Key::Enter);
    assert_eq!(fs::read(other.template("Summer & Sea.sm2t")).unwrap(), fs::read(&made).unwrap());

    h.key_press_modifiers(Modifiers::COMMAND, Key::N);
    h.run();
    assert_eq!(listed(&h), ["Blank Scrapbook", "Summer & Sea"]);
    h.get_by_role_and_label(Role::ListBoxOption, "Summer & Sea").click();
    h.run();
    press(&mut h, "OK");
    let app = app.borrow();
    let file = app.editor.file().expect("a scrapbook was made");
    let images = file.parent().unwrap().join("Resources/AutoPlay/Images");
    assert!(images.join("leaf.png").is_file() && images.join("garden bg.jpg").is_file());
    assert!(!images.join("beach.png").exists());
    assert_eq!(names(&Document::read(file).unwrap().pages[0].objects).len(), 4);
}

#[test]
fn what_is_not_ticked_stays() {
    let folder = Folder::new();
    let app = folder.app_with_scrapbook();
    let mut h = window(&app);
    export(&app, &mut h);
    for name in ["Remove photos", "Ungroup/unpin/unlock objects"] {
        h.get_by_role_and_label(Role::CheckBox, name).click();
        h.run();
    }
    press(&mut h, "OK");
    assert!(shows(&h, "Your template has been exported."));
    let made = folder.template("Trip.sm2t");
    let page = &pages(&made).pages[0];
    assert_eq!(names(&page.objects), ["Photo1", "Ribbon Text1", "Journal Text1", "Group1"]);
    assert!(page.objects[1].locked && page.objects[1].pinned);
    assert!(Template::open(&made).unwrap().has(&resource_entry(r"AutoPlay\Images\beach.png")));
    // The scrapbook itself is as it was.
    let open = app.borrow().editor.as_project().save().unwrap();
    assert_eq!(open.pages[0].objects.len(), 4);
    let ObjectBody::Picture(photo) = &open.pages[0].objects[0].body else { panic!("a photo") };
    assert!(photo.image.kind == PictureKind::Photo && !photo.image.file.is_empty());
}

#[test]
fn optimize_makes_only_embellishments_smaller() {
    let folder = Folder::new();
    let app = folder.app_with_scrapbook();
    let mut h = window(&app);
    export(&app, &mut h);
    for name in ["Remove photos", "Optimize embellishment sizes"] {
        h.get_by_role_and_label(Role::CheckBox, name).click();
        h.run();
    }
    press(&mut h, "OK");
    let mut template = Template::open(&folder.template("Trip.sm2t")).unwrap();
    let mut width = |name: &str| {
        let bytes = template.resource(&format!(r"AutoPlay\Images\{name}")).unwrap();
        image::load_from_memory(&bytes).unwrap().width()
    };
    // It is 100 page pixels wide, and keeps a fifth more.
    assert_eq!(width("leaf.png"), 120);
    assert_eq!((width("beach.png"), width("garden bg.jpg")), (300, 60));
}

#[test]
fn a_bad_name_is_told_and_a_taken_one_asks() {
    let folder = Folder::new();
    let app = folder.app_with_scrapbook();
    let mut h = window(&app);
    export(&app, &mut h);
    for (name, told) in [
        (" ", "You must enter a template name."),
        ("../up", "Template names cannot contain the following characters"),
        ("Blank Scrapbook", "Give yours another name."),
    ] {
        field(&mut h, "Template name:", name);
        key(&mut h, Key::Enter);
        assert!(shows(&h, told), "{name}");
        key(&mut h, Key::Enter);
        assert_eq!(value(&h, "Template name:"), name, "the form is back as it was");
    }
    assert!(!folder.0.join("up.sm2t").exists() && !folder.documents().join("up.sm2t").exists());

    fs::create_dir_all(folder.documents().join("Templates")).unwrap();
    fs::write(folder.template("Trip.sm2t"), b"another").unwrap();
    field(&mut h, "Template name:", "Trip");
    key(&mut h, Key::Enter);
    assert!(shows(&h, "The template \"Trip\" already exists."));
    press(&mut h, "No");
    assert_eq!(fs::read(folder.template("Trip.sm2t")).unwrap(), b"another");
    press(&mut h, "OK");
    press(&mut h, "Yes");
    assert!(shows(&h, "Your template has been exported."));
    assert_eq!(pages(&folder.template("Trip.sm2t")).pages.len(), 1);
}

#[test]
fn a_file_that_leads_out_of_the_folder_is_refused() {
    let folder = Folder::new();
    let blank = fs::read(fixture("blank.sbm")).unwrap();
    let map: &[u8] = br#"<FileMap><FileMapItem FileToInclude="AutoPlay\Images\a.png">
        <FileMapsTo>AutoPlay\Images\..\..\..\..\up.png</FileMapsTo></FileMapItem></FileMap>"#;
    let app = folder.app();
    let mut h = window(&app);
    for (at, bad) in [
        ("Resources/AutoPlay/Images/../../../../up.png", &b"x"[..]),
        (r"Resources\AutoPlay\Images\..\..\..\..\up.png", b"x"),
        ("/up.png", b"x"),
        ("../../up/", b""),
        ("C:/up.png", b"x"),
        ("_filemap.xml", map),
    ]
    .iter()
    .enumerate()
    {
        let file = folder.0.join(format!("bad{at}.sm2t"));
        fs::write(&file, zipped(&[("_sbm_template.sbm", &blank), *bad])).unwrap();
        import(&app, &mut h, &file);
        assert!(shows(&h, "This is not a valid template or gallery pack:"), "{}", bad.0);
        key(&mut h, Key::Enter);
        let mut template = Template::open(&file).unwrap();
        assert!(matches!(template.check(), Err(TemplateError::BadName(_))), "{}", bad.0);
    }
    assert!(!folder.documents().exists(), "nothing was written");
}

/// Stands for the app's window, which a test has none of.
struct AppWindow;

impl HasWindowHandle for AppWindow {
    fn window_handle(&self) -> Result<WindowHandle<'_>, HandleError> {
        // Safety: it is a number that nothing here looks up.
        Ok(unsafe { WindowHandle::borrow_raw(XlibWindowHandle::new(7741).into()) })
    }
}

impl HasDisplayHandle for AppWindow {
    fn display_handle(&self) -> Result<DisplayHandle<'_>, HandleError> {
        Err(HandleError::Unavailable)
    }
}

#[test]
fn the_file_window_of_import_belongs_to_the_apps_window() {
    let folder = Folder::new();
    let app = folder.app();
    app.borrow_mut().own_file_windows(&AppWindow);
    assert!(IMPORT_TEMPLATE.run(&mut app.borrow_mut()));
    let made_from = FILE_WINDOW.take();
    assert!(made_from.contains("7741"), "{made_from}");
}

#[test]
fn import_tells_what_is_wrong_and_asks_before_it_replaces() {
    let folder = Folder::new();
    let app = folder.app();
    let mut h = window(&app);
    let blank = fs::read(fixture("blank.sbm")).unwrap();
    let not_one = folder.0.join("Notes.sm2t");
    fs::write(&not_one, b"no ZIP").unwrap();
    import(&app, &mut h, &not_one);
    assert!(shows(&h, "This is not a valid template or gallery pack:"));
    key(&mut h, Key::Enter);
    import(&app, &mut h, &folder.0.join("gone.sm2t"));
    assert!(shows(&h, "The file cannot be read:"));
    key(&mut h, Key::Enter);

    // The older ending is kept, and listed.
    let old = folder.0.join("Old.smt");
    fs::write(&old, zipped(&[("_sbm_template.sbm", &blank)])).unwrap();
    import(&app, &mut h, &old);
    key(&mut h, Key::Enter);
    let there = folder.template("Old.smt");
    fs::write(&there, b"mine").unwrap();
    import(&app, &mut h, &old);
    press(&mut h, "No");
    assert_eq!(fs::read(&there).unwrap(), b"mine");
    import(&app, &mut h, &old);
    press(&mut h, "Yes");
    assert_eq!(fs::read(&there).unwrap(), fs::read(&old).unwrap());
    key(&mut h, Key::Enter);
    import(&app, &mut h, &there);
    assert!(shows(&h, "already installed to the correct location"));
    key(&mut h, Key::Enter);
    h.key_press_modifiers(Modifiers::COMMAND, Key::N);
    h.run();
    assert_eq!(listed(&h), ["Blank Scrapbook", "Old"]);
}

#[test]
fn cancel_gives_the_file_window_up() {
    let folder = Folder::new();
    let app = folder.app();
    let mut h = window(&app);
    assert!(IMPORT_TEMPLATE.run(&mut app.borrow_mut()));
    // The box is measured before it is shown.
    h.run_steps(3);
    let browser = BROWSER.take().unwrap();
    h.get_by_role_and_label(Role::Button, "Cancel").click();
    h.run();
    let _ = browser.send(Some(folder.0.join("late.sm2t")));
    h.run();
    assert!(!shows(&h, "cannot be read"));
}

const LIST: &str = "[Information]\r\nFormat=1\r\n[GalleryFiles]\r\n\
    Embellishments\\Sea\\*.* = #GALLERY#\\Images\\Embellishments\\Sea\r\n\
    extra\\s?ll*.png=#GALLERY#\\Images\\Paper Scraps\\Sea\r\n\
    [Fonts]\r\nSea Hand=sea.ttf\r\nArial=NONE\r\n";

#[test]
fn a_gallery_pack_goes_in_the_users_own_gallery() {
    let folder = Folder::new();
    let app = folder.app();
    let mut h = window(&app);
    let pack = folder.0.join("Sea.smb");
    let files: [(&str, &[u8]); 7] = [
        ("install.ini", LIST.as_bytes()),
        ("Embellishments/Sea/shell.png", b"shell"),
        ("Embellishments/Sea/deep/", b""),
        ("Embellishments/Sea/deep/not.png", b"in a folder the list does not name"),
        ("extra/sill 1.png", b"sill"),
        ("extra/other.png", b"other"),
        ("sea.ttf", b"font"),
    ];
    fs::write(&pack, zipped(&files)).unwrap();
    import(&app, &mut h, &pack);
    assert!(shows(
        &h,
        "2 file(s) were added. Details shows where each is. Its fonts were not installed."
    ));
    press(&mut h, "Details...");
    assert!(shows(&h, "Font: \"sea.ttf\" was not installed"));
    key(&mut h, Key::Enter);
    key(&mut h, Key::Enter);
    let images = folder.documents().join("Gallery/Images");
    let shell = images.join("Embellishments/Sea/shell.png");
    assert_eq!(fs::read(&shell).unwrap(), b"shell");
    assert_eq!(fs::read(images.join("Paper Scraps/Sea/sill 1.png")).unwrap(), b"sill");
    assert_eq!(fs::read_dir(images.join("Embellishments/Sea")).unwrap().count(), 1);

    // Again: nothing to ask while they are the same.
    import(&app, &mut h, &pack);
    assert!(shows(&h, "2 file(s) were added"));
    key(&mut h, Key::Enter);
    fs::write(&shell, b"mine").unwrap();
    import(&app, &mut h, &pack);
    assert!(shows(&h, "1 of the files in \"Sea\" are already there"));
    press(&mut h, "No");
    assert_eq!(fs::read(&shell).unwrap(), b"mine");
    import(&app, &mut h, &pack);
    press(&mut h, "Yes");
    assert_eq!(fs::read(&shell).unwrap(), b"shell");
}

#[test]
fn enter_on_a_checkbox_ticks_it_and_exports_nothing() {
    let folder = Folder::new();
    let app = folder.app_with_scrapbook();
    let mut h = window(&app);
    export(&app, &mut h);
    h.get_by_role_and_label(Role::CheckBox, "Remove photos").focus();
    h.run();
    key(&mut h, Key::Enter);
    assert!(!ticked(&h, "Remove photos"), "the form is still there");
    assert!(!folder.template("Trip.sm2t").exists());
    press(&mut h, "OK");
    h.get_by_role_and_label(Role::CheckBox, "Open templates folder").focus();
    h.run();
    key(&mut h, Key::Enter);
    assert!(!ticked(&h, "Open templates folder"), "the box is still there");
}

#[test]
fn a_pack_keeps_files_of_one_name_and_its_templates_are_checked() {
    let list = b"[Information]\nFormat=1\n[GalleryFiles]\nA\\*.*=#GALLERY#\\Sea\n\
        B\\*.*=#GALLERY#\\Sea\nA\\*.png=#GALLERY#\\Sea\nT\\*.*=#TEMPLATES#\n";
    let folder = Folder::new();
    let app = folder.app();
    let mut h = window(&app);
    let blank = zipped(&[("_sbm_template.sbm", &fs::read(fixture("blank.sbm")).unwrap())]);
    let pack = folder.0.join("Sea.smb");
    for (name, template, good) in [
        ("T/Sea.sm2t", &b"no ZIP"[..], false),
        ("T/Blank Scrapbook.sm2t", &blank, false),
        ("T/Sea.sm2t", &blank, true),
    ] {
        let files =
            [("install.ini", &list[..]), ("A/1.png", b"a"), ("B/1.PNG", b"b"), (name, template)];
        fs::write(&pack, zipped(&files)).unwrap();
        import(&app, &mut h, &pack);
        assert_eq!(shows(&h, "3 file(s) were added."), good, "{name}");
        assert_eq!(folder.documents().exists(), good, "all or nothing");
        key(&mut h, Key::Enter);
    }
    let sea = folder.documents().join("Gallery/Sea");
    assert_eq!(fs::read(sea.join("1.png")).unwrap(), b"a");
    assert_eq!(fs::read(sea.join("1_2.PNG")).unwrap(), b"b");
    assert!(folder.template("Sea.sm2t").is_file());
}

#[test]
fn a_pack_that_would_write_anywhere_else_is_refused() {
    let list = |to: &str| format!("[Information]\nFormat=1\n[GalleryFiles]\na.png={to}\n");
    for to in [
        r"#GALLERY#\..\..\x",
        r"C:\Windows",
        "/etc",
        "#MYDOCUMENTS#",
        r"#HOMEDIR#\..",
        r"#GALLERY#\C:\x",
    ] {
        let zip = zipped(&[("install.ini", list(to).as_bytes()), ("a.png", b"a")]);
        let opened = Pack::from_reader(Cursor::new(zip));
        assert!(matches!(opened, Err(TemplateError::BadName(_))), "{to}");
    }
    let good = list(r"#HOMEDIR#\Gallery\Images");
    let zip = zipped(&[("install.ini", good.as_bytes()), ("a.png", b"a")]);
    let pack = Pack::from_reader(Cursor::new(zip)).ok().unwrap();
    assert_eq!(
        (pack.files()[0].place, pack.files()[0].path.as_path()),
        (Place::Gallery, Path::new("Images/a.png"))
    );
    let zip = zipped(&[("install.ini", good.as_bytes()), ("../a.png", b"a")]);
    assert!(matches!(Pack::from_reader(Cursor::new(zip)), Err(TemplateError::BadName(_))));
    for files in [&[("a.png", &b"a"[..])][..], &[("install.ini", &b"[GalleryFiles]\n"[..])]] {
        assert!(matches!(
            Pack::from_reader(Cursor::new(zipped(files))),
            Err(TemplateError::Missing(_))
        ));
    }
}

#[test]
fn files_that_are_the_same_are_read_under_each_name() {
    let folder = Folder::new();
    let map: &[u8] = br#"<FileMap><FileMapItem FileToInclude="AutoPlay\Images\one.png">
        <FileMapsTo>AutoPlay\Images\two.png</FileMapsTo></FileMapItem></FileMap>"#;
    let bytes = zipped(&[("_filemap.xml", map), ("Resources/AutoPlay/Images/one.png", b"same")]);
    let mut template = Template::from_bytes(&bytes).unwrap();
    assert_eq!(template.resource(r"AutoPlay\Images\two.png").unwrap(), b"same");
    template.unpack(&folder.0).unwrap();
    for name in ["one.png", "two.png"] {
        let file = folder.0.join("Resources/AutoPlay/Images").join(name);
        assert_eq!(fs::read(file).unwrap(), b"same", "{name}");
    }
}

#[test]
fn a_picture_named_by_a_place_on_the_disk_gets_a_name_in_the_template() {
    let folder = Folder::new();
    let outside = folder.0.join("caf\u{e9}.png");
    picture(&outside, 20);
    let mut document = Document::read(&fixture("template.sbm")).unwrap();
    document.pages[0].background.image_file = outside.to_string_lossy().into_owned();
    let find = |name: &str| Some(PathBuf::from(name)).filter(|path| path.is_file());
    let choices = Choices { name: "Trip".to_string(), ..Choices::default() };
    let document = export::prepare(&document, &choices);
    assert_eq!(document.project_info.template_name, "", "where the theme was is not told");
    let mut lost = document.clone();
    lost.pages[0].background.image_file = "/home/ann/pictures/lost.png".to_string();
    let bytes = export::write(&lost, &choices, &find, &[]).unwrap();
    let lost = Template::from_bytes(&bytes).unwrap().new_project("").unwrap();
    assert_eq!(lost.pages[0].background.image_file, r"AutoPlay\Images\lost.png");
    let bytes = export::write(&document, &choices, &find, &[]).unwrap();
    let mut template = Template::from_bytes(&bytes).unwrap();
    template.check().unwrap();
    assert!(template.entries().iter().all(|name| name.is_ascii()));
    let named = &template.new_project("").unwrap().pages[0].background.image_file;
    assert_eq!(named, "AutoPlay\\Images\\caf\u{e9}.png");
    assert_eq!(template.resource(named).unwrap(), fs::read(&outside).unwrap());
}
