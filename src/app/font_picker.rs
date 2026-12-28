//! The list of fonts in the text Properties windows: each font's name in its own letters.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};

use egui::{
    Align2, Color32, ColorImage, CornerRadius, Event, FontId, Key, Modifiers, Popup,
    PopupCloseBehavior, Rect, Response, Role, ScrollArea, Sense, Stroke, StrokeKind, TextureHandle,
    TextureOptions, Ui, WidgetInfo, pos2, vec2,
};

use super::colours;
use crate::builtin_content::Content;
use crate::page_render::{Images, font_families, font_sample, windows_family_names};

const ROW: f32 = 24.0;
/// How big the letters are, in points.
const EM: f32 = 15.0;
/// How wide the open list is, and how high at most.
const LIST: egui::Vec2 = vec2(260.0, 290.0);
/// What the list calls the font of a text that names none.
const DEFAULT: &str = "Default";

/// The names drawn so far, at that many pixels to a point; no texture for a font that cannot draw
/// its name.
type Samples = HashMap<(String, u32), Option<TextureHandle>>;

/// The fonts to pick from. Copies share what they drew.
#[derive(Clone)]
pub(super) struct Fonts {
    /// The default font, which has no name, then the others.
    names: Arc<Vec<String>>,
    samples: Arc<Mutex<Samples>>,
}

impl PartialEq for Fonts {
    fn eq(&self, other: &Fonts) -> bool {
        Arc::ptr_eq(&self.names, &other.names)
    }
}

impl std::fmt::Debug for Fonts {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Fonts").field("names", &self.names.len()).finish()
    }
}

/// The families in the built-in content's font folder: every openscrap has them, so a template in
/// one of them looks the same everywhere.
fn template_safe(content: &Content) -> Vec<String> {
    let folder = content.builtin.as_ref().map(|root| root.fonts());
    let files = folder.and_then(|folder| std::fs::read_dir(folder).ok()).into_iter().flatten();
    let read = files.filter_map(|file| std::fs::read(file.ok()?.path()).ok());
    // A licence beside the fonts names no family.
    read.flat_map(|data| windows_family_names(&data)).collect()
}

impl Fonts {
    /// The fonts there are, or only those openscrap comes with.
    pub(super) fn find(images: &Images, content: &Content, only_safe: bool) -> Fonts {
        let mut names = font_families(images);
        if only_safe {
            let safe = template_safe(content);
            names.retain(|name| safe.iter().any(|one| one.eq_ignore_ascii_case(name)));
        }
        names.insert(0, String::new());
        Fonts { names: Arc::new(names), samples: Arc::default() }
    }

    fn position(&self, font: &str) -> Option<usize> {
        self.names.iter().position(|name| name.eq_ignore_ascii_case(font.trim()))
    }

    /// The next font after this one whose name starts with this letter, round the end.
    fn next_with(&self, letter: &str, after: usize) -> Option<usize> {
        let letter = letter.to_lowercase();
        let count = self.names.len();
        (1..=count)
            .map(|on| (after + on) % count)
            .find(|at| !letter.is_empty() && self.names[*at].to_lowercase().starts_with(&letter))
    }

    /// Write a font's name in its own letters into this place.
    fn write(&self, ui: &Ui, at: Rect, font: &str, ink: Color32, images: &Images) {
        let painter = ui.painter_at(at);
        let plain = |name: &str| {
            let font = FontId::proportional(12.0);
            painter.text(at.left_center(), Align2::LEFT_CENTER, name, font, ink);
        };
        if font.is_empty() {
            return plain(DEFAULT);
        }
        let scale = ui.pixels_per_point();
        let size = vec2(LIST.x, ROW);
        let mut samples = self.samples.lock().unwrap_or_else(PoisonError::into_inner);
        let key = (font.to_string(), scale.to_bits());
        let sample = samples.entry(key).or_insert_with(|| {
            let pixels = ((size.x * scale).ceil() as u32, (size.y * scale).ceil() as u32);
            let drawn = font_sample(font, f64::from(EM * scale), pixels, images)?;
            let size = [drawn.width() as usize, drawn.height() as usize];
            let drawn = ColorImage::from_rgba_unmultiplied(size, drawn.as_raw());
            Some(ui.ctx().load_texture("font", drawn, TextureOptions::LINEAR))
        });
        let Some(sample) = sample else { return plain(font) };
        let whole = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
        let to = Rect::from_min_size(pos2(at.left(), at.center().y - ROW / 2.0), size);
        painter.image(sample.id(), to, whole, ink);
    }
}

