//! The page editor: the page on the grey stage, its items, and the outline of the selected one.
//!
//! First slice of the editor on the picked GUI stack (egui for the app shell, see
//! `research/gui-stack.md`). It shows one [`Page`], selects the item under a click (by its turned
//! frame, so a click on a turned item's corner selects it) and moves it by dragging. The selected
//! item's corner and side handles (and its sides) resize it ([`resized`]), a drag in the rotate
//! zone just outside a corner turns it ([`rotated`]), with the original's pointers ([`Pointer`]);
//! Undo (Ctrl+Z) and Redo (Ctrl+Y) take moves, resizes and turns back and forth, up to
//! [`UNDO_LEVELS`] of them unless the person sets another number ([`EditorPreferences`]).
//! [`Editor::open`] shows a project file's pages, one page tab each.
//!
//! With a GPU ([`Editor::attach_gpu`], done by [`crate::app::run`]) the page, its papers, photos and
//! embellishments are drawn by the page renderer ([`crate::page_render`], vello) into a texture
//! egui shows, text too, each in its layer order; outlines and handles are drawn by egui on top.
//! Without one (tests with no renderer), papers are plain colours, pictures warm stand-ins with
//! their file names, and egui draws the text over them.
//!
//! What is drawn around items is worked out by [`Editor::outlines`], apart from the drawing, so it
//! can be tested without a GPU:
//! - the selected item gets the original's selected-object outline ([`SELECTED_OUTLINE`]) and
//!   corner handles; items selected beside it get the same outline in dashes ([`selection`]). A
//!   group's is green, and a pinned one's maroon and with no handles ([`groups`]);
//! - an item that uses an extra (for example its background removed) gets that extra's
//!   [`Highlight`] (accent outline and badge), and only while the extra is on.

use egui::{
    Align2, Color32, CornerRadius, FontId, Modifiers, Pos2, Rect, Sense, Shape, Stroke, Vec2, pos2,
    vec2,
};

use crate::app::colours::page_editor;
use crate::features::{Extra, Extras, Highlight};
use crate::model::{ItemId, ItemKind, Page, Paper, Placement, Rgba, Size, TextItem};
use crate::page_render::{self, Images};
use crate::project::PublishLocations;
use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

/// The original's default selected-object outline (Preferences > Environment, "Selected"), RGBA.
/// See `research/ui-colours.md`.
pub const SELECTED_OUTLINE: [u8; 4] = [152, 176, 192, 255];

/// The original's default outline of a selected group (Preferences > Environment, "Grouped"), RGBA.
pub const GROUPED_OUTLINE: [u8; 4] = [76, 137, 22, 255];

/// The original's default outline of a selected object that is pinned (Preferences > Environment,
/// "Pinned"), RGBA.
pub const PINNED_OUTLINE: [u8; 4] = [130, 57, 71, 255];

/// The original's default stage colour: the area around the page, RGBA.
pub const STAGE: [u8; 4] = [220, 220, 220, 255];

/// Width of the selected-object outline, in screen points: one pixel in the original.
pub const SELECTED_WIDTH: f32 = 1.0;

/// The dashes round an item selected beside the dominant one: how long each is, and the gap after
/// it, in screen points.
const DASHES: (f32, f32) = (4.0, 3.0);

/// The edge of the rectangle dragged on the empty page to select items, RGBA.
pub const DRAGGED_RECTANGLE: [u8; 4] = [128, 128, 128, 255];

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
    /// Over a control dot, or a bendable caption's line: a drag bends the text.
    Bend,
}

/// One outline the editor draws around an item.
#[derive(Debug, Clone, PartialEq)]
pub struct Outline {
    /// The item it goes round.
    pub item: ItemId,
    /// What kind of outline it is.
    pub kind: OutlineKind,
    /// Its colour, RGBA.
    pub colour: [u8; 4],
    /// The item's four corners in inches on the page: top-left, top-right, bottom-right,
    /// bottom-left of its unturned frame, turned with it.
    pub corners: [(f64, f64); 4],
}

