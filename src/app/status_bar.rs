//! The status bar along the bottom of the App window: what the command under the pointer does,
//! then the zoom (click it for the zoom list), where the pointer is, and the selected object's
//! position and size, all in page pixels (`research/ui-inventory.md`, section 5).

use egui::{
    Align2, CornerRadius, Id, Popup, PopupCloseBehavior, Rect, RectAlign, Response, Role, Sense,
    Shape, Stroke, Style, Ui, WidgetInfo, pos2, vec2,
};

use super::colours;
use super::commands::Command;
use super::icons::{self, Icon};
use super::menus::{FONT, menu_look, rows};
use super::view::ZOOM_LEVEL;
use super::{App, icons::SIZE};
use crate::editor::{Editor, bounds};

/// The status bar's height.
pub const HEIGHT: f32 = 23.0;
/// What it says while no command is under the pointer.
pub const IDLE: &str = "Press F1 for Help";
/// What it says then when this machine's graphics cannot run the page renderer.
pub const NO_PICTURES: &str = "Pictures cannot be drawn with this computer's graphics";

/// A cell's width.
const CELL: f32 = 89.0;

/// What the cells on the right say.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cells {
    /// The zoom ("36%").
    pub zoom: String,
    /// The page pixel the pointer was last over ("609,1125"); empty until it was over the page.
    pub pointer: String,
    /// The top-left of the box round the selected object, turned as it is; "0,0" for the page.
    pub position: String,
    /// The selected object's own size, unturned ("300x200"), or the page's.
    pub size: String,
}

/// What the cells say about this page editor.
pub fn cells(editor: &Editor) -> Cells {
    let dpi = editor.page_dpi();
    // Whole pixels, cut and not rounded, as the original does. The hair is for inches that do not
    // come out even.
    let pixel = |inches: f64| (inches * dpi + 0.01).floor() as i64;
    let selected = editor.selected.and_then(|id| editor.page.placement(id));
    let corner = selected.map_or((0.0, 0.0), |placement| bounds(&placement)[0]);
    let size = selected.map_or(editor.page.size, |placement| placement.size);
    let pair = |(x, y): (f64, f64)| format!("{},{}", pixel(x), pixel(y));
    Cells {
        zoom: format!("{:.0}%", editor.zoom_percent()),
        pointer: editor.pointer_on_page().map(pair).unwrap_or_default(),
        position: pair(corner),
        size: format!("{}x{}", pixel(size.width), pixel(size.height)),
    }
}

fn explained() -> Id {
    Id::unique("command the status bar explains")
}

/// Show this command's help in the status bar while the pointer is on its menu row or button.
pub fn explain(at: &Response, command: &'static Command) {
    if at.contains_pointer() {
        at.ctx.data_mut(|data| data.insert_temp(explained(), command.help));
    }
}

/// Show the status bar here. Returns the command picked from the zoom list, if any.
pub(super) fn show(app: &App, ui: &mut Ui, bar: Rect) -> Option<&'static Command> {
    let cells = cells(&app.editor);
    let colours = colours::of(ui.ctx());
    ui.painter().rect_filled(bar, CornerRadius::ZERO, colours.bars.face);
    let edge = Stroke::new(1.0, colours.bars.line);
    ui.painter().hline(bar.x_range(), bar.top() + 0.5, edge);

    let mut left = bar.right();
    let mut cell = || {
        left -= CELL;
        Rect::from_min_max(pos2(left, bar.top() + 1.0), pos2(left + CELL, bar.bottom()))
    };
    let (size, position, pointer, zoom) = (cell(), cell(), cell(), cell());
    text_cell(ui, size, "size", icons::size, &cells.size);
    text_cell(ui, position, "position", icons::position, &cells.position);
    text_cell(ui, pointer, "pointer", icons::mouse, &cells.pointer);
    let picked = zoom_cell(app, ui, zoom, &cells.zoom);

    // Last, so the zoom list's rows are explained too.
    let help = ui.ctx().data_mut(|data| data.remove_temp::<&'static str>(explained()));
    let help = help.unwrap_or(if app.no_pictures { NO_PICTURES } else { IDLE });
    let room = Rect::from_min_max(bar.min, pos2(zoom.left(), bar.bottom()));
    say(ui, room, "help", help);
    let at = pos2(bar.left() + 3.0, bar.center().y);
    let painter = ui.painter_at(room);
    painter.text(at, Align2::LEFT_CENTER, help, FONT, colours.words);
    picked
}

/// Give a part of the bar its text for screen readers.
fn say(ui: &mut Ui, at: Rect, name: &str, text: &str) {
    let id = ui.make_persistent_id(("status bar", name));
    let response = ui.interact(at, id, Sense::hover());
    response.widget_info(|| WidgetInfo::labeled(Role::Label, true, text));
}

/// A cell with a line on its left, an icon and a text.
fn text_cell(ui: &mut Ui, cell: Rect, name: &str, icon: Icon, text: &str) {
    say(ui, cell, name, text);
    let painter = ui.painter_at(cell);
    let line = (cell.top() + 2.0)..=(cell.bottom() - 2.0);
    let edge = Stroke::new(1.0, colours::of(ui.ctx()).bars.line);
    painter.vline(cell.left() + 0.5, line, edge);
    draw(ui, cell, 6.0, icon, text);
}

/// An icon and a text this far into a cell.
fn draw(ui: &Ui, cell: Rect, inset: f32, icon: Icon, text: &str) {
    let painter = ui.painter_at(cell);
    let middle = cell.center().y;
    let corner = pos2(cell.left() + inset, (middle - SIZE / 2.0).round());
    icons::draw(&painter, Rect::from_min_size(corner, vec2(SIZE, SIZE)), icon, true);
    let at = pos2(corner.x + SIZE + 3.0, middle);
    painter.text(at, Align2::LEFT_CENTER, text, FONT, colours::of(ui.ctx()).words);
}

/// The zoom, which opens the zoom list above it.
fn zoom_cell(app: &App, ui: &mut Ui, cell: Rect, text: &str) -> Option<&'static Command> {
    let id = ui.make_persistent_id("status bar zoom");
    let response = ui.interact(cell, id, Sense::click());
    response.widget_info(|| WidgetInfo::labeled(Role::Button, true, text));
    draw(ui, cell, 14.0, icons::magnifier, text);
    let tip = pos2(cell.right() - 11.0, cell.center().y + 2.0);
    let arrow = vec![tip, tip + vec2(-4.0, -6.0), tip + vec2(4.0, -6.0)];
    let ink = colours::of(ui.ctx()).bars.zoom_arrow;
    ui.painter().add(Shape::convex_polygon(arrow, ink, Stroke::NONE));

    let mut picked = None;
    Popup::menu(&response)
        .align(RectAlign::TOP_START)
        .gap(0.0)
        .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
        .style(menu_look as fn(&mut Style))
        .show(|ui| rows(ZOOM_LEVEL, app, ui, &mut picked));
    picked
}
