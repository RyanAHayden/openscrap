//! Lays out the themes openscrap comes with (`assets/Templates`).
//!
//! Each theme is a few pages of empty photo frames, captions, journal text and embellishments, made
//! only of the built-in gallery (`assets/Gallery`) and the open fonts beside it (`assets/Fonts`).
//! The same code always lays out the same pages, so the files can be made again: see
//! `tests/builtin_templates.rs`. This is a tool for the repo, not a part of the app.

use std::fs;
use std::io::Cursor;
use std::path::{Path, PathBuf};

use image::codecs::jpeg::JpegEncoder;
use image::imageops::{self, FilterType};
use openscrap::app::thumbnails::SIDE;
use openscrap::gallery::{open_picture, picture_size};
use openscrap::model::{
    ItemId, ItemKind, Mask, Page, Paper, Placement, Rgba, Size, TextAlign, TextItem,
};
use openscrap::page_render::{Gpu, Images, render_page, text_ink};
use openscrap::project::{Document, ObjectBody};
use openscrap::project_model::{LoadedPage, ProjectPages};
use openscrap::template::AuthorInfo;
use openscrap::template::export::{self, Choices};

/// Every page is this wide and high, in inches: the size the built-in backgrounds are made for.
pub const PAGE_SIDE: f64 = 12.0;
/// The page is drawn this many times bigger than its thumbnail first, as the app does.
const FINER: u32 = 4;

/// A theme: its name, what it is tagged with, and what lays out each of its pages.
pub struct StarterTheme {
    pub name: &'static str,
    pub tags: &'static str,
    pages: &'static [fn(&mut Sheet<'_>)],
}

/// Every theme openscrap comes with, beside the one empty page of Blank Scrapbook.
pub static THEMES: [StarterTheme; 3] = [
    StarterTheme {
        name: "Warm Craft",
        tags: "craft, kraft paper, family, autumn",
        pages: &[craft_opening, craft_pair, craft_cork_board, craft_big_story],
    },
    StarterTheme {
        name: "Everyday Bright",
        tags: "bright, everyday, children, birthday",
        pages: &[bright_opening, bright_pair, bright_grid, bright_circles],
    },
    StarterTheme {
        name: "Botanical Journal",
        tags: "botanical, garden, wedding, journal",
        pages: &[garden_opening, garden_pair, garden_wreath, garden_journal],
    },
];

impl StarterTheme {
    /// The theme's pages as a template keeps them. Pictures are named by their place in the gallery.
    pub fn document(&self, assets: &Path) -> Document {
        let kit = Kit::new(assets);
        let mut document = Document::new_blank("");
        document.pages.clear();
        let mut pages = ProjectPages::load(&document);
        for (at, lay_out) in self.pages.iter().enumerate() {
            let mut sheet = Sheet::new(&kit);
            lay_out(&mut sheet);
            pages.pages.push(LoadedPage::new(&format!("Page {}", at + 1), sheet.page));
        }
        let mut document = pages.save().expect("the pages can be saved");
        for (page, laid_out) in document.pages.iter_mut().zip(&pages.pages) {
            for (object, item) in page.objects.iter_mut().zip(laid_out.page.items()) {
                let ObjectBody::Picture(picture) = &mut object.body else { continue };
                let image = &mut picture.image;
                if !image.file.is_empty() {
                    let (width, height) = kit.size(&image.file);
                    image.transforms.source_width = Some(width);
                    image.transforms.source_height = Some(height);
                }
                // Saving a page does not write a new picture's shape yet.
                if let Some(shape) = &item.look.shape {
                    (image.apply_shape, image.shape_file) = (true, shape.source.clone());
                    let (width, height) = kit.size(&shape.source);
                    if let Some(place) = &mut image.shape_transforms {
                        (place.source_width, place.source_height) = (Some(width), Some(height));
                    }
                }
            }
        }
        export::prepare(&document, &self.choices())
    }

