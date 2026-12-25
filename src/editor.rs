//! The page editor: the page on the grey stage, its items, and the outline of the selected one.
//!
//! First slice of the editor on the picked GUI stack (egui for the app shell, see
//! `research/gui-stack.md`). It shows one [`Page`], selects the item under a click (by its turned
//! frame, so a click on a turned item's corner selects it) and moves it by dragging. The selected
//! item's corner and side handles (and its sides) resize it ([`resized`]), a drag in the rotate
//! zone just outside a corner turns it ([`rotated`]), with the original's pointers ([`Pointer`]);
//! Undo (Ctrl+Z) and Redo (Ctrl+Y) take moves, resizes and turns back and forth, up to
//! [`UNDO_LEVELS`] of them. [`Editor::open`] shows a project file's pages, one page tab each.
//!
//! With a GPU ([`Editor::attach_gpu`], done by [`run`]) the page, its papers, photos and
//! embellishments are drawn by the page renderer ([`crate::page_render`], vello) into a texture
//! egui shows, text too, each in its layer order; outlines and handles are drawn by egui on top.
//! Without one (tests with no renderer), papers are plain colours, pictures warm stand-ins with
//! their file names, and egui draws the text over them.
//!
//! What is drawn around items is worked out by [`Editor::outlines`], apart from the drawing, so it
//! can be tested without a GPU:
//! - the selected item gets the original's selected-object outline ([`SELECTED_OUTLINE`]) and
//!   corner handles;
//! - an item that uses an extra (for example its background removed) gets that extra's
//!   [`Highlight`] (accent outline and badge), and only while the extra is on.

use egui::{
    Align2, Color32, CornerRadius, FontId, Pos2, Rect, Sense, Shape, Stroke, Vec2, pos2, vec2,
};

use crate::features::{Extra, Extras, Highlight};
use crate::model::{ItemId, ItemKind, Page, Paper, Placement, Rgba, Size, TextItem};
use crate::page_render::{self, Images};
use std::sync::{Arc, Mutex};

/// The original's default selected-object outline (Preferences > Environment, "Selected"), RGBA.
/// See `research/ui-colours.md`.
pub const SELECTED_OUTLINE: [u8; 4] = [152, 176, 192, 255];

/// The original's default stage colour: the area around the page, RGBA.
pub const STAGE: [u8; 4] = [220, 220, 220, 255];

/// Width of the selected-object outline, in screen points: one pixel in the original.
pub const SELECTED_WIDTH: f32 = 1.0;

/// Fill of a resize handle's circle, RGBA, as the original draws it.
pub const HANDLE_FILL: [u8; 4] = [247, 250, 246, 255];

/// Edge of a resize handle's circle, RGBA, as the original draws it.
pub const HANDLE_EDGE: [u8; 4] = [193, 208, 215, 255];

/// The pointer the editor shows, as the original does: an arrow off the selected item, the
/// four-way arrow over it, a two-way arrow over a resize handle or side, and a curved arrow just
/// outside a corner, where a drag turns the item.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pointer {
    /// The plain arrow.
    Arrow,
    /// Over the selected item: a drag moves it.
    Move,
    /// Over a resize handle or side: this system pointer.
    Resize(egui::CursorIcon),
    /// Just outside a corner of the selected item: a drag turns it (the editor draws this one).
    Rotate,
}

/// One outline the editor draws around an item.
#[derive(Debug, Clone, PartialEq)]
pub struct Outline {
    /// The item it goes round.
    pub item: ItemId,
    /// What kind of outline it is.
    pub kind: OutlineKind,
    /// The item's four corners in inches on the page: top-left, top-right, bottom-right,
    /// bottom-left of its unturned frame, turned with it.
    pub corners: [(f64, f64); 4],
}

/// Why an outline is drawn.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum OutlineKind {
    /// The item is selected: the original's selected outline, with corner handles.
    Selected,
    /// The item uses an extra that is on: its accent outline and badge.
    Extra(Highlight),
}

mod add;
mod geometry;
mod input;
mod pages;
mod render;

