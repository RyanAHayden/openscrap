//! Letters as the original draws them: each character's outline from a font made 100 pixels high,
//! not hinted, its advance rounded up to a whole pixel, neighbours moved together by the font's
//! own kerning table. Text is laid out in those pixels and scaled to its size after
//! (`research/text-look.md`).
//!
//! A font with no bold or italic face is made bold or slanted as the original's Windows (Wine)
//! does: outlines thickened by a 24th of the em, or leant a quarter to the right.

use std::collections::HashMap;
use std::rc::Rc;

use parley::fontique::{FontStyle, FontWeight, FontWidth, GenericFamily};
use parley::{Alignment, PositionedLayoutItem};
use skrifa::instance::{LocationRef, Size};
use skrifa::outline::{DrawSettings, OutlinePen};
use skrifa::raw::TableProvider;
use skrifa::{FontRef, GlyphId, MetadataProvider};
use vello::kurbo::{Affine, BezPath, PathEl, Point};
use vello::peniko::Blob;

use super::fonts::TextLayouts;
use crate::model::TextItem;

/// The height, in pixels, letters are made at.
pub(super) const EM: f64 = 100.0;

/// The families an empty font name, or one not on this machine, stands for (see
/// [`crate::text_metrics`]).
const DEFAULT_FAMILIES: [&str; 2] = ["Arial", "Liberation Sans"];
/// Where Wine finds a letter that the text's own font lacks.
const FALLBACK_FAMILIES: [&str; 2] = ["Tahoma", "DejaVu Sans"];

/// One character's shape, in pixels at [`EM`]: y grows downwards, the baseline is 0.
#[derive(Debug)]
pub(super) struct Letter {
    pub character: char,
    pub path: BezPath,
    pub advance: f64,
    /// The smallest whole-pixel box round all its outline points: left, top, right, bottom. All
    /// 0 for a letter with no outline.
    pub bounds: [f64; 4],
    /// Its glyph in the text's own font, to look kerning up.
    glyph: Option<u16>,
}

/// A line through or under letters, in pixels at [`EM`]: how far its top is above the baseline
/// (below when negative), and its thickness.
#[derive(Debug, Clone, Copy)]
pub(super) struct Rule {
    pub above: f64,
    pub thickness: f64,
}

/// A font as text asks for it, its letters made as they are needed.
#[derive(Debug)]
pub(super) struct LetterFont {
    face: Option<Face>,
    fallback: Option<Face>,
    kerning: HashMap<(u16, u16), f64>,
    pub underline: Rule,
    pub strikethrough: Rule,
    /// The typographic ascender.
    pub ascent: f64,
    letters: HashMap<char, Rc<Letter>>,
}

#[derive(Debug, Clone)]
struct Face {
    blob: Blob<u8>,
    index: u32,
    embolden: bool,
    slant: bool,
}

/// The fonts made so far, by family, bold and italic.
pub(super) type LetterFonts = HashMap<(String, bool, bool), LetterFont>;

/// A text's letters, and what its font says about lines of them.
#[derive(Debug, Clone)]
pub(super) struct Letters {
    pub letters: Vec<Rc<Letter>>,
    /// How far each letter moves towards the one before it (0 for the first).
    pub kerning: Vec<f64>,
    /// What `Character spacing` adds after every letter but the last of a line.
    pub gap: f64,
    /// From the top of the highest letter to the bottom of the lowest, `|y` counted in.
    pub height: f64,
    /// How far the lowest of those reaches below the baseline.
    pub below: f64,
    pub cap_height: f64,
    pub ascent: f64,
    pub underline: Rule,
    pub strikethrough: Rule,
}

impl Letters {
    /// How far the letter at `i` moves the next one on, with `last` ending the line.
    pub fn step(&self, i: usize, last: bool) -> f64 {
        let advance = self.letters[i].advance;
        match (last, self.gap < -advance) {
            (true, _) => advance,
            (false, true) => 0.0,
            (false, false) => advance + self.gap,
        }
    }

    /// How far a line starting with the letter at `i` is moved right, so its ink starts at 0.
    pub fn indent(&self, i: usize) -> f64 {
        (-self.letters[i].bounds[0]).max(0.0)
    }

