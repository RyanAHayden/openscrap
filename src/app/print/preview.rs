//! Print Preview: the sheets as they will be printed, over the whole window.

use egui::{
    Button, Color32, ColorImage, CornerRadius, Frame, Id, Key, Modal, Modifiers, Rect, ScrollArea,
    Sense, Stroke, StrokeKind, TextureHandle, TextureOptions, Ui, UiBuilder, Vec2, WidgetInfo,
    pos2, vec2,
};

use super::Step;
use crate::app::App;
use crate::app::colours::{parts, windows};
use crate::app::page_settings::words;
use crate::model::Size;
use crate::publish::images::without_empty_frames;
use crate::publish::print::Layout;

const BUTTONS: f32 = 38.0;
const STATUS: f32 = 24.0;
/// The grey round the sheets.
const GAP: f32 = 16.0;
/// How many times larger than the whole sheet each zoom is.
const ZOOMS: [f32; 4] = [1.0, 1.75, 3.0, 5.0];
/// The sides a page's picture is drawn at, in pixels: the next one up from what is shown.
const SIDES: [u32; 4] = [512, 1024, 2048, 4096];

/// What the preview shows.
#[derive(Debug, Clone, PartialEq)]
pub(in crate::app) struct Preview {
    /// The place of the first page shown, from 0.
    first: usize,
    two: bool,
    /// Its place in [`ZOOMS`].
    zoom: usize,
    /// The pages' sizes.
    pages: Vec<Size>,
}

impl Preview {
    pub(super) fn new(pages: Vec<Size>) -> Preview {
        Preview { first: 0, two: false, zoom: 0, pages }
    }

    /// The places of the pages shown.
    fn shown(&self) -> std::ops::Range<usize> {
        let count = if self.two { 2 } else { 1 };
        self.first..(self.first + count).min(self.pages.len())
    }

    fn status(&self) -> String {
        let shown = self.shown();
        match shown.len() {
            2 => format!("Pages {}-{}", shown.start + 1, shown.end),
            _ => format!("Page {}", shown.start + 1),
        }
    }

    fn can(&self, answer: Answer) -> bool {
        match answer {
            Answer::Next => self.shown().end < self.pages.len(),
            Answer::Previous => self.first > 0,
            Answer::Two => self.two || self.pages.len() > 1,
            Answer::In => self.zoom + 1 < ZOOMS.len(),
            Answer::Out => self.zoom > 0,
            Answer::Print | Answer::Close => true,
        }
    }

    fn change(&mut self, answer: Answer) {
        match answer {
            Answer::Next => self.first += 1,
            Answer::Previous => self.first -= 1,
            Answer::Two => {
                self.two = !self.two;
                // Two whole ones, also at the end.
                if self.two {
                    self.first = self.first.min(self.pages.len().saturating_sub(2));
                }
            }
            Answer::In => self.zoom += 1,
            Answer::Out => self.zoom -= 1,
            Answer::Print | Answer::Close => {}
        }
    }
}

/// The pages' pictures drawn so far: the page's place, the picture's longer side and the picture,
/// or why there is none.
#[derive(Clone, Default)]
pub(super) struct Pictures(Vec<(usize, u32, Result<TextureHandle, String>)>);

impl std::fmt::Debug for Pictures {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Pictures").field("drawn", &self.0.len()).finish()
    }
}

/// What was done in the preview.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Answer {
    Print,
    Next,
    Previous,
    Two,
    In,
    Out,
    Close,
}

/// Show the preview and do what is answered. Returns whether something was.
pub(super) fn show(app: &mut App, ctx: &egui::Context, mut seen: Preview, fresh: bool) -> bool {
    let mut answer = None;
    if !fresh {
        let keys = [
            (Key::Escape, Answer::Close),
            (Key::PageDown, Answer::Next),
            (Key::PageUp, Answer::Previous),
        ];
        let pressed = |key| ctx.input_mut(|input| input.consume_key(Modifiers::NONE, key));
        answer = keys.into_iter().find(|(key, _)| pressed(*key)).map(|(_, answer)| answer);
    }
    let layout = app.printing.setup.layout();
    let room = ctx.content_rect();
    let frame = Frame::new().fill(windows::of(ctx).face);
    Modal::new(Id::unique("Print Preview")).frame(frame).show(ctx, |ui| {
        let (all, _) = ui.allocate_exact_size(room.size(), Sense::hover());
        let (bar, rest) = all.split_top_bottom_at_y(all.top() + BUTTONS);
        let (stage, foot) = rest.split_top_bottom_at_y(rest.bottom() - STATUS);
        let bar = UiBuilder::new().max_rect(bar.shrink(6.0));
        ui.scope_builder(bar, |ui| {
            answer = button_row(ui, &seen).or(answer);
        });
        ui.scope_builder(UiBuilder::new().max_rect(foot.shrink2(vec2(8.0, 4.0))), |ui| {
            ui.label(words(&seen.status()));
        });
        ui.painter().rect_filled(stage, CornerRadius::ZERO, parts::of(ctx).around_sheets);
        ui.scope_builder(UiBuilder::new().max_rect(stage), |ui| match &layout {
            Ok(layout) => sheets(app, ui, &seen, layout),
            Err(why) => drop(ui.label(words(why))),
        });
    });
    let answer = answer.filter(|answer| seen.can(*answer));
    match answer {
        Some(Answer::Print | Answer::Close) => {
            app.printing.pictures = Pictures::default();
            app.save.close();
            if answer == Some(Answer::Print) {
                super::print_from(app, seen.first);
            }
        }
        _ => {
            if let Some(answer) = answer {
                seen.change(answer);
            }
            super::keep(app, Step::Preview(seen));
        }
    }
    answer.is_some()
}