pub use add::{CAPTION_WORDS, RIBBON_WORDS, new_caption_box, new_ribbon_box, new_ribbon_box_in};
use geometry::handle_point;
pub use geometry::{
    EDGE_REACH, HANDLE_RADIUS, HANDLE_REACH, Handle, MIN_SIDE, ROTATE_REACH, UNDO_LEVELS, contains,
    corners, handle_under, keeps_aspect, resize_cursor, resized, rotated,
};
use input::Gesture;
use pages::OpenProject;
use render::PageView;

/// The editor's state: the page, the selection and the extras turned on.
#[derive(Debug, Clone)]
pub struct Editor {
    /// The page being edited.
    pub page: Page,
    /// The selected item, if any.
    pub selected: Option<ItemId>,
    /// The extras the user turned on.
    pub extras: Extras,
    /// Screen points per inch at zoom 1.
    pub points_per_inch: f32,
    /// Items that use an extra (e.g. their background was removed), in the order marked.
    uses: Vec<(ItemId, Extra)>,
    gesture: Option<Gesture>,
    /// The page as it was when the drag in progress started, to undo it.
    before_gesture: Option<Page>,
    /// Pages to go back to, oldest first, at most [`UNDO_LEVELS`], each with the index of the
    /// project page it belongs to: one history for the whole project, as the original keeps it.
    undo: Vec<(usize, Page)>,
    /// Pages undone, to go forward to again, the last undone last, each with its page index.
    redo: Vec<(usize, Page)>,
    /// Where the page's top-left corner was drawn last frame, in screen points.
    origin: Pos2,
    /// The project file open in the editor, when one is.
    project: Option<OpenProject>,
    /// The pictures the pages name, found on disk and read once.
    pub images: Images,
    /// The page renderer on the GPU, once [`Editor::attach_gpu`] gave it one.
    view: Option<Arc<Mutex<PageView>>>,
}

impl Editor {
    /// An editor on this page, nothing selected.
    pub fn new(page: Page, extras: Extras) -> Editor {
        Editor {
            page,
            selected: None,
            extras,
            points_per_inch: 40.0,
            uses: Vec::new(),
            gesture: None,
            before_gesture: None,
            undo: Vec::new(),
            redo: Vec::new(),
            origin: Pos2::ZERO,
            project: None,
            images: Images::new(),
            view: None,
        }
    }

    /// A sample page to open the editor on: a background paper, a mat, two photos and a title.
    /// The first photo uses [`Extra::RemoveBackground`].
    pub fn sample(extras: Extras) -> Editor {
        let mut page = Page::new(Size::new(12.0, 12.0));
        page.background = Paper::Solid(Rgba { r: 250, g: 246, b: 236, a: 255 });
        page.add(
            ItemKind::Paper { paper: Paper::Solid(Rgba { r: 205, g: 222, b: 210, a: 255 }) },
            Placement::new(0.8, 2.4, 10.4, 6.6),
        );
        let cut_out = page.add(
            ItemKind::Photo { source: "beach.jpg".into() },
            Placement::new(1.4, 3.2, 4.6, 3.4).rotated(-6.0),
        );
        let selected = page.add(
            ItemKind::Photo { source: "picnic.jpg".into() },
            Placement::new(6.6, 3.6, 4.2, 3.0).rotated(8.0),
        );
        let mut title = TextItem::new("Summer 2026", "Noto Sans", 40.0);
        title.colour = Rgba { r: 70, g: 60, b: 90, a: 255 };
        page.add(ItemKind::Text(title), Placement::new(2.5, 0.8, 7.0, 1.2));
        let mut editor = Editor::new(page, extras);
        editor.mark_uses(cut_out, Extra::RemoveBackground);
        editor.selected = Some(selected);
        editor
    }

    /// Record that an item uses an extra, so it is drawn with that extra's highlight while the
    /// extra is on.
    pub fn mark_uses(&mut self, item: ItemId, extra: Extra) {
        if !self.uses.contains(&(item, extra)) {
            self.uses.push((item, extra));
        }
    }

    /// The extras an item uses.
    pub fn uses(&self, item: ItemId) -> Vec<Extra> {
        self.uses.iter().filter(|(i, _)| *i == item).map(|(_, e)| *e).collect()
    }