    /// How wide these letters are as one line, to the end of the last one's ink. A gap that pulls
    /// letters together counts as none with `tight` off, as when lines are broken.
    pub fn width(&self, line: std::ops::Range<usize>, tight: bool) -> f64 {
        let Some(last) = line.end.checked_sub(1).filter(|last| *last >= line.start) else {
            return 0.0;
        };
        let mut width = self.indent(line.start);
        for i in line.clone() {
            if i > line.start {
                width += self.kerning[i];
            }
            let letter = &self.letters[i];
            width += if i == last {
                letter.advance.max(letter.bounds[2])
            } else if tight || self.gap > 0.0 {
                self.step(i, false)
            } else {
                letter.advance
            };
        }
        width
    }
}

impl TextLayouts {
    /// The letters of a text in its own font, bold and italic as its style says.
    pub(super) fn letters(&mut self, item: &TextItem) -> Letters {
        let key = (item.font.clone(), item.style.bold, item.style.italic);
        let mut font = match self.letter_fonts.remove(&key) {
            Some(font) => font,
            None => self.letter_font(&item.font, key.1, key.2),
        };
        let letters: Vec<Rc<Letter>> =
            item.text.chars().map(|c| self.letter(&mut font, c)).collect();
        let kerning = std::iter::once(0.0)
            .chain(letters.windows(2).map(|pair| match (pair[0].glyph, pair[1].glyph) {
                (Some(a), Some(b)) => font.kerning.get(&(a, b)).copied().unwrap_or(0.0),
                _ => 0.0,
            }))
            .collect();
        let space = self.letter(&mut font, ' ').advance;
        let space = if space > 0.0 { space } else { self.letter(&mut font, 'm').advance };
        let (mut top, mut bottom) = (0.0_f64, 0.0_f64);
        let sample = ['|', 'y'].map(|c| self.letter(&mut font, c));
        for letter in letters.iter().chain(&sample) {
            top = top.min(letter.bounds[1]);
            bottom = bottom.max(letter.bounds[3]);
        }
        let h = self.letter(&mut font, 'H').bounds;
        let made = Letters {
            letters,
            kerning,
            gap: (item.style.character_spacing - 1.0) * space,
            height: bottom - top,
            below: bottom,
            cap_height: h[3] - h[1],
            ascent: font.ascent,
            underline: font.underline,
            strikethrough: font.strikethrough,
        };
        self.letter_fonts.insert(key, font);
        made
    }

    fn letter(&mut self, font: &mut LetterFont, character: char) -> Rc<Letter> {
        if let Some(letter) = font.letters.get(&character) {
            return letter.clone();
        }
        // A line break has no shape and takes no room.
        let made = if character == '\n' || character == '\r' {
            Letter { character, path: BezPath::new(), advance: 0.0, bounds: [0.0; 4], glyph: None }
        } else {
            let own = font.face.as_ref().and_then(|f| Some((f, f.glyph(character)?, true)));
            let fallback = || {
                let face = font.fallback.as_ref()?;
                Some((face, face.glyph(character)?, false))
            };
            match own.or_else(fallback) {
                Some((face, glyph, own)) => face.letter(character, glyph, own),
                None => self
                    .letter_from_any_font(character)
                    .or_else(|| {
                        let face = font.face.as_ref()?;
                        Some(face.letter(character, GlyphId::NOTDEF, false))
                    })
                    .unwrap_or_else(|| Letter {
                        character,
                        path: BezPath::new(),
                        advance: 0.0,
                        bounds: [0.0; 4],
                        glyph: None,
                    }),
            }
        };
        let made = Rc::new(made);
        font.letters.insert(character, made.clone());
        made
    }

    /// The character from whichever font on this machine has it.
    fn letter_from_any_font(&mut self, character: char) -> Option<Letter> {
        let mut text = [0; 4];
        let text = character.encode_utf8(&mut text);
        let layout = self.layout(text, "", 10.0, false, None, None, Alignment::Start);
        let line = layout.lines().next()?;
        let run = line.items().find_map(|item| match item {
            PositionedLayoutItem::GlyphRun(run) => Some(run),
            _ => None,
        })?;
        let glyph = run.glyphs().next().filter(|g| g.id != 0)?;
        let font = run.run().font();
        let face =
            Face { blob: font.data.clone(), index: font.index, embolden: false, slant: false };
        Some(face.letter(character, GlyphId::new(glyph.id), false))
    }

