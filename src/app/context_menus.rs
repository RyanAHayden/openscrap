//! The right-click menus: the page's and an object's, with the command table's commands
//! (`research/right-click-menus.md`).

use egui::{Align, Id, LayerId, Layout, Order, Popup, PopupCloseBehavior, PopupKind, Pos2};

use super::commands::{Command, Entry};
use super::{App, align, edit, effects, menus, object, page};
use crate::model::ItemKind;

/// What the right-click menus keep from one frame to the next.
#[derive(Debug, Clone, Default)]
pub struct ContextMenus {
    /// The menu that is open.
    open: Option<Opened>,
    /// How many were opened: each is a menu of its own, at its own place.
    count: usize,
}

#[derive(Debug, Clone, Copy)]
struct Opened {
    /// Where the right-click was, on the screen.
    at: Pos2,
    /// The same place on the page, in inches.
    point: (f64, f64),
    /// Whether it was on an object.
    on_object: bool,
}

/// Paste, with what is pasted going where the right-click was.
pub static PASTE_HERE: Command = edit::PASTE.on_app(paste_here, |app| app.editor.can_paste());

// The six Add items, whose names end in dots here.
static PHOTO: Command = Command { name: "Photo...", ..object::PHOTO };
static EMBELLISHMENT: Command = Command { name: "Embellishment...", ..object::EMBELLISHMENT };
static PAPER_SCRAP: Command = Command { name: "Paper Scrap...", ..object::PAPER_SCRAP };
static CAPTION: Command = Command { name: "Caption...", ..object::CAPTION };
static RIBBON_TEXT: Command = Command { name: "Ribbon Text...", ..object::RIBBON_TEXT };

/// The page's menu.
static PAGE: &[Entry] = &[
    Entry::Command(&PASTE_HERE),
    Entry::Line,
    Entry::Command(&PHOTO),
    Entry::Command(&EMBELLISHMENT),
    Entry::Command(&PAPER_SCRAP),
    Entry::Line,
    Entry::Command(&CAPTION),
    Entry::Command(&RIBBON_TEXT),
    Entry::Command(&object::JOURNAL_TEXT),
    Entry::Line,
    Entry::Command(&page::SAVE_AS_IMAGE),
    Entry::Line,
    Entry::Command(&page::SETTINGS),
];

/// An object's menu. A locked one has Unlock for Lock, only a photo or an embellishment has Effects
/// and Clear image, and only a text has Bendable.
fn object_menu(app: &App) -> Vec<Entry> {
    let editor = &app.editor;
    let lock = if editor.can_unlock() { &object::UNLOCK } else { &edit::LOCK };
    let dominant = editor.selected.and_then(|id| editor.page.get(id));
    let is_text = dominant.is_some_and(|item| matches!(item.kind, ItemKind::Text(_)));
    let is_picture = dominant.is_some_and(|item| {
        matches!(item.kind, ItemKind::Photo { .. } | ItemKind::Embellishment { .. })
    });
    let mut entries = vec![
        Entry::Command(&object::PROPERTIES),
        Entry::Line,
        Entry::Command(&edit::CUT),
        Entry::Command(&edit::COPY),
        Entry::Command(&edit::DELETE),
        Entry::Line,
        Entry::Menu("Align", align::MENU),
        Entry::Menu("Arrange", edit::ARRANGE),
    ];
    if is_picture {
        entries.push(Entry::Menu("Effects", effects::MENU));
    }
    entries.extend([
        Entry::Line,
        Entry::Command(&edit::GROUP),
        Entry::Command(&edit::UNGROUP),
        Entry::Line,
        Entry::Command(lock),
        Entry::Command(&edit::PIN),
        Entry::Command(&edit::UNPIN),
        Entry::Line,
    ]);
    if is_picture {
        entries.push(Entry::Command(&object::CLEAR_IMAGE));
    }
    entries.push(Entry::Command(&object::RESTORE_ASPECT));
    if is_text {
        entries.push(Entry::Command(&object::BENDABLE));
    }
    entries.extend([Entry::Line, Entry::Command(&object::SAVE_AS_PNG)]);
    entries
}

/// Show the right-click menu that is open, and run what is picked in it.
pub(super) fn show(app: &mut App, ctx: &egui::Context) {
    if let Some(at) = right_clicked(app, ctx) {
        // On a bending line of the selected text a right-click adds a control dot, with no menu.
        if app.editor.add_control_dot(at) {
            app.context_menus.open = None;
            ctx.request_repaint();
            return;
        }
        let point = app.editor.to_page(at);
        let on_object = app.editor.right_click(at);
        app.context_menus.count += 1;
        app.context_menus.open = Some(Opened { at, point, on_object });
        // The page was drawn before the selection changed.
        ctx.request_repaint();
    }
    let Some(opened) = app.context_menus.open else { return };
    // A key can take the object away while its menu is open.
    if opened.on_object && app.editor.selection().is_empty() {
        app.context_menus.open = None;
        return;
    }
    let entries = if opened.on_object { object_menu(app) } else { PAGE.to_vec() };
    let (mut stays, mut picked) = (true, None);
    let id = Id::unique(("right-click menu", app.context_menus.count));
    Popup::new(id, ctx.clone(), opened.at, LayerId::background())
        .kind(PopupKind::Menu)
        .layout(Layout::top_down_justified(Align::Min))
        .style(menus::menu_look as fn(&mut egui::Style))
        // A click on a greyed row leaves the menu open.
        .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
        .open_bool(&mut stays)
        .show(|ui| menus::rows(&entries, app, ui, &mut picked));
    if let Some(command) = picked {
        command.run(app);
        ctx.request_repaint();
    }
    if picked.is_some() || !stays {
        app.context_menus.open = None;
    }
}

/// Where the page, or the stage round it, was right-clicked this frame, with nothing over it.
fn right_clicked(app: &App, ctx: &egui::Context) -> Option<Pos2> {
    let clicked = ctx.input(|input| input.pointer.secondary_clicked());
    let at = ctx.input(|input| input.pointer.interact_pos()).filter(|_| clicked)?;
    let covered = ctx.layer_id_at(at).is_some_and(|layer| layer.order != Order::Background)
        || ctx.memory(|memory| memory.top_modal_layer().is_some());
    (app.editor.on_stage(at) && !covered).then_some(at)
}

fn paste_here(app: &mut App) {
    match app.context_menus.open {
        Some(opened) => app.editor.paste_at(opened.point),
        None => app.editor.paste(),
    }
}