    /// The topmost item whose turned frame holds this page point (inches).
    pub fn hit_test(&self, point: (f64, f64)) -> Option<ItemId> {
        self.page.items().iter().rev().find(|it| contains(&it.placement, point)).map(|it| it.id)
    }

    /// Select the topmost item under a page point (inches), or nothing when it is on bare paper.
    pub fn click(&mut self, point: (f64, f64)) {
        self.selected = self.hit_test(point);
    }

    /// Move an item by this much (inches).
    pub fn move_by(&mut self, item: ItemId, dx: f64, dy: f64) {
        // An item not on the page has nothing to move.
        let _ = self.page.move_by(item, dx, dy);
    }

    /// Give an item a new placement (an item not on the page is left alone).
    pub fn place(&mut self, item: ItemId, p: Placement) {
        if self.page.move_to(item, p.x, p.y).is_ok() {
            let _ = self.page.resize(item, p.size);
            let _ = self.page.rotate_to(item, p.rotation);
        }
    }

    /// The selected item's eight resize handles and where each is drawn, in screen points (as
    /// drawn last frame). Empty when nothing is selected. The rotate zone has no handle drawn.
    pub fn handles(&self) -> Vec<(Handle, Pos2)> {
        let Some(item) = self.selected.and_then(|id| self.page.get(id)) else {
            return Vec::new();
        };
        let c = self.screen_corners(&item.placement);
        let mid = |a: Pos2, b: Pos2| a + (b - a) / 2.0;
        let mut v = Vec::with_capacity(8);
        for (i, p) in c.iter().enumerate() {
            v.push((Handle::Corner(i), *p));
        }
        for i in 0..4 {
            v.push((Handle::Side(i), mid(c[i], c[(i + 1) % 4])));
        }
        v
    }

    /// The handle of the selected item under this screen point, if any: a resize handle, a
    /// side, or the rotate zone just outside a corner ([`handle_under`]).
    pub fn handle_at(&self, screen: Pos2) -> Option<Handle> {
        let item = self.selected.and_then(|id| self.page.get(id))?;
        handle_under(self.screen_corners(&item.placement), screen)
    }

    /// The pointer to show at this screen point (as drawn last frame), when no drag is going on.
    pub fn pointer_at(&self, screen: Pos2) -> Pointer {
        let Some(item) = self.selected.and_then(|id| self.page.get(id)) else {
            return Pointer::Arrow;
        };
        match self.handle_at(screen) {
            Some(Handle::Rotate) => Pointer::Rotate,
            Some(h) => {
                resize_cursor(h, item.placement.rotation).map_or(Pointer::Arrow, Pointer::Resize)
            }
            None if contains(&item.placement, self.to_page(screen)) => Pointer::Move,
            None => Pointer::Arrow,
        }
    }

    /// The pointer of the drag in progress, if any: it keeps the look it started with.
    fn pointer_of_gesture(&self) -> Option<Pointer> {
        match self.gesture.as_ref()? {
            Gesture::Move { .. } => Some(Pointer::Move),
            Gesture::Handle { handle: Handle::Rotate, .. } => Some(Pointer::Rotate),
            Gesture::Handle { item, handle, .. } => {
                let rotation = self.page.get(*item)?.placement.rotation;
                resize_cursor(*handle, rotation).map(Pointer::Resize)
            }
        }
    }

    /// Whether there is a change to undo.
    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    /// Whether there is an undone change to do again.
    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    /// Take back the last move, resize or rotation, on whichever page of the project it was made.
    /// The page shown stays shown. Returns false when there is none.
    pub fn undo(&mut self) -> bool {
        let Some((index, page)) = self.undo.pop() else { return false };
        let restored = page.clone();
        let now = self.swap_page(index, page);
        self.note_restored(index, &restored, &now);
        self.redo.push((index, now));
        self.after_history();
        true
    }

    /// Do again the last change undone, on whichever page it was made. Returns false when there
    /// is none.
    pub fn redo(&mut self) -> bool {
        let Some((index, page)) = self.redo.pop() else { return false };
        let restored = page.clone();
        let now = self.swap_page(index, page);
        self.note_restored(index, &restored, &now);
        self.undo.push((index, now));
        self.after_history();
        true
    }

