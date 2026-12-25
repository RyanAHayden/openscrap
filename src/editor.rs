//! The page editor: the page on the grey stage, its items, and the outline of the selected one.
//!
//! First slice of the editor on the picked GUI stack (egui for the app shell, see
//! `research/gui-stack.md`). It shows one [`Page`], selects the item under a click (by its turned
//! frame, so a click on a turned item's corner selects it) and moves it by dragging. The selected
//! item's corner and side handles resize it ([`resized`]), its rotate handle turns it
//! ([`rotated`]); Undo (Ctrl+Z) and Redo (Ctrl+Y) take moves, resizes and turns back and forth, up
//! to [`UNDO_LEVELS`] of them. [`Editor::open`] shows a project file's pages, one page tab each.
//!
//! With a GPU ([`Editor::attach_gpu`], done by [`run`]) the page, its papers, photos and
//! embellishments are drawn by the page renderer ([`crate::page_render`], vello) into a texture
//! egui shows; text, outlines and handles are drawn by egui on top. Without one (tests with no
//! renderer), papers are plain colours and pictures warm stand-ins with their file names.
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
use crate::project::Document;
use crate::project_model::ProjectPages;
use eframe::egui_wgpu::{self, wgpu};
use egui::mutex::RwLock;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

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

/// Distance of the rotate handle out from the selected item's top-right corner, along its
/// diagonal, in screen points.
pub const ROTATE_OFFSET: f32 = 18.0;

/// Radius of the rotate handle's circle, in screen points.
pub const ROTATE_RADIUS: f32 = 5.0;

/// How many moves, resizes and rotations Undo can take back: the original's default undo levels
/// (Preferences, 10). See `research/ui-inventory.md`.
pub const UNDO_LEVELS: usize = 10;

/// The smallest width or height a resize leaves an item, in inches.
pub const MIN_SIDE: f64 = 0.05;

/// A handle on the selected item's outline.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Handle {
    /// A corner: 0 top-left, 1 top-right, 2 bottom-right, 3 bottom-left (of the unturned frame).
    /// Resizes from the opposite corner.
    Corner(usize),
    /// The middle of a side: 0 top, 1 right, 2 bottom, 3 left. Resizes from the opposite side.
    Side(usize),
    /// The rotate handle: turns the item about its centre.
    Rotate,
}

impl Handle {
    /// The eight resize handles and the rotate handle.
    pub const ALL: [Handle; 9] = [
        Handle::Corner(0),
        Handle::Corner(1),
        Handle::Corner(2),
        Handle::Corner(3),
        Handle::Side(0),
        Handle::Side(1),
        Handle::Side(2),
        Handle::Side(3),
        Handle::Rotate,
    ];

    /// Which way the handle points from the item's centre in its own frame: -1, 0 or 1 on each
    /// axis (x right, y down).
    fn signs(self) -> (f64, f64) {
        match self {
            Handle::Corner(0) => (-1.0, -1.0),
            Handle::Corner(1) => (1.0, -1.0),
            Handle::Corner(2) => (1.0, 1.0),
            Handle::Corner(_) => (-1.0, 1.0),
            Handle::Side(0) => (0.0, -1.0),
            Handle::Side(1) => (1.0, 0.0),
            Handle::Side(2) => (0.0, 1.0),
            Handle::Side(_) => (-1.0, 0.0),
            Handle::Rotate => (1.0, -1.0),
        }
    }
}

/// Whether a resize by this handle keeps the item's aspect: corner handles keep it for pictures
/// and papers, side handles do not; text keeps it on neither. Shift flips the rule, as in the
/// original (`research/ui-inventory.md`, section 6).
pub fn keeps_aspect(kind: &ItemKind, handle: Handle, shift: bool) -> bool {
    let by_default = matches!(handle, Handle::Corner(_)) && !matches!(kind, ItemKind::Text(_));
    by_default != shift
}

