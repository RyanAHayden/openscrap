//! The welcome screen the app starts with: make a new scrapbook, or open a saved one.
//!
//! The artwork is our own. What the original does is in `research/new-scrapbook.md`.

use egui::emath::Rot2;
use egui::epaint::{PathShape, TextShape};
use egui::text::LayoutJob;
use egui::{
    Align, Align2, Color32, CornerRadius, FontId, Frame, Id, Key, Modal, Modifiers, Pos2, Rect,
    Role, Sense, Stroke, StrokeKind, Ui, WidgetInfo, pos2, vec2,
};

use super::colours::first_screens;
use super::save::{self, Dialog, Next};
use super::{App, artwork, open};

/// The window's size when the app has the room for it.
const SIZE: egui::Vec2 = vec2(752.0, 540.0);
const BAR: f32 = 26.0;
/// The lilac round the white sheet, and under it.
const ASIDE: f32 = 40.0;
const UNDER: f32 = 78.0;

/// Have the app start with the welcome screen.
pub fn start(app: &mut App) {
    app.save.welcomed = true;
    app.save.show(Dialog::Welcome);
}

/// What was done in the window.
#[derive(Clone, Copy)]
enum Answer {
    Create,
    Open,
    Close,
}

/// Show the screen and do what is answered.
pub(super) fn show(app: &mut App, ctx: &egui::Context, fresh: bool) {
    let escape = !fresh && ctx.input_mut(|input| input.consume_key(Modifiers::NONE, Key::Escape));
    let Some(answer) = window(ctx, fresh).or(escape.then_some(Answer::Close)) else {
        return;
    };
    // What it leads to is drawn next, without waiting for the pointer.
    ctx.request_repaint();
    match answer {
        Answer::Create => {
            app.save.close();
            save::ask(app, Next::New);
        }
        Answer::Open => open::open(app),
        Answer::Close => app.save.show(Dialog::Quit),
    }
}

/// The screen as it stands, under a box that is open over it.
pub(super) fn behind(ctx: &egui::Context) {
    window(ctx, false);
}

fn window(ctx: &egui::Context, fresh: bool) -> Option<Answer> {
    artwork::keep_centred(ctx);
    let size = SIZE.min(ctx.content_rect().size() - vec2(16.0, 16.0)).max(vec2(320.0, 300.0));
    let shown = Modal::new(Id::unique("welcome")).frame(Frame::NONE).show(ctx, |ui| {
        let mut answer = None;
        let colours = first_screens::of(ui.ctx());
        let (all, _) = ui.allocate_exact_size(size, Sense::hover());
        let (bar, lilac) = all.split_top_bottom_at_y(all.top() + BAR);
        if title_bar(ui, bar) {
            answer = Some(Answer::Close);
        }
        artwork::shade(ui, lilac);
        let edge = Stroke::new(1.0, colours.window_edge);
        ui.painter().rect_stroke(all, CornerRadius::ZERO, edge, StrokeKind::Inside);

        let sheet = Rect::from_min_max(
            lilac.min + vec2(ASIDE, ASIDE * 0.75),
            lilac.max - vec2(ASIDE, UNDER),
        );
        let line = Stroke::new(1.0, colours.sheet_edge);
        let shadow = Color32::from_black_alpha(45);
        ui.painter().rect_filled(sheet.translate(vec2(3.0, 3.0)), CornerRadius::ZERO, shadow);
        ui.painter().rect(sheet, CornerRadius::ZERO, colours.sheet, line, StrokeKind::Inside);
        corners(ui, sheet);

        // Laid out for the full size, and drawn smaller in a small window.
        let scale = (sheet.width() / 672.0).min(sheet.height() / 406.0);
        let font = FontId::proportional(30.0 * scale);
        let at = pos2(sheet.center().x, sheet.top() + 52.0 * scale);
        let words = "What would you like to do?";
        ui.painter().text(at, Align2::CENTER_CENTER, words, font, colours.words);
        let middle = sheet.top() + sheet.height() * 0.58;
        ui.scope(|ui| {
            let at = pos2(sheet.left() + sheet.width() * 0.29, middle);
            let lines = "Create a\nNew\nScrapbook";
            let create =
                note(ui, at, scale, -0.1, colours.create_note, "Create a New Scrapbook", lines);
            if fresh {
                create.request_focus();
            }
            if create.clicked() {
                answer = Some(Answer::Create);
            }
            let at = pos2(sheet.left() + sheet.width() * 0.71, middle);
            let lines = "Open a\nSaved\nScrapbook";
            if note(ui, at, scale, 0.1, colours.open_note, "Open a Saved Scrapbook", lines)
                .clicked()
            {
                answer = Some(Answer::Open);
            }
        });
        answer
    });
    shown.inner
}

