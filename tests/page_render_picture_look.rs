//! A picture's crop, transparency, shadow and Adjust color: read from a project, drawn and saved
//! as the original does. The numbers asked for here were measured in the original's own exports
//! (`research/picture-look.md`); the last test compares whole pages with those exports, where they
//! are on this machine.

use std::path::{Path, PathBuf};

use image::{Rgba as Px, RgbaImage};
use openscrap::model::{
    AdjustColour, Crop, ItemId, ItemKind, Mask, Page, Paper, PictureLook, Placement, Rgba, Shadow,
    ShadowStyle, Size, TextItem,
};
use openscrap::page_render::{Gpu, Images, render_page};
use openscrap::project::{Document, ObjectBody};
use openscrap::project_model::ProjectPages;
use openscrap::publish::Progress;
use openscrap::publish::images::page_image;

/// A GPU for vello, or `None` when this machine has none. Set `OPENSCRAP_REQUIRE_GPU=1` to make
/// that a failure instead of a skip.
fn gpu() -> Option<Gpu> {
    match Gpu::headless() {
        Ok(g) => Some(g),
        Err(e) if std::env::var_os("OPENSCRAP_REQUIRE_GPU").is_none() => {
            eprintln!("skipped: {e} (set OPENSCRAP_REQUIRE_GPU=1 to fail)");
            None
        }
        Err(e) => panic!("{e}"),
    }
}