/// The placement after dragging `handle` of an item placed at `start` to the page point `to`
/// (inches). The opposite corner or side stays where it was; the turn is kept.
pub fn resized(start: &Placement, handle: Handle, to: (f64, f64), keep_aspect: bool) -> Placement {
    let (w, h) = (start.size.width, start.size.height);
    let (cx, cy) = (start.x + w / 2.0, start.y + h / 2.0);
    let (sin, cos) = start.rotation.to_radians().sin_cos();
    // The pointer in the item's own frame, from its centre.
    let (dx, dy) = (to.0 - cx, to.1 - cy);
    let (lx, ly) = (dx * cos + dy * sin, -dx * sin + dy * cos);
    let (sx, sy) = handle.signs();
    // The fixed point: the opposite corner, or the middle of the opposite side.
    let (ax, ay) = (-sx * w / 2.0, -sy * h / 2.0);
    let mut nw = if sx == 0.0 { w } else { (sx * (lx - ax)).max(MIN_SIDE) };
    let mut nh = if sy == 0.0 { h } else { (sy * (ly - ay)).max(MIN_SIDE) };
    if keep_aspect {
        let scale = match (sx == 0.0, sy == 0.0) {
            (true, _) => nh / h,
            (_, true) => nw / w,
            _ => (nw / w).max(nh / h),
        };
        // The smallest scale that leaves both sides at least MIN_SIDE, so the shape is kept.
        let scale = scale.max(MIN_SIDE / w).max(MIN_SIDE / h);
        nw = w * scale;
        nh = h * scale;
    }
    // The new centre in the item's frame: the fixed point plus half the new size towards the
    // handle (a side handle keeps the centre line).
    let (ncx, ncy) = (ax + sx * nw / 2.0, ay + sy * nh / 2.0);
    let (ncx, ncy) = (if sx == 0.0 { 0.0 } else { ncx }, if sy == 0.0 { 0.0 } else { ncy });
    let (gx, gy) = (cx + ncx * cos - ncy * sin, cy + ncx * sin + ncy * cos);
    Placement::new(gx - nw / 2.0, gy - nh / 2.0, nw, nh).rotated(start.rotation)
}

/// Where a resize handle sits on a placement, in inches on the page.
fn handle_point(p: &Placement, handle: Handle) -> (f64, f64) {
    let (w, h) = (p.size.width, p.size.height);
    let (cx, cy) = (p.x + w / 2.0, p.y + h / 2.0);
    let (sin, cos) = p.rotation.to_radians().sin_cos();
    let (sx, sy) = handle.signs();
    let (lx, ly) = (sx * w / 2.0, sy * h / 2.0);
    (cx + lx * cos - ly * sin, cy + lx * sin + ly * cos)
}

/// The placement after turning an item placed at `start` with the rotate handle, grabbed at the
/// page point `from` and dragged to `to` (inches): it turns about its centre by the angle the
/// pointer swept round it.
pub fn rotated(start: &Placement, from: (f64, f64), to: (f64, f64)) -> Placement {
    let (cx, cy) = (start.x + start.size.width / 2.0, start.y + start.size.height / 2.0);
    let a0 = (from.1 - cy).atan2(from.0 - cx);
    let a1 = (to.1 - cy).atan2(to.0 - cx);
    start.rotated(start.rotation + (a1 - a0).to_degrees())
}

/// A drag in progress.
#[derive(Debug, Clone, PartialEq)]
enum Gesture {
    /// Moving an item: the page point (inches) it was at last frame.
    Move { item: ItemId, last: (f64, f64) },
    /// Resizing or turning an item by a handle: where it was placed and grabbed at the start.
    Handle { item: ItemId, handle: Handle, start: Placement, from: (f64, f64) },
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
    gesture: Option<Gesture>,
    /// The page as it was when the drag in progress started, to undo it.
    before_gesture: Option<Page>,
    /// Pages to go back to, oldest first, at most [`UNDO_LEVELS`].
    undo: Vec<Page>,
    /// Pages undone, to go forward to again, the last undone last.
    redo: Vec<Page>,
    /// Where the page's top-left corner was drawn last frame, in screen points.
    origin: Pos2,
    /// The project file open in the editor, when one is.
    project: Option<OpenProject>,
    /// The pictures the pages name, found on disk and read once.
    pub images: Images,
    /// The page renderer on the GPU, once [`Editor::attach_gpu`] gave it one.
    view: Option<Arc<Mutex<PageView>>>,
}