    fn letter_font(&mut self, name: &str, bold: bool, italic: bool) -> LetterFont {
        let names = name.split(',').map(str::trim).filter(|n| !n.is_empty());
        let names: Vec<&str> = names.collect();
        let tahoma = || {
            let blob = crate::text_metrics::wine_tahoma(bold)?;
            Some(Face { blob, index: 0, embolden: false, slant: italic })
        };
        let own = self
            .face(&names, bold, italic)
            .or_else(|| names.iter().any(|n| n.eq_ignore_ascii_case("Tahoma")).then(tahoma)?);
        let face = own.or_else(|| self.face(&DEFAULT_FAMILIES, bold, italic)).or_else(|| {
            let collection = &mut self.fonts.collection;
            let family = collection.generic_families(GenericFamily::SansSerif).next()?;
            let name = collection.family_name(family)?.to_string();
            self.face(&[&name], bold, italic)
        });
        let fallback = self.face(&FALLBACK_FAMILIES, bold, italic).or_else(tahoma);
        let mut font = LetterFont {
            face,
            fallback,
            kerning: HashMap::new(),
            underline: Rule { above: -11.0, thickness: 7.0 },
            strikethrough: Rule { above: 26.0, thickness: 5.0 },
            ascent: 0.0,
            letters: HashMap::new(),
        };
        let face = font.face.clone();
        if let Some(face) = face.as_ref().and_then(Face::font) {
            font.read_tables(&face);
        }
        font
    }

    /// The first of these families on this machine, in its nearest face.
    fn face(&mut self, names: &[&str], bold: bool, italic: bool) -> Option<Face> {
        let family = names.iter().find_map(|n| self.fonts.collection.family_by_name(n))?;
        let weight = if bold { FontWeight::BOLD } else { FontWeight::NORMAL };
        let style = if italic { FontStyle::Italic } else { FontStyle::Normal };
        let info = family.match_font(FontWidth::NORMAL, style, weight, false)?.clone();
        let blob = info.load(Some(&mut self.fonts.source_cache))?;
        Some(Face {
            blob,
            index: info.index(),
            // Wine thickens a face lighter than 550 asked for bold.
            embolden: bold && info.weight().value() <= 550.0,
            slant: italic && info.style() == FontStyle::Normal,
        })
    }
}

impl LetterFont {
    /// The kerning and the lines' places, in whole pixels as Windows gives them.
    fn read_tables(&mut self, font: &FontRef) {
        let units = font.head().map_or(1000.0, |h| f64::from(h.units_per_em().max(1)));
        let pixels = |v: f64| (v * EM / units).round();
        if let Ok(post) = font.post() {
            self.underline = Rule {
                above: pixels(f64::from(post.underline_position().to_i16())),
                thickness: pixels(f64::from(post.underline_thickness().to_i16())),
            };
        }
        if let Ok(os2) = font.os2() {
            self.strikethrough = Rule {
                above: pixels(f64::from(os2.y_strikeout_position())),
                thickness: pixels(f64::from(os2.y_strikeout_size())),
            };
            self.ascent = pixels(f64::from(os2.s_typo_ascender()));
        }
        let table = font.table_data(skrifa::Tag::new(b"kern"));
        for (pair, units) in table.map(|t| kerning_pairs(t.as_bytes())).unwrap_or_default() {
            self.kerning.insert(pair, pixels(units));
        }
    }
}