/// Why an outline is drawn.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum OutlineKind {
    /// The item is the dominant selected one: the original's selected outline, with handles unless
    /// it is pinned.
    Selected,
    /// The item is selected beside the dominant one: the same outline in dashes, no handles.
    AlsoSelected,
    /// The box round all the selected items that are not pinned, with handles, shown while Shift is held. Its item is
    /// the dominant one.
    SelectionBox,
    /// The item uses an extra that is on: its accent outline and badge.
    Extra(Highlight),
}

mod add;
mod align;
mod arrange;
mod bend;
mod clipboard;
mod compared;
mod geometry;
mod groups;
mod input;
mod page_settings;
mod pages;
mod picture_effects;
mod picture_properties;
mod pictures;
mod preferences;
mod render;
mod right_click;
mod scroll;
mod selection;
mod snap;
mod text_properties;
mod zoom;

pub use add::{
    CAPTION_WORDS, JOURNAL_WORDS, RIBBON_WORDS, new_caption_box, new_ribbon_box, new_ribbon_box_in,
};
pub use align::{Direction, Edge, Same};
pub use arrange::ARROW_STEPS;
pub use bend::{BendLine, ControlDot, DOT_RADIUS, DOT_REACH};
pub use clipboard::PASTE_SHIFT;
use clipboard::{Clipboard, Pasting};
use geometry::handle_point;
pub use geometry::{
    EDGE_REACH, HANDLE_RADIUS, HANDLE_REACH, Handle, MIN_SIDE, ROTATE_REACH, STAGE_MARGIN,
    StageLayout, UNDO_LEVELS, bounds, contains, corners, distance, fit_scale, handle_under,
    keeps_aspect, lay_out_stage, resize_cursor, resized, resized_together, resizes_with_shift_only,
    rotated, touches, turned_together,
};
use input::Gesture;
pub(crate) use input::keep_tab;
pub use page_settings::{BackgroundPicture, PageSettings};
pub use pages::MAX_PAGES;
use pages::{OpenProject, PageChange};
pub use picture_effects::{EffectFile, grey_png, see_through};
pub use picture_properties::PictureProperties;
pub(crate) use pictures::copied::Copied;
pub use pictures::{fitting_crop, new_picture_size};
pub use preferences::EditorPreferences;
use preferences::handle_edge;
pub(crate) use render::PageDrawer;
use render::PageView;
pub use scroll::BAR;
use selection::Others;
pub use snap::{SNAP_GUIDE, SNAP_REACH, SnapGuide, snap_offset};
pub use text_properties::TextProperties;
use zoom::Zoom;
pub use zoom::{WHEEL_STEP, ZOOM_BOUNDS, ZOOM_LEVELS};

/// One change in the Undo or Redo history.
#[derive(Debug, Clone)]
enum Step {
    /// A change on a page.
    Page {
        /// What the change was, as the Edit menu names it.
        name: &'static str,
        /// The index of the project page it was made on.
        index: usize,
        /// That page on the other side of the change.
        page: Box<Page>,
        /// What was selected when it was made, the dominant item last.
        selection: Vec<ItemId>,
        /// The page's extras marks on that side.
        uses: Vec<(ItemId, Extra)>,
    },
    /// A change to the list of pages: its name, and the change that takes it back.
    List(&'static str, PageChange),
}

impl Step {
    fn name(&self) -> &'static str {
        match self {
            Step::Page { name, .. } | Step::List(name, _) => name,
        }
    }
}