/// The page renderer's state in the editor: vello on egui's GPU, rendering into a texture egui
/// shows.
struct PageView {
    gpu: page_render::Gpu,
    /// egui's renderer, to show the page texture through.
    egui: Arc<RwLock<egui_wgpu::Renderer>>,
    /// The page texture and its id in egui.
    texture: Option<(wgpu::Texture, egui::TextureId)>,
    /// What the texture holds: the page, its size in pixels and the pictures' generation
    /// ([`Images::generation`]), to render again only on a change.
    rendered: Option<(Page, (u32, u32), u64)>,
}

impl std::fmt::Debug for PageView {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PageView").field("rendered", &self.rendered.is_some()).finish()
    }
}

/// A project file open in the editor: its pages, the folder it is kept in, and which page is shown.
#[derive(Debug, Clone)]
struct OpenProject {
    /// The project's pages. The shown page lives in [`Editor::page`] while it is shown, so its
    /// entry here is out of date until the page is switched or [`Editor::project`] is asked.
    pages: ProjectPages,
    /// The folder that holds the project file and its `Resources`.
    folder: Option<PathBuf>,
    /// The index of the page shown.
    current: usize,
    /// Each page's Undo, Redo and extras marks, kept while another page is shown.
    kept: Vec<PageState>,
}

/// What the editor keeps for a page that is not shown.
#[derive(Debug, Clone, Default)]
struct PageState {
    undo: Vec<Page>,
    redo: Vec<Page>,
    uses: Vec<(ItemId, Extra)>,
}

impl Editor {
    /// An editor on a project file's first page, nothing selected. The file's folder is kept
    /// ([`Editor::folder`]): it holds the `Resources` the pictures are copied into.
    pub fn open(path: &Path, extras: Extras) -> Result<Editor, String> {
        let document = Document::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
        let folder = path.parent().map(Path::to_path_buf);
        Editor::from_project(ProjectPages::load(&document), folder, extras)
            .map_err(|e| format!("{}: {e}", path.display()))
    }

    /// An editor on a project's first page, nothing selected. `folder` is the folder that holds
    /// the project file, when there is one. A project with no pages cannot be shown.
    pub fn from_project(
        pages: ProjectPages,
        folder: Option<PathBuf>,
        extras: Extras,
    ) -> Result<Editor, String> {
        let Some(first) = pages.pages.first() else {
            return Err("the project has no pages".to_string());
        };
        let mut editor = Editor::new(first.page.clone(), extras);
        if let Some(folder) = &folder {
            editor.images.add_project(folder);
        }
        let kept = vec![PageState::default(); pages.pages.len()];
        editor.project = Some(OpenProject { pages, folder, current: 0, kept });
        Ok(editor)
    }

    /// The project open in the editor, with the shown page's edits in it; `None` on a lone page.
    pub fn project(&self) -> Option<ProjectPages> {
        let open = self.project.as_ref()?;
        let mut pages = open.pages.clone();
        pages.pages[open.current].page = self.page.clone();
        Some(pages)
    }

    /// The folder that holds the open project file, when there is one.
    pub fn folder(&self) -> Option<&Path> {
        self.project.as_ref()?.folder.as_deref()
    }

    /// How many pages there are to switch between: the project's pages, or 1 on a lone page.
    pub fn page_count(&self) -> usize {
        self.project.as_ref().map_or(1, |p| p.pages.pages.len())
    }

    /// The index of the page shown, from 0.
    pub fn page_index(&self) -> usize {
        self.project.as_ref().map_or(0, |p| p.current)
    }