/// The title bar with its close button. Returns whether that was clicked.
fn title_bar(ui: &mut Ui, bar: Rect) -> bool {
    let colours = first_screens::of(ui.ctx());
    ui.painter().rect_filled(bar, CornerRadius::ZERO, colours.title_bar);
    let font = FontId::proportional(13.0);
    let at = bar.left_center() + vec2(8.0, 0.0);
    let title = format!("Welcome to {}", crate::NAME);
    ui.painter().text(at, Align2::LEFT_CENTER, title, font, colours.title);
    let place = Rect::from_center_size(bar.right_center() - vec2(15.0, 0.0), vec2(22.0, 20.0));
    let close = ui.interact(place, ui.scope_id().with("close"), Sense::click());
    close.widget_info(|| WidgetInfo::labeled(Role::Button, true, "Close"));
    if close.hovered() || close.has_focus() {
        ui.painter().rect_filled(place, CornerRadius::ZERO, colours.close_lit);
    }
    let cross = Rect::from_center_size(place.center(), vec2(9.0, 9.0));
    let ink = Stroke::new(1.5, colours.title);
    ui.painter().line_segment([cross.left_top(), cross.right_bottom()], ink);
    ui.painter().line_segment([cross.right_top(), cross.left_bottom()], ink);
    close.clicked()
}

/// Photo corners at the sheet's top left and bottom right.
fn corners(ui: &Ui, sheet: Rect) {
    let ink = first_screens::of(ui.ctx()).corners;
    for (corner, way) in [(sheet.min - vec2(6.0, 6.0), 1.0), (sheet.max + vec2(6.0, 6.0), -1.0)] {
        let at = |x: f32, y: f32| corner + vec2(x, y) * way;
        for shape in [
            vec![at(0.0, 0.0), at(66.0, 0.0), at(50.0, 16.0), at(0.0, 16.0)],
            vec![at(0.0, 0.0), at(16.0, 0.0), at(16.0, 50.0), at(0.0, 66.0)],
        ] {
            ui.painter().add(PathShape::convex_polygon(shape, ink, Stroke::NONE));
        }
    }
}

/// A square note, turned by this much, that is a button.
fn note(
    ui: &mut Ui,
    at: Pos2,
    scale: f32,
    turn: f32,
    paper: Color32,
    name: &str,
    lines: &str,
) -> egui::Response {
    let half = 88.0 * scale;
    let turned = Rot2::from_angle(turn);
    let square = |half: f32, by: egui::Vec2| {
        let corners = [vec2(-half, -half), vec2(half, -half), vec2(half, half), vec2(-half, half)];
        corners.map(|corner| at + by + turned * corner).to_vec()
    };
    let place = Rect::from_center_size(at, egui::Vec2::splat(2.0 * half));
    let response = ui.interact(place, ui.scope_id().with(name), Sense::click());
    let enabled = ui.is_enabled();
    response.widget_info(|| WidgetInfo::labeled(Role::Button, enabled, name));

    let colours = first_screens::of(ui.ctx());
    let shadow = Color32::from_black_alpha(60);
    let painter = ui.painter();
    painter.add(PathShape::convex_polygon(square(half, vec2(4.0, 5.0)), shadow, Stroke::NONE));
    let face = if response.hovered() { paper.lerp_to_gamma(Color32::WHITE, 0.35) } else { paper };
    let edge = if response.has_focus() {
        Stroke::new(3.0, colours.note_focus)
    } else {
        Stroke::new(1.0, paper.lerp_to_gamma(Color32::BLACK, 0.2))
    };
    painter.add(PathShape::convex_polygon(square(half, vec2(0.0, 0.0)), face, edge));

    let font = FontId::proportional(25.0 * scale);
    let mut job = LayoutJob::simple(lines.to_string(), font, colours.note_words, f32::INFINITY);
    job.halign = Align::Center;
    let words = painter.layout_job(job);
    // Centred lines reach left and right of where the text is put.
    let top = at + turned * vec2(0.0, -words.size().y / 2.0);
    painter.add(TextShape::new(top, words, colours.note_words).with_angle(turn));
    response
}
