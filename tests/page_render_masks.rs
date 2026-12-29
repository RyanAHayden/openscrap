//! A picture's flips, shape and eraser, drawn as the original draws them: the picture mirrored in
//! its frame, cut by the eraser's mask (mirrored with it) and by the shape's mask (stretched over
//! the frame, not mirrored). White keeps, black cuts, grey shows the picture partly; an inverted
//! mask keeps black.

use std::path::{Path, PathBuf};

use image::{Rgba as Px, RgbaImage};
use openscrap::model::{ItemKind, Mask, Page, Paper, PictureLook, Placement, Rgba, Size};
use openscrap::page_render::{Gpu, Images, render_page};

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

fn shots() -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("page-render-shots");
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// The page's colour where a picture is cut away.
const BACKGROUND: [u8; 3] = [100, 100, 100];
const RED: [u8; 3] = [255, 0, 0];
const GREEN: [u8; 3] = [0, 255, 0];
const BLUE: [u8; 3] = [0, 0, 255];
const YELLOW: [u8; 3] = [255, 255, 0];

/// Pictures written for these tests: a photo whose four quarters have their own colours (red
/// top left, green top right, blue bottom left, yellow bottom right) and masks of the same size.
struct Files {
    dir: PathBuf,
}

impl Files {
    fn new(name: &str) -> Files {
        let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("page-render-masks").join(name);
        std::fs::create_dir_all(&dir).unwrap();
        let photo = RgbaImage::from_fn(40, 20, |x, y| {
            let c = match (x < 20, y < 10) {
                (true, true) => RED,
                (false, true) => GREEN,
                (true, false) => BLUE,
                (false, false) => YELLOW,
            };
            Px([c[0], c[1], c[2], 255])
        });
        photo.save(dir.join("photo.png")).unwrap();
        // Masks: white on the top half, white on the left half, and plain mid grey.
        let mask = |f: &dyn Fn(u32, u32) -> u8| {
            RgbaImage::from_fn(40, 20, |x, y| {
                let v = f(x, y);
                Px([v, v, v, 255])
            })
        };
        mask(&|_, y| if y < 10 { 255 } else { 0 }).save(dir.join("top.png")).unwrap();
        mask(&|x, _| if x < 20 { 255 } else { 0 }).save(dir.join("left.png")).unwrap();
        mask(&|_, _| 128).save(dir.join("grey.png")).unwrap();
        Files { dir }
    }

    fn path(&self, name: &str) -> String {
        self.dir.join(name).to_string_lossy().into_owned()
    }

    fn mask(&self, name: &str, invert: bool) -> Option<Mask> {
        Some(Mask { source: self.path(name), invert })
    }
}

/// A 4 x 2 inch page in [`BACKGROUND`] grey with the test photo filling it, shown with `look`,
/// drawn at 20 pixels per inch (80 x 40 pixels).
fn render(gpu: &mut Gpu, files: &Files, look: PictureLook, name: &str) -> RgbaImage {
    let mut page = Page::new(Size::new(4.0, 2.0));
    let [r, g, b] = BACKGROUND;
    page.background = Paper::Solid(Rgba { r, g, b, a: 255 });
    let id = page.add(
        ItemKind::Photo { source: files.path("photo.png") },
        Placement::new(0.0, 0.0, 4.0, 2.0),
    );
    page.set_look(id, look).unwrap();
    let out = render_page(gpu, &page, &mut Images::new(), 20.0).unwrap();
    out.save(shots().join(format!("masks-{name}.png"))).unwrap();
    out
}

/// The colour in the middle of each quarter of the page: top left, top right, bottom left,
/// bottom right.
fn quarters(img: &RgbaImage) -> [[u8; 3]; 4] {
    [(20, 10), (60, 10), (20, 30), (60, 30)].map(|(x, y)| {
        let p = img.get_pixel(x, y).0;
        [p[0], p[1], p[2]]
    })
}

fn assert_quarters(img: &RgbaImage, expected: [[u8; 3]; 4], what: &str) {
    let got = quarters(img);
    for (i, (g, e)) in got.iter().zip(expected).enumerate() {
        let near = (0..3).all(|c| g[c].abs_diff(e[c]) <= 3);
        assert!(near, "{what}: quarter {i} is {g:?}, expected {e:?} (all: {got:?})");
    }
}