    /// A page's tab text ("Page 1"), as the project names it.
    pub fn page_name(&self, index: usize) -> Option<String> {
        match &self.project {
            Some(p) => p.pages.pages.get(index).map(|lp| lp.name().to_string()),
            None => (index == 0).then(|| "Page 1".to_string()),
        }
    }

    /// Show another page of the project. The shown page's edits, Undo and Redo are kept for when
    /// it is shown again; the selection is cleared. Returns false when there is no such page.
    pub fn show_page(&mut self, index: usize) -> bool {
        let Some(open) = self.project.as_mut() else { return index == 0 };
        if index >= open.pages.pages.len() {
            return false;
        }
        if index == open.current {
            return true;
        }
        let leaving = open.current;
        open.pages.pages[leaving].page =
            std::mem::replace(&mut self.page, open.pages.pages[index].page.clone());
        open.kept[leaving] = PageState {
            undo: std::mem::take(&mut self.undo),
            redo: std::mem::take(&mut self.redo),
            uses: std::mem::take(&mut self.uses),
        };
        let shown = std::mem::take(&mut open.kept[index]);
        (self.undo, self.redo, self.uses) = (shown.undo, shown.redo, shown.uses);
        open.current = index;
        self.selected = None;
        self.gesture = None;
        self.before_gesture = None;
        true
    }

    /// Show the next page (Page Down). Returns false on the last page.
    pub fn next_page(&mut self) -> bool {
        let next = self.page_index() + 1;
        next < self.page_count() && self.show_page(next)
    }

    /// Show the previous page (Page Up). Returns false on the first page.
    pub fn previous_page(&mut self) -> bool {
        let i = self.page_index();
        i > 0 && self.show_page(i - 1)
    }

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

    /// The selected item's handles and where each is drawn, in screen points (as drawn last
    /// frame). Empty when nothing is selected.
    pub fn handles(&self) -> Vec<(Handle, Pos2)> {
        let Some(item) = self.selected.and_then(|id| self.page.get(id)) else {
            return Vec::new();
        };
        let c = self.screen_corners(&item.placement);
        let mid = |a: Pos2, b: Pos2| a + (b - a) / 2.0;
        let centre = self.to_screen(centre(&item.placement));
        let out = (c[1] - centre).normalized() * ROTATE_OFFSET;
        let mut v = Vec::with_capacity(9);
        for (i, p) in c.iter().enumerate() {
            v.push((Handle::Corner(i), *p));
        }
        for i in 0..4 {
            v.push((Handle::Side(i), mid(c[i], c[(i + 1) % 4])));
        }
        v.push((Handle::Rotate, c[1] + out));
        v
    }

    /// The handle of the selected item under this screen point, if any.
    pub fn handle_at(&self, screen: Pos2) -> Option<Handle> {
        let reach = HANDLE_SIDE / 2.0 + 2.0;
        self.handles()
            .into_iter()
            .find(|(h, p)| {
                let d = screen - *p;
                match h {
                    Handle::Rotate => d.length() <= ROTATE_RADIUS + 2.0,
                    _ => d.x.abs() <= reach && d.y.abs() <= reach,
                }
            })
            .map(|(h, _)| h)
    }

    /// Whether there is a change to undo.
    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    /// Whether there is an undone change to do again.
    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    /// Take back the last move, resize or rotation. Returns false when there is none.
    pub fn undo(&mut self) -> bool {
        let Some(page) = self.undo.pop() else { return false };
        self.redo.push(std::mem::replace(&mut self.page, page));
        self.after_history();
        true
    }

    /// Do again the last change undone. Returns false when there is none.
    pub fn redo(&mut self) -> bool {
        let Some(page) = self.redo.pop() else { return false };
        self.undo.push(std::mem::replace(&mut self.page, page));
        self.after_history();
        true
    }