/// Show the field with this font, which opens the list. Returns the font picked in it.
pub(super) fn show(
    ui: &mut Ui,
    width: f32,
    now: &str,
    fonts: &Fonts,
    images: &Images,
) -> Option<String> {
    let (at, field) = ui.allocate_exact_size(vec2(width, ROW), Sense::click());
    let shown = if now.is_empty() { DEFAULT } else { now };
    let name = format!("Font: {shown}");
    field.widget_info(|| WidgetInfo::labeled(Role::ComboBox, ui.is_enabled(), &name));
    let colours = colours::windows::of(ui.ctx());
    let lit = field.hovered() || field.has_focus();
    let edge = Stroke::new(1.0, if lit { colours.edge_lit } else { colours.edge });
    ui.painter().rect(at, CornerRadius::ZERO, colours.field, edge, StrokeKind::Inside);
    let words = Rect::from_min_max(at.min + vec2(5.0, 1.0), at.max - vec2(20.0, 1.0));
    fonts.write(ui, words, now, colours.words, images);
    let tip = pos2(at.right() - 10.0, at.center().y + 2.5);
    let arrow = vec![tip - vec2(4.0, 5.0), tip + vec2(4.0, -5.0), tip];
    ui.painter().add(egui::Shape::convex_polygon(arrow, colours.arrow, Stroke::NONE));

    let id = Popup::default_response_id(&field);
    let was_open = Popup::is_id_open(ui.ctx(), id);
    let mut picked = None;
    Popup::menu(&field).close_behavior(PopupCloseBehavior::CloseOnClickOutside).show(|ui| {
        ui.set_width(LIST.x);
        let current = fonts.position(now);
        let to = if was_open { stepped(ui, fonts, current) } else { None };
        picked = list(ui, fonts, to.or(current), to.is_some() || !was_open, images);
        if picked.is_some() || ui.input(|input| input.key_pressed(Key::Enter)) && was_open {
            ui.close();
        }
        // The keys only move the pick: the list stays open.
        picked = picked.take().or(to);
    });
    picked.and_then(|at| fonts.names.get(at).cloned())
}

/// Where the arrows and letters pressed move the pick of the open list.
fn stepped(ui: &Ui, fonts: &Fonts, current: Option<usize>) -> Option<usize> {
    let at = current.unwrap_or(0);
    let last = fonts.names.len() - 1;
    let page = (LIST.y / ROW) as isize;
    let moves = [
        (Key::ArrowUp, -1),
        (Key::ArrowDown, 1),
        (Key::PageUp, -page),
        (Key::PageDown, page),
        (Key::Home, isize::MIN),
        (Key::End, isize::MAX),
    ];
    let mut to = None;
    ui.input_mut(|input| {
        for (key, by) in moves {
            if input.consume_key(Modifiers::NONE, key) {
                let from = to.unwrap_or(at);
                to = Some(from.saturating_add_signed(by).min(last));
            }
        }
        for event in &input.events {
            if let Event::Text(letter) = event {
                to = fonts.next_with(letter, to.unwrap_or(at)).or(to);
            }
        }
    });
    to
}

/// The rows. `follow`: scroll to the picked one. Returns the one clicked.
fn list(
    ui: &mut Ui,
    fonts: &Fonts,
    picked: Option<usize>,
    follow: bool,
    images: &Images,
) -> Option<usize> {
    let mut clicked = None;
    ui.spacing_mut().item_spacing.y = 0.0;
    let mut area = ScrollArea::vertical().max_height(LIST.y).auto_shrink([false, true]);
    if let Some(at) = picked.filter(|_| follow) {
        // In the middle, when there is as much above it.
        area = area.vertical_scroll_offset((at as f32 * ROW - (LIST.y - ROW) / 2.0).max(0.0));
    }
    area.show_rows(ui, ROW, fonts.names.len(), |ui, rows| {
        for at in rows {
            let row = row(ui, fonts, at, picked == Some(at), images);
            if row.clicked() {
                clicked = Some(at);
            }
        }
    });
    clicked
}

fn row(ui: &mut Ui, fonts: &Fonts, at: usize, picked: bool, images: &Images) -> Response {
    let font = &fonts.names[at];
    let (place, response) = ui.allocate_exact_size(vec2(ui.available_width(), ROW), Sense::click());
    let name = if font.is_empty() { DEFAULT } else { font };
    response.widget_info(|| WidgetInfo::selected(Role::ListBoxOption, true, picked, name));
    let colours = colours::windows::of(ui.ctx());
    let ink = if picked { colours.picked_words } else { colours.words };
    let fill = match (picked, response.hovered() || response.has_focus()) {
        (true, _) => colours.picked,
        (false, true) => colours.hovered,
        (false, false) => Color32::TRANSPARENT,
    };
    ui.painter().rect_filled(place, CornerRadius::ZERO, fill);
    let words = Rect::from_min_max(place.min + vec2(5.0, 0.0), place.max);
    fonts.write(ui, words, font, ink, images);
    // For names that cannot be read in their own letters.
    response.on_hover_text(name)
}