/// The editor's state: the page, the selection and the extras turned on.
#[derive(Debug, Clone)]
pub struct Editor {
    /// The page being edited.
    pub page: Page,
    /// The dominant selected item, if any: the last one selected. Setting it to another item selects
    /// that item alone. To drop the others beside the one it already is, use [`Editor::select`].
    pub selected: Option<ItemId>,
    /// The items selected beside it.
    others: Others,
    /// Align > To Page: whether the Align menu's commands go by the page, not the dominant item.
    pub align_to_page: bool,
    /// Whether what is moved snaps to the other objects and the page. On at first.
    pub snap: bool,
    /// Whether Shift was held last frame.
    shift: bool,
    /// The keys held when the mouse button last went down.
    pressed_with: Modifiers,
    /// The extras the user turned on.
    pub extras: Extras,
    /// Screen points per inch of the page: the zoom. Fit All sets it anew on every frame.
    pub points_per_inch: f32,
    /// Room left free above and left of the stage, in screen points, for the app's rulers.
    pub ruler_room: f32,
    /// What set the zoom.
    zoom: Zoom,
    /// How far right and down the page is scrolled, in screen points.
    scroll: Vec2,
    /// Where a zoom since the last frame wants the page's top-left corner, in place of `scroll`.
    zoomed_corner: Option<Pos2>,
    /// The box round the page's objects, in inches, for the scroll bars: a drag leaves it as it is,
    /// so that nothing scrolls under the pointer.
    objects_box: Rect,
    /// Where the page was seen last frame, scroll bars left out.
    stage: Rect,
    /// The screen's pixels per point, once drawn.
    pixels_per_point: Option<f32>,
    /// The page point (inches) the pointer was last over.
    pointer_on_page: Option<(f64, f64)>,
    /// Items that use an extra (e.g. their background was removed), in the order marked.
    uses: Vec<(ItemId, Extra)>,
    gesture: Option<Gesture>,
    /// The page as it was when the drag in progress started, to undo it.
    before_gesture: Option<Page>,
    /// What the person set in Preferences.
    preferences: EditorPreferences,
    /// Changes to take back, oldest first, at most [`EditorPreferences::undo_levels`]: one history
    /// for the whole project, as the original keeps it.
    undo: Vec<Step>,
    /// Changes undone, to do again, the last undone last.
    redo: Vec<Step>,
    /// What was last cut or copied.
    clipboard: Option<Clipboard>,
    /// Whether that was since the last frame: the system's clipboard is not told yet.
    just_copied: bool,
    /// Reads the text on the system's clipboard; `None` when only Ctrl+V tells of it.
    system_clipboard: Option<fn() -> Option<String>>,
    /// Whether objects were on the system's clipboard when the window last became the active one.
    objects_wait: bool,
    /// Whether the window was the active one last frame.
    was_active: bool,
    /// Pastes from another scrapbook whose pictures are not all here yet, the first one first.
    pastings: VecDeque<Pasting>,
    /// Why the last Paste could not be done, until the app asks for it.
    paste_failure: Option<String>,
    /// The item that was double-clicked, until the app asks for it.
    double_clicked: Option<ItemId>,
    /// The button that opened a window with its second press, until it is let go.
    second_press: pictures::SecondPress,
    /// Where the page's top-left corner was drawn last frame, in screen points.
    origin: Pos2,
    /// The project file open in the editor, when one is.
    project: Option<OpenProject>,
    /// Every page's name and the page as they were when opened or last saved ([`Editor::changed`]).
    saved: Vec<(String, Page)>,
    /// Where the project was last published, as its file says.
    saved_places: PublishLocations,
    /// The pictures the pages name, found on disk and read once.
    pub images: Images,
    /// The page renderer on the GPU, once [`Editor::attach_gpu`] gave it one.
    view: Option<Arc<Mutex<PageView>>>,
    /// What the window last showed of the page, to show again while that renderer is busy.
    painted: Option<render::Painted>,
}

