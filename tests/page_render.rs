//! The page renderer: pictures found where the project keeps them, and a page with a photo
//! rendered through vello and compared pixel by pixel with the photo's file.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use image::{Rgba as Px, RgbaImage};
use openscrap::model::{ItemKind, Page, Paper, Placement, Rgba, Size};
use openscrap::page_render::{Gpu, Images, PLACEHOLDER, pixel_size, render_page, sources};

/// A fresh, empty folder under the tests' temp folder.
fn temp_dir(name: &str) -> PathBuf {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let n = NEXT.fetch_add(1, Ordering::SeqCst);
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("page-render-{}-{n}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

/// A 100 x 50 test photo: red grows to the right, green grows down, blue fixed.
fn gradient() -> RgbaImage {
    RgbaImage::from_fn(100, 50, |x, y| Px([(x * 2 + 30) as u8, (y * 4 + 20) as u8, 140, 255]))
}

/// A project folder with the picture copied where the original copies it, under
/// `Resources\AutoPlay\Images\`.
fn project_with(name: &str, file: &str, img: &RgbaImage) -> PathBuf {
    let dir = temp_dir(name);
    let images = dir.join("Resources/AutoPlay/Images");
    fs::create_dir_all(&images).unwrap();
    if file.ends_with(".jpg") {
        // JPEG has no alpha.
        image::DynamicImage::ImageRgba8(img.clone()).to_rgb8().save(images.join(file)).unwrap();
    } else {
        img.save(images.join(file)).unwrap();
    }
    dir
}

/// A GPU for vello, or `None` when this machine has none (no GPU and no software Vulkan). Set
/// `OPENSCRAP_REQUIRE_GPU=1` to make that a failure instead of a skip.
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

fn save(img: &RgbaImage, name: &str) {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("page-render-shots");
    fs::create_dir_all(&dir).unwrap();
    img.save(dir.join(format!("{name}.png"))).unwrap();
}

fn diff(a: &Px<u8>, b: &Px<u8>) -> u8 {
    (0..4).map(|i| a[i].abs_diff(b[i])).max().unwrap()
}

// ------------------------------------------------------------------ finding pictures

#[test]
fn a_project_picture_is_found_in_its_resources_folder() {
    let dir = project_with("resolve", "beach day.jpg", &gradient());
    let mut images = Images::new();
    images.add_project(&dir);
    let found = images.resolve(r"AutoPlay\Images\beach day.jpg").unwrap();
    assert_eq!(found, dir.join("Resources/AutoPlay/Images/beach day.jpg"));
    let pic = images.get(r"AutoPlay\Images\beach day.jpg").expect("read");
    assert_eq!((pic.width, pic.height), (100, 50));
    // An absolute path is used as it is.
    let abs = found.to_str().unwrap();
    assert_eq!(images.resolve(abs).as_deref(), Some(found.as_path()));
    assert!(images.resolve(r"AutoPlay\Images\nothing.png").is_none());
    assert!(images.resolve("").is_none());
}

#[test]
fn a_picture_not_found_is_looked_for_again_once_a_folder_is_added() {
    let dir = project_with("later", "leaf.png", &gradient());
    let mut images = Images::new();
    assert!(images.get(r"AutoPlay\Images\leaf.png").is_none());
    images.add_root(dir.join("Resources"));
    assert!(images.get(r"AutoPlay\Images\leaf.png").is_some());
}

#[test]
fn a_file_that_is_not_a_picture_is_missing() {
    let dir = temp_dir("broken");
    fs::create_dir_all(dir.join("Resources/AutoPlay/Images")).unwrap();
    fs::write(dir.join("Resources/AutoPlay/Images/bad.png"), b"not a png").unwrap();
    let mut images = Images::new();
    images.add_project(&dir);
    assert!(images.resolve(r"AutoPlay\Images\bad.png").is_some());
    assert!(images.get(r"AutoPlay\Images\bad.png").is_none());
}

#[test]
fn the_missing_list_names_each_source_once() {
    let mut page = Page::new(Size::new(4.0, 4.0));
    page.background = Paper::Image("bg.jpg".into());
    page.add(ItemKind::Photo { source: "a.jpg".into() }, Placement::new(0.0, 0.0, 1.0, 1.0));
    page.add(
        ItemKind::Embellishment { source: "a.jpg".into() },
        Placement::new(0.0, 0.0, 1.0, 1.0),
    );
    page.add(
        ItemKind::Paper { paper: Paper::Solid(Rgba::WHITE) },
        Placement::new(0.0, 0.0, 1.0, 1.0),
    );
    assert_eq!(sources(&page), vec!["bg.jpg", "a.jpg", "a.jpg"]);
    assert_eq!(Images::new().missing(&page), vec!["bg.jpg", "a.jpg"]);
}

// ------------------------------------------------------------------ rendering

/// A 4 x 3 inch page on a plain colour, with the test photo at (1, 1), 2 x 1 inches: at 50 pixels
/// per inch the photo covers pixels (50, 50) to (150, 100), one page pixel per photo pixel.
fn photo_page(source: &str) -> Page {
    let mut page = Page::new(Size::new(4.0, 3.0));
    page.background = Paper::Solid(Rgba { r: 250, g: 246, b: 236, a: 255 });
    page.add(ItemKind::Photo { source: source.into() }, Placement::new(1.0, 1.0, 2.0, 1.0));
    page
}

#[test]
fn a_page_with_a_photo_renders_the_photos_pixels() {
    let Some(mut gpu) = gpu() else { return };
    let src = gradient();
    let dir = project_with("render", "beach.png", &src);
    let mut images = Images::new();
    images.add_project(&dir);
    let page = photo_page(r"AutoPlay\Images\beach.png");
    let out = render_page(&mut gpu, &page, &mut images, 50.0).unwrap();
    save(&out, "photo");
    assert_eq!(out.dimensions(), pixel_size(&page, 50.0));
    assert_eq!(out.dimensions(), (200, 150));

    // Every pixel of the photo, at one page pixel per photo pixel.
    let mut worst = 0;
    let mut total = 0u64;
    for y in 0..50 {
        for x in 0..100 {
            let d = diff(out.get_pixel(50 + x, 50 + y), src.get_pixel(x, y));
            worst = worst.max(d);
            total += u64::from(d);
        }
    }
    let mean = total as f64 / 5000.0;
    eprintln!("photo vs source: worst {worst}, mean {mean:.3}");
    assert!(mean < 1.0, "mean difference {mean}");
    // Bilinear sampling may blend in the page colour at the photo's very edge only.
    let mut inner_worst = 0;
    for y in 1..49 {
        for x in 1..99 {
            inner_worst = inner_worst.max(diff(out.get_pixel(50 + x, 50 + y), src.get_pixel(x, y)));
        }
    }
    assert!(inner_worst <= 2, "worst inner difference {inner_worst}");

    // Around the photo, the page's colour.
    for (x, y) in [(10, 10), (49, 75), (151, 75), (100, 120), (199, 149)] {
        assert_eq!(out.get_pixel(x, y).0, [250, 246, 236, 255], "page at ({x}, {y})");
    }
}

#[test]
fn a_photo_turned_half_round_renders_upside_down() {
    let Some(mut gpu) = gpu() else { return };
    let src = gradient();
    let dir = project_with("turned", "beach.png", &src);
    let mut images = Images::new();
    images.add_project(&dir);
    let mut page = photo_page(r"AutoPlay\Images\beach.png");
    let id = page.items()[0].id;
    page.rotate_to(id, 180.0).unwrap();
    let out = render_page(&mut gpu, &page, &mut images, 50.0).unwrap();
    save(&out, "photo-turned");
    let mut worst = 0;
    for y in 1..49 {
        for x in 1..99 {
            let d = diff(out.get_pixel(50 + x, 50 + y), src.get_pixel(99 - x, 49 - y));
            worst = worst.max(d);
        }
    }
    assert!(worst <= 2, "worst difference {worst}");
}

#[test]
fn a_transparent_embellishment_shows_the_paper_under_it_and_a_missing_photo_its_placeholder() {
    let Some(mut gpu) = gpu() else { return };
    // Left half opaque blue, right half fully transparent.
    let star = RgbaImage::from_fn(50, 50, |x, _| {
        if x < 25 { Px([20, 40, 200, 255]) } else { Px([255, 0, 0, 0]) }
    });
    let dir = project_with("embel", "star.png", &star);
    let mut images = Images::new();
    images.add_project(&dir);
    let mut page = Page::new(Size::new(4.0, 2.0));
    page.background = Paper::Solid(Rgba::WHITE);
    let mat = Rgba { r: 205, g: 222, b: 210, a: 255 };
    page.add(ItemKind::Paper { paper: Paper::Solid(mat) }, Placement::new(0.0, 0.0, 2.0, 2.0));
    page.add(
        ItemKind::Embellishment { source: r"AutoPlay\Images\star.png".into() },
        Placement::new(0.5, 0.5, 1.0, 1.0),
    );
    page.add(ItemKind::Photo { source: "gone.jpg".into() }, Placement::new(2.5, 0.5, 1.0, 1.0));
    let out = render_page(&mut gpu, &page, &mut images, 50.0).unwrap();
    save(&out, "embellishment");
    // The star's opaque half, then the mat through its transparent half.
    assert!(
        diff(out.get_pixel(30, 50), &Px([20, 40, 200, 255])) <= 1,
        "{:?}",
        out.get_pixel(30, 50)
    );
    assert!(diff(out.get_pixel(65, 50), &Px([mat.r, mat.g, mat.b, 255])) <= 1);
    // The missing photo is the placeholder.
    assert_eq!(out.get_pixel(150, 50).0, PLACEHOLDER);
    // The white page beyond the mat.
    assert_eq!(out.get_pixel(110, 10).0, [255, 255, 255, 255]);
}

#[test]
fn an_image_paper_and_background_are_drawn_from_their_files() {
    let Some(mut gpu) = gpu() else { return };
    let red = RgbaImage::from_pixel(8, 8, Px([200, 30, 30, 255]));
    let dir = project_with("papers", "red.png", &red);
    RgbaImage::from_pixel(8, 8, Px([30, 160, 60, 255]))
        .save(dir.join("Resources/AutoPlay/Images/green.png"))
        .unwrap();
    let mut images = Images::new();
    images.add_project(&dir);
    let mut page = Page::new(Size::new(2.0, 2.0));
    page.background = Paper::Image(r"AutoPlay\Images\green.png".into());
    page.add(
        ItemKind::Paper { paper: Paper::Image(r"AutoPlay\Images\red.png".into()) },
        Placement::new(0.5, 0.5, 1.0, 1.0),
    );
    let out = render_page(&mut gpu, &page, &mut images, 40.0).unwrap();
    assert_eq!(out.get_pixel(5, 5).0, [30, 160, 60, 255]);
    assert_eq!(out.get_pixel(40, 40).0, [200, 30, 30, 255]);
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

/// Render the editor once on egui's GPU and return the screenshot.
fn editor_shot(
    ed: openscrap::editor::Editor,
    rs: egui_wgpu::RenderState,
    size: egui::Vec2,
) -> (RgbaImage, openscrap::editor::Editor) {
    let ed = std::cell::RefCell::new(ed);
    ed.borrow_mut().attach_gpu(&rs).unwrap();
    let mut h = egui_kittest::Harness::builder()
        .with_size(size)
        .with_max_steps(200)
        .renderer(egui_kittest::wgpu::WgpuTestRenderer::from_render_state(rs))
        .build_ui(|ui| ed.borrow_mut().ui(ui));
    h.step();
    // Its pictures are read beside the window.
    while ed.borrow().page_loads() {
        std::thread::sleep(std::time::Duration::from_millis(2));
        h.step();
    }
    h.run();
    let img = h.render().expect("render");
    drop(h);
    (img, ed.into_inner())
}

#[test]
fn the_editor_shows_the_photo_through_vello() {
    let Some(rs) = render_state() else { return };
    let src = gradient();
    let dir = project_with("editor", "beach.png", &src);
    let mut ed = openscrap::editor::Editor::new(
        photo_page(r"AutoPlay\Images\beach.png"),
        openscrap::features::Extras::none(),
    );
    ed.images.add_project(&dir);
    // 50 points per inch at one pixel per point: one screen pixel per photo pixel.
    ed.points_per_inch = 50.0;
    let (img, mut ed) = editor_shot(ed, rs, egui::vec2(400.0, 300.0));
    save(&img, "editor-photo");
    assert!(ed.on_gpu());
    let tl = ed.to_screen((1.0, 1.0));
    let (ox, oy) = (tl.x.round() as u32, tl.y.round() as u32);
    let mut total = 0u64;
    let mut inner_worst = 0;
    for y in 0..50 {
        for x in 0..100 {
            let d = diff(img.get_pixel(ox + x, oy + y), src.get_pixel(x, y));
            total += u64::from(d);
            if (2..98).contains(&x) && (2..48).contains(&y) {
                inner_worst = inner_worst.max(d);
            }
        }
    }
    let mean = total as f64 / 5000.0;
    eprintln!("editor photo vs source: mean {mean:.3}, worst inside {inner_worst}");
    assert!(mean < 3.0, "mean difference {mean}");
    assert!(inner_worst <= 4, "worst difference inside the photo {inner_worst}");
    // No file-name label over a photo that is shown.
    assert!(ed.images.missing(&ed.page).is_empty());
}

/// The crafty template the original installs, as R3 dumped it with its pictures and the
/// original's own page images. It lives in the git-ignored `context/` (the original's content
/// never enters git), so the test is skipped where it is missing.
#[test]
fn a_template_page_from_the_original_looks_like_the_originals_page_image() {
    let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("context/dumps/r3/crafty");
    let file = base.join("_sbm_template.sbm");
    if !file.exists() {
        eprintln!("skipped: {} is not on this machine", file.display());
        return;
    }
    let Some(mut gpu) = gpu() else { return };
    let pages = openscrap::project_model::ProjectPages::load(
        &openscrap::project::Document::read(&file).unwrap(),
    );
    let mut images = Images::new();
    images.add_project(&base);
    let page = &pages.pages[0].page;
    let missing = images.missing(page);
    let original = image::open(base.join("_pgImage_0.jpg")).unwrap().to_rgb8();
    // Render at the original page image's own size.
    let ppi = f64::from(original.width()) / page.size.width;
    let out = render_page(&mut gpu, page, &mut images, ppi).unwrap();
    save(&out, "crafty-page-0");
    let ours = image::DynamicImage::ImageRgba8(out).to_rgb8();
    eprintln!(
        "crafty page 0: {} items, missing {missing:?}, ours {:?}, original {:?}",
        page.len(),
        ours.dimensions(),
        original.dimensions()
    );
    assert!(missing.is_empty(), "pictures not found: {missing:?}");
    let (w, h) = (ours.width().min(original.width()), ours.height().min(original.height()));
    let mut total = 0u64;
    for y in 0..h {
        for x in 0..w {
            let (a, b) = (ours.get_pixel(x, y), original.get_pixel(x, y));
            total += (0..3).map(|i| u64::from(a[i].abs_diff(b[i]))).sum::<u64>();
        }
    }
    let mean = total as f64 / f64::from(w * h * 3);
    eprintln!("crafty page 0 vs the original's page image: mean difference {mean:.2} of 255");
    // 13 when written: the original also draws text and its empty photo frames' prompt, which
    // this renderer leaves out, and its page image is a small JPEG.
    assert!(mean < 20.0, "mean difference {mean:.2}");
}

/// The page editor on the crafty template (as above, skipped where it is missing): every picture
/// is found and drawn through vello, with no file-name stand-ins.
#[test]
fn the_editor_opens_a_template_from_the_original_with_its_pictures() {
    let file =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("context/dumps/r3/crafty/_sbm_template.sbm");
    if !file.exists() {
        eprintln!("skipped: {} is not on this machine", file.display());
        return;
    }
    let Some(rs) = render_state() else { return };
    let ed = openscrap::editor::Editor::open(&file, openscrap::features::Extras::none()).unwrap();
    let (img, mut ed) = editor_shot(ed, rs, egui::vec2(560.0, 560.0));
    save(&img, "editor-crafty");
    assert!(ed.on_gpu());
    assert!(ed.images.missing(&ed.page).is_empty());
}

#[test]
fn a_paper_from_the_install_is_found_after_the_projects_own_copy() {
    // An install folder holds a paper; a project holds its own copy of a photo of the same name.
    let install = temp_dir("install");
    fs::create_dir_all(install.join("Papers/Crafty")).unwrap();
    RgbaImage::from_pixel(4, 4, Px([10, 20, 30, 255]))
        .save(install.join("Papers/Crafty/blue.png"))
        .unwrap();
    let dir =
        project_with("own-copy", "blue.png", &RgbaImage::from_pixel(4, 4, Px([1, 2, 3, 255])));
    let mut images = Images::new();
    images.add_project(&dir);
    let before = images.generation();
    images.add_root(install.clone());
    assert_ne!(images.generation(), before, "a new folder changes the generation");
    images.add_root(install.clone());
    let same = images.generation();
    images.add_root(install.clone());
    assert_eq!(images.generation(), same, "a folder added twice changes nothing");

    assert_eq!(
        images.resolve(r"Papers\Crafty\blue.png"),
        Some(install.join("Papers/Crafty/blue.png"))
    );
    // The project's own copy comes first.
    assert_eq!(
        images.resolve(r"AutoPlay\Images\blue.png"),
        Some(dir.join("Resources/AutoPlay/Images/blue.png"))
    );
}

#[test]
fn an_empty_photo_frame_names_no_picture() {
    let mut page = Page::new(Size::new(4.0, 4.0));
    page.add(ItemKind::Photo { source: String::new() }, Placement::new(0.0, 0.0, 1.0, 1.0));
    page.background = Paper::Image(String::new());
    assert!(sources(&page).is_empty());
    assert!(Images::new().missing(&page).is_empty());
}
