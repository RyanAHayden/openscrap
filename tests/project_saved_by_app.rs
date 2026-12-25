//! Projects saved by the running original (Scrapbook MAX! 2.0.7 under Wine, T18), read
//! by openscrap's project reader.
//!
//! One photo (300 x 200 pixels) was given, in turn and saved after each step: a shape
//! (Photo Properties > Custom shape, Objects > `photoshape-arrow23`), Invert shape, an
//! eraser stroke (Effects > Eraser, one drag), Flip Horizontal, Flip Vertical, a move and
//! a clockwise turn by dragging just outside the top-right handle.
//!
//! The saved files stay out of git (they name the original's content), so the test that
//! always runs takes the hand-written photo sample and puts in the values the original
//! wrote, number for number. `saves_from_the_original_when_given` reads the saves
//! themselves when `OPENSCRAP_SAVED_BY_APP` names their folder.

use std::path::{Path, PathBuf};

use openscrap::project::*;
use openscrap::project_model::ProjectPages;

fn sample_photo() -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/project/photo.sbm");
    let text: String = std::fs::read(path).unwrap().iter().map(|&b| b as char).collect();
    text.replace("\r\n", "\n")
}

fn replace_once(text: &str, from: &str, to: &str) -> String {
    assert_eq!(text.matches(from).count(), 1, "expected once: {from}");
    text.replacen(from, to, 1)
}

/// Replaces the `n`th (0-based) occurrence of `from`.
fn replace_nth(text: &str, from: &str, to: &str, n: usize) -> String {
    let (at, _) = text.match_indices(from).nth(n).unwrap_or_else(|| panic!("no {n}th {from}"));
    format!("{}{}{}", &text[..at], to, &text[at + from.len()..])
}