impl Editor {
    /// An editor on this page, nothing selected, at 40 points per inch until a zoom is picked (the
    /// app picks Fit All).
    pub fn new(page: Page, extras: Extras) -> Editor {
        Editor {
            saved: vec![(pages::FIRST_PAGE.to_string(), page.clone())],
            saved_places: PublishLocations::default(),
            page,
            selected: None,
            others: Others::default(),
            align_to_page: false,
            snap: true,
            shift: false,
            pressed_with: Modifiers::NONE,
            extras,
            points_per_inch: 40.0,
            ruler_room: 0.0,
            zoom: Zoom::Unset,
            scroll: Vec2::ZERO,
            zoomed_corner: None,
            objects_box: Rect::NOTHING,
            stage: Rect::ZERO,
            pixels_per_point: None,
            pointer_on_page: None,
            uses: Vec::new(),
            gesture: None,
            before_gesture: None,
            preferences: EditorPreferences::default(),
            undo: Vec::new(),
            redo: Vec::new(),
            clipboard: None,
            just_copied: false,
            system_clipboard: None,
            objects_wait: false,
            was_active: false,
            pastings: VecDeque::new(),
            paste_failure: None,
            double_clicked: None,
            second_press: pictures::SecondPress::default(),
            origin: Pos2::ZERO,
            project: None,
            images: Images::new(),
            view: None,
            painted: None,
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

    /// The object of the topmost item whose turned frame holds this page point (inches). A locked
    /// object lets it through.
    pub fn hit_test(&self, point: (f64, f64)) -> Option<ItemId> {
        let hit = self.page.items().iter().rev().filter(|it| bend::holds(it, point));
        hit.filter_map(|it| self.page.object_of(it.id)).find(|id| !self.page.is_locked(*id))
    }

    /// Click a page point (inches) with no key held ([`Editor::click_with`]).
    pub fn click(&mut self, point: (f64, f64)) {
        self.click_with(point, Modifiers::NONE);
    }

    /// Move an object by this much (inches).
    pub fn move_by(&mut self, item: ItemId, dx: f64, dy: f64) {
        // An object not on the page has nothing to move.
        let _ = self.page.move_by(item, dx, dy);
    }

    /// Give an object a new placement (one not on the page is left alone). A group keeps its shape,
    /// and what is in it goes with it.
    pub fn place(&mut self, item: ItemId, p: Placement) {
        if self.is_group(item) {
            let start = self.page.clone();
            self.page.place_group(&start, item, p);
            return;
        }
        if self.page.move_to(item, p.x, p.y).is_ok() {
            let _ = self.page.resize(item, p.size);
            let _ = self.page.rotate_to(item, p.rotation);
        }
    }

    /// The eight resize handles, on the dominant selected item or on the box round several while
    /// Shift is held, and where each is drawn, in screen points (as drawn last frame). Text that
    /// shows its control dots has them there once Shift is held. Empty when
    /// nothing is selected or the dominant one is pinned. The rotate zone has no handle drawn.
    pub fn handles(&self) -> Vec<(Handle, Pos2)> {
        let Some(frame) = self.handle_frame() else { return Vec::new() };
        let c = self.screen_corners(&frame);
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

    /// The handle of the selection under this screen point, if any: a resize handle, a side, or
    /// the rotate zone just outside a corner ([`handle_under`]). Several items, ribbon text and
    /// bendable captions resize only while Shift is held.
    pub fn handle_at(&self, screen: Pos2) -> Option<Handle> {
        if self.on_idle_handle(screen) {
            return None;
        }
        handle_under(self.screen_corners(&self.handle_frame()?), screen)
    }

    /// The pointer to show at this screen point (as drawn last frame), when no drag is going on.
    pub fn pointer_at(&self, screen: Pos2) -> Pointer {
        let turn = self.handle_frame().map_or(0.0, |frame| frame.rotation);
        if self.bend_grab(screen).is_some() {
            return Pointer::Bend;
        }
        match self.handle_at(screen) {
            Some(Handle::Rotate) => Pointer::Rotate,
            Some(h) => resize_cursor(h, turn).map_or(Pointer::Arrow, Pointer::Resize),
            None if self.moves_from(screen) => Pointer::Move,
            None => Pointer::Arrow,
        }
    }

    /// The pointer of the drag in progress, if any: it keeps the look it started with.
    fn pointer_of_gesture(&self) -> Option<Pointer> {
        match self.gesture.as_ref()? {
            Gesture::Move { .. } => Some(Pointer::Move),
            Gesture::Rectangle { .. } => Some(Pointer::Arrow),
            Gesture::Bend { .. } => Some(Pointer::Bend),
            Gesture::Handle { handle: Handle::Rotate, .. }
            | Gesture::Together { handle: Handle::Rotate, .. } => Some(Pointer::Rotate),
            Gesture::Together { handle, frame, .. } => {
                resize_cursor(*handle, frame.rotation).map(Pointer::Resize)
            }
            Gesture::Handle { item, handle, .. } => {
                let rotation = self.page.placement(*item)?.rotation;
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

    /// What Undo would take back, such as "object move" (`research/undo-names.md`).
    pub fn undo_name(&self) -> Option<&'static str> {
        self.undo.last().map(Step::name)
    }

    /// What Redo would do again.
    pub fn redo_name(&self) -> Option<&'static str> {
        self.redo.last().map(Step::name)
    }

    /// Take back the last change, on whichever page of the project it was made. The page shown stays
    /// shown, unless the change was to the list of pages. Returns false when there is none.
    pub fn undo(&mut self) -> bool {
        self.finish_pastings();
        let Some(step) = self.undo.pop() else { return false };
        let undone = self.swap_step(step);
        self.redo.extend(undone);
        self.after_history();
        true
    }

    /// Do again the last change undone, on whichever page it was made. Returns false when there
    /// is none.
    pub fn redo(&mut self) -> bool {
        let Some(step) = self.redo.pop() else { return false };
        let redone = self.swap_step(step);
        self.undo.extend(redone);
        self.drop_oldest_changes();
        self.after_history();
        true
    }

    /// Put a step's page back and select what the change was made to. Gives back the step that
    /// reverses it.
    fn swap_step(&mut self, step: Step) -> Option<Step> {
        let (name, index, page, selection, uses) = match step {
            Step::Page { name, index, page, selection, uses } => {
                (name, index, page, selection, uses)
            }
            Step::List(name, change) => {
                return self.change_pages(change).map(|back| Step::List(name, back));
            }
        };
        let restored = page.clone();
        let now = Box::new(self.swap_page(index, *page));
        let uses = self.swap_uses(index, uses);
        self.note_restored(index, &restored, &now, &selection);
        Some(Step::Page { name, index, page: now, selection, uses })
    }

    /// Record the page as it was before a change with no name of its own, so Undo can go back to
    /// it. Clears Redo.
    pub fn remember(&mut self, before: Page) {
        self.remember_as("page change", before);
    }

    /// The same for a change the Edit menu names so.
    fn remember_as(&mut self, name: &'static str, before: Page) {
        self.remember_change_to(name, before, self.selection());
    }

    /// The same for a change to these items: Undo selects them again.
    fn remember_change_to(&mut self, name: &'static str, before: Page, selection: Vec<ItemId>) {
        if before == self.page {
            return;
        }
        let (index, uses) = (self.page_index(), self.uses.clone());
        self.remember_step(Step::Page { name, index, page: Box::new(before), selection, uses });
    }

    /// Add a change to the history. Clears Redo.
    fn remember_step(&mut self, step: Step) {
        self.undo.push(step);
        self.drop_oldest_changes();
        self.redo.clear();
    }

    fn after_history(&mut self) {
        self.gesture = None;
        self.before_gesture = None;
        // Items that are gone are no longer selected.
        self.select(self.selection());
    }

    /// The outlines to draw, bottom first: the extras' highlights of items that use an extra that
    /// is on, then the outlines of the selected items on top of them, the dominant one's last.
    pub fn outlines(&self) -> Vec<Outline> {
        let mut out = Vec::new();
        for item in self.page.items() {
            for extra in self.uses(item.id) {
                if let Some(h) = self.extras.highlight(extra) {
                    out.push(Outline {
                        item: item.id,
                        kind: OutlineKind::Extra(h),
                        colour: h.outline,
                        corners: corners(&item.placement),
                    });
                }
            }
        }
        let boxed = self.boxed();
        for (item, placement) in self.selected_placements() {
            let (dominant, pinned) = (Some(item) == self.selected, self.page.is_pinned(item));
            // The box stands for those in it; pinned ones beside it keep their own.
            if boxed && (dominant || !pinned) {
                continue;
            }
            let kind = if dominant { OutlineKind::Selected } else { OutlineKind::AlsoSelected };
            let colour = match self.is_group(item) {
                _ if pinned => self.preferences.pinned,
                true => self.preferences.grouped,
                false => self.preferences.selected,
            };
            out.push(Outline { item, kind, colour, corners: corners(&placement) });
        }
        if boxed && let Some((item, frame)) = self.selected.zip(self.handle_frame()) {
            let (kind, colour) = (OutlineKind::SelectionBox, self.preferences.selected);
            out.push(Outline { item, kind, colour, corners: corners(&frame) });
        }
        out
    }

    /// The page point (inches) under a screen point, as drawn last frame.
    pub fn to_page(&self, screen: Pos2) -> (f64, f64) {
        let d = (screen - self.origin) / self.points_per_inch;
        (d.x as f64, d.y as f64)
    }

    /// Whether this screen point is on the page or the grey stage round it, as drawn last frame.
    pub(crate) fn on_stage(&self, screen: Pos2) -> bool {
        self.stage.contains(screen)
    }

    /// The screen point (as drawn last frame) of a page point in inches.
    pub fn to_screen(&self, page: (f64, f64)) -> Pos2 {
        self.origin + vec2(page.0 as f32, page.1 as f32) * self.points_per_inch
    }

    /// Draw the editor into this UI and handle clicks and drags on the page.
    pub fn ui(&mut self, ui: &mut egui::Ui) {
        keep_tab(ui.ctx());
        self.shift = ui.input(|i| i.modifiers.shift);
        if self.project.is_some() {
            self.page_tabs(ui);
        }
        let mut room = ui.available_rect_before_wrap();
        room.min += Vec2::splat(self.ruler_room);
        let response = ui.allocate_rect(room, Sense::click_and_drag());

        self.look_at_system_clipboard(ui.ctx());
        self.handle_keys(ui.ctx());
        self.go_on_pasting(ui.ctx());
        self.tell_system_clipboard(ui.ctx());
        self.handle_wheel(&response);
        self.lay_out(ui, room);
        let painter = ui.painter_at(self.stage);
        let stage = self.stage_colour(ui.ctx());
        // Filled below, unless the page's picture covers it: painting it twice is slow without a
        // graphics card.
        let below = painter.add(Shape::Noop);
        let page_size =
            vec2(self.page.size.width as f32, self.page.size.height as f32) * self.points_per_inch;
        let page_rect = Rect::from_min_size(self.origin, page_size);

        if !self.second_press.is_held(ui.ctx()) {
            self.handle_pointer(&response);
            self.note_double_click(&response);
        }
        let pointer = response
            .hover_pos()
            .or(response.interact_pointer_pos())
            .map(|at| (at, self.pointer_of_gesture().unwrap_or_else(|| self.pointer_at(at))));
        if let Some((at, _)) = pointer {
            self.pointer_on_page = Some(self.to_page(at));
        }

        // The page with its pictures, through vello, when the editor has a GPU; else egui's
        // painter draws plain stand-ins.
        let on_gpu = self.paint_page_texture(&painter, stage);
        if !(on_gpu && self.page_picture_covers_stage()) {
            painter.set(below, Shape::rect_filled(self.stage, CornerRadius::ZERO, stage));
        }
        if !on_gpu {
            painter.rect_filled(page_rect, CornerRadius::ZERO, paper_colour(&self.page.background));
        }
        let missing = if on_gpu { self.images.known_missing(&self.page) } else { Vec::new() };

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
                OutlineKind::Selected | OutlineKind::AlsoSelected | OutlineKind::SelectionBox => {
                    if outline.kind == OutlineKind::Selected
                        && self.draw_bends(&painter, colour(outline.colour))
                    {
                        continue;
                    }
                    let stroke = Stroke::new(SELECTED_WIDTH, colour(outline.colour));
                    // An upright item's outline and handles go on pixel centres, so the
                    // one-pixel line is crisp, as the original's is; a turned one keeps its
                    // straight, smoothed edges.
                    let upright = outline.kind == OutlineKind::SelectionBox
                        || self
                            .page
                            .placement(outline.item)
                            .is_some_and(|p| p.rotation.rem_euclid(90.0) == 0.0);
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
                    let mut line: Vec<Pos2> = pts.iter().map(|p| snap(*p)).collect();
                    if outline.kind == OutlineKind::AlsoSelected {
                        line.push(line[0]);
                        painter.extend(Shape::dashed_line(&line, stroke, DASHES.0, DASHES.1));
                        continue;
                    }
                    painter.add(Shape::closed_line(line, stroke));
                    let edge = Stroke::new(1.0, colour(handle_edge(outline.colour)));
                    for (_, p) in self.handles() {
                        painter.circle(snap(p), HANDLE_RADIUS, colour(HANDLE_FILL), edge);
                    }
                }
                OutlineKind::Extra(h) => {
                    let stroke = Stroke::new(f32::from(h.outline_width), colour(outline.colour));
                    painter.add(Shape::closed_line(pts.clone(), stroke));
                    draw_badge(&painter, pts[1], h);
                }
            }
        }

        if let Some(Gesture::Rectangle { from, to }) = self.gesture {
            let round = |p: Pos2| {
                pos2(painter.round_to_pixel_center(p.x), painter.round_to_pixel_center(p.y))
            };
            let dragged =
                Rect::from_two_pos(round(self.to_screen(from)), round(self.to_screen(to)));
            let stroke = Stroke::new(1.0, colour(DRAGGED_RECTANGLE));
            painter.rect_stroke(dragged, CornerRadius::ZERO, stroke, egui::StrokeKind::Middle);
        }

        self.draw_snap_guides(&painter);

        match pointer {
            Some((_, Pointer::Arrow)) | None => {}
            Some((_, Pointer::Move)) => ui.ctx().set_cursor_icon(egui::CursorIcon::Move),
            Some((_, Pointer::Resize(icon))) => ui.ctx().set_cursor_icon(icon),
            Some((_, Pointer::Bend)) => ui.ctx().set_cursor_icon(match self.gesture {
                Some(_) => egui::CursorIcon::Grabbing,
                None => egui::CursorIcon::Grab,
            }),
            Some((at, Pointer::Rotate)) => {
                // No system pointer is a curved arrow: hide it and draw one.
                ui.ctx().set_cursor_icon(egui::CursorIcon::None);
                let out = self
                    .handle_frame()
                    .map(|frame| (at - self.to_screen(centre(&frame))).normalized())
                    .unwrap_or(vec2(1.0, 0.0));
                draw_rotate_pointer(&painter, at, out);
            }
        }
    }

    /// The stage's colour: the one the person picked, else the one of the look in use.
    fn stage_colour(&self, ctx: &egui::Context) -> Color32 {
        match self.preferences.stage {
            STAGE => page_editor::of(ctx).stage,
            picked => colour(picked),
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