#[test]
fn a_plain_picture_fills_its_frame() {
    let Some(mut gpu) = gpu() else { return };
    let files = Files::new("plain");
    let out = render(&mut gpu, &files, PictureLook::default(), "plain");
    assert_quarters(&out, [RED, GREEN, BLUE, YELLOW], "no look");
}

#[test]
fn flips_mirror_the_picture_in_its_frame() {
    let Some(mut gpu) = gpu() else { return };
    let files = Files::new("flips");
    let x = PictureLook { flip_x: true, ..PictureLook::default() };
    assert_quarters(&render(&mut gpu, &files, x, "flip-x"), [GREEN, RED, YELLOW, BLUE], "flip x");
    let y = PictureLook { flip_y: true, ..PictureLook::default() };
    assert_quarters(&render(&mut gpu, &files, y, "flip-y"), [BLUE, YELLOW, RED, GREEN], "flip y");
    let xy = PictureLook { flip_x: true, flip_y: true, ..PictureLook::default() };
    assert_quarters(&render(&mut gpu, &files, xy, "flip-xy"), [YELLOW, BLUE, GREEN, RED], "both");
}

#[test]
fn a_shape_keeps_white_and_an_inverted_shape_keeps_black() {
    let Some(mut gpu) = gpu() else { return };
    let files = Files::new("shape");
    let g = BACKGROUND;
    let keep_white = PictureLook { shape: files.mask("left.png", false), ..PictureLook::default() };
    let out = render(&mut gpu, &files, keep_white, "shape");
    assert_quarters(&out, [RED, g, BLUE, g], "shape");
    let keep_black = PictureLook { shape: files.mask("left.png", true), ..PictureLook::default() };
    let out = render(&mut gpu, &files, keep_black, "shape-inverted");
    assert_quarters(&out, [g, GREEN, g, YELLOW], "inverted shape");
}

#[test]
fn grey_in_a_mask_shows_the_picture_partly() {
    let Some(mut gpu) = gpu() else { return };
    let files = Files::new("grey");
    let look = PictureLook { shape: files.mask("grey.png", false), ..PictureLook::default() };
    let got = quarters(&render(&mut gpu, &files, look, "shape-grey"))[0];
    // Half red over the grey page.
    let half = [177, 50, 50];
    assert!((0..3).all(|c| got[c].abs_diff(half[c]) <= 8), "grey mask over red: {got:?}");
}

/// The original's order (T18): the eraser is mirrored with the picture, the shape is not.
#[test]
fn the_eraser_flips_with_the_picture_and_the_shape_does_not() {
    let Some(mut gpu) = gpu() else { return };
    let files = Files::new("both");
    let g = BACKGROUND;
    let look = PictureLook {
        flip_x: true,
        flip_y: true,
        shape: files.mask("left.png", false),
        eraser: files.mask("top.png", false),
        ..PictureLook::default()
    };
    // Mirrored both ways the photo shows yellow, blue / green, red. The eraser's kept top half
    // is mirrored to the bottom; the shape keeps the left half where it is.
    let out = render(&mut gpu, &files, look, "flipped-shape-eraser");
    assert_quarters(&out, [g, g, GREEN, g], "flipped photo with shape and eraser");
    // An inverted eraser keeps what the plain one cuts.
    let look = PictureLook { eraser: files.mask("top.png", true), ..PictureLook::default() };
    let out = render(&mut gpu, &files, look, "eraser-inverted");
    assert_quarters(&out, [g, g, BLUE, YELLOW], "inverted eraser");
}