/// The pairs of an old-style `kern` table's plain lists (format 0), in font units.
fn kerning_pairs(table: &[u8]) -> Vec<((u16, u16), f64)> {
    let u16_at = |at: usize| Some(u16::from_be_bytes(table.get(at..at + 2)?.try_into().ok()?));
    let mut out = Vec::new();
    let (Some(0), Some(count)) = (u16_at(0), u16_at(2)) else { return out };
    let mut at = 4;
    for _ in 0..count {
        let (Some(length), Some(coverage)) = (u16_at(at + 2), u16_at(at + 4)) else { break };
        // Horizontal kerning, not minimums nor across the line.
        if coverage & 0xff07 == 1 {
            let pairs = u16_at(at + 6).unwrap_or(0);
            for pair in 0..usize::from(pairs) {
                let entry = at + 14 + pair * 6;
                let (Some(a), Some(b), Some(by)) =
                    (u16_at(entry), u16_at(entry + 2), u16_at(entry + 4))
                else {
                    break;
                };
                out.push(((a, b), f64::from(by.cast_signed())));
            }
        }
        at += usize::from(length).max(6);
    }
    out
}

impl Face {
    fn font(&self) -> Option<FontRef<'_>> {
        FontRef::from_index(self.blob.data(), self.index).ok()
    }

    fn glyph(&self, character: char) -> Option<GlyphId> {
        let font = self.font()?;
        let map = font.charmap();
        // A symbol font keeps its characters in the private area.
        map.map(character).or_else(|| {
            let code = u32::from(character);
            (code < 0x100).then(|| map.map(0xf000 + code))?
        })
    }

    fn letter(&self, character: char, glyph: GlyphId, own: bool) -> Letter {
        let mut pen = Pen(BezPath::new());
        let mut advance = 0.0;
        let size = Size::new(EM as f32);
        if let Some(font) = self.font() {
            let metrics = font.glyph_metrics(size, LocationRef::default());
            advance = to_64ths(f64::from(metrics.advance_width(glyph).unwrap_or(0.0)));
            if let Some(outline) = font.outline_glyphs().get(glyph) {
                let settings = DrawSettings::unhinted(size, LocationRef::default());
                let _ = outline.draw(settings, &mut pen);
            }
        }
        let mut path = pen.0;
        if self.embolden {
            path = emboldened(&path, to_64ths(EM / 24.0));
            advance += 1.0;
        }
        // Slanted, and turned over: a font's y grows upwards.
        let lean = if self.slant { 0.25 } else { 0.0 };
        path.apply_affine(Affine::new([1.0, 0.0, lean, -1.0, 0.0, 0.0]));
        let bounds = whole_pixel_box(&path);
        let glyph = own.then(|| u16::try_from(glyph.to_u32()).ok()).flatten();
        Letter { character, path, advance: advance.ceil(), bounds, glyph }
    }
}

/// A length in pixels as Wine gives it: in 64ths of a pixel.
fn to_64ths(v: f64) -> f64 {
    (v * 64.0).round() / 64.0
}

/// A glyph's outline as a path, its points in 64ths of a pixel.
struct Pen(BezPath);

impl Pen {
    fn at(x: f32, y: f32) -> Point {
        Point::new(to_64ths(f64::from(x)), to_64ths(f64::from(y)))
    }
}

impl OutlinePen for Pen {
    fn move_to(&mut self, x: f32, y: f32) {
        self.0.move_to(Pen::at(x, y));
    }
    fn line_to(&mut self, x: f32, y: f32) {
        self.0.line_to(Pen::at(x, y));
    }
    fn quad_to(&mut self, cx: f32, cy: f32, x: f32, y: f32) {
        self.0.quad_to(Pen::at(cx, cy), Pen::at(x, y));
    }
    fn curve_to(&mut self, ax: f32, ay: f32, bx: f32, by: f32, x: f32, y: f32) {
        self.0.curve_to(Pen::at(ax, ay), Pen::at(bx, by), Pen::at(x, y));
    }
    fn close(&mut self) {
        self.0.close_path();
    }
}

/// The points of one piece of a path, control points too.
pub(super) fn piece_points(el: PathEl) -> Vec<Point> {
    match el {
        PathEl::MoveTo(p) | PathEl::LineTo(p) => vec![p],
        PathEl::QuadTo(a, p) => vec![a, p],
        PathEl::CurveTo(a, b, p) => vec![a, b, p],
        PathEl::ClosePath => Vec::new(),
    }
}

