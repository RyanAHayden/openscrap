//! The page model loaded from and saved to the project file: each sample in
//! `tests/fixtures/project` is converted to page models and back and written to
//! the same bytes; edits in the page model land in the file.

use std::path::Path;

use openscrap::model::{ItemKind, Paper, Placement, Rgba, Size, TextItem, TextKind};
use openscrap::project::{Document, Object, ObjectBody};
use openscrap::project_model::{LoadedPage, ProjectPages, SaveError};

const SAMPLES: [&str; 6] = ["blank", "paper", "photo", "text", "embel", "template"];

fn fixture(name: &str) -> Vec<u8> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/project")
        .join(format!("{name}.sbm"));
    std::fs::read(path).unwrap()
}

fn load(name: &str) -> ProjectPages {
    ProjectPages::load(&Document::parse(&fixture(name)).unwrap())
}

/// Save, write to bytes, read the bytes again and load them.
fn reload(pages: &ProjectPages) -> (Document, ProjectPages) {
    let doc = Document::parse(&pages.save().unwrap().to_bytes()).unwrap();
    let again = ProjectPages::load(&doc);
    (doc, again)
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

fn assert_placement(got: Placement, want: Placement) {
    assert!(
        close(got.x, want.x)
            && close(got.y, want.y)
            && close(got.size.width, want.size.width)
            && close(got.size.height, want.size.height)
            && (close(got.rotation, want.rotation)
                || close((got.rotation - want.rotation).abs(), 360.0)),
        "got {got:?}, want {want:?}"
    );
}

fn names(objects: &[Object]) -> Vec<&str> {
    objects.iter().map(|o| o.name.as_str()).collect()
}

fn points(o: &Object) -> Vec<(f64, f64)> {
    let pts = match &o.body {
        ObjectBody::Picture(p) => &p.rectangle.points,
        ObjectBody::JournalText(j) => &j.rectangle.points,
        ObjectBody::Group(g) => &g.rectangle.points,
        other => panic!("no rectangle: {other:?}"),
    };
    pts.iter().map(|p| (p.x, p.y)).collect()
}

#[test]
fn each_sample_converts_to_the_page_model_and_back_to_the_same_bytes() {
    for name in SAMPLES {
        let bytes = fixture(name);
        let saved = load(name).save().unwrap_or_else(|e| panic!("{name}: {e}"));
        assert!(saved.to_bytes() == bytes, "{name}: saved bytes differ from the sample");
    }
}

#[test]
fn page_size_is_in_inches_and_background_is_the_page_colour() {
    let pages = load("blank");
    assert_eq!(pages.pages.len(), 1);
    let page = &pages.pages[0];
    assert_eq!(page.page.size, Size::new(8.0, 8.0));
    assert_eq!(page.dpi(), 200.0);
    assert_eq!(page.name(), "Page 1");
    assert_eq!(page.page.background, Paper::Solid(Rgba::WHITE));
    assert!(page.page.is_empty());
}

#[test]
fn pictures_become_photos_paper_scraps_and_embellishments_in_inches() {
    let pages = load("embel");
    let items = pages.pages[0].page.items();
    assert_eq!(items.len(), 4);
    assert_eq!(
        items[0].kind,
        ItemKind::Paper { paper: Paper::Image(r"AutoPlay\Images\red-check.jpg".into()) }
    );
    assert_eq!(items[1].kind, ItemKind::Photo { source: r"AutoPlay\Images\beach day.jpg".into() });
    assert!(matches!(items[3].kind, ItemKind::Embellishment { .. }));
    // Photo1: corners (120, 80.5) to (440, 320.5) at 200 dpi.
    assert_placement(items[1].placement, Placement::new(0.6, 0.4025, 1.6, 1.2));
    assert_placement(items[0].placement, Placement::new(0.0, 0.0, 4.0, 4.0));
}

#[test]
fn caption_becomes_text_with_its_box_and_size_in_points() {
    let pages = load("text");
    let items = pages.pages[0].page.items();
    let caption = &items[2];
    let ItemKind::Text(t) = &caption.kind else { panic!("not text: {:?}", caption.kind) };
    assert_eq!(t.text, "Summer 2026");
    assert!(close(t.point_size, 36.0), "{}", t.point_size); // 100 px at 200 dpi
    assert_eq!(t.colour, Rgba::BLACK);
    assert_placement(caption.placement, Placement::new(0.0, 0.0, 2.56, 0.48));
}

#[test]
fn journal_text_ribbon_text_and_groups_load_from_the_template() {
    let pages = load("template");
    let page = &pages.pages[0];
    let items = page.page.items();
    // Photo1, ribbon text, journal text, the group's embellishment; the unknown
    // object is not a page-model item.
    assert_eq!(items.len(), 4);
    let ItemKind::Text(ribbon) = &items[1].kind else { panic!() };
    assert_eq!(ribbon.text, "In the garden");
    assert_eq!(ribbon.font, "Georgia");
    assert!(close(ribbon.point_size, 54.0));
    // Its ends (1300.5, 1900.25) and (2100.125, 1910) are not level, so it is turned by the
    // chord's angle, its box as long as the chord.
    let p = items[1].placement;
    let (dx, dy) = (2100.125 - 1300.5, 1910.0 - 1900.25);
    assert!(close(p.rotation, f64::atan2(dy, dx).to_degrees()), "{p:?}");
    assert!(close(p.size.width, f64::hypot(dx, dy) / 200.0), "{p:?}");
    let ItemKind::Text(journal) = &items[2].kind else { panic!() };
    assert!(journal.text.starts_with("We planted tomatoes & beans."));
    assert_placement(items[2].placement, Placement::new(7.0, 7.5, 4.0, 1.5));

    let groups = page.groups();
    // Group2, inside it, has nothing the page model shows: it is kept as read.
    assert_eq!(groups.len(), 1);
    assert_eq!(groups[0].name, "Group1");
    assert_eq!(groups[0].items, vec![items[3].id]);
    assert_placement(groups[0].placement, Placement::new(0.2, 0.15, 0.5, 1.0));
}

#[test]
fn moved_turned_and_resized_items_save_their_new_corners() {
    let mut pages = load("photo");
    let page = &mut pages.pages[0].page;
    let photo = page.ids()[1];
    page.move_by(photo, 1.0, 0.5).unwrap();
    let (doc, again) = reload(&pages);
    assert_eq!(
        points(&doc.pages[0].objects[1]),
        vec![(320.0, 180.5), (640.0, 180.5), (640.0, 420.5), (320.0, 420.5)]
    );
    // The paper scrap was not touched: its points are as read.
    assert_eq!(points(&doc.pages[0].objects[0])[3], (2.143131898507868e-014, 800.0));

    let mut pages = again;
    let page = &mut pages.pages[0].page;
    page.rotate_to(photo, 90.0).unwrap();
    page.resize(photo, Size::new(2.0, 1.0)).unwrap();
    let want = page.get(photo).unwrap().placement;
    let (doc, again) = reload(&pages);
    assert_placement(again.pages[0].page.get(photo).unwrap().placement, want);
    let ObjectBody::Picture(p) = &doc.pages[0].objects[1].body else { panic!() };
    assert!(close(p.rectangle.settings.aspect_ratio, 2.0));
    // Turned 90 degrees clockwise: the first edge points down.
    let pts = points(&doc.pages[0].objects[1]);
    assert!(close(pts[0].0, pts[1].0) && pts[1].1 > pts[0].1, "{pts:?}");
}

#[test]
fn text_edits_save_into_the_caption() {
    let mut pages = load("text");
    let page = &mut pages.pages[0].page;
    let caption = page.ids()[2];
    if let Some(ItemKind::Text(t)) = page.kind_mut(caption) {
        t.text = "Summer 2027".into();
        t.point_size = 72.0;
        t.font = "Georgia".into();
        t.colour = Rgba { r: 255, g: 0, b: 0, a: 255 };
    }
    let (doc, again) = reload(&pages);
    let ObjectBody::Caption(c) = &doc.pages[0].objects[2].body else { panic!() };
    assert_eq!(c.text, "Summer 2027");
    assert!(close(c.font.height, 200.0));
    assert_eq!(c.font.typeface, "Georgia");
    assert_eq!(c.fill.color_one.0, "ff0000ff");
    // What the page model does not hold is kept.
    assert_eq!(c.font.weight, 700);
    assert_eq!(c.font.charset, Some(1));
    assert_eq!(doc.pages[0].objects[2].name, "Caption1");
    assert_eq!(again.pages[0].page.items()[2].kind, pages.pages[0].page.items()[2].kind);
}

#[test]
fn layer_order_and_removal_save_in_the_file() {
    let mut pages = load("embel");
    let page = &mut pages.pages[0].page;
    let ids = page.ids();
    page.send_to_back(ids[3]).unwrap();
    page.remove(ids[2]).unwrap();
    let (doc, _) = reload(&pages);
    assert_eq!(names(&doc.pages[0].objects), vec!["Embellishment1", "Paper Scrap1", "Photo1"]);
}

#[test]
fn new_items_save_as_new_objects_with_free_names() {
    let mut pages = load("photo");
    let page = &mut pages.pages[0].page;
    page.add(ItemKind::Photo { source: "two.jpg".into() }, Placement::new(1.0, 2.0, 3.0, 2.0));
    page.add(
        ItemKind::Text(TextItem::new("Hello", "Arial", 18.0)),
        Placement::new(0.5, 0.5, 2.0, 1.0).rotated(30.0),
    );
    page.add(
        ItemKind::Paper { paper: Paper::Image("mat.jpg".into()) },
        Placement::new(0.0, 0.0, 1.0, 1.0),
    );
    let want: Vec<_> = page.items().iter().map(|i| (i.kind.clone(), i.placement)).collect();
    let (doc, again) = reload(&pages);
    assert_eq!(
        names(&doc.pages[0].objects),
        vec!["Paper Scrap1", "Photo1", "Photo2", "Journal Text1", "Paper Scrap2"]
    );
    assert_eq!(points(&doc.pages[0].objects[2])[0], (200.0, 400.0));
    let got = again.pages[0].page.items();
    assert_eq!(got.len(), want.len());
    for (item, (kind, placement)) in got.iter().zip(&want) {
        assert_eq!(&item.kind, kind);
        assert_placement(item.placement, *placement);
    }
    // Saved once more without changes, the new objects write the same bytes.
    let bytes = doc.to_bytes();
    assert!(again.save().unwrap().to_bytes() == bytes);
}

#[test]
fn a_paper_scrap_of_plain_colour_cannot_be_saved() {
    let mut pages = load("blank");
    let id = pages.pages[0].page.add(
        ItemKind::Paper { paper: Paper::Solid(Rgba::BLACK) },
        Placement::new(0.0, 0.0, 1.0, 1.0),
    );
    assert_eq!(pages.save().unwrap_err(), SaveError::SolidPaperScrap { page: 0, item: id });
}

#[test]
fn moving_a_group_member_refits_the_group_and_keeps_unknown_objects() {
    let mut pages = load("template");
    let page = &mut pages.pages[0];
    let member = page.groups()[0].items[0];
    page.page.move_by(member, 1.0, 0.0).unwrap();
    let (doc, again) = reload(&pages);
    let objects = &doc.pages[0].objects;
    assert_eq!(
        names(objects),
        vec!["Photo1", "Ribbon Text1", "Journal Text1", "Group1", "Mystery1"]
    );
    // The group's box now runs round the moved leaf (x 240..340) and the empty
    // Group2 inside it (x 40..140 is not an item, so it does not count).
    assert_eq!(
        points(&objects[3]),
        vec![(240.0, 30.0), (340.0, 30.0), (340.0, 130.0), (240.0, 130.0)]
    );
    let ObjectBody::Group(g) = &objects[3].body else { panic!() };
    assert_eq!(names(&g.objects), vec!["Embellishment1", "Group2"]);
    assert_eq!(again.pages[0].groups()[0].items.len(), 1);
}

#[test]
fn placing_a_group_moves_its_box() {
    let mut pages = load("template");
    let page = &mut pages.pages[0];
    let p = page.groups()[0].placement;
    page.place_group(0, Placement { x: p.x + 0.5, ..p });
    let (doc, _) = reload(&pages);
    assert_eq!(
        points(&doc.pages[0].objects[3]),
        vec![(140.0, 30.0), (240.0, 30.0), (240.0, 230.0), (140.0, 230.0)]
    );
}

#[test]
fn removing_every_item_of_a_group_drops_the_group() {
    let mut pages = load("template");
    let member = pages.pages[0].groups()[0].items[0];
    pages.pages[0].page.remove(member).unwrap();
    let (doc, _) = reload(&pages);
    assert_eq!(
        names(&doc.pages[0].objects),
        vec!["Photo1", "Ribbon Text1", "Journal Text1", "Mystery1"]
    );
}

#[test]
fn page_size_background_and_new_pages_save() {
    let mut pages = load("blank");
    pages.pages[0].page.size = Size::new(12.0, 12.0);
    pages.pages[0].page.background = Paper::Solid(Rgba { r: 240, g: 235, b: 220, a: 255 });
    let mut second = openscrap::model::Page::new(Size::new(8.5, 11.0));
    second.add(
        ItemKind::Embellishment { source: "bow.png".into() },
        Placement::new(1.0, 1.0, 1.0, 1.0),
    );
    pages.pages.push(LoadedPage::new("Page 2", second));
    let (doc, again) = reload(&pages);
    assert_eq!(doc.pages[0].width, 2400.0);
    assert_eq!(doc.pages[0].size.width, 12.0);
    assert_eq!(doc.pages[0].background.color.0, "f0ebdcff");
    assert_eq!(doc.pages[1].name, "Page 2");
    assert_eq!(doc.pages[1].width, 1700.0);
    assert_eq!(names(&doc.pages[1].objects), vec!["Embellishment1"]);
    assert_eq!(again.pages[1].page.size, Size::new(8.5, 11.0));
}

/// A project folder in the temp dir with one picture file, removed on drop.
struct ProjectFolder(std::path::PathBuf);

impl ProjectFolder {
    /// A folder whose `Resources\AutoPlay\Images\pic.png` is `width` x `height`.
    fn with_picture(name: &str, width: u32, height: u32) -> ProjectFolder {
        let dir = std::env::temp_dir()
            .join(format!("openscrap-project-model-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let images = dir.join("Resources/AutoPlay/Images");
        std::fs::create_dir_all(&images).unwrap();
        image::RgbImage::new(width, height).save(images.join("pic.png")).unwrap();
        ProjectFolder(dir)
    }
}

impl Drop for ProjectFolder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn source_size(o: &Object) -> (Option<f64>, Option<f64>) {
    let ObjectBody::Picture(p) = &o.body else { panic!("not a picture: {o:?}") };
    (p.image.transforms.source_width, p.image.transforms.source_height)
}

#[test]
fn new_journal_text_and_pictures_get_the_defaults_the_original_writes() {
    // T12: journal text added in the original itself saves line spacing 1.2,
    // CharSet 1 and a 12 pt height of 33.33333333333334 at 200 dpi; a picture
    // saves its file's pixel size.
    let folder = ProjectFolder::with_picture("defaults", 30, 20);
    let mut pages = load("photo");
    let page = &mut pages.pages[0].page;
    page.add(
        ItemKind::Photo { source: r"AutoPlay\Images\pic.png".into() },
        Placement::new(4.0, 4.0, 1.5, 1.0),
    );
    page.add(
        ItemKind::Text(TextItem::new("New journal text", "Arial", 12.0)),
        Placement::new(1.0, 5.0, 3.0, 1.0),
    );
    let doc = pages.save_in(&folder.0).unwrap();
    let objects = &doc.pages[0].objects;
    assert_eq!(names(objects), vec!["Paper Scrap1", "Photo1", "Photo2", "Journal Text1"]);
    assert_eq!(source_size(&objects[2]), (Some(30.0), Some(20.0)));
    let ObjectBody::JournalText(j) = &objects[3].body else { panic!() };
    assert_eq!(j.line_spacing, 1.2);
    assert_eq!(j.font.charset, Some(1));
    let text = String::from_utf8_lossy(&doc.to_bytes()).into_owned();
    assert!(
        text.contains(
            r#"<Font Typeface="Arial" Height="33.33333333333334" Width="0" Weight="400" CharSet="1"/>"#
        ),
        "{text}"
    );

    // Without the project folder the size is left for the original to fill in.
    assert_eq!(source_size(&pages.save().unwrap().pages[0].objects[2]), (Some(0.0), Some(0.0)));
}

#[test]
fn a_picture_whose_file_changed_saves_the_new_files_size() {
    // F10: Photo1 is a 320 x 240 picture; swapped for a 30 x 20 one, save_in
    // writes the new size, as for a new picture.
    let folder = ProjectFolder::with_picture("swapped", 30, 20);
    let mut pages = load("photo");
    let photo = pages.pages[0].page.ids()[1];
    let before = pages.save_in(&folder.0).unwrap();
    assert_eq!(source_size(&before.pages[0].objects[1]), (Some(320.0), Some(240.0)));
    *pages.pages[0].page.kind_mut(photo).unwrap() =
        ItemKind::Photo { source: r"AutoPlay\Images\pic.png".into() };
    let doc = pages.save_in(&folder.0).unwrap();
    let ObjectBody::Picture(p) = &doc.pages[0].objects[1].body else { panic!() };
    assert_eq!(p.image.file, r"AutoPlay\Images\pic.png");
    assert_eq!(source_size(&doc.pages[0].objects[1]), (Some(30.0), Some(20.0)));
    // The paper scrap, whose file did not change, keeps its size.
    assert_eq!(source_size(&doc.pages[0].objects[0]), (Some(64.0), Some(64.0)));

    // Without the project folder the old size is not kept: 0, for the original to fill in.
    assert_eq!(source_size(&pages.save().unwrap().pages[0].objects[1]), (Some(0.0), Some(0.0)));
}

/// F10: the R2 `s-photo` save with Photo1's file changed to a 150 x 400
/// `swap.jpg`, saved by openscrap, then opened in the original and saved again
/// with File > Save As (git-ignored, in `context/dumps/f10`; see
/// `research/project-writer.md`). Skipped when the files are not on this machine.
#[test]
fn a_changed_picture_file_saves_as_the_original_saves_it_again_when_present() {
    let ctx = Path::new(env!("CARGO_MANIFEST_DIR")).join("context/dumps");
    let (Ok(orig), Ok(theirs)) = (
        std::fs::read(ctx.join("t12/orig/s-photo/s-photo.sbm")),
        std::fs::read(ctx.join("f10/resaved/Copy of ours/Copy of ours.sbm")),
    ) else {
        eprintln!("context/dumps/f10 not present: skipped");
        return;
    };
    let mut p = ProjectPages::load(&Document::parse(&orig).unwrap());
    let photo = p.pages[0].page.ids()[1];
    *p.pages[0].page.kind_mut(photo).unwrap() =
        ItemKind::Photo { source: r"AutoPlay\Images\swap.jpg".into() };
    let ours = p.save_in(&ctx.join("f10/ours")).unwrap().to_bytes();
    assert!(ours == theirs, "{}", String::from_utf8_lossy(&ours));
}

/// Significant digits of each number written in attribute values.
fn longest_number(text: &str) -> usize {
    text.split('"')
        .skip(1)
        .step_by(2)
        .filter(|v| v.parse::<f64>().is_ok() && v.chars().any(|c| c.is_ascii_digit()))
        .map(|v| {
            let mantissa = v.split(['e', 'E']).next().unwrap();
            mantissa
                .chars()
                .filter(char::is_ascii_digit)
                .collect::<String>()
                .trim_start_matches('0')
                .len()
        })
        .max()
        .unwrap_or(0)
}

#[test]
fn numbers_worked_out_on_save_have_16_digits_as_the_original_writes() {
    // The original always prints 16 significant digits, so a value needing 17
    // came back changed in its save (a refitted group's AspectRatio, in T12).
    let mut pages = load("template");
    let page = &mut pages.pages[0];
    let ids = page.page.ids();
    page.page.rotate_to(ids[0], 33.3).unwrap();
    page.page.resize(ids[0], Size::new(1.234567, 0.7654321)).unwrap();
    page.page.move_by(ids[2], 0.1234567, 0.3).unwrap();
    let member = page.groups()[0].items[0];
    page.page.rotate_to(member, 17.0).unwrap();
    page.page.add(
        ItemKind::Photo { source: "x.jpg".into() },
        Placement::new(1.1, 2.2, 1.0 / 3.0, 0.7).rotated(12.5),
    );
    let text = String::from_utf8_lossy(&pages.save().unwrap().to_bytes()).into_owned();
    assert!(longest_number(&text) <= 16, "{text}");
}

/// T12's samples: projects saved by openscrap, then opened in the original and
/// saved again with File > Save As (git-ignored, in `context/dumps/t12`; see
/// `research/project-writer.md`). Each edit made here again must give the bytes
/// of the original's save, apart from the empty font names it fills in with
/// `Arial`. Skipped when the files are not on this machine.
#[test]
fn edits_save_as_the_original_saves_them_again_when_present() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("context/dumps/t12");
    let orig = |name: &str| {
        let bytes = std::fs::read(root.join(format!("orig/{name}/{name}.sbm"))).ok()?;
        Some(ProjectPages::load(&Document::parse(&bytes).unwrap()))
    };
    let resaved = |name: &str| std::fs::read(root.join(format!("resaved/{name}/{name}.sbm"))).ok();
    let (Some(_), Some(_)) = (orig("s-photo"), resaved("Copy of t12-move")) else {
        eprintln!("context/dumps/t12 not present: skipped");
        return;
    };

    // A moved photo.
    let mut p = orig("s-photo").unwrap();
    let page = &mut p.pages[0].page;
    let photo = page.ids()[1];
    page.move_by(photo, 1.0, 0.5).unwrap();
    assert!(p.save().unwrap().to_bytes() == resaved("Copy of t12-move").unwrap(), "move");

    // Edited caption text. The original writes `Typeface="Arial"` for the
    // empty font name of every text object, even in its own untouched file.
    let mut p = orig("r12-text").unwrap();
    let caption = p.pages[0].page.ids()[0];
    if let Some(ItemKind::Text(t)) = p.pages[0].page.kind_mut(caption) {
        t.text = "Edited caption".into();
    }
    let ours = String::from_utf8_lossy(&p.save().unwrap().to_bytes())
        .replace(r#"Typeface="""#, r#"Typeface="Arial""#);
    let theirs = resaved("Copy of t12-caption").unwrap();
    // The original kept the old words' TextWidth of the file it opened. Since B33 openscrap
    // measures the new words (tests/project_text_measures.rs).
    let theirs = String::from_utf8_lossy(&theirs).into_owned();
    let width = |text: &str| {
        let from = text.find("TextWidth=").unwrap();
        let long = text[from..].find(" RectangleMode").unwrap();
        text[from..from + long].to_string()
    };
    let ours = ours.replacen(&width(&ours), &width(&theirs), 1);
    assert!(ours == theirs, "caption");

    // A new photo and new journal text.
    let mut p = orig("s-photo").unwrap();
    let page = &mut p.pages[0].page;
    page.add(
        ItemKind::Photo { source: r"AutoPlay\Images\test-photo.jpg".into() },
        Placement::new(4.0, 4.0, 1.5, 1.0),
    );
    page.add(
        ItemKind::Text(TextItem::new("New journal text", "Arial", 12.0)),
        Placement::new(1.0, 5.0, 3.0, 1.0),
    );
    let ours = p.save_in(&root.join("orig/s-photo")).unwrap().to_bytes();
    assert!(ours == resaved("Copy of t12-new fixed").unwrap(), "new");

    // A refitted group: one member moved.
    let mut p = orig("r12-pic").unwrap();
    let member = p.pages[0].groups()[0].items[0];
    p.pages[0].page.move_by(member, 0.5, 0.5).unwrap();
    assert!(p.save().unwrap().to_bytes() == resaved("Copy of t12-group").unwrap(), "group");
}

/// F15: a caption and ribbon text added in the original itself (Caption, OK;
/// Ribbon Text, OK, on a blank 8 x 8 inch page at 200 dpi) saved these values.
/// The same two items made in the page model save the same attributes.
#[test]
fn new_captions_and_ribbon_text_get_the_defaults_the_original_writes() {
    let mut pages = load("blank");
    let page = &mut pages.pages[0].page;
    page.add(
        ItemKind::Text(TextItem::caption("This is Caption Text")),
        Placement::new(0.0, 0.0, 953.9999999999999 / 200.0, 96.0 / 200.0),
    );
    page.add(
        ItemKind::Text(TextItem::ribbon("This is ribbon text")),
        Placement::new(
            17.57777777777778 / 200.0,
            63.33333333333334 / 200.0,
            (544.9111111111112 - 17.57777777777778) / 200.0,
            (116.0666666666667 - 63.33333333333334) / 200.0,
        ),
    );
    let doc = pages.save().unwrap();
    let objects = &doc.pages[0].objects;
    assert_eq!(names(objects), vec!["Caption1", "Ribbon Text1"]);
    let ObjectBody::Caption(c) = &objects[0].body else { panic!("{:?}", objects[0].body) };
    let line = |l: &openscrap::project::SmoothedLine| -> Vec<(f64, f64)> {
        assert!(!l.closed);
        assert_eq!(l.smoothness, 1.0);
        l.points.iter().map(|p| (p.x, p.y)).collect()
    };
    assert_eq!(line(&c.top), vec![(0.0, 0.0), (953.9999999999999, 0.0)]);
    assert_eq!(line(&c.bottom), vec![(0.0, 96.0), (953.9999999999999, 96.0)]);
    let ObjectBody::RibbonText(r) = &objects[1].body else { panic!("{:?}", objects[1].body) };
    for (shadow, fill, outline) in
        [(&c.shadow, &c.fill, &c.outline), (&r.shadow, &r.fill, &r.outline)]
    {
        assert!(!shadow.enabled);
        assert_eq!(
            (fill.color_one.0.as_str(), fill.color_two.0.as_str()),
            ("000000ff", "0000ffff")
        );
        assert_eq!(fill.fill_style, 0);
        assert_eq!(
            (outline.color.0.as_str(), outline.thickness, outline.visible),
            ("ff99ccff", 0.05, false)
        );
    }
    let text = String::from_utf8_lossy(&doc.to_bytes()).into_owned();
    for want in [
        r#"<InteractiveStretchableText Text="This is Caption Text" Spacing="1" DistBelowPath="0" yFontAdjustment="23" Baseheight="96" TextWidth="954" RectangleMode="1" StretchTextToFit="1" PreserveXScale="1">"#,
        r#"<Font Typeface="" Height="100" Width="0" Weight="700" CharSet="1"/>"#,
        r#"<Point x="953.9999999999999" y="96"/>"#,
        r#"<RectangleSettings AspectRatio="9.937499999999998"/>"#,
        r#"<InteractiveBendableText Text="This is ribbon text" Spacing="1" DistBelowPath="-3" yFontAdjustment="0" PreventOverlapping="0" OverlapMode="0">"#,
        r#"<Font Typeface="" Height="66.66666666666667" Width="0" Weight="400" CharSet="1"/>"#,
        r#"<Point x="17.57777777777778" y="116.0666666666667"/>"#,
        r#"<Point x="281.2444444444445" y="63.33333333333334"/>"#,
        r#"<Point x="544.9111111111112" y="116.0666666666667"/>"#,
    ] {
        assert!(text.contains(want), "missing {want}\n{text}");
    }

    // Read back, they are a caption and ribbon text again, in the same boxes.
    let (_, again) = reload(&pages);
    let items = again.pages[0].page.items();
    let kinds: Vec<_> = items
        .iter()
        .map(|i| match &i.kind {
            ItemKind::Text(t) => t.kind,
            k => panic!("not text: {k:?}"),
        })
        .collect();
    assert_eq!(kinds, vec![TextKind::Caption, TextKind::Ribbon]);
    for (got, want) in items.iter().zip(pages.pages[0].page.items()) {
        assert_placement(got.placement, want.placement);
    }
}

#[test]
fn text_that_changes_kind_saves_as_a_new_object_of_that_kind() {
    // The sample's caption made ribbon text: a new Ribbon Text object in its
    // place in the stack.
    let mut pages = load("text");
    let page = &mut pages.pages[0].page;
    let at = page.items().iter().position(|i| matches!(i.kind, ItemKind::Text(_))).unwrap();
    let caption = page.ids()[at];
    if let Some(ItemKind::Text(t)) = page.kind_mut(caption) {
        t.kind = TextKind::Ribbon;
    }
    let doc = pages.save().unwrap();
    let objects = &doc.pages[0].objects;
    assert!(matches!(objects[at].body, ObjectBody::RibbonText(_)), "{:?}", objects[at].body);
    assert_eq!(names(objects)[at], "Ribbon Text1");
}

/// F15's sample: a caption and ribbon text added in the original under Wine to
/// T12's blank project and saved with File > Save (git-ignored, in
/// `context/dumps/f15`; see `research/project-writer.md`). The same two items
/// added in openscrap, in the boxes the original gave them, save the same bytes,
/// apart from the page's `Thumbnail`, which a plain Save writes as a full path.
#[test]
fn new_captions_and_ribbon_text_save_as_the_original_adds_them_when_present() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("context/dumps");
    let (Ok(blank), Ok(theirs)) = (
        std::fs::read(root.join("t12/orig/s-blank/s-blank.sbm")),
        std::fs::read(root.join("f15/original-new/f15-new.sbm")),
    ) else {
        eprintln!("context/dumps/f15 not present: skipped");
        return;
    };
    let theirs_doc = Document::parse(&theirs).unwrap();
    let added = ProjectPages::load(&theirs_doc);
    let mut p = ProjectPages::load(&Document::parse(&blank).unwrap());
    for item in added.pages[0].page.items() {
        let ItemKind::Text(t) = &item.kind else { panic!() };
        let fresh = match t.kind {
            TextKind::Caption => TextItem::caption(t.text.clone()),
            TextKind::Ribbon => TextItem::ribbon(t.text.clone()),
            TextKind::Journal => panic!("no journal text in the sample"),
        };
        p.pages[0].page.add(ItemKind::Text(fresh), item.placement);
    }
    let mut ours = p.save().unwrap();
    ours.pages[0].thumbnail = theirs_doc.pages[0].thumbnail.clone();
    let ours = String::from_utf8_lossy(&ours.to_bytes()).into_owned();
    let theirs = String::from_utf8_lossy(&theirs).into_owned();
    for (n, (a, b)) in ours.lines().zip(theirs.lines()).enumerate() {
        assert_eq!(a, b, "line {}", n + 1);
    }
    assert_eq!(ours, theirs);
}

/// A turned ribbon text: the original keeps only its turned curve, so the turn is read from the
/// curve's ends, and the box is the arch's, turned that way.
#[test]
fn turned_ribbon_text_loads_with_its_turn_and_saves_back_unchanged() {
    let mut pages = load("blank");
    let turned = Placement::new(1.0, 1.5, 2.6, 0.26).rotated(30.0);
    pages.pages[0].page.add(ItemKind::Text(TextItem::ribbon("This is ribbon text")), turned);
    let (doc, again) = reload(&pages);
    let item = again.pages[0].page.items().last().unwrap();
    assert_placement(item.placement, turned);
    let ItemKind::Text(t) = &item.kind else { panic!("{item:?}") };
    let want = [(0.0, 1.0), (0.5, 0.0), (1.0, 1.0)];
    assert_eq!(t.curve.len(), 3);
    for (got, want) in t.curve.iter().zip(want) {
        assert!(close(got.0, want.0) && close(got.1, want.1), "{:?}", t.curve);
    }
    assert_eq!(again.save().unwrap().to_bytes(), doc.to_bytes());
}

/// F18's sample: ribbon text added in the original under Wine and turned by dragging outside
/// its corner (git-ignored, in `context/dumps/t21`). It loads turned by its chord's angle and
/// saves back byte for byte.
#[test]
fn the_originals_turned_ribbon_text_loads_turned_and_saves_back_when_present() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("context/dumps/t21/original-turned/f18-turned-font.sbm");
    let Ok(theirs) = std::fs::read(path) else {
        eprintln!("context/dumps/t21 not present: skipped");
        return;
    };
    let doc = Document::parse(&theirs).unwrap();
    let pages = ProjectPages::load(&doc);
    let items = pages.pages[0].page.items();
    let ribbon = items
        .iter()
        .find(|i| matches!(&i.kind, ItemKind::Text(t) if t.kind == TextKind::Ribbon))
        .unwrap();
    let turn = ribbon.placement.rotation;
    assert!((turn - 53.7).abs() < 0.05, "turn {turn}");
    // The arch's box: as long as its chord, a tenth of it high.
    let (d, c) = ((212.4043273293963, -272.1857743820992), (496.688888888889, 115.4000000000001));
    let chord = f64::hypot(c.0 - d.0, c.1 - d.1) / 200.0;
    assert!((ribbon.placement.size.width - chord).abs() < 1e-6, "{:?}", ribbon.placement);
    assert!((ribbon.placement.size.height - chord / 10.0).abs() < 1e-3, "{:?}", ribbon.placement);
    assert_eq!(pages.save().unwrap().to_bytes(), theirs);
}

/// A new caption in a font that is not on this machine gets the default font's line height
/// and baseline shift, as measured in the original (96 and 23 for its height of 100).
#[test]
fn a_new_caption_in_a_font_not_on_this_machine_gets_the_default_fonts_metrics() {
    let mut pages = load("blank");
    let mut caption = TextItem::caption("This is Caption Text");
    caption.font = "No Such Font At All 12345".into();
    pages.pages[0]
        .page
        .add(ItemKind::Text(caption), Placement::new(0.0, 0.0, 954.0 / 200.0, 96.0 / 200.0));
    let doc = pages.save().unwrap();
    let ObjectBody::Caption(c) = &doc.pages[0].objects[0].body else { panic!() };
    assert_eq!((c.baseheight, c.y_font_adjustment), (96.0, 23.0));
}