/// The photo sample with the last save's values (shape inverted, eraser, both flips,
/// turned), as the original wrote them.
fn last_save() -> String {
    let mut t = sample_photo();
    t = replace_once(
        &t,
        r#"<Image Type="0" File="AutoPlay\Images\beach day.jpg" Alpha="255" ApplyShape="0" InvertShape="0" ShapeFile="" ApplyEraser="0" InvertEraser="0" EraserFile="">"#,
        r#"<Image Type="0" File="AutoPlay\Images\test-photo.jpg" Alpha="255" ApplyShape="1" InvertShape="1" ShapeFile="AutoPlay\Images\photoshape-arrow23.png" ApplyEraser="1" InvertEraser="0" EraserFile="AutoPlay\Images\eraser_976f9e6f.png">"#,
    );
    t = replace_once(
        &t,
        r#"<ImageTransforms FlipX="0" FlipY="0" BGColor="00000000" SourceWidth="320" SourceHeight="240">"#,
        r#"<ImageTransforms FlipX="1" FlipY="1" BGColor="00000000" SourceWidth="300" SourceHeight="200">"#,
    );
    // In the photo object, the first identity Matrix is the image's Preadjust; once that is
    // replaced, the second is the eraser's Preadjust (the image's crop comes between).
    let photo_at = t.find(r#"Name="Photo1""#).unwrap();
    let (head, mut photo) = (t[..photo_at].to_string(), t[photo_at..].to_string());
    let identity = r#"<Matrix sx="1" shy="0" shx="0" sy="1" tx="0" ty="0"/>"#;
    let flipped = r#"<Matrix sx="-1" shy="-0" shx="-0" sy="-1" tx="300" ty="200"/>"#;
    photo = replace_nth(&photo, identity, flipped, 0);
    photo = replace_nth(&photo, identity, flipped, 1);
    photo = replace_once(
        &photo,
        r#"<EraserTransforms FlipX="0" FlipY="0" BGColor="0000" SourceWidth="0" SourceHeight="0">"#,
        r#"<EraserTransforms FlipX="1" FlipY="1" BGColor="0000" SourceWidth="300" SourceHeight="200">"#,
    );
    photo = replace_once(
        &photo,
        r#"<ShapeTransforms FlipX="0" FlipY="0" BGColor="0000" SourceWidth="0" SourceHeight="0">"#,
        r#"<ShapeTransforms FlipX="0" FlipY="0" BGColor="0000" SourceWidth="640" SourceHeight="481">"#,
    );
    photo = replace_once(
        &photo,
        r#"<Point x="120" y="80.5"/>
<Point x="440" y="80.5"/>
<Point x="440" y="320.5"/>
<Point x="120" y="320.5"/>"#,
        r#"<Point x="1026.721821564072" y="858.8690907424909"/>
<Point x="1260.382920275387" y="1047.024587470653"/>
<Point x="1134.945922456612" y="1202.798653278196"/>
<Point x="901.2848237452977" y="1014.643156550034"/>"#,
    );
    photo = replace_once(
        &photo,
        r#"AspectRatio="1.333333333333333""#,
        r#"AspectRatio="1.499999999999999""#,
    );
    format!("{head}{photo}").replace('\n', "\r\n")
}

fn photo(doc: &Document) -> &Picture {
    doc.pages[0]
        .objects
        .iter()
        .find_map(|o| match &o.body {
            ObjectBody::Picture(p) if p.image.kind == PictureKind::Photo => Some(p),
            _ => None,
        })
        .expect("a photo")
}

/// Checks what the last save holds; shared by the sample and the real file.
fn check_last_save(doc: &Document) {
    let p = photo(doc);
    let img = &p.image;
    // Shape: applied, inverted, the file copied into the project.
    assert!(img.apply_shape && img.invert_shape);
    assert_eq!(img.shape_file, r"AutoPlay\Images\photoshape-arrow23.png");
    // Eraser: a grey mask file of the photo's own size, named eraser_<8 hex>.png.
    let eraser = img.eraser.as_ref().expect("eraser fields");
    assert!(eraser.apply && !eraser.invert);
    let name = eraser.file.strip_prefix(r"AutoPlay\Images\eraser_").expect("eraser file name");
    let hex = name.strip_suffix(".png").expect(".png");
    assert!(hex.len() == 8 && hex.chars().all(|c| c.is_ascii_hexdigit()), "{hex}");

    // Both flips: flags plus a Preadjust matrix mirrored about the source size.
    let flip = Matrix { sx: -1.0, shy: 0.0, shx: 0.0, sy: -1.0, tx: 300.0, ty: 200.0 };
    let t = &img.transforms;
    assert!(t.flip_x && t.flip_y);
    assert_eq!((t.source_width, t.source_height), (Some(300.0), Some(200.0)));
    assert_eq!(t.preadjust_matrix, flip);
    assert_eq!(t.crop_matrix, Matrix::IDENTITY);
    // The eraser mask flips with the photo, the same way.
    let e = img.eraser_transforms.as_ref().expect("eraser transforms");
    assert!(e.flip_x && e.flip_y);
    assert_eq!((e.source_width, e.source_height), (Some(300.0), Some(200.0)));
    assert_eq!(e.preadjust_matrix, flip);
    // The shape does not flip; its source size is the copy in Images\Resized.
    let s = img.shape_transforms.as_ref().expect("shape transforms");
    assert!(!s.flip_x && !s.flip_y);
    assert_eq!((s.source_width, s.source_height), (Some(640.0), Some(481.0)));
    assert_eq!(s.preadjust_matrix, Matrix::IDENTITY);

    // Turned clockwise: corners still top-left, top-right, bottom-right, bottom-left of the
    // unturned frame, flips or not; the frame keeps 300 x 200.
    let pts = &p.rectangle.points;
    assert_eq!(pts.len(), 4);
    let side = |a: Point, b: Point| ((b.x - a.x).powi(2) + (b.y - a.y).powi(2)).sqrt();
    assert!((side(pts[0], pts[1]) - 300.0).abs() < 1e-6);
    assert!((side(pts[1], pts[2]) - 200.0).abs() < 1e-6);
    let angle = (pts[1].y - pts[0].y).atan2(pts[1].x - pts[0].x).to_degrees();
    assert!((angle - 38.84).abs() < 0.01, "angle {angle}");

    // The page model sees the same turn, clockwise.
    let pages = ProjectPages::load(doc);
    let item = pages.pages[0]
        .page
        .items()
        .iter()
        .find(|i| matches!(&i.kind, openscrap::model::ItemKind::Photo { .. }))
        .expect("photo item");
    assert!((item.placement.rotation - 38.84).abs() < 0.01, "{}", item.placement.rotation);
    let ratio = item.placement.size.width / item.placement.size.height;
    assert!((ratio - 1.5).abs() < 1e-9);
}

#[test]
fn last_save_reads_shape_eraser_flips_and_turn() {
    let doc = Document::parse_str(&last_save()).unwrap();
    check_last_save(&doc);
}

#[test]
fn last_save_writes_back_the_same() {
    let doc = Document::parse_str(&last_save()).unwrap();
    let again = Document::parse(&doc.to_bytes()).unwrap();
    assert_eq!(doc, again);
    check_last_save(&again);
}

/// Reads the original's own saves when `OPENSCRAP_SAVED_BY_APP` names their folder
/// (`1-shape.sbm` … `6-rotated.sbm`, kept in git-ignored `context/dumps/t18/`).
#[test]
fn saves_from_the_original_when_given() {
    let Some(dir) = std::env::var_os("OPENSCRAP_SAVED_BY_APP") else { return };
    let dir = PathBuf::from(dir);
    let read = |name: &str| {
        Document::read(&dir.join(name)).unwrap_or_else(|e| panic!("{name}: {e}"))
    };

    let shape = read("1-shape.sbm");
    let img = &photo(&shape).image;
    assert!(img.apply_shape && !img.invert_shape);
    assert!(!img.eraser.as_ref().unwrap().apply);

    let invert = read("2-invert.sbm");
    assert!(photo(&invert).image.invert_shape);

    let eraser = read("3-eraser.sbm");
    let img = &photo(&eraser).image;
    assert!(img.eraser.as_ref().unwrap().apply);
    let e = img.eraser_transforms.as_ref().unwrap();
    assert!(!e.flip_x && !e.flip_y);
    assert_eq!((e.source_width, e.source_height), (Some(300.0), Some(200.0)));

    let flip_x = read("4-flipx.sbm");
    let img = &photo(&flip_x).image;
    let mirrored = Matrix { sx: -1.0, shy: 0.0, shx: 0.0, sy: 1.0, tx: 300.0, ty: 0.0 };
    assert!(img.transforms.flip_x && !img.transforms.flip_y);
    assert_eq!(img.transforms.preadjust_matrix, mirrored);
    assert_eq!(img.eraser_transforms.as_ref().unwrap().preadjust_matrix, mirrored);
    // A flip leaves the corners as they were (top-left still first).
    assert_eq!(photo(&flip_x).rectangle.points, photo(&eraser).rectangle.points);

    let flip_xy = read("5-flipxy.sbm");
    assert_eq!(photo(&flip_xy).rectangle.points, photo(&eraser).rectangle.points);

    let turned = read("6-rotated.sbm");
    check_last_save(&turned);
    let again = Document::parse(&turned.to_bytes()).unwrap();
    assert_eq!(turned, again);
}