fn whole_pixel_box(path: &BezPath) -> [f64; 4] {
    let points: Vec<Point> = path.iter().flat_map(piece_points).collect();
    let Some(first) = points.first() else { return [0.0; 4] };
    let (mut low, mut high) = (*first, *first);
    for p in &points {
        low = Point::new(low.x.min(p.x), low.y.min(p.y));
        high = Point::new(high.x.max(p.x), high.y.max(p.y));
    }
    [low.x.floor(), low.y.floor(), high.x.ceil(), high.y.ceil()]
}

/// An outline (y upwards) made thicker by `strength`: each point moves out along the middle of
/// its two sides, and the whole goes right and up, so the letter's left and bottom stay put.
fn emboldened(path: &BezPath, strength: f64) -> BezPath {
    let half = strength / 2.0;
    // Each closed line of points, with where each point is in the path's elements.
    let mut contours: Vec<Vec<Point>> = Vec::new();
    for el in path.iter() {
        match (el, contours.last_mut()) {
            (PathEl::MoveTo(p), _) => contours.push(vec![p]),
            (el, Some(points)) => points.extend(piece_points(el)),
            _ => {}
        }
    }
    let area: f64 = contours.iter().map(|points| twice_area(points)).sum();
    // Which side of its line a filled shape lies on: fonts of both kinds exist.
    let side = if area > 0.0 { 1.0 } else { -1.0 };
    let mut moved = contours.iter().flat_map(|points| {
        // The start point given again at the end is one point.
        let closed = points.len() > 1 && points.first() == points.last();
        let ring = &points[..points.len() - usize::from(closed)];
        let mut out: Vec<Point> = (0..ring.len()).map(|i| moved_out(ring, i, half, side)).collect();
        if closed {
            out.extend(out.first().copied());
        }
        out
    });
    let mut next = |old: Point| moved.next().unwrap_or(old);
    let elements = path.elements().iter().map(|el| match *el {
        PathEl::MoveTo(p) => PathEl::MoveTo(next(p)),
        PathEl::LineTo(p) => PathEl::LineTo(next(p)),
        PathEl::QuadTo(a, p) => PathEl::QuadTo(next(a), next(p)),
        PathEl::CurveTo(a, b, p) => PathEl::CurveTo(next(a), next(b), next(p)),
        PathEl::ClosePath => PathEl::ClosePath,
    });
    BezPath::from_vec(elements.collect())
}

fn twice_area(points: &[Point]) -> f64 {
    let next = points.iter().cycle().skip(1);
    points.iter().zip(next).map(|(a, b)| a.x * b.y - b.x * a.y).sum()
}

/// Where point `i` of a closed line goes when its shape grows by `half` on every side and then
/// moves right and up by as much.
fn moved_out(ring: &[Point], i: usize, half: f64, side: f64) -> Point {
    let n = ring.len();
    let at = ring[i];
    // The nearest points before and after it that are somewhere else.
    let before = (1..n).map(|k| ring[(i + n - k) % n]).find(|p| *p != at);
    let after = (1..n).map(|k| ring[(i + k) % n]).find(|p| *p != at);
    let (Some(before), Some(after)) = (before, after) else {
        return Point::new(at.x + half, at.y + half);
    };
    let (enter, leave) = (at - before, after - at);
    let (enter_length, leave_length) = (enter.hypot(), leave.hypot());
    let (enter, leave) = (enter / enter_length, leave / leave_length);
    let turn = enter.dot(leave);
    let (mut dx, mut dy) = (0.0, 0.0);
    // A sharper turn than about 160 degrees stays where it is.
    if turn > -0.9375 {
        let (across_x, across_y) = (side * (enter.y + leave.y), -side * (enter.x + leave.x));
        // How sharply it turns inwards: short sides there are not turned inside out.
        let inwards = side * (leave.x * enter.y - leave.y * enter.x);
        let shortest = enter_length.min(leave_length);
        let by = if half * inwards <= shortest * (turn + 1.0) {
            half / (turn + 1.0)
        } else {
            shortest / inwards
        };
        (dx, dy) = (across_x * by, across_y * by);
    }
    Point::new(at.x + half + dx, at.y + half + dy)
}