    /// Record the page as it was before a change, so Undo can go back to it. Clears Redo.
    pub fn remember(&mut self, before: Page) {
        if before == self.page {
            return;
        }
        self.undo.push(before);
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
                    let edge = Stroke::new(1.0, colour(SELECTED_OUTLINE));
                    for (handle, p) in self.handles() {
                        if handle == Handle::Rotate {
                            // A circle out from the top-right corner, joined to it by a line.
                            painter.line_segment([pts[1], p], edge);
                            painter.circle(p, ROTATE_RADIUS, Color32::WHITE, edge);
                            continue;
                        }
                        let r = Rect::from_center_size(p, Vec2::splat(HANDLE_SIDE));
                        painter.rect_filled(r, CornerRadius::ZERO, Color32::WHITE);
                        painter.rect_stroke(r, CornerRadius::ZERO, edge, egui::StrokeKind::Inside);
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

    /// Draw the page with its pictures through vello on egui's GPU, from then on (see
    /// [`page_render`]). Without it the editor draws plain stand-ins for pictures. An error when
    /// vello cannot start on that device.
    pub fn attach_gpu(&mut self, render_state: &egui_wgpu::RenderState) -> Result<(), String> {
        let gpu = page_render::Gpu::new(render_state.device.clone(), render_state.queue.clone())?;
        let view =
            PageView { gpu, egui: render_state.renderer.clone(), texture: None, rendered: None };
        self.view = Some(Arc::new(Mutex::new(view)));
        Ok(())
    }

    /// Whether the page is drawn through vello (a GPU was attached).
    pub fn on_gpu(&self) -> bool {
        self.view.is_some()
    }

    /// Render the page into the page texture when it changed, and paint the texture over
    /// `page_rect`. Returns false when there is no GPU, or the render failed (then egui's painter
    /// draws the page instead).
    fn paint_page_texture(
        &mut self,
        ctx: &egui::Context,
        painter: &egui::Painter,
        page_rect: Rect,
    ) -> bool {
        let Some(view) = self.view.clone() else { return false };
        let Ok(mut view) = view.lock() else { return false };
        // One texture pixel per screen pixel.
        let ppp = ctx.pixels_per_point();
        let pixels_per_inch = f64::from(self.points_per_inch * ppp);
        let size = page_render::pixel_size(&self.page, pixels_per_inch);
        let stale_size = view.texture.as_ref().is_none_or(|(t, _)| {
            let s = t.size();
            (s.width, s.height) != size
        });
        if stale_size {
            let texture = view.gpu.texture(size.0, size.1);
            let tex_view = texture.create_view(&Default::default());
            let device = view.gpu.device.clone();
            let filter = wgpu::FilterMode::Linear;
            let id = match view.texture.take() {
                Some((_, id)) => {
                    view.egui
                        .write()
                        .update_egui_texture_from_wgpu_texture(&device, &tex_view, filter, id);
                    id
                }
                None => view.egui.write().register_native_texture(&device, &tex_view, filter),
            };
            view.texture = Some((texture, id));
            view.rendered = None;
        }
        let generation = self.images.generation();
        let fresh = view
            .rendered
            .as_ref()
            .is_some_and(|(p, s, g)| *p == self.page && *s == size && *g == generation);
        if !fresh {
            let scene = page_render::scene(&self.page, &mut self.images, pixels_per_inch);
            let PageView { gpu, texture, .. } = &mut *view;
            let Some((texture, _)) = texture.as_ref() else { return false };
            if let Err(e) = gpu.render(&scene, texture) {
                eprintln!("page render: {e}");
                return false;
            }
            view.rendered = Some((self.page.clone(), size, generation));
        }
        let Some((_, id)) = view.texture.as_ref() else { return false };
        let uv = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
        painter.image(*id, page_rect, uv, Color32::WHITE);
        true
    }

    /// The page tabs above the page, one per page of the project, named as the project names
    /// them ("Page 1", "Page 2"...), as in the original. A click on a tab shows its page.
    fn page_tabs(&mut self, ui: &mut egui::Ui) {
        let mut pick = None;
        ui.horizontal(|ui| {
            for i in 0..self.page_count() {
                let name = self.page_name(i).unwrap_or_default();
                if ui.selectable_label(i == self.page_index(), name).clicked() {
                    pick = Some(i);
                }
            }
        });
        if let Some(i) = pick {
            self.show_page(i);
        }
    }

    /// Ctrl+Z undoes, Ctrl+Y (or Ctrl+Shift+Z) redoes, as in the original's Edit menu; Page Up
    /// and Page Down show the previous and next page, as in its Page menu.
    fn handle_keys(&mut self, ctx: &egui::Context) {
        // A text field being typed in keeps its own keys (and its own undo).
        if ctx.egui_wants_keyboard_input() {
            return;
        }
        let (previous, next) = ctx.input_mut(|i| {
            let previous = i.consume_key(egui::Modifiers::NONE, egui::Key::PageUp);
            let next = i.consume_key(egui::Modifiers::NONE, egui::Key::PageDown);
            (previous, next)
        });
        if previous {
            self.previous_page();
        }
        if next {
            self.next_page();
        }
        let (undo, redo) = ctx.input_mut(|i| {
            let redo = i.consume_key(egui::Modifiers::COMMAND, egui::Key::Y)
                || i.consume_key(egui::Modifiers::COMMAND | egui::Modifiers::SHIFT, egui::Key::Z);
            let undo = i.consume_key(egui::Modifiers::COMMAND, egui::Key::Z);
            (undo, redo)
        });
        if undo {
            self.undo();
        }
        if redo {
            self.redo();
        }
    }

    /// Carry the drag in progress to this screen point.
    fn drag_to(&mut self, at: Pos2, shift: bool) {
        let point = self.to_page(at);
        match self.gesture.clone() {
            Some(Gesture::Move { item, last }) => {
                self.move_by(item, point.0 - last.0, point.1 - last.1);
                self.gesture = Some(Gesture::Move { item, last: point });
            }
            // Back where the drag started: the item is as it was.
            Some(Gesture::Handle { item, start, from, .. }) if point == from => {
                self.place(item, start);
            }
            Some(Gesture::Handle { item, handle: Handle::Rotate, start, from }) => {
                self.place(item, rotated(&start, from, point));
            }
            Some(Gesture::Handle { item, handle, start, from }) => {
                let Some(kind) = self.page.get(item).map(|it| it.kind.clone()) else { return };
                let keep = keeps_aspect(&kind, handle, shift);
                // The handle follows the pointer, wherever on the handle it was grabbed.
                let at = handle_point(&start, handle);
                let to = (at.0 + point.0 - from.0, at.1 + point.1 - from.1);
                self.place(item, resized(&start, handle, to, keep));
            }
            None => {}
        }
    }

    fn handle_pointer(&mut self, response: &egui::Response) {
        let shift = response.ctx.input(|i| i.modifiers.shift);
        if response.drag_started() {
            // egui starts a drag only after the pointer has moved a little: grab the item (or
            // handle) where the button went down, so the change is not short by that distance.
            let pressed = response.ctx.input(|i| i.pointer.press_origin());
            if let Some(at) = pressed.or(response.interact_pointer_pos()) {
                let grabbed = self.to_page(at);
                let on_handle = self.handle_at(at).zip(self.selected);
                self.gesture = match on_handle {
                    Some((handle, item)) => {
                        let start = self.page.get(item).map(|it| it.placement);
                        start.map(|start| Gesture::Handle { item, handle, start, from: grabbed })
                    }
                    None => {
                        self.click(grabbed);
                        self.selected.map(|item| Gesture::Move { item, last: grabbed })
                    }
                };
                self.before_gesture = self.gesture.as_ref().map(|_| self.page.clone());
            }
            if let Some(at) = response.interact_pointer_pos() {
                self.drag_to(at, shift);
            }
        } else if response.dragged() {
            if let Some(at) = response.interact_pointer_pos() {
                self.drag_to(at, shift);
            }
        } else if response.drag_stopped() {
            self.gesture = None;
            if let Some(before) = self.before_gesture.take() {
                self.remember(before);
            }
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