/// T18's photo in the running original (in the git-ignored `context/`, skipped where it is
/// missing): a 300 x 200 photo, flipped both ways, with Objects > `photoshape-arrow23` inverted
/// as its shape and one eraser stroke, on a tiled brick paper scrap (`5-flipxy.sbm`), and the
/// original's window showing it at 145% zoom (`15-crop.png`, the photo's corner at (40, 28)).
/// Where the original shows the photo ours shows it, and where the original shows the brick
/// through the cuts ours does too.
#[test]
fn t18s_flipped_photo_is_kept_and_cut_where_the_original_keeps_and_cuts_it() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let file = root.join("context/dumps/t18/5-flipxy.sbm");
    let project = root.join("context/dumps/t18/t18-shape");
    let shot = root.join("context/screenshots/t18/15-crop.png");
    if !file.exists() || !shot.exists() || !project.join("Resources").exists() {
        eprintln!("skipped: T18's saved project or screenshot is not on this machine");
        return;
    }
    let Some(mut gpu) = gpu() else { return };
    let pages = openscrap::project_model::ProjectPages::load(
        &openscrap::project::Document::read(&file).unwrap(),
    );
    let loaded = &pages.pages[0];
    let photo = loaded
        .page
        .items()
        .iter()
        .find(|it| matches!(&it.kind, ItemKind::Photo { source } if !source.is_empty()))
        .expect("T18's page has its photo");
    let look = &photo.look;
    assert!(look.flip_x && look.flip_y, "both flips are read: {look:?}");
    assert!(look.shape.as_ref().is_some_and(|m| m.invert), "the inverted shape is read: {look:?}");
    assert!(look.eraser.as_ref().is_some_and(|m| !m.invert), "the eraser is read: {look:?}");
    let mut images = Images::new();
    images.add_project(&project);
    // 145% zoom: one page pixel is 1.45 screen pixels.
    let zoom = 1.45;
    let out = render_page(&mut gpu, &loaded.page, &mut images, loaded.dpi() * zoom).unwrap();
    out.save(shots().join("masks-t18-flipped.png")).unwrap();
    let theirs = image::open(&shot).unwrap().to_rgb8();
    // The photo's gradient runs from blue to red with no green; the brick and its mortar have
    // green. Blurred edges between the two are left out.
    let class = |p: [u8; 3]| {
        let [r, g, b] = p;
        if g < 45 && u16::from(r) + u16::from(b) > 180 {
            Some(true)
        } else if g > 70 {
            Some(false)
        } else {
            None
        }
    };
    let (mut same, mut differ, mut kept, mut cut) = (0, 0, 0, 0);
    // Inside the photo's 435 x 290 screen pixels, clear of the selected outline's handles.
    for y in 15..276u32 {
        for x in 15..421u32 {
            let o = out.get_pixel(x, y).0;
            let (Some(a), Some(b)) =
                (class(theirs.get_pixel(x + 40, y + 28).0), class([o[0], o[1], o[2]]))
            else {
                continue;
            };
            if a == b {
                same += 1;
            } else {
                differ += 1;
            }
            if a {
                kept += 1;
            } else {
                cut += 1;
            }
        }
    }
    let share = f64::from(same) / f64::from(same + differ);
    eprintln!(
        "kept or cut alike at {same} of {} pixels ({share:.3}); original keeps {kept}, cuts {cut}",
        same + differ
    );
    assert!(kept > 20_000 && cut > 20_000, "the original both keeps and cuts: {kept}, {cut}");
    assert!(share > 0.95, "ours keeps and cuts where the original does at only {share:.3}");
}

/// T31: the original never cuts an embellishment by a shape (Embellishment Properties has no
/// Custom shape, and one saved with a shape is drawn whole), but it does mirror and erase one.
#[test]
fn an_embellishment_is_flipped_and_erased_but_never_shaped() {
    let Some(mut gpu) = gpu() else { return };
    let files = Files::new("embellishment");
    let draw = |gpu: &mut Gpu, look: PictureLook, name: &str| {
        let mut page = Page::new(Size::new(4.0, 2.0));
        let [r, g, b] = BACKGROUND;
        page.background = Paper::Solid(Rgba { r, g, b, a: 255 });
        let id = page.add(
            ItemKind::Embellishment { source: files.path("photo.png") },
            Placement::new(0.0, 0.0, 4.0, 2.0),
        );
        page.set_look(id, look).unwrap();
        let out = render_page(gpu, &page, &mut Images::new(), 20.0).unwrap();
        out.save(shots().join(format!("masks-{name}.png"))).unwrap();
        out
    };
    let g = BACKGROUND;
    let look = PictureLook { shape: files.mask("left.png", false), ..PictureLook::default() };
    let out = draw(&mut gpu, look, "embellishment-shape");
    assert_quarters(&out, [RED, GREEN, BLUE, YELLOW], "embellishment with a shape");
    let look = PictureLook {
        flip_x: true,
        shape: files.mask("left.png", true),
        eraser: files.mask("top.png", false),
        ..PictureLook::default()
    };
    let out = draw(&mut gpu, look, "embellishment-flip-eraser");
    assert_quarters(&out, [GREEN, RED, g, g], "flipped, erased embellishment");
}

