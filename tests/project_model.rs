//! The page model loaded from and saved to the project file: each sample in
//! `tests/fixtures/project` is converted to page models and back and written to
//! the same bytes; edits in the page model land in the file.

use std::path::Path;

use openscrap::model::{ItemKind, Paper, Placement, Rgba, Size, TextItem};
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
    // The curve's bounds: x 1300.5..2100.125, y 1900.25..2050.75.
    assert_placement(
        items[1].placement,
        Placement::new(1300.5 / 200.0, 1900.25 / 200.0, 799.625 / 200.0, 150.5 / 200.0),
    );
    let ItemKind::Text(journal) = &items[2].kind else { panic!() };
    assert!(journal.text.starts_with("We planted tomatoes & beans."));
    assert_placement(items[2].placement, Placement::new(7.0, 7.5, 4.0, 1.5));

    let groups = page.groups();
    assert_eq!(groups.len(), 2);
    assert_eq!(groups[0].name, "Group1");
    assert_eq!(groups[0].items, vec![items[3].id]);
    assert_placement(groups[0].placement, Placement::new(0.2, 0.15, 0.5, 1.0));
    assert_eq!(groups[1].name, "Group2");
    assert!(groups[1].items.is_empty());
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