fn button_row(ui: &mut Ui, seen: &Preview) -> Option<Answer> {
    let mut clicked = None;
    ui.horizontal(|ui| {
        let edge = Stroke::new(1.0, windows::of(ui.ctx()).edge);
        ui.visuals_mut().widgets.inactive.bg_stroke = edge;
        for (answer, name) in [
            (Answer::Print, "Print..."),
            (Answer::Next, "Next Page"),
            (Answer::Previous, "Prev Page"),
            (Answer::Two, if seen.two { "One Page" } else { "Two Page" }),
            (Answer::In, "Zoom In"),
            (Answer::Out, "Zoom Out"),
            (Answer::Close, "Close"),
        ] {
            let button = Button::new(name).min_size(vec2(76.0, 26.0));
            if ui.add_enabled(seen.can(answer), button).clicked() {
                clicked = Some(answer);
            }
        }
    });
    clicked
}

/// Draw the sheets shown, side by side in the middle.
fn sheets(app: &mut App, ui: &mut Ui, seen: &Preview, layout: &Layout) {
    let room = ui.available_size();
    let sheet = layout.sheet();
    let sheet = vec2(sheet.width as f32, sheet.height as f32);
    let shown = seen.shown();
    let count = if seen.two { 2.0 } else { 1.0 };
    let whole = (room - vec2(GAP * (count + 1.0), GAP * 2.0)) / vec2(sheet.x * count, sheet.y);
    // Points per inch.
    let scale = whole.min_elem().max(1.0) * ZOOMS[seen.zoom];
    let size = sheet * scale;
    let full = vec2(size.x * count + GAP * (count + 1.0), size.y + GAP * 2.0);
    ScrollArea::both().auto_shrink(false).show(ui, |ui| {
        let (all, _) = ui.allocate_exact_size(full.max(room.floor()), Sense::hover());
        let corner = all.center() - full / 2.0 + Vec2::splat(GAP);
        for (across, index) in shown.enumerate() {
            let left = corner.x + across as f32 * (size.x + GAP);
            let paper = Rect::from_min_size(pos2(left, corner.y), size);
            ui.painter().rect_filled(paper, CornerRadius::ZERO, Color32::WHITE);
            let edge = Stroke::new(1.0, parts::of(ui.ctx()).sheet_edge);
            ui.painter().rect_stroke(paper, CornerRadius::ZERO, edge, StrokeKind::Outside);
            let place = layout.place(seen.pages[index]).map(|inches| inches as f32 * scale);
            let [x, y, width, height] = place;
            let page = Rect::from_min_size(paper.min + vec2(x, y), vec2(width, height));
            let painter = ui.painter().with_clip_rect(paper.intersect(ui.clip_rect()));
            match picture(app, ui.ctx(), index, page.size().max_elem()) {
                Ok(picture) => {
                    let whole = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
                    painter.image(picture.id(), page, whole, Color32::WHITE);
                }
                Err(why) => {
                    painter.rect_filled(page, CornerRadius::ZERO, Color32::from_gray(225));
                    let at = UiBuilder::new().max_rect(page.shrink(8.0));
                    // The sheet is as light in Dark Mode.
                    let why = words(&why).color(Color32::BLACK);
                    ui.scope_builder(at, |ui| ui.label(why));
                }
            }
            // For screen readers: the page and where it lies on the paper.
            let page = ui.interact(page, Id::unique(("print preview", index)), Sense::hover());
            let name = format!("Sheet {}", index + 1);
            page.widget_info(|| WidgetInfo::labeled(egui::Role::Image, true, &name));
        }
    });
}

/// The page's picture, its longer side at least this many points when it can be.
fn picture(
    app: &mut App,
    ctx: &egui::Context,
    index: usize,
    points: f32,
) -> Result<TextureHandle, String> {
    let pixels = (points * ctx.pixels_per_point()).ceil() as u32;
    let side = SIDES.into_iter().find(|side| *side >= pixels).unwrap_or(SIDES[3]);
    let drawn = &mut app.printing.pictures.0;
    if let Some((.., picture)) = drawn.iter().find(|one| (one.0, one.1) == (index, side)) {
        return picture.clone();
    }
    // Only a few: a scrapbook can have hundreds of pages.
    if drawn.len() >= 6 {
        drawn.drain(..1);
    }
    let pages = app.editor.as_project().pages;
    let page = without_empty_frames(&pages[index].page);
    let mut images = app.editor.images.clone();
    let picture = match app.editor.picture_of(&page, &mut images, side) {
        Some(Ok(picture)) => {
            let size = [picture.width() as usize, picture.height() as usize];
            let picture = ColorImage::from_rgba_unmultiplied(size, picture.as_raw());
            Ok(ctx.load_texture("print preview", picture, TextureOptions::LINEAR))
        }
        Some(Err(why)) => Err(why),
        None => Err("This page cannot be drawn.".to_string()),
    };
    app.printing.pictures.0.push((index, side, picture.clone()));
    picture
}