    /// Record the page as it was before a change, so Undo can go back to it. Clears Redo.
    pub fn remember(&mut self, before: Page) {
        if before == self.page {
            return;
        }
        self.undo.push((self.page_index(), before));
        if self.undo.len() > UNDO_LEVELS {
            self.undo.remove(0);
        }
        self.redo.clear();
    }

    fn after_history(&mut self) {
        self.gesture = None;
        self.before_gesture = None;
        if self.selected.is_some_and(|id| self.page.get(id).is_none()) {
            self.selected = None;
        }
    }

    /// The outlines to draw, bottom first: the extras' highlights of items that use an extra that
    /// is on, then the selected item's outline on top of them.
    pub fn outlines(&self) -> Vec<Outline> {
        let mut out = Vec::new();
        for item in self.page.items() {
            for extra in self.uses(item.id) {
                if let Some(h) = self.extras.highlight(extra) {
                    out.push(Outline {
                        item: item.id,
                        kind: OutlineKind::Extra(h),
                        corners: corners(&item.placement),
                    });
                }
            }
        }
        if let Some(item) = self.selected.and_then(|id| self.page.get(id)) {
            out.push(Outline {
                item: item.id,
                kind: OutlineKind::Selected,
                corners: corners(&item.placement),
            });
        }
        out
    }

    /// The page point (inches) under a screen point, as drawn last frame.
    pub fn to_page(&self, screen: Pos2) -> (f64, f64) {
        let d = (screen - self.origin) / self.points_per_inch;
        (d.x as f64, d.y as f64)
    }

    /// The screen point (as drawn last frame) of a page point in inches.
    pub fn to_screen(&self, page: (f64, f64)) -> Pos2 {
        self.origin + vec2(page.0 as f32, page.1 as f32) * self.points_per_inch
    }