fn folder(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("picture-look").join(name);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// A picture file written for a test, by its path.
fn picture(dir: &Path, name: &str, w: u32, h: u32, f: impl Fn(u32, u32) -> [u8; 4]) -> String {
    let path = dir.join(name);
    RgbaImage::from_fn(w, h, |x, y| Px(f(x, y))).save(&path).unwrap();
    path.to_string_lossy().into_owned()
}

/// The tests' pages are at 100 pixels per inch.
const PPI: f64 = 100.0;

/// A white 4 x 4 inch page with one photo 2 x 2 inches at (1, 1), drawn with this look.
fn draw(gpu: &mut Gpu, source: &str, look: PictureLook) -> RgbaImage {
    let mut page = Page::new(Size::new(4.0, 4.0));
    let photo = ItemKind::Photo { source: source.to_string() };
    let id = page.add(photo, Placement::new(1.0, 1.0, 2.0, 2.0));
    page.set_look(id, look).unwrap();
    render_page(gpu, &page, &mut Images::new(), PPI).unwrap()
}

fn assert_near(out: &RgbaImage, x: u32, y: u32, want: [u8; 3], what: &str) {
    let got = out.get_pixel(x, y).0;
    let near = (0..3).all(|i| got[i].abs_diff(want[i]) <= 3);
    assert!(near, "{what}: ({x}, {y}) is {got:?}, not {want:?}");
}

fn style(angle: f64, distance: f64, blur: f64, colour: [u8; 4]) -> ShadowStyle {
    let [r, g, b, a] = colour;
    ShadowStyle { angle, distance: distance / PPI, blur: blur / PPI, colour: Rgba { r, g, b, a } }
}

fn shadowed(style: ShadowStyle) -> PictureLook {
    let shadow = Shadow { enabled: true, global: false, style };
    PictureLook { shadow, ..PictureLook::default() }
}

const WHITE: [u8; 3] = [255, 255, 255];
const RED: [u8; 3] = [220, 40, 40];

fn red(dir: &Path) -> String {
    picture(dir, "red.png", 200, 200, |_, _| [220, 40, 40, 255])
}

#[test]
fn a_crop_fills_the_frame_with_the_kept_part_measured_after_the_flips() {
    let Some(mut gpu) = gpu() else { return };
    let dir = folder("crop");
    // Four columns and four rows, each its own shade: red by column, green by row.
    let shades = [0u8, 80, 160, 240];
    let source = picture(&dir, "steps.png", 200, 200, |x, y| {
        [shades[x as usize / 50], shades[y as usize / 50], 0, 255]
    });
    // Columns 1 and 2, rows 2 and 3.
    let crop = Crop { x: 0.25, y: 0.5, width: 0.5, height: 0.5 };
    let look = PictureLook { crop, ..PictureLook::default() };
    let out = draw(&mut gpu, &source, look.clone());
    assert_near(&out, 150, 150, [80, 160, 0], "top left");
    assert_near(&out, 250, 150, [160, 160, 0], "top right");
    assert_near(&out, 150, 250, [80, 240, 0], "bottom left");
    assert_near(&out, 50, 150, WHITE, "outside the frame");
    // Mirrored left to right first: columns 3 2 1 0, of which the crop keeps the first two.
    let crop = Crop { x: 0.0, y: 0.5, width: 0.5, height: 0.5 };
    let look = PictureLook { crop, flip_x: true, ..PictureLook::default() };
    let out = draw(&mut gpu, &source, look);
    assert_near(&out, 150, 150, [240, 160, 0], "flipped, top left");
    assert_near(&out, 250, 150, [160, 160, 0], "flipped, top right");
}

#[test]
fn the_eraser_is_cropped_with_the_picture_and_the_shape_is_not() {
    let Some(mut gpu) = gpu() else { return };
    let dir = folder("crop-masks");
    let source = red(&dir);
    // Keeps the left half.
    let grey = |on: bool| if on { [255; 4] } else { [0, 0, 0, 255] };
    let mask = picture(&dir, "left.png", 200, 200, |x, _| grey(x < 100));
    let mask = Some(Mask { source: mask, invert: false });
    // Only the picture's left half is shown, and the eraser keeps all of that.
    let crop = Crop { width: 0.5, ..Crop::WHOLE };
    let look = PictureLook { crop, eraser: mask.clone(), ..PictureLook::default() };
    let out = draw(&mut gpu, &source, look);
    assert_near(&out, 280, 200, RED, "erased, right");
    let out = draw(&mut gpu, &source, PictureLook { crop, shape: mask, ..PictureLook::default() });
    assert_near(&out, 120, 200, RED, "shaped, left");
    assert_near(&out, 280, 200, WHITE, "shaped, right");
}

#[test]
fn a_shadow_falls_where_its_angle_and_distance_say() {
    let Some(mut gpu) = gpu() else { return };
    let source = red(&folder("angle"));
    let blue = [0, 0, 255, 255];
    // The dialog's angle, and where the 20 pixels show beyond the photo.
    for (angle, inside, clear) in [
        (0.0, (200, 310), (200, 90)),
        (90.0, (90, 200), (310, 200)),
        (180.0, (200, 90), (200, 310)),
        (270.0, (310, 200), (90, 200)),
        (315.0, (310, 310), (90, 90)),
    ] {
        let out = draw(&mut gpu, &source, shadowed(style(angle, 20.0, 0.0, blue)));
        assert_near(&out, inside.0, inside.1, [0, 0, 255], &format!("{angle} degrees"));
        assert_near(&out, clear.0, clear.1, WHITE, &format!("{angle} degrees, other side"));
        assert_near(&out, 200, 200, RED, "the photo is over its shadow");
    }
}

/// Across the edge of a shadow with blur 8 the original's export goes 3, 9, 18, 31 ... 255 in
/// steps of 1, 3, 6, 10 ... parts of 81.
#[test]
fn a_shadow_blurs_in_the_originals_steps() {
    let Some(mut gpu) = gpu() else { return };
    let source = red(&folder("blur"));
    let look = shadowed(style(0.0, 40.0, 8.0, [255, 0, 0, 255]));
    let out = draw(&mut gpu, &source, look);
    // Green along a row below the photo, over the shadow's left edge at x = 100.
    let original =
        [255, 255, 252, 246, 237, 224, 208, 189, 167, 142, 114, 88, 66, 47, 32, 19, 10, 3, 0, 0];
    for (i, want) in original.into_iter().enumerate() {
        let got = out.get_pixel(90 + i as u32, 320).0[1];
        assert!(got.abs_diff(want) <= 2, "x {}: {got}, the original has {want}", 90 + i);
    }
}

#[test]
fn a_see_through_picture_shows_its_own_fainter_shadow_through_it() {
    let Some(mut gpu) = gpu() else { return };
    let source = red(&folder("opacity"));
    let look = PictureLook { opacity: 0.5, ..PictureLook::default() };
    let out = draw(&mut gpu, &source, look);
    assert_near(&out, 200, 200, [238, 148, 148], "half over white");
    let look = PictureLook { opacity: 0.5, ..shadowed(style(0.0, 40.0, 0.0, [0, 0, 0, 255])) };
    let out = draw(&mut gpu, &source, look);
    assert_near(&out, 200, 320, [128, 128, 128], "the shadow is half as dark");
    assert_near(&out, 200, 200, [174, 84, 84], "half over the shadow");
}

#[test]
fn a_shape_cuts_the_shadow_even_of_an_embellishment_drawn_whole() {
    let Some(mut gpu) = gpu() else { return };
    let dir = folder("shape");
    let source = red(&dir);
    let grey = |on: bool| if on { [255; 4] } else { [0, 0, 0, 255] };
    let mask = picture(&dir, "left.png", 200, 200, |x, _| grey(x < 100));
    let look = PictureLook {
        shape: Some(Mask { source: mask, invert: false }),
        ..shadowed(style(0.0, 40.0, 0.0, [0, 0, 255, 255]))
    };
    let mut page = Page::new(Size::new(4.0, 4.0));
    let id = page.add(ItemKind::Embellishment { source }, Placement::new(1.0, 1.0, 2.0, 2.0));
    page.set_look(id, look).unwrap();
    let out = render_page(&mut gpu, &page, &mut Images::new(), PPI).unwrap();
    assert_near(&out, 250, 200, RED, "the embellishment's right half");
    assert_near(&out, 150, 320, [0, 0, 255], "the shadow's left half");
    assert_near(&out, 250, 320, WHITE, "the shadow's right half");
}

/// Colours read off the original's export of a chart under Adjust color.
#[test]
fn adjust_color_gives_the_originals_colours() {
    let Some(mut gpu) = gpu() else { return };
    let dir = folder("adjust");
    let plain = AdjustColour { enabled: true, ..AdjustColour::default() };
    let sepia = AdjustColour {
        hue: 37.0 / 360.0,
        hue_relative: false,
        saturation: 0.25,
        saturation_relative: false,
        lightness: -0.1,
        ..plain
    };
    let grey = AdjustColour { saturation_relative: false, ..plain };
    let cases = [
        (
            "more saturation",
            [177, 59, 59],
            AdjustColour { saturation: 0.1, ..plain },
            [182, 53, 53],
        ),
        (
            "less saturation",
            [194, 72, 72],
            AdjustColour { saturation: -0.5, ..plain },
            [163, 102, 102],
        ),
        ("darker", [240, 0, 0], AdjustColour { lightness: -0.5, ..plain }, [120, 0, 0]),
        ("lighter", [255, 15, 15], AdjustColour { lightness: 0.5, ..plain }, [255, 134, 134]),
        ("hue moved", [30, 0, 0], AdjustColour { hue: 0.5, ..plain }, [0, 30, 30]),
        (
            "one hue",
            [255, 15, 15],
            AdjustColour { hue: 0.1, hue_relative: false, ..plain },
            [254, 159, 15],
        ),
        ("Grayscale", [255, 105, 105], grey, [179, 179, 179]),
        ("Sepia", [42, 14, 14], sepia, [31, 26, 18]),
        ("switched off", [177, 59, 59], AdjustColour { enabled: false, ..sepia }, [177, 59, 59]),
    ];
    for (name, [r, g, b], adjust, want) in cases {
        let source = picture(&dir, &format!("{r}-{g}-{b}.png"), 20, 20, |_, _| [r, g, b, 255]);
        let out = draw(&mut gpu, &source, PictureLook { adjust, ..PictureLook::default() });
        assert_near(&out, 200, 200, want, name);
    }
}

#[test]
fn a_flipped_paper_scrap_mirrors_each_tile_from_its_top_left_corner() {
    let Some(mut gpu) = gpu() else { return };
    let dir = folder("tiles");
    // 60 pixels wide with a blue band on its left; the scrap is 2.2 tiles wide at 200 per inch.
    let source = picture(&dir, "tile.png", 60, 60, |x, _| {
        if x < 20 { [0, 0, 255, 255] } else { [220, 40, 40, 255] }
    });
    let mut page = Page::new(Size::new(1.0, 1.0));
    let paper = ItemKind::Paper { paper: Paper::Image(source) };
    let id = page.add(paper, Placement::new(0.0, 0.0, 0.66, 0.5));
    page.set_look(id, PictureLook { flip_x: true, ..PictureLook::default() }).unwrap();
    let out = render_page(&mut gpu, &page, &mut Images::new(), 200.0).unwrap();
    assert_near(&out, 10, 50, RED, "the tile's right side comes first");
    assert_near(&out, 50, 50, [0, 0, 255], "its band comes last");
    assert_near(&out, 70, 50, RED, "the second tile alike");
}

#[test]
fn a_global_shadow_changes_with_the_others_and_each_keeps_its_own_switch() {
    let mut page = Page::new(Size::new(4.0, 4.0));
    let mut add = |shadow: Shadow| {
        let photo = ItemKind::Photo { source: "a.png".into() };
        let id = page.add(photo, Placement::new(0.0, 0.0, 1.0, 1.0));
        page.set_look(id, PictureLook { shadow, ..PictureLook::default() }).unwrap();
        id
    };
    let on = Shadow { enabled: true, ..Shadow::default() };
    let (a, b) = (add(on), add(Shadow::default()));
    let own = add(Shadow { global: false, ..on });
    let new = style(225.0, 90.0, 4.0, [128, 0, 255, 255]);
    page.set_shadow(a, Shadow { style: new, ..on }).unwrap();
    let shadow = |id: ItemId| page.get(id).unwrap().look.shadow;
    assert_eq!(page.global_shadow, new);
    assert_eq!(shadow(a), Shadow { style: new, ..on });
    assert_eq!(shadow(b), Shadow { style: new, ..Shadow::default() });
    assert_eq!(shadow(own).style, ShadowStyle::default());
}

/// A new project with one photo (400 x 300 pixels), one journal text, saved and read again.
fn project(name: &str) -> (PathBuf, ProjectPages, ItemId) {
    let dir = folder(name);
    std::fs::create_dir_all(dir.join("Resources")).unwrap();
    picture(&dir.join("Resources"), "photo.png", 400, 300, |x, y| [x as u8, y as u8, 0, 255]);
    let blank = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/project/blank.sbm");
    let mut pages = ProjectPages::load(&Document::read(&blank).unwrap());
    let mut page = Page::new(Size::new(8.0, 8.0));
    let photo = ItemKind::Photo { source: "photo.png".into() };
    let id = page.add(photo, Placement::new(1.0, 1.0, 2.0, 1.5));
    page.add(ItemKind::Text(TextItem::new("words", "", 12.0)), Placement::new(4.0, 4.0, 2.0, 1.0));
    pages.pages = vec![openscrap::project_model::LoadedPage::new("Page 1", page)];
    let saved = pages.save_in(&dir).unwrap();
    (dir, ProjectPages::load(&saved), id)
}

/// The look the save tests give the photo: a crop, a flip, transparency, its own shadow and Adjust
/// color.
fn changed_look() -> PictureLook {
    PictureLook {
        crop: Crop { x: 0.25, y: 0.5, width: 0.5, height: 0.5 },
        opacity: 0.7,
        shadow: Shadow {
            enabled: true,
            global: false,
            style: ShadowStyle {
                angle: 90.0,
                distance: 0.1,
                blur: 0.02,
                colour: Rgba { a: 127, ..Rgba::BLACK },
            },
        },
        adjust: AdjustColour {
            enabled: true,
            hue: 20.0 / 360.0,
            saturation: 0.1,
            lightness: 0.05,
            ..AdjustColour::default()
        },
        flip_x: true,
        ..PictureLook::default()
    }
}

#[test]
fn a_look_is_saved_in_the_originals_numbers_and_read_back() {
    let (dir, mut pages, _) = project("save");
    let id = pages.pages[0].page.ids()[0];
    let look = changed_look();
    pages.pages[0].page.set_look(id, look.clone()).unwrap();
    let saved = pages.save_in(&dir).unwrap();
    // Left in the test's folder, to open in the original.
    saved.write(&dir.join("save.sbm")).unwrap();
    let object = &saved.pages[0].objects[0];
    assert!(!object.global_shadow_enabled);
    let ObjectBody::Picture(p) = &object.body else { panic!("a picture") };
    // R13's shadow: dialog angle 90, distance 20, transparency 50, blur 4.
    assert!((p.shadow.angle - std::f64::consts::PI).abs() < 1e-12);
    assert_eq!((p.shadow.enabled, p.shadow.distance, p.shadow.blur_radius), (true, 20.0, 4.0));
    assert_eq!(p.shadow.color.0, "0000007f");
    // R13's Transparency 30.
    assert_eq!(p.image.alpha, 178.0);
    assert!((p.adjust_color.hue - 20.0 / 360.0).abs() < 1e-15);
    assert_eq!(p.adjust_color.relative_hue, 1.0);
    let t = &p.image.transforms;
    assert_eq!((t.flip_x, t.preadjust_matrix.sx, t.preadjust_matrix.tx), (true, -1.0, 400.0));
    assert_eq!((t.crop_scale_x, t.crop_matrix.sx, t.crop_matrix.sy), (0.5, 0.5, 0.5));
    assert_eq!((t.crop_matrix.tx, t.crop_matrix.ty), (100.0, 150.0));

    let again = ProjectPages::load(&saved);
    let item = &again.pages[0].page.items()[0];
    // The hue is a third of 1/6: 16 digits hold it but for the last.
    let hue = item.look.adjust.hue;
    assert!((hue - look.adjust.hue).abs() < 1e-15);
    let adjust = AdjustColour { hue, ..look.adjust };
    assert_eq!(item.look, PictureLook { opacity: 178.0 / 255.0, adjust, ..look });
    assert_eq!(again.save_in(&dir).unwrap(), saved, "saved untouched, nothing changes");
}

#[test]
fn a_new_global_shadow_is_saved_on_the_page_and_on_text_that_uses_it() {
    let (dir, mut pages, _) = project("global");
    let page = &mut pages.pages[0].page;
    let id = page.ids()[0];
    let new = ShadowStyle { angle: 225.0, distance: 0.45, ..ShadowStyle::default() };
    page.set_shadow(id, Shadow { enabled: true, global: true, style: new }).unwrap();
    let saved = pages.save_in(&dir).unwrap();
    let ObjectBody::Picture(p) = &saved.pages[0].objects[0].body else { panic!("a picture") };
    let ObjectBody::JournalText(j) = &saved.pages[0].objects[1].body else { panic!("text") };
    assert_eq!(saved.pages[0].shadow.distance, 90.0);
    assert_eq!((p.shadow.enabled, p.shadow.distance), (true, 90.0));
    assert_eq!((j.shadow.enabled, j.shadow.distance), (false, 90.0));
}

/// A page at 100 pixels per inch: the page's own shadow, read as pixels of that page, is what new
/// items get, and it is the same size after saving.
#[test]
fn a_new_item_gets_the_pages_shadow_at_any_resolution() {
    let (dir, mut pages, _) = project("resolution");
    let mut file = pages.save_in(&dir).unwrap();
    file.pages[0].size.resolution = 100.0;
    file.pages[0].shadow.distance = 30.0;
    pages = ProjectPages::load(&file);
    let page = &mut pages.pages[0].page;
    assert_eq!(page.global_shadow.distance, 0.3);
    let photo = ItemKind::Photo { source: "photo.png".into() };
    let at = Placement::new(0.0, 0.0, 1.0, 1.0);
    let id = page.add(photo, at);
    page.add(ItemKind::Text(TextItem::new("new", "", 12.0)), at);
    let shadow = page.get(id).unwrap().look.shadow;
    assert_eq!(shadow.style, page.global_shadow);
    page.set_shadow(id, Shadow { enabled: true, ..shadow }).unwrap();
    let saved = pages.save_in(&dir).unwrap();
    let ObjectBody::Picture(p) = &saved.pages[0].objects[2].body else { panic!("a picture") };
    let ObjectBody::JournalText(j) = &saved.pages[0].objects[3].body else { panic!("text") };
    assert_eq!((p.shadow.enabled, p.shadow.distance, p.shadow.blur_radius), (true, 30.0, 8.0));
    assert_eq!(j.shadow.distance, 30.0);
    // With the model's own default style, whose lengths are inches, the file gets it in pixels.
    let page = &mut pages.pages[0].page;
    page.set_look(id, PictureLook::default()).unwrap();
    let saved = pages.save_in(&dir).unwrap();
    let ObjectBody::Picture(p) = &saved.pages[0].objects[2].body else { panic!("a picture") };
    assert_eq!((p.shadow.distance, p.shadow.blur_radius), (5.0, 4.0));
}

#[test]
fn a_mirrored_matrix_is_a_flip_whatever_the_flag_says() {
    let (dir, mut pages, _) = project("matrix");
    let page = &mut pages.pages[0].page;
    let id = page.ids()[0];
    page.set_look(id, PictureLook { flip_y: true, ..PictureLook::default() }).unwrap();
    let mut saved = pages.save_in(&dir).unwrap();
    let ObjectBody::Picture(p) = &mut saved.pages[0].objects[0].body else { panic!("a picture") };
    // As the original leaves it after opening and saving some flipped pictures.
    p.image.transforms.flip_y = false;
    let look = ProjectPages::load(&saved).pages[0].page.items()[0].look.clone();
    assert!(look.flip_y && !look.flip_x);
}

/// The mean difference of two pages, out of 255, and the share of pixels more than 16 off. A box
/// (left, top, right, bottom) is left out.
fn difference(
    ours: &RgbaImage,
    theirs: &image::RgbImage,
    [left, top, right, bottom]: [u32; 4],
) -> (f64, f64) {
    let (mut sum, mut far) = (0u64, 0u64);
    for ((x, y, a), b) in ours.enumerate_pixels().zip(theirs.pixels()) {
        if (left..right).contains(&x) && (top..bottom).contains(&y) {
            continue;
        }
        let d: Vec<u8> = (0..3).map(|i| a.0[i].abs_diff(b.0[i])).collect();
        sum += d.iter().map(|&v| u64::from(v)).sum::<u64>();
        far += u64::from(d.iter().any(|&v| v > 16));
    }
    let n = f64::from(ours.width() * ours.height());
    (sum as f64 / n / 3.0, far as f64 / n)
}

/// F44's two projects, exported by the original with Save As Image (Full Size, PNG) under Wine
/// (`context/dumps/f44`; skipped where they are missing). Every page is drawn at the export's size
/// and compared pixel by pixel.
#[test]
fn pages_match_the_originals_own_export() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("context/dumps/f44");
    // The project, its page, the share of pixels that may differ by more than 16 of 255, and a box
    // (left, top, right, bottom) left out. An enlarged picture's hard edges differ a little: the
    // original sharpens them, ours are smooth.
    let nothing = [0; 4];
    let pages = [
        ("look", 0, 0.001, nothing),
        ("look", 1, 0.01, nothing),
        ("look", 2, 0.001, nothing),
        ("look", 3, 0.001, nothing),
        // An embellishment with a shape: the original's export cuts it, its screen does not
        // (T31), and ours draws what the screen shows.
        ("look2", 0, 0.01, [0, 1200, 400, 1600]),
        ("look2", 1, 0.001, nothing),
        // A photo whose file is missing: ours has its own placeholder. The empty frames' prompts
        // differ in their letters' edges.
        ("look2", 2, 0.01, [0, 550, 480, 1000]),
    ];
    if !root.join("look/p1.png").exists() {
        eprintln!("skipped: F44's projects and exports are not on this machine");
        return;
    }
    let Some(mut gpu) = gpu() else { return };
    let mut bad = Vec::new();
    for (name, index, far_allowed, [left, top, right, bottom]) in pages {
        let dir = root.join(name);
        let loaded = ProjectPages::load(&Document::read(&dir.join(format!("{name}.sbm"))).unwrap());
        let page = &loaded.pages[index];
        let mut images = Images::new();
        images.add_project(&dir);
        let ours = render_page(&mut gpu, &page.page, &mut images, page.dpi()).unwrap();
        ours.save(folder("export").join(format!("{name}-{}.png", index + 1))).unwrap();
        let theirs = image::open(dir.join(format!("p{}.png", index + 1))).unwrap().to_rgb8();
        assert_eq!(ours.dimensions(), theirs.dimensions(), "{name} page {}", index + 1);
        let (mean, far) = difference(&ours, &theirs, [left, top, right, bottom]);
        eprintln!("{name} page {}: mean {mean:.3} of 255, {:.3}% far off", index + 1, far * 100.0);
        if mean > 0.5 || far > far_allowed {
            bad.push(format!("{name} page {}: mean {mean:.3}, far {far:.5}", index + 1));
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

/// A project openscrap saved with a changed look, opened by the original and exported with Save As
/// Image (Full Size, PNG) under Wine (`context/dumps/f44a`; skipped where it is missing). The file
/// must still be what openscrap writes, and its page must look as the original's export does.
#[test]
fn a_project_we_saved_looks_the_same_in_the_original() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("context/dumps/f44a");
    if !root.join("p1.png").exists() {
        eprintln!("skipped: F44a's project and export are not on this machine");
        return;
    }
    let (dir, mut pages, id) = project("reopened");
    pages.pages[0].page.set_look(id, changed_look()).unwrap();
    let opened = Document::read(&root.join("save.sbm")).unwrap();
    assert_eq!(pages.save_in(&dir).unwrap(), opened, "the file the original opened");

    let Some(mut gpu) = gpu() else { return };
    let loaded = ProjectPages::load(&opened);
    let page = &loaded.pages[0];
    let mut images = Images::new();
    images.add_project(&root);
    let ours = render_page(&mut gpu, &page.page, &mut images, page.dpi()).unwrap();
    ours.save(dir.join("ours.png")).unwrap();
    let theirs = image::open(root.join("p1.png")).unwrap().to_rgb8();
    assert_eq!(ours.dimensions(), theirs.dimensions());
    // The photo with its shadow, and then the text, which has its own small differences.
    let (page_mean, page_far) = difference(&ours, &theirs, [0; 4]);
    let (mean, far) = difference(&ours, &theirs, [800, 800, 1200, 1000]);
    eprintln!("whole page: mean {page_mean:.3} of 255, {:.3}% far off", page_far * 100.0);
    eprintln!("without the text: mean {mean:.3} of 255, {:.3}% far off", far * 100.0);
    // The photo is a twentieth of the page, so the page's mean must be small to say anything.
    assert!(mean < 0.1 && far < 0.0005, "mean {mean:.3}, far {far:.5}");
}

// ------------------------------------------------------------------ in the page editor

/// egui's wgpu device, for the editor and egui_kittest's renderer to share, or `None` (as `gpu`).
fn render_state() -> Option<egui_wgpu::RenderState> {
    let made = std::panic::catch_unwind(|| {
        egui_kittest::wgpu::create_render_state(
            egui_kittest::wgpu::default_wgpu_setup(),
            egui_wgpu::RendererOptions::PREDICTABLE,
        )
    });
    match made {
        Ok(rs) => Some(rs),
        Err(_) if std::env::var_os("OPENSCRAP_REQUIRE_GPU").is_none() => {
            eprintln!("skipped: no wgpu adapter (set OPENSCRAP_REQUIRE_GPU=1 to fail)");
            None
        }
        Err(e) => std::panic::resume_unwind(e),
    }
}

/// The window never waits for a large photo's new colours: the frame after the change still shows
/// the old ones, and the new ones come by themselves. A picture of the page made meanwhile has
/// the new ones at once.
#[test]
fn a_large_photo_keeps_its_old_colours_on_screen_until_the_new_are_worked_out() {
    use std::cell::RefCell;
    use std::time::{Duration, Instant};

    let Some(rs) = render_state() else { return };
    let source = picture(&folder("beside"), "large.png", 2400, 2400, |_, _| [220, 40, 40, 255]);
    let mut page = Page::new(Size::new(4.0, 4.0));
    let id = page.add(ItemKind::Photo { source }, Placement::new(1.0, 1.0, 2.0, 2.0));
    let editor = openscrap::editor::Editor::new(page, openscrap::features::Extras::none());
    let editor = RefCell::new(editor);
    editor.borrow_mut().attach_gpu(&rs).unwrap();
    let mut export = Gpu::new(rs.device.clone(), rs.queue.clone()).unwrap();
    let mut h = egui_kittest::Harness::builder()
        .with_size(egui::vec2(400.0, 400.0))
        .with_max_steps(200)
        .renderer(egui_kittest::wgpu::WgpuTestRenderer::from_render_state(rs))
        .build_ui(|ui| editor.borrow_mut().ui(ui));
    h.run();
    while editor.borrow().page_loads() {
        std::thread::sleep(std::time::Duration::from_millis(2));
        h.step();
    }

    let colours = |saturation: f64, hue: f64| AdjustColour {
        enabled: true,
        hue,
        hue_relative: false,
        saturation,
        saturation_relative: false,
        lightness: 0.0,
    };
    let near = |got: [u8; 3], want: [u8; 3]| (0..3).all(|i| got[i].abs_diff(want[i]) <= 3);
    let mut old = RED;
    // Grey, then blue: the second time the old colours are changed ones too.
    for (adjust, new) in [(colours(0.0, 0.0), [130; 3]), (colours(1.0, 2.0 / 3.0), [5, 5, 255])] {
        editor
            .borrow_mut()
            .page
            .set_look(id, PictureLook { adjust, ..Default::default() })
            .unwrap();
        h.step();
        let shown = |h: &mut egui_kittest::Harness<'_>| {
            let at = editor.borrow().to_screen((2.0, 2.0));
            let [r, g, b, _] = h.render().unwrap().get_pixel(at.x as u32, at.y as u32).0;
            [r, g, b]
        };
        let first = shown(&mut h);
        assert!(near(first, old), "the frame waited for the new colours: {first:?}, not {old:?}");
        if old != RED {
            // As Publish To > Images does it: with a copy of the editor's pictures.
            let (page, mut images) = (editor.borrow().page.clone(), editor.borrow().images.clone());
            let progress = Progress::default();
            let part = progress.part(0, 1);
            let made = page_image(&mut export, &page, &mut images, (400, 400), false, part);
            assert_near(&made.unwrap().into_rgba8(), 200, 200, new, "a page export");
            let made = editor.borrow_mut().page_picture(0, 400).unwrap().unwrap();
            assert_near(&made, 200, 200, new, "a picture of the page");
        }
        let until = Instant::now() + Duration::from_secs(120);
        loop {
            // Nobody touches the window: it is drawn again because the colours are there.
            if h.ctx.has_requested_repaint() {
                h.step();
            }
            let now = shown(&mut h);
            if near(now, new) {
                break;
            }
            assert!(near(now, old), "neither the old colours nor the new: {now:?}");
            assert!(Instant::now() < until, "the new colours never came");
            std::thread::sleep(Duration::from_millis(5));
        }
        old = new;
    }
}

/// More recoloured photos than are worked on side by side, and more than are kept for later: all
/// get their colours, and then the page is left alone.
#[test]
fn a_page_of_many_recoloured_photos_comes_to_rest() {
    use std::sync::mpsc::channel;
    use std::time::Duration;

    let dir = folder("many");
    let mut page = Page::new(Size::new(4.0, 4.0));
    let adjust = AdjustColour { enabled: true, hue: 0.5, ..AdjustColour::default() };
    for i in 0..40 {
        let source = picture(&dir, &format!("{i}.png"), 300, 300, |_, _| [220, i, 40, 255]);
        let id = page.add(ItemKind::Photo { source }, Placement::new(1.0, 1.0, 2.0, 2.0));
        page.set_look(id, PictureLook { adjust, ..PictureLook::default() }).unwrap();
    }
    let mut images = Images::new();
    let (tell, told) = channel();
    let draw = |images: &mut Images, page: &Page| {
        let tell = tell.clone();
        openscrap::page_render::screen_scene(page, images, 20.0, move || {
            let _ = tell.send(());
        });
    };
    // First the photos are read, with their own colours.
    let mut plain = page.clone();
    for id in page.ids() {
        plain.set_look(id, PictureLook::default()).unwrap();
    }
    loop {
        draw(&mut images, &plain);
        images.start_loading();
        if !images.page_loads() {
            break;
        }
        told.recv_timeout(Duration::from_secs(60)).expect("the photos are read");
        images.take_loaded();
    }
    while told.try_recv().is_ok() {}
    draw(&mut images, &page);
    for done in 0..40 {
        let woken = told.recv_timeout(Duration::from_secs(60));
        assert!(woken.is_ok(), "only {done} photos were recoloured");
        images.take_recoloured();
        draw(&mut images, &page);
    }
    let settled = images.generation();
    assert!(told.recv_timeout(Duration::from_millis(500)).is_err(), "recoloured once more");
    images.take_recoloured();
    assert_eq!(images.generation(), settled);
}
