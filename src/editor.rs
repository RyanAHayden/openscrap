//! The page editor: the page on the grey stage, its items, and the outline of the selected one.
//!
//! First slice of the editor on the picked GUI stack (egui for the app shell, see
//! `research/gui-stack.md`). It shows one [`Page`], selects the item under a click (by its turned
//! frame, so a click on a turned item's corner selects it) and moves it by dragging. Photos and
//! embellishments are drawn as placeholders until the page renderer loads their images.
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

/// The original's default selected-object outline (Preferences > Environment, "Selected"), RGBA.
/// See `research/ui-colours.md`.
pub const SELECTED_OUTLINE: [u8; 4] = [152, 176, 192, 255];

/// The original's default stage colour: the area around the page, RGBA.
pub const STAGE: [u8; 4] = [220, 220, 220, 255];

/// Width of the selected-object outline, in screen points.
pub const SELECTED_WIDTH: f32 = 2.0;

/// Side of a corner handle of the selected item, in screen points.
pub const HANDLE_SIDE: f32 = 7.0;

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

/// The four corners of a placement, in inches, turned clockwise about its centre.
pub fn corners(p: &Placement) -> [(f64, f64); 4] {
    let (w, h) = (p.size.width, p.size.height);
    let (cx, cy) = (p.x + w / 2.0, p.y + h / 2.0);
    let (sin, cos) = p.rotation.to_radians().sin_cos();
    let turn = |dx: f64, dy: f64| (cx + dx * cos - dy * sin, cy + dx * sin + dy * cos);
    [
        turn(-w / 2.0, -h / 2.0),
        turn(w / 2.0, -h / 2.0),
        turn(w / 2.0, h / 2.0),
        turn(-w / 2.0, h / 2.0),
    ]
}

/// Whether a page point (inches) is inside a placement's turned frame.
pub fn contains(p: &Placement, point: (f64, f64)) -> bool {
    let (w, h) = (p.size.width, p.size.height);
    let (cx, cy) = (p.x + w / 2.0, p.y + h / 2.0);
    let (sin, cos) = p.rotation.to_radians().sin_cos();
    let (dx, dy) = (point.0 - cx, point.1 - cy);
    // Turn the point back by the rotation, into the item's own frame.
    let (lx, ly) = (dx * cos + dy * sin, -dx * sin + dy * cos);
    lx.abs() <= w / 2.0 && ly.abs() <= h / 2.0
}

/// A drag in progress: the item and the page point (inches) it was grabbed at.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Grab {
    item: ItemId,
    last: (f64, f64),
}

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
    grab: Option<Grab>,
    /// Where the page's top-left corner was drawn last frame, in screen points.
    origin: Pos2,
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
            grab: None,
            origin: Pos2::ZERO,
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
        painter.rect_filled(page_rect, CornerRadius::ZERO, paper_colour(&self.page.background));

        self.handle_pointer(&response);

        for item in self.page.items() {
            let pts = self.screen_corners(&item.placement);
            match &item.kind {
                ItemKind::Paper { paper } => {
                    painter.add(Shape::convex_polygon(
                        pts.to_vec(),
                        paper_colour(paper),
                        Stroke::NONE,
                    ));
                }
                ItemKind::Photo { source } | ItemKind::Embellishment { source } => {
                    // A warm placeholder, far from the blue-grey selected outline.
                    let fill = Color32::from_rgb(214, 200, 176);
                    let edge = Stroke::new(1.0, Color32::from_rgb(160, 144, 120));
                    painter.add(Shape::convex_polygon(pts.to_vec(), fill, edge));
                    let centre = self.to_screen(centre(&item.placement));
                    painter.text(
                        centre,
                        Align2::CENTER_CENTER,
                        source,
                        FontId::proportional(12.0),
                        Color32::from_rgb(60, 70, 90),
                    );
                }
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
                    painter.add(Shape::closed_line(pts.clone(), stroke));
                    for p in &pts {
                        let r = Rect::from_center_size(*p, Vec2::splat(HANDLE_SIDE));
                        painter.rect_filled(r, CornerRadius::ZERO, Color32::WHITE);
                        painter.rect_stroke(
                            r,
                            CornerRadius::ZERO,
                            Stroke::new(1.0, colour(SELECTED_OUTLINE)),
                            egui::StrokeKind::Inside,
                        );
                    }
                }
                OutlineKind::Extra(h) => {
                    let stroke = Stroke::new(f32::from(h.outline_width), colour(h.outline));
                    painter.add(Shape::closed_line(pts.clone(), stroke));
                    draw_badge(&painter, pts[1], h);
                }
            }
        }
    }

    fn screen_corners(&self, p: &Placement) -> [Pos2; 4] {
        corners(p).map(|c| self.to_screen(c))
    }

    fn handle_pointer(&mut self, response: &egui::Response) {
        if response.drag_started() {
            // egui starts a drag only after the pointer has moved a little: grab the item where
            // the button went down, so the move is not short by that distance.
            let pressed = response.ctx.input(|i| i.pointer.press_origin());
            if let Some(at) = pressed.or(response.interact_pointer_pos()) {
                let grabbed = self.to_page(at);
                self.click(grabbed);
                self.grab = self.selected.map(|item| Grab { item, last: grabbed });
            }
            if let (Some(grab), Some(at)) = (self.grab, response.interact_pointer_pos()) {
                let point = self.to_page(at);
                self.move_by(grab.item, point.0 - grab.last.0, point.1 - grab.last.1);
                self.grab = Some(Grab { item: grab.item, last: point });
            }
        } else if response.dragged() {
            if let (Some(grab), Some(at)) = (self.grab, response.interact_pointer_pos()) {
                let point = self.to_page(at);
                self.move_by(grab.item, point.0 - grab.last.0, point.1 - grab.last.1);
                self.grab = Some(Grab { item: grab.item, last: point });
            }
        } else if response.drag_stopped() {
            self.grab = None;
        } else if response.clicked()
            && let Some(at) = response.interact_pointer_pos()
        {
            let point = self.to_page(at);
            self.click(point);
        }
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
    eframe::run_ui_native(&format!("{} editor", crate::NAME), options, move |ui, _frame| {
        egui::CentralPanel::default().frame(egui::Frame::NONE).show(ui, |ui| editor.ui(ui));
    })
    .map_err(|e| e.to_string())
}