    /// Draw the editor into this UI and handle clicks and drags on the page.
    pub fn ui(&mut self, ui: &mut egui::Ui) {
        self.add_toolbar(ui);
        if self.project.is_some() {
            self.page_tabs(ui);
        }
        let full = ui.available_rect_before_wrap();
        let response = ui.allocate_rect(full, Sense::click_and_drag());
        let painter = ui.painter_at(full);
        painter.rect_filled(full, CornerRadius::ZERO, colour(STAGE));

        let page_size =
            vec2(self.page.size.width as f32, self.page.size.height as f32) * self.points_per_inch;
        let margin = 16.0;
        let left_top = pos2(
            full.left() + ((full.width() - page_size.x) / 2.0).max(margin),
            full.top() + ((full.height() - page_size.y) / 2.0).max(margin),
        );
        self.origin = left_top;
        let page_rect = Rect::from_min_size(left_top, page_size);

        self.handle_keys(ui.ctx());
        self.handle_pointer(&response);
        let pointer = response
            .hover_pos()
            .or(response.interact_pointer_pos())
            .map(|at| (at, self.pointer_of_gesture().unwrap_or_else(|| self.pointer_at(at))));

        // The page with its pictures, through vello, when the editor has a GPU; else egui's
        // painter draws plain stand-ins.
        let on_gpu = self.paint_page_texture(ui.ctx(), &painter, page_rect);
        if !on_gpu {
            painter.rect_filled(page_rect, CornerRadius::ZERO, paper_colour(&self.page.background));
        }
        let missing = self.images.missing(&self.page);

        for item in self.page.items() {
            let pts = self.screen_corners(&item.placement);
            match &item.kind {
                ItemKind::Paper { paper } => {
                    if !on_gpu {
                        painter.add(Shape::convex_polygon(
                            pts.to_vec(),
                            paper_colour(paper),
                            Stroke::NONE,
                        ));
                    }
                }
                ItemKind::Photo { source } | ItemKind::Embellishment { source } => {
                    if on_gpu && !missing.contains(source) {
                        continue;
                    }
                    if !on_gpu && source.is_empty() {
                        // An empty photo frame: the original's grey (the page renderer also
                        // draws its prompt).
                        let fill = colour(page_render::EMPTY_FRAME);
                        painter.add(Shape::convex_polygon(pts.to_vec(), fill, Stroke::NONE));
                        continue;
                    }
                    if !on_gpu {
                        // A warm placeholder, far from the blue-grey selected outline.
                        let fill = colour(page_render::PLACEHOLDER);
                        let edge = Stroke::new(1.0, Color32::from_rgb(160, 144, 120));
                        painter.add(Shape::convex_polygon(pts.to_vec(), fill, edge));
                    }
                    // The picture is not shown: its file name says what goes there.
                    let centre = self.to_screen(centre(&item.placement));
                    painter.text(
                        centre,
                        Align2::CENTER_CENTER,
                        source,
                        FontId::proportional(12.0),
                        Color32::from_rgb(60, 70, 90),
                    );
                }
                // With a GPU the page renderer draws text, in its layer order.
                ItemKind::Text(_) if on_gpu => {}
                ItemKind::Text(text) => {
                    // A point is 1/72 inch.
                    let size = (text.point_size / 72.0) as f32 * self.points_per_inch;
                    let galley = painter.layout_no_wrap(
                        text.text.clone(),
                        FontId::proportional(size),
                        rgba(text.colour),
                    );
                    let c = self.to_screen(centre(&item.placement));
                    let half = galley.size() / 2.0;
                    let angle = (item.placement.rotation as f32).to_radians();
                    let (sin, cos) = angle.sin_cos();
                    // Turn the galley's top-left about the item's centre.
                    let tl = c + vec2(-half.x * cos + half.y * sin, -half.x * sin - half.y * cos);
                    painter.add(
                        egui::epaint::TextShape::new(tl, galley, Color32::PLACEHOLDER)
                            .with_angle(angle),
                    );
                }
            }
        }

        for outline in self.outlines() {
            let pts: Vec<Pos2> = outline.corners.iter().map(|c| self.to_screen(*c)).collect();
            match outline.kind {
                OutlineKind::Selected => {
                    let stroke = Stroke::new(SELECTED_WIDTH, colour(SELECTED_OUTLINE));
                    // An upright item's outline and handles go on pixel centres, so the
                    // one-pixel line is crisp, as the original's is; a turned one keeps its
                    // straight, smoothed edges.
                    let upright = self
                        .page
                        .get(outline.item)
                        .is_some_and(|it| it.placement.rotation.rem_euclid(90.0) == 0.0);
                    let snap = |p: Pos2| {
                        if upright {
                            pos2(
                                painter.round_to_pixel_center(p.x),
                                painter.round_to_pixel_center(p.y),
                            )
                        } else {
                            p
                        }
                    };
                    painter.add(Shape::closed_line(pts.iter().map(|p| snap(*p)).collect(), stroke));
                    let edge = Stroke::new(1.0, colour(HANDLE_EDGE));
                    for (_, p) in self.handles() {
                        painter.circle(snap(p), HANDLE_RADIUS, colour(HANDLE_FILL), edge);
                    }
                }
                OutlineKind::Extra(h) => {
                    let stroke = Stroke::new(f32::from(h.outline_width), colour(h.outline));
                    painter.add(Shape::closed_line(pts.clone(), stroke));
                    draw_badge(&painter, pts[1], h);
                }
            }
        }

        match pointer {
            Some((_, Pointer::Arrow)) | None => {}
            Some((_, Pointer::Move)) => ui.ctx().set_cursor_icon(egui::CursorIcon::Move),
            Some((_, Pointer::Resize(icon))) => ui.ctx().set_cursor_icon(icon),
            Some((at, Pointer::Rotate)) => {
                // No system pointer is a curved arrow: hide it and draw one.
                ui.ctx().set_cursor_icon(egui::CursorIcon::None);
                let out = self
                    .selected
                    .and_then(|id| self.page.get(id))
                    .map(|it| (at - self.to_screen(centre(&it.placement))).normalized())
                    .unwrap_or(vec2(1.0, 0.0));
                draw_rotate_pointer(&painter, at, out);
            }
        }
    }

    fn screen_corners(&self, p: &Placement) -> [Pos2; 4] {
        corners(p).map(|c| self.to_screen(c))
    }
}