/// T31's hand-made project in the running original at 64% zoom (`context/dumps/t28/t28-check`,
/// screenshot `context/screenshots/t28/01-page.png`; skipped where they are missing): a brick
/// paper scrap under Objects > `photoshape-apple`, a photo used as an embellishment under the
/// same shape, and Crafty Charm 012 under it inverted. The original cuts the paper scrap to the
/// apple and draws both embellishments whole; so does ours.
#[test]
fn a_shaped_paper_scrap_and_shaped_embellishments_look_as_in_the_original() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let project = root.join("context/dumps/t28/t28-check");
    let file = project.join("t28-check.sbm");
    let shot = root.join("context/screenshots/t28/01-page.png");
    if !file.exists() || !shot.exists() {
        eprintln!("skipped: T31's project or screenshot is not on this machine");
        return;
    }
    let Some(mut gpu) = gpu() else { return };
    let pages = openscrap::project_model::ProjectPages::load(
        &openscrap::project::Document::read(&file).unwrap(),
    );
    let loaded = &pages.pages[0];
    let shaped = loaded.page.items().iter().filter(|it| it.look.shape.is_some()).count();
    assert_eq!(shaped, 3, "the scrap and both embellishments keep their shape in the model");
    let mut images = Images::new();
    images.add_project(&project);
    let out = render_page(&mut gpu, &loaded.page, &mut images, loaded.dpi() * 0.64).unwrap();
    out.save(shots().join("masks-t31-shaped.png")).unwrap();
    let theirs = image::open(&shot).unwrap().to_rgb8();
    // Each object's box in page pixels, at 64%: the shaped scrap, the photo, Crafty Charm 012.
    let boxes = [(900, 150, 1450, 650), (150, 1000, 600, 1300), (900, 950, 1300, 1340)];
    for (x0, y0, x1, y1) in boxes {
        let s = |v: u32| v * 64 / 100;
        let (mut same, mut n) = (0u32, 0u32);
        for y in s(y0)..s(y1) {
            for x in s(x0)..s(x1) {
                let o = out.get_pixel(x, y).0;
                let t = theirs.get_pixel(x, y).0;
                // Page white or not: the shape's cut shows the white page.
                let white = |p: [u8; 3]| p.iter().all(|&c| c > 235);
                n += 1;
                if white([o[0], o[1], o[2]]) == white(t) {
                    same += 1;
                }
            }
        }
        let share = f64::from(same) / f64::from(n);
        eprintln!("box {x0},{y0}: drawn and cut alike at {share:.3} of {n} pixels");
        assert!(share > 0.97, "box {x0},{y0}: drawn and cut alike at only {share:.3}");
    }
}

/// A shape whose file was changed and picked again: nothing made from the old one is left, not its
/// other way round either. A picture of the same file stays as it was read.
#[test]
fn a_mask_added_again_replaces_both_ways_round() {
    let files = Files::new("added-again");
    let file = files.dir.join("changing.png");
    let write = |grey: u8| image::GrayImage::from_pixel(8, 8, image::Luma([grey])).save(&file);
    let read = |invert| openscrap::page_render::read_mask(&file, invert).unwrap();
    let mask = |invert| Mask { source: "changing.png".to_string(), invert };
    let grey =
        |images: &mut Images, invert| images.mask(&mask(invert)).unwrap().data.data.data()[0];
    let mut images = Images::new();
    write(255).unwrap();
    images.mask_added(&mask(false), Some(file.clone()), read(false));
    let picture = images.get("changing.png").unwrap().data.data.id();
    assert_eq!((grey(&mut images, false), grey(&mut images, true)), (255, 0));
    write(200).unwrap();
    images.mask_added(&mask(false), Some(file.clone()), read(false));
    assert_eq!((grey(&mut images, false), grey(&mut images, true)), (200, 55));
    assert_eq!(images.get("changing.png").unwrap().data.data.id(), picture);
}
