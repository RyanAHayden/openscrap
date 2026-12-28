//! The Help window: openscrap's own help (docs/help.md) and every menu's commands, a list of
//! topics on the left and the picked topic on the right.

use std::borrow::Cow;

use egui::os::OperatingSystem;
use egui::{FontId, RichText, ScrollArea, Ui, vec2};

use crate::app::colours;
use crate::app::commands::{Action, Command, Entry, MENUS};
use crate::app::extra_mark::{self, BADGE_ROOM};
use crate::features::Extras;

/// The help's text. Each `## ` heading starts a topic; under it are `### ` subheadings,
/// paragraphs and `- ` bullets, each on one line, in plain words with no other markdown.
/// The key to hold is Ctrl in it, for every system.
const TEXT: &str = include_str!("../../../docs/help.md");

const TITLE: FontId = FontId::proportional(20.0);
const HEADING: FontId = FontId::proportional(15.0);
const BODY: FontId = FontId::proportional(13.0);
/// The topic list's width.
const LIST: f32 = 160.0;
/// The window's size when it first opens.
const SIZE: egui::Vec2 = vec2(640.0, 440.0);

/// What a topic shows.
enum Topic {
    /// These lines of the help's text.
    Text(Vec<&'static str>),
    /// A menu's commands.
    Menu(&'static [Entry]),
}

/// The topics with their titles: the help's text, then the menus.
fn topics() -> Vec<(String, Topic)> {
    let mut found: Vec<(String, Topic)> = Vec::new();
    for line in TEXT.lines().filter(|line| !line.is_empty()) {
        if let Some(title) = line.strip_prefix("## ") {
            found.push((title.to_string(), Topic::Text(Vec::new())));
        } else if let Some((_, Topic::Text(lines))) = found.last_mut() {
            lines.push(line);
        }
    }
    let menus = MENUS.iter().map(|m| (format!("{} menu", m.name), Topic::Menu(m.entries)));
    found.extend(menus);
    found
}

/// The place of the topic with this title.
pub(super) fn topic_named(title: &str) -> Option<usize> {
    topics().iter().position(|(name, _)| name == title)
}

/// Show the Help window, on the topic at `picked`. It closes when `picked` becomes `None`.
/// `raise`: it comes to the top, its topic's name in sight.
pub(super) fn show(
    picked: &mut Option<usize>,
    extras: &Extras,
    ctx: &egui::Context,
    over_box: bool,
    raise: bool,
) {
    let Some(mut at) = *picked else { return };
    let mut open = true;
    let shown = egui::Window::new(super::HELP.name)
        .open(&mut open)
        .collapsible(false)
        // One opened from a box is over it.
        .order(if over_box { egui::Order::Foreground } else { egui::Order::Middle })
        .default_size(SIZE)
        // In the middle, clear of the menu bar and toolbars.
        .default_pos(ctx.content_rect().center() - vec2(SIZE.x / 2.0, SIZE.y / 2.0 - 30.0))
        .min_size(vec2(420.0, 200.0))
        .show(ctx, |ui| {
            let topics = topics();
            let tall = ui.available_height();
            ui.horizontal_top(|ui| {
                ScrollArea::vertical().id_salt("help topics").max_height(tall).show(ui, |ui| {
                    ui.vertical(|ui| {
                        ui.set_width(LIST);
                        for (index, (title, _)) in topics.iter().enumerate() {
                            let title = RichText::new(title).font(BODY);
                            let row = ui.selectable_label(index == at, title);
                            if raise && index == at {
                                row.scroll_to_me(None);
                            }
                            if row.clicked() {
                                at = index;
                            }
                        }
                    });
                });
                ui.separator();
                // Each topic keeps its own place, so a new one starts at its top.
                ScrollArea::vertical()
                    .id_salt(("help topic", at))
                    .max_height(tall)
                    .auto_shrink(false)
                    .show(ui, |ui| ui.vertical(|ui| topic(ui, &topics[at], extras)));
            });
        });
    if let Some(shown) = shown.filter(|_| raise) {
        ctx.move_to_top(shown.response.layer_id);
    }
    *picked = open.then_some(at);
}

fn topic(ui: &mut Ui, (title, topic): &(String, Topic), extras: &Extras) {
    let colours = colours::text::of(ui.ctx());
    ui.label(RichText::new(title).font(TITLE).color(colours.ink));
    ui.add_space(6.0);
    match topic {
        Topic::Text(lines) => {
            for line in lines {
                let line = with_keys_of(line, ui.ctx().os());
                if let Some(subheading) = line.strip_prefix("### ") {
                    ui.add_space(4.0);
                    ui.label(RichText::new(subheading).font(HEADING).color(colours.ink));
                    ui.add_space(3.0);
                    continue;
                }
                match line.strip_prefix("- ") {
                    Some(bullet) => {
                        ui.horizontal_top(|ui| {
                            ui.label(RichText::new("•").font(BODY).color(colours.ink));
                            // Its own column, so a long bullet wraps beside its dot.
                            ui.vertical(|ui| {
                                ui.label(RichText::new(bullet).font(BODY).color(colours.ink))
                            });
                        });
                    }
                    None => {
                        ui.label(RichText::new(line).font(BODY).color(colours.ink));
                    }
                }
                ui.add_space(3.0);
            }
        }
        Topic::Menu(entries) => commands(ui, entries, extras),
    }
}

/// A line of the help's text with the key to hold on this system: it says Ctrl, which is Command on
/// a Mac, as in the menus' shortcuts.
fn with_keys_of(line: &str, os: OperatingSystem) -> Cow<'_, str> {
    if os.is_mac() { line.replace("Ctrl", "Command").into() } else { line.into() }
}

/// The commands of a menu, each submenu's under its name.
fn commands(ui: &mut Ui, entries: &[Entry], extras: &Extras) {
    let colours = colours::text::of(ui.ctx());
    for entry in entries {
        match entry {
            Entry::Line | Entry::Recent(_) | Entry::OwnToolbars(_) => {}
            Entry::Command(command) if extra_mark::is_shown(command, extras) => {
                describe(ui, command, extras);
            }
            Entry::Command(_) => {}
            Entry::Menu(name, entries) => {
                ui.add_space(4.0);
                ui.label(RichText::new(*name).font(HEADING).color(colours.ink));
                ui.indent(*name, |ui| commands(ui, entries, extras));
                ui.add_space(4.0);
            }
        }
    }
}

/// A command's name and shortcut, and what it does under them.
fn describe(ui: &mut Ui, command: &Command, extras: &Extras) {
    let colours = colours::text::of(ui.ctx());
    let named = ui.horizontal(|ui| {
        ui.label(RichText::new(command.name).font(BODY).color(colours.ink).strong());
        let shortcut = command.shortcut_text_in(ui.ctx());
        if !shortcut.is_empty() {
            ui.label(RichText::new(shortcut).font(BODY).color(colours.quiet));
        }
        if matches!(command.action, Action::NotBuilt) {
            ui.label(RichText::new("(not built yet)").font(BODY).color(colours.quiet).italics());
        }
        let room = command.extra.map_or(0.0, |_| BADGE_ROOM);
        ui.add_space(room);
        room
    });
    if let Some(highlight) = command.extra.and_then(|extra| extras.highlight(extra)) {
        let place = named.response.rect.expand2(vec2(3.0, 1.0));
        extra_mark::mark(ui.painter(), place, place.right() - named.inner, highlight);
    }
    ui.label(RichText::new(command.help).font(BODY).color(colours.quiet));
    ui.add_space(5.0);
}