/// The badge of an extra, on the item's top-right corner: the badge text, white, on the badge fill.
fn draw_badge(painter: &egui::Painter, corner: Pos2, h: Highlight) {
    let galley =
        painter.layout_no_wrap(h.badge.to_string(), FontId::proportional(11.0), Color32::WHITE);
    let pad = vec2(5.0, 2.0);
    let size = galley.size() + pad * 2.0;
    // Right-aligned to the corner, sitting just above it.
    let rect = Rect::from_min_size(corner + vec2(-size.x, -size.y), size);
    painter.rect_filled(rect, CornerRadius::same(3), colour(h.badge_fill));
    painter.galley(rect.min + pad, galley, Color32::WHITE);
}

/// The rotate pointer at `at`: a black curved arrow with a white rim, an arrowhead at each end,
/// like the original's. It bulges away from the item (along `out`, a unit vector from the item's
/// centre), so each corner gets its own turn of it, as in the original; the arc's middle is the
/// pointer's hot spot.
fn draw_rotate_pointer(painter: &egui::Painter, at: Pos2, out: Vec2) {
    let radius = 8.0;
    let centre = at - out * radius;
    let middle = out.y.atan2(out.x).to_degrees();
    let arc: Vec<Pos2> = (0..=12)
        .map(|k| {
            let a = (middle - 70.0 + 140.0 * k as f32 / 12.0).to_radians();
            centre + vec2(a.cos(), a.sin()) * radius
        })
        .collect();
    let head = |tip: Pos2, along: Vec2| {
        let along = along.normalized() * 4.0;
        let side = vec2(-along.y, along.x);
        vec![tip + along, tip - along * 0.2 + side, tip - along * 0.2 - side]
    };
    let (first, last) = (arc[0], arc[arc.len() - 1]);
    let heads = [head(first, first - arc[1]), head(last, last - arc[arc.len() - 2])];
    for (width, fill) in [(4.0, Color32::WHITE), (2.0, Color32::BLACK)] {
        painter.add(Shape::line(arc.clone(), Stroke::new(width, fill)));
        for h in &heads {
            let rim = if fill == Color32::WHITE {
                Stroke::new(1.5, Color32::WHITE)
            } else {
                Stroke::NONE
            };
            painter.add(Shape::convex_polygon(h.clone(), fill, rim));
        }
    }
}

fn centre(p: &Placement) -> (f64, f64) {
    (p.x + p.size.width / 2.0, p.y + p.size.height / 2.0)
}

fn colour(c: [u8; 4]) -> Color32 {
    Color32::from_rgba_unmultiplied(c[0], c[1], c[2], c[3])
}

fn rgba(c: Rgba) -> Color32 {
    Color32::from_rgba_unmultiplied(c.r, c.g, c.b, c.a)
}

fn paper_colour(p: &Paper) -> Color32 {
    match p {
        Paper::Solid(c) => rgba(*c),
        // A paper's image is not loaded yet: a neutral paper tone stands in.
        Paper::Image(_) => Color32::from_rgb(236, 228, 210),
    }
}

/// Open the editor in a window on this page. Returns when the window closes.
pub fn run(editor: Editor) -> Result<(), String> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title(format!("{} editor", crate::NAME))
            .with_inner_size([600.0, 560.0]),
        ..Default::default()
    };
    let mut editor = editor;
    // Papers and embellishments named from the user's install are found there.
    if let Ok(install) = crate::install::find_user_install(None) {
        editor.images.add_root(install.root);
    }
    let mut tried_gpu = false;
    eframe::run_ui_native(&format!("{} editor", crate::NAME), options, move |ui, frame| {
        if !tried_gpu {
            tried_gpu = true;
            match frame.wgpu_render_state() {
                Some(rs) => {
                    if let Err(e) = editor.attach_gpu(rs) {
                        eprintln!("the page renderer cannot start, pictures are not shown: {e}");
                    }
                }
                None => eprintln!("no GPU renderer: pictures are not shown"),
            }
        }
        egui::CentralPanel::default().frame(egui::Frame::NONE).show(ui, |ui| editor.ui(ui));
    })
    .map_err(|e| e.to_string())
}