    /// The theme's file. It needs a GPU, for the thumbnails.
    pub fn build(&self, assets: &Path) -> Result<Vec<u8>, String> {
        let document = self.document(assets);
        let mut images = images(assets);
        let mut pictures = Vec::new();
        for page in &ProjectPages::load(&document).pages {
            let per_inch = f64::from(SIDE * FINER) / PAGE_SIDE;
            // A renderer of its own: one that drew other pages still holds their pictures, and leaves
            // out those of this page that no longer fit beside them.
            let mut gpu = Gpu::headless()?;
            let drawn = render_page(&mut gpu, &page.page, &mut images, per_inch)?;
            let small = imageops::resize(&drawn, SIDE, SIDE, FilterType::Triangle);
            let small = image::DynamicImage::ImageRgba8(small).into_rgb8();
            let mut jpeg = Cursor::new(Vec::new());
            let encoder = JpegEncoder::new_with_quality(&mut jpeg, 90);
            small.write_with_encoder(encoder).map_err(|e| e.to_string())?;
            pictures.push(jpeg.into_inner());
        }
        export::write(&document, &self.choices(), &|source| images.resolve(source), &pictures)
    }

    fn choices(&self) -> Choices {
        Choices {
            name: self.name.to_string(),
            tags: self.tags.to_string(),
            author: AuthorInfo {
                copyright: "CC0 1.0, public domain".to_string(),
                designer: "openscrap".to_string(),
                ..AuthorInfo::default()
            },
            ..Choices::default()
        }
    }
}

/// Write every theme into this content folder's `Templates`.
pub fn write_all(assets: &Path) -> Result<(), String> {
    let folder = assets.join("Templates");
    fs::create_dir_all(&folder).map_err(|e| e.to_string())?;
    for theme in &THEMES {
        let file = folder.join(format!("{}.sm2t", theme.name));
        fs::write(&file, theme.build(assets)?).map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// The built-in gallery's pictures and the fonts beside it.
fn images(assets: &Path) -> Images {
    let mut images = Images::new();
    images.add_root(assets.join("Gallery").join("Images"));
    images.add_root(assets.to_path_buf());
    images
}

/// What pages are laid out from.
struct Kit {
    images: Images,
}

impl Kit {
    fn new(assets: &Path) -> Kit {
        Kit { images: images(assets) }
    }

    fn file(&self, source: &str) -> PathBuf {
        self.images.resolve(source).unwrap_or_else(|| panic!("no {source} in the gallery"))
    }

    /// A picture's width and height, in pixels.
    fn size(&self, source: &str) -> (f64, f64) {
        let (width, height) = picture_size(&self.file(source)).expect("a gallery picture");
        (f64::from(width), f64::from(height))
    }

    /// The see-through middle of a frame, as shares of its width and height: left, top, right and
    /// bottom.
    fn window(&self, source: &str) -> [f64; 4] {
        let frame = open_picture(&self.file(source)).expect("a gallery picture").into_rgba8();
        let (width, height) = frame.dimensions();
        let (x, y) = (width / 2, height / 2);
        let open = |x: u32, y: u32| frame.get_pixel(x, y)[3] < 128;
        let across = |x: u32| f64::from(x) / f64::from(width);
        let down = |y: u32| f64::from(y) / f64::from(height);
        [
            across((0..x).rev().find(|x| !open(*x, y)).map_or(0, |x| x + 1)),
            down((0..y).rev().find(|y| !open(x, *y)).map_or(0, |y| y + 1)),
            across((x..width).find(|x| !open(*x, y)).unwrap_or(width)),
            down((y..height).find(|y| !open(x, *y)).unwrap_or(height)),
        ]
    }
}

/// A font a theme uses, and whether its captions are bold: only where the font has bold letters.
#[derive(Clone, Copy)]
struct Hand(&'static str, bool);

const AMATIC: Hand = Hand("Amatic SC", true);
const PATRICK: Hand = Hand("Patrick Hand", false);
const BUBBLEGUM: Hand = Hand("Bubblegum Sans", false);
const LATO: Hand = Hand("Lato", false);
const GREAT_VIBES: Hand = Hand("Great Vibes", false);
const CRIMSON: Hand = Hand("Crimson Text", false);

const COCOA: Rgba = ink(74, 47, 30);
const BRICK: Rgba = ink(158, 52, 44);
const NAVY: Rgba = ink(33, 50, 88);
const TEAL: Rgba = ink(24, 112, 112);
const CORAL: Rgba = ink(214, 74, 76);
const WHITE: Rgba = ink(255, 255, 255);
const FOREST: Rgba = ink(46, 78, 58);
const MOSS: Rgba = ink(84, 104, 78);

const fn ink(r: u8, g: u8, b: u8) -> Rgba {
    Rgba { r, g, b, a: 255 }
}

/// A box on the page, in inches: left, top, width and height.
type Area = [f64; 4];

/// The box this much bigger on every side.
fn wider([x, y, w, h]: Area, by: f64) -> Area {
    [x - by, y - by, w + 2.0 * by, h + 2.0 * by]
}

/// A page being laid out, bottom layer first. Places are inches, turns degrees clockwise.
struct Sheet<'k> {
    kit: &'k Kit,
    page: Page,
}

impl<'k> Sheet<'k> {
    fn new(kit: &'k Kit) -> Sheet<'k> {
        Sheet { kit, page: Page::new(Size::new(PAGE_SIDE, PAGE_SIDE)) }
    }

    fn background(&mut self, name: &str) {
        self.page.background = Paper::Image(format!("Backgrounds/{name}.jpg"));
    }

    /// Paper scraps side by side as the page's background.
    fn tiled_background(&mut self, name: &str) {
        self.page.background = Paper::Image(format!("Paper Scraps/{name}.jpg"));
        self.page.background_tiled = true;
    }

    fn put(&mut self, kind: ItemKind, [x, y, w, h]: Area, turn: f64) -> ItemId {
        self.page.add(kind, Placement::new(x, y, w, h).rotated(turn))
    }

    /// Give a picture the page's shadow, and cut it by this shape.
    fn finish(&mut self, id: ItemId, shadow: bool, shape: Option<&str>) {
        let mut look = self.page.get(id).expect("the item just added").look.clone();
        look.shadow.enabled = shadow;
        look.shape = shape.map(|name| Mask { source: format!("Shapes/{name}.png"), invert: false });
        self.page.set_look(id, look).expect("the item just added");
    }

    fn scrap(&mut self, name: &str, area: Area, turn: f64) {
        self.shaped_scrap(name, None, area, turn);
    }

    fn shaped_scrap(&mut self, name: &str, shape: Option<&str>, area: Area, turn: f64) {
        let paper = Paper::Image(format!("Paper Scraps/{name}.jpg"));
        let id = self.put(ItemKind::Paper { paper }, area, turn);
        self.finish(id, true, shape);
    }

    /// An empty photo frame.
    fn photo(&mut self, shape: Option<&str>, area: Area, turn: f64) {
        let id = self.put(ItemKind::Photo { source: String::new() }, area, turn);
        self.finish(id, false, shape);
    }

    /// An empty photo frame on a mat of these paper scraps, the lowest first, each this much wider
    /// than the photo on every side.
    fn matted(&mut self, mats: &[(&str, f64)], area: Area, turn: f64) {
        for (name, by) in mats {
            self.scrap(name, wider(area, *by), turn);
        }
        self.photo(None, area, turn);
    }

    /// An embellishment, this wide, with its middle here.
    fn sticker(&mut self, name: &str, (x, y): (f64, f64), width: f64, turn: f64) {
        let source = format!("Embellishments/{name}.png");
        let (across, down) = self.kit.size(&source);
        let height = rounded(width * down / across);
        let area = [x - width / 2.0, y - height / 2.0, width, height];
        let id = self.put(ItemKind::Embellishment { source }, area, turn);
        self.finish(id, true, None);
    }

    /// An empty photo frame behind the window of this frame, which is this wide.
    fn framed(
        &mut self,
        name: &str,
        shape: Option<&str>,
        middle: (f64, f64),
        width: f64,
        turn: f64,
    ) {
        let source = format!("Embellishments/{name}.png");
        let (across, down) = self.kit.size(&source);
        let height = width * down / across;
        let [left, top, right, bottom] = self.kit.window(&source);
        // The photo goes a little way under the frame.
        const UNDER: f64 = 0.06;
        let w = (right - left) * width + 2.0 * UNDER;
        let h = (bottom - top) * height + 2.0 * UNDER;
        // From the frame's middle to the window's, turned with it.
        let dx = ((left + right) / 2.0 - 0.5) * width;
        let dy = ((top + bottom) / 2.0 - 0.5) * height;
        let (sin, cos) = turn.to_radians().sin_cos();
        let (x, y) = (middle.0 + dx * cos - dy * sin, middle.1 + dx * sin + dy * cos);
        let area = [x - w / 2.0, y - h / 2.0, w, h].map(rounded);
        self.photo(shape, area, turn);
        self.sticker(name, middle, width, turn);
    }

    /// A caption, this wide, with its middle here. Its height keeps the letters' own shape.
    fn caption(
        &mut self,
        text: &str,
        hand: Hand,
        colour: Rgba,
        (x, y): (f64, f64),
        width: f64,
        turn: f64,
    ) {
        let mut caption = TextItem::caption(text);
        (caption.font, caption.style.bold) = (hand.0.to_string(), hand.1);
        caption.colour = colour;
        // The box is filled by the letters, and by the bar as high and low as letters go.
        let ink = |text: &str| {
            let mut line = TextItem::new(text, hand.0, 72.0);
            line.style.bold = hand.1;
            let room = Placement::new(0.0, 0.0, 200.0, 20.0);
            text_ink(&room, &line, &self.kit.images).expect("the text has letters")
        };
        let ([(left, _), (right, _)], [(_, top), (_, bottom)]) =
            (ink(text), ink(&format!("{text}|y")));
        let height = rounded(width * (bottom - top) / (right - left));
        let area = [x - width / 2.0, y - height / 2.0, width, height];
        self.put(ItemKind::Text(caption), area, turn);
    }

    /// Journal text, for the person to write their own over.
    fn words(
        &mut self,
        text: &str,
        (hand, points, colour): (Hand, f64, Rgba),
        align: TextAlign,
        area: Area,
        turn: f64,
    ) {
        let mut words = TextItem::new(text, hand.0, points);
        (words.colour, words.style.align) = (colour, align);
        (words.style.bold, words.style.line_spacing) = (hand.1, 1.3);
        self.put(ItemKind::Text(words), area, turn);
    }
}

/// To a thousandth of an inch, so that every system lays out the same numbers.
fn rounded(inches: f64) -> f64 {
    (inches * 1000.0).round() / 1000.0
}

const STORY: &str = "Write your story here: who was there, what you did, and what you never want \
                     to forget.";

// ---------------------------------------------------------------- Warm Craft

/// One big photo on plaid, with the title on a label.
fn craft_opening(s: &mut Sheet<'_>) {
    s.background("Linen & Kraft/Stitched Kraft");
    s.shaped_scrap("Plaid/Autumn Plaid", Some("Frames/Torn Edges"), [0.0, 5.6, 12.0, 3.9], 0.0);
    s.matted(
        &[("Kraft/Dark Kraft", 0.42), ("Kraft/White Kraft", 0.25)],
        [2.2, 1.7, 7.6, 5.7],
        -1.5,
    );
    s.sticker("Tape & Fasteners/Masking Tape", (2.2, 1.6), 2.4, -42.0);
    s.sticker("Tape & Fasteners/Masking Tape", (9.75, 1.4), 2.4, 40.0);
    s.sticker("Ribbons & Tags/Stitched Label", (6.0, 9.2), 6.2, 0.0);
    s.caption("Our Story", AMATIC, BRICK, (6.0, 9.0), 3.5, 0.0);
    s.words(
        "names and dates",
        (PATRICK, 18.0, COCOA),
        TextAlign::Centre,
        [3.6, 9.85, 4.8, 0.5],
        0.0,
    );
    s.sticker("Botanicals & Frames/Autumn Leaf", (1.9, 8.9), 2.2, -18.0);
    s.sticker("Botanicals & Frames/Autumn Leaf", (10.2, 9.5), 1.7, 28.0);
}

/// Two photos, one above the other, beside a tag to write on.
fn craft_pair(s: &mut Sheet<'_>) {
    s.background("Linen & Kraft/Stitched Kraft");
    s.scrap("Gingham/Red Gingham", [1.0, 0.9, 4.2, 10.2], 0.0);
    s.matted(&[("Kraft/White Kraft", 0.2)], [1.6, 1.5, 5.4, 4.05], -2.0);
    s.matted(&[("Kraft/White Kraft", 0.2)], [1.9, 6.35, 5.4, 4.05], 2.0);
    s.sticker("Tape & Fasteners/Button Blue", (1.6, 5.95), 0.8, 12.0);
    s.caption("Good Times", AMATIC, COCOA, (9.2, 1.95), 3.1, 0.0);
    s.sticker("Hearts & Stickers/Heart Red Felt", (9.2, 3.35), 1.15, 8.0);
    s.shaped_scrap("Kraft/White Kraft", Some("Frames/Deckled Edge"), [7.75, 4.3, 3.0, 5.4], 1.0);
    s.words(STORY, (PATRICK, 19.0, COCOA), TextAlign::Left, [8.1, 4.85, 2.35, 4.3], 1.0);
    s.sticker("Tape & Fasteners/Masking Tape", (9.3, 4.3), 1.7, -3.0);
    s.sticker("Botanicals & Frames/Autumn Leaf", (10.0, 9.75), 1.6, 20.0);
}

/// Instant photos pinned to a cork board.
fn craft_cork_board(s: &mut Sheet<'_>) {
    s.tiled_background("Cork/Natural Cork");
    for (middle, turn) in
        [((3.3, 4.5), -5.0), ((8.7, 4.4), 4.0), ((3.5, 9.1), 3.0), ((8.6, 9.1), -4.0)]
    {
        s.framed("Botanicals & Frames/Frame Instant Photo", None, middle, 3.6, turn);
        let pin = (middle.0 + 0.12, middle.1 - 2.05);
        s.sticker("Tape & Fasteners/Pushpin Red", pin, 0.62, 0.0);
    }
    s.shaped_scrap("Kraft/White Kraft", Some("Frames/Torn Strip"), [2.5, 0.35, 7.0, 1.75], -1.0);
    s.caption("Snapshots", AMATIC, BRICK, (6.0, 1.2), 3.4, -1.0);
    s.sticker("Ribbons & Tags/Gift Tag Kraft", (6.05, 6.8), 1.35, 8.0);
    s.words("place\n& date", (PATRICK, 15.0, COCOA), TextAlign::Centre, [5.5, 7.05, 1.0, 0.8], 8.0);
}

/// One wide photo in a wooden frame, over a long story.
fn craft_big_story(s: &mut Sheet<'_>) {
    s.background("Linen & Kraft/Stitched Kraft");
    s.scrap("Plaid/Autumn Plaid", [0.9, 1.3, 10.2, 4.6], 0.0);
    s.framed("Botanicals & Frames/Frame Wood", None, (6.0, 4.0), 8.2, 0.0);
    s.shaped_scrap("Kraft/White Kraft", Some("Frames/Deckled Edge"), [1.6, 7.7, 8.8, 3.3], 0.0);
    s.caption("Together Is Our Favorite Place", AMATIC, BRICK, (6.0, 8.5), 6.6, 0.0);
    s.words(STORY, (PATRICK, 20.0, COCOA), TextAlign::Centre, [2.4, 9.2, 7.2, 1.4], 0.0);
    s.sticker("Ribbons & Tags/Bow Red", (6.0, 0.95), 1.9, 0.0);
    s.sticker("Tape & Fasteners/Button Blue", (1.75, 7.8), 0.75, 0.0);
    s.sticker("Tape & Fasteners/Button Blue", (10.25, 7.8), 0.75, 40.0);
}

// ---------------------------------------------------------------- Everyday Bright

/// One big photo in the clouds, under bunting.
fn bright_opening(s: &mut Sheet<'_>) {
    s.background("Soft Pastels/Sky Clouds");
    s.scrap("Construction Paper/Teal", [0.0, 8.9, 12.0, 3.1], 0.0);
    s.scrap("Stripes/Sherbet Stripe", [0.0, 8.7, 12.0, 0.5], 0.0);
    s.matted(
        &[("Construction Paper/School Yellow", 0.4), ("Kraft/White Kraft", 0.22)],
        [2.35, 2.9, 7.3, 5.475],
        2.0,
    );
    s.sticker("Ribbons & Tags/Bunting", (6.0, 1.35), 11.6, 0.0);
    s.caption("Hello, Sunshine!", BUBBLEGUM, WHITE, (6.0, 10.3), 7.0, 0.0);
    s.words(
        "add your names and the date",
        (LATO, 16.0, WHITE),
        TextAlign::Centre,
        [2.5, 11.15, 7.0, 0.45],
        0.0,
    );
    s.sticker("Hearts & Stickers/Sticker Sun", (1.75, 7.9), 2.6, -10.0);
    s.sticker("Hearts & Stickers/Balloons", (10.55, 7.0), 2.0, 6.0);
}

/// Two photos and a speech bubble.
fn bright_pair(s: &mut Sheet<'_>) {
    s.background("Soft Pastels/Mint Dots");
    s.scrap("Polka Dots/Mixed Dots", [0.7, 0.7, 10.6, 4.4], 0.0);
    s.sticker("Tape & Fasteners/Washi Tape Stripes", (6.0, 11.4), 11.8, 0.0);
    s.matted(&[("Kraft/White Kraft", 0.22)], [1.3, 1.4, 4.5, 6.0], -3.0);
    s.matted(&[("Construction Paper/Teal", 0.22)], [6.4, 3.0, 4.5, 3.375], 3.0);
    s.sticker("Tape & Fasteners/Washi Tape Dots", (3.4, 1.25), 1.9, -6.0);
    s.sticker("Tape & Fasteners/Washi Tape Dots", (8.75, 2.8), 1.9, 5.0);
    s.caption("Best Day Ever", BUBBLEGUM, CORAL, (8.5, 8.0), 4.9, 0.0);
    s.words(STORY, (LATO, 16.0, NAVY), TextAlign::Left, [6.2, 8.85, 4.7, 2.1], 0.0);
    s.sticker("Hearts & Stickers/Speech Bubble", (3.6, 9.4), 4.0, 0.0);
    s.caption("ha ha!", BUBBLEGUM, TEAL, (3.6, 9.05), 1.8, -4.0);
    s.sticker("Hearts & Stickers/Star Scatter", (9.9, 1.6), 2.0, 0.0);
}

/// Four photos the same size, on paper of four colours.
fn bright_grid(s: &mut Sheet<'_>) {
    s.tiled_background("Kraft/White Kraft");
    let papers = [
        ("Construction Paper/School Yellow", 0.6, 2.4),
        ("Construction Paper/Teal", 6.1, 2.4),
        ("Stripes/Sherbet Stripe", 0.6, 6.95),
        ("Polka Dots/Mixed Dots", 6.1, 6.95),
    ];
    for (paper, x, y) in papers {
        s.scrap(paper, [x, y, 5.3, 4.35], 0.0);
        s.photo(None, [x + 0.35, y + 0.35, 4.6, 3.65], 0.0);
    }
    s.sticker("Hearts & Stickers/Sticker Camera", (1.7, 1.25), 1.8, -8.0);
    s.caption("Little Moments", BUBBLEGUM, TEAL, (6.2, 1.05), 5.6, 0.0);
    s.words(
        "a week, a month or a whole year",
        (LATO, 15.0, NAVY),
        TextAlign::Centre,
        [3.2, 1.72, 6.0, 0.4],
        0.0,
    );
    s.sticker("Hearts & Stickers/Star Scatter", (10.4, 1.25), 1.9, 8.0);
    s.sticker("Hearts & Stickers/Heart Trio", (6.0, 6.85), 2.2, 0.0);
}

/// Three round photos under a rainbow.
fn bright_circles(s: &mut Sheet<'_>) {
    s.background("Soft Pastels/Sky Clouds");
    let photos = [
        ("Construction Paper/School Yellow", 4.1, 4.2, 6.2),
        ("Construction Paper/Teal", 9.1, 6.3, 4.4),
        ("Polka Dots/Mixed Dots", 5.8, 9.1, 3.8),
    ];
    for (paper, x, y, across) in photos {
        let area = [x - across / 2.0, y - across / 2.0, across, across];
        s.shaped_scrap(paper, Some("Frames/Scalloped Square"), wider(area, 0.35), 0.0);
        s.photo(Some("Basic/Circle"), area, 0.0);
    }
    s.sticker("Hearts & Stickers/Sticker Rainbow", (9.3, 2.0), 4.2, 6.0);
    s.sticker("Hearts & Stickers/Sticker Cloud", (1.8, 8.3), 2.3, -5.0);
    s.shaped_scrap("Kraft/White Kraft", Some("Basic/Rounded Rectangle"), [8.0, 9.0, 3.5, 2.4], 0.0);
    s.caption("Play All Day", BUBBLEGUM, CORAL, (9.75, 9.6), 2.9, 0.0);
    s.words(
        "What made everyone laugh?",
        (LATO, 14.0, NAVY),
        TextAlign::Centre,
        [8.3, 10.2, 2.9, 0.9],
        0.0,
    );
    s.sticker("Hearts & Stickers/Star Yellow Felt", (2.2, 10.4), 1.7, 12.0);
}

// ---------------------------------------------------------------- Botanical Journal

/// A portrait in a gold frame, below eucalyptus.
fn garden_opening(s: &mut Sheet<'_>) {
    s.background("Botanical & Seasonal/Eucalyptus Garland");
    s.shaped_scrap(
        "Watercolor/Sage Mist",
        Some("Frames/Brush Strokes"),
        [0.8, 3.6, 10.4, 4.6],
        0.0,
    );
    s.framed("Botanicals & Frames/Frame Gold Oval", Some("Basic/Oval Tall"), (6.0, 5.4), 5.2, 0.0);
    s.sticker("Botanicals & Frames/Leaf Sprig", (2.75, 7.4), 1.7, -30.0);
    s.sticker("Botanicals & Frames/Leaf Sprig", (9.25, 7.4), 1.7, 30.0);
    s.sticker("Botanicals & Frames/Daisy", (3.75, 8.0), 1.35, 0.0);
    s.sticker("Botanicals & Frames/Daisy", (8.25, 8.0), 1.35, 25.0);
    s.caption("In Full Bloom", GREAT_VIBES, FOREST, (6.0, 9.95), 6.4, 0.0);
    s.words(
        "names, a place and a date",
        (CRIMSON, 18.0, MOSS),
        TextAlign::Centre,
        [3.0, 10.95, 6.0, 0.5],
        0.0,
    );
}

/// Two photos between ferns, with a few lines beside each.
fn garden_pair(s: &mut Sheet<'_>) {
    s.background("Botanical & Seasonal/Fern Corners");
    s.shaped_scrap("Kraft/White Kraft", Some("Frames/Deckled Edge"), [7.2, 3.3, 4.3, 3.0], 0.0);
    s.matted(&[("Linen/Flax Linen", 0.35), ("Kraft/White Kraft", 0.18)], [1.1, 1.2, 5.6, 4.2], 0.0);
    s.matted(&[("Linen/Flax Linen", 0.35), ("Kraft/White Kraft", 0.18)], [5.3, 6.6, 5.6, 4.2], 0.0);
    s.sticker("Tape & Fasteners/Photo Corner Kraft", (1.4, 1.5), 1.0, 0.0);
    s.sticker("Tape & Fasteners/Photo Corner Kraft", (6.4, 5.1), 1.0, 180.0);
    s.sticker("Tape & Fasteners/Photo Corner Kraft", (5.6, 6.9), 1.0, 0.0);
    s.sticker("Tape & Fasteners/Photo Corner Kraft", (10.6, 10.5), 1.0, 180.0);
    s.caption("Garden Days", GREAT_VIBES, FOREST, (9.35, 4.25), 3.3, 0.0);
    s.words(
        "What was growing, and who was there to see it?",
        (CRIMSON, 17.0, FOREST),
        TextAlign::Left,
        [7.75, 4.95, 3.3, 1.0],
        0.0,
    );
    s.sticker("Botanicals & Frames/Tulip", (1.9, 7.85), 1.15, -8.0);
    s.sticker("Botanicals & Frames/Tulip", (3.0, 8.0), 1.05, 7.0);
}

/// A round photo inside a wreath.
fn garden_wreath(s: &mut Sheet<'_>) {
    s.tiled_background("Kraft/White Kraft");
    s.shaped_scrap("Watercolor/Sage Mist", Some("Frames/Torn Edges"), [0.4, 0.4, 11.2, 11.2], 0.0);
    s.shaped_scrap("Kraft/White Kraft", Some("Frames/Deckled Edge"), [1.0, 1.0, 10.0, 10.0], 0.0);
    s.photo(Some("Basic/Circle"), [3.35, 2.05, 5.3, 5.3], 0.0);
    s.sticker("Botanicals & Frames/Wreath", (6.0, 4.7), 6.9, 0.0);
    s.caption("Forever & Always", GREAT_VIBES, FOREST, (6.0, 9.0), 6.4, 0.0);
    s.words(
        "a few words to remember this day by",
        (CRIMSON, 18.0, MOSS),
        TextAlign::Centre,
        [2.5, 9.95, 7.0, 0.5],
        0.0,
    );
}

/// A journal page with three small photos.
fn garden_journal(s: &mut Sheet<'_>) {
    s.background("Botanical & Seasonal/Fern Corners");
    s.scrap("Watercolor/Sage Mist", [1.0, 0.9, 3.9, 10.2], 0.0);
    for (at, y) in [1.35, 4.6, 7.85].into_iter().enumerate() {
        let turn = [-1.5, 1.5, -1.0][at];
        s.matted(&[("Kraft/White Kraft", 0.15)], [1.25, y, 3.75, 2.8], turn);
    }
    s.shaped_scrap("Kraft/White Kraft", Some("Frames/Deckled Edge"), [5.5, 2.3, 5.5, 8.4], 0.0);
    s.caption("Field Notes", GREAT_VIBES, FOREST, (8.25, 3.5), 3.8, 0.0);
    s.words(
        "Date and weather\n\nWhere we walked\n\nWhat we found along the way\n\nWhat to come back \
         for next year",
        (CRIMSON, 19.0, FOREST),
        TextAlign::Left,
        [6.15, 4.6, 4.2, 4.2],
        0.0,
    );
    s.sticker("Tape & Fasteners/Clear Tape", (8.25, 2.35), 1.9, 2.0);
    s.sticker("Botanicals & Frames/Eucalyptus", (9.9, 9.2), 1.35, 28.0);
    s.sticker("Botanicals & Frames/Daisy", (9.35, 10.15), 1.1, 0.0);
}
