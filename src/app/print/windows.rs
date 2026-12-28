//! The Print window, the Print Setup window and the printer's properties.

use egui::{
    Checkbox, ComboBox, Id, Key, Label, Modifiers, Role, TextEdit, Ui, UiBuilder, WidgetInfo, vec2,
};

use super::{Form, Length, Printing, Range, ScalingKind, UNITS};
use crate::app::page_settings::{group, words};
use crate::app::plain_window::{buttons, window as plain_window};
use crate::app::publish_images::{list, row};
use crate::publish::print::Paper;
use crate::publish::print::system::{Colour, Properties, Quality, Sides};

/// How wide the lists of printers and papers are.
const WIDE: f32 = 220.0;

/// What was done in the window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Answer {
    Ok,
    Cancel,
    Help,
    Properties,
}

/// The ids of the fields to type in.
fn field_ids() -> [Id; 5] {
    ["from", "to", "copies", "height", "width"].map(|name| Id::unique(("print", name)))
}

/// Escape and Enter, when they are for this window: Cancel and OK.
fn keys(ctx: &egui::Context, live: bool) -> (bool, bool) {
    // An open list has its keys to itself.
    let live = live && !egui::Popup::is_any_open(ctx);
    let escape = live && ctx.input_mut(|input| input.consume_key(Modifiers::NONE, Key::Escape));
    // Enter on a focused button or list is that one's.
    let free = ctx.memory(|memory| memory.focused()).is_none_or(|at| field_ids().contains(&at));
    (escape, live && free && ctx.input(|input| input.key_pressed(Key::Enter)))
}

/// Draw Print or Print Setup. `live`: it takes keys and clicks.
pub(super) fn window(
    printing: &Printing,
    ctx: &egui::Context,
    form: &mut Form,
    live: bool,
    fresh: bool,
) -> Option<Answer> {
    let (escape, enter) = keys(ctx, live && !fresh);
    let (title, height) = if form.print { ("Print", 434.0) } else { ("Print Setup", 550.0) };
    let answer = plain_window(ctx, title, vec2(480.0, height), |ui| {
        let all = ui.max_rect();
        let (above, foot) = all.split_top_bottom_at_y(all.bottom() - 26.0);
        let fields = UiBuilder::new().max_rect(above);
        let properties = ui.scope_builder(fields, |ui| {
            let properties = group(ui, "Printer", |ui| printer_group(printing, ui, form));
            ui.add_space(6.0);
            if form.print {
                group(ui, "Print range", |ui| range_group(ui, form));
                ui.add_space(6.0);
                group(ui, "Copies", |ui| copies_group(ui, form));
            } else {
                group(ui, "Paper", |ui| paper_group(printing, ui, form));
                ui.add_space(6.0);
                group(ui, "Orientation", |ui| {
                    ui.horizontal(|ui| {
                        ui.radio_value(&mut form.setup.landscape, false, words("Portrait"));
                        ui.radio_value(&mut form.setup.landscape, true, words("Landscape"));
                    });
                });
                ui.add_space(6.0);
                group(ui, "Page Scaling", |ui| scaling_group(ui, form));
            }
            properties
        });
        let (names, answers): (&[&str], &[Answer]) = if form.print {
            (&["OK", "Cancel"], &[Answer::Ok, Answer::Cancel])
        } else {
            (&["OK", "Cancel", "Help"], &[Answer::Ok, Answer::Cancel, Answer::Help])
        };
        let button = buttons(ui, foot, names).map(|at| answers[at]);
        button.or(properties.inner.then_some(Answer::Properties))
    });
    let key = escape.then_some(Answer::Cancel).or(enter.then_some(Answer::Ok));
    answer.or(key).filter(|_| live)
}

/// Which printer, and what is known of it. Returns whether Properties was clicked.
fn printer_group(printing: &Printing, ui: &mut Ui, form: &mut Form) -> bool {
    let printers = printing.printers();
    let shown = match (&form.setup.printer, &printing.found) {
        (Some(name), _) => name.clone(),
        (None, None) => "Looking for printers...".to_string(),
        (None, Some(_)) => "No printer".to_string(),
    };
    let names: Vec<&str> = printers.iter().map(|one| one.name.as_str()).collect();
    let clicked = row(ui, "Name:", true, |ui, _| {
        if let Some(at) = pick(ui, "Name:", WIDE, &shown, &names) {
            form.setup.use_printer(names[at].to_string(), printing);
        }
        let there = form.setup.printer.is_some();
        ui.add_enabled(there, egui::Button::new("Properties...")).clicked()
    });
    let printer = printing.printer(&form.setup).cloned().unwrap_or_default();
    let status = match &printing.found {
        Some(Err(why)) => why,
        _ => &printer.status,
    };
    let told = [
        ("Status:", status),
        ("Type:", &printer.kind),
        ("Where:", &printer.place),
        ("Comment:", &printer.comment),
    ];
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        for (name, text) in told {
            row(ui, name, true, |ui, label| {
                ui.add(Label::new(words(text)).truncate()).labelled_by(label);
            });
        }
    });
    if form.print {
        ui.add(Checkbox::new(&mut form.to_file, words("Print to file")));
    }
    clicked
}

fn range_group(ui: &mut Ui, form: &mut Form) {
    let [from_id, to_id, ..] = field_ids();
    ui.radio_value(&mut form.range, Range::All, words("All"));
    ui.horizontal(|ui| {
        ui.radio_value(&mut form.range, Range::Pages, words("Pages"));
        let mut typed = false;
        for (name, id, text) in [("from:", from_id, &mut form.from), ("to:", to_id, &mut form.to)] {
            let label = ui.label(words(name)).id;
            let field = TextEdit::singleline(text).id(id).desired_width(44.0);
            typed |= ui.add(field).labelled_by(label).changed();
        }
        if typed {
            form.range = Range::Pages;
        }
    });
    ui.radio_value(&mut form.range, Range::Current, words("Current Page"));
}

fn copies_group(ui: &mut Ui, form: &mut Form) {
    let [_, _, copies_id, ..] = field_ids();
    row(ui, "Number of copies:", true, |ui, label| {
        let field = TextEdit::singleline(&mut form.copies).id(copies_id).desired_width(44.0);
        // A file has the pages once.
        ui.add_enabled(!form.to_file, field).labelled_by(label);
        ui.add_space(20.0);
        let several = !form.to_file && form.copies().is_ok_and(|copies| copies > 1);
        ui.add_enabled(several, Checkbox::new(&mut form.collate, words("Collate")));
    });
}

fn paper_group(printing: &Printing, ui: &mut Ui, form: &mut Form) {
    let setup = &mut form.setup;
    let printer = printing.printer(setup);
    let own = printer.map(|one| one.papers.clone()).filter(|papers| !papers.is_empty());
    let papers = own.unwrap_or_else(Paper::all);
    let names: Vec<&str> = papers.iter().map(|one| one.name.as_str()).collect();
    let picked = row(ui, "Size:", true, |ui, _| pick(ui, "Size:", WIDE, &setup.paper.name, &names));
    if let Some(at) = picked {
        setup.paper = papers[at].clone();
        setup.picked_paper = true;
    }
    let automatic = "Automatically Select";
    let sources = printer.map(|one| one.sources.as_slice()).unwrap_or_default();
    let names: Vec<&str> =
        std::iter::once(automatic).chain(sources.iter().map(String::as_str)).collect();
    let shown = setup.source.clone().unwrap_or(automatic.to_string());
    let picked = row(ui, "Source:", true, |ui, _| pick(ui, "Source:", WIDE, &shown, &names));
    if let Some(at) = picked {
        setup.source = at.checked_sub(1).map(|at| sources[at].clone());
    }
}

fn scaling_group(ui: &mut Ui, form: &mut Form) {
    let [.., height_id, width_id] = field_ids();
    let setup = &mut form.setup;
    ui.radio_value(&mut setup.scaling, ScalingKind::Shrink, words("Shrink large pages"));
    ui.radio_value(&mut setup.scaling, ScalingKind::Fit, words("Fit to paper"));
    ui.radio_value(&mut setup.scaling, ScalingKind::Size, words("Scale to size:"));
    let enabled = setup.scaling == ScalingKind::Size;
    length_row(ui, "Height:", "Height units:", height_id, enabled, &mut setup.height);
    length_row(ui, "Width:", "Width units:", width_id, enabled, &mut setup.width);
}

fn length_row(ui: &mut Ui, name: &str, units: &str, id: Id, enabled: bool, length: &mut Length) {
    row(ui, name, enabled, |ui, label| {
        let field = TextEdit::singleline(&mut length.text).id(id).desired_width(60.0);
        ui.add(field).labelled_by(label);
        let names = UNITS.map(|(name, _)| name);
        if let Some(unit) = pick(ui, units, 110.0, names[length.unit], &names) {
            length.use_unit(unit);
        }
    });
}

/// A list to pick one of these from. Returns the place of the one picked. `name`: what a screen
/// reader calls it.
fn pick(ui: &mut Ui, name: &str, width: f32, shown: &str, all: &[&str]) -> Option<usize> {
    let mut picked = None;
    let list = ComboBox::from_id_salt(name).selected_text(shown).width(width).truncate();
    let list = list.height(300.0).show_ui(ui, |ui| {
        for (at, one) in all.iter().enumerate() {
            if ui.selectable_label(*one == shown, *one).clicked() {
                picked = Some(at);
            }
        }
    });
    let (label, enabled) = (format!("{name} {shown}"), ui.is_enabled());
    list.response.widget_info(|| WidgetInfo::labeled(Role::ComboBox, enabled, &label));
    picked
}

/// Draw the printer's properties. Returns whether they were accepted, once they are answered.
pub(super) fn properties(
    ctx: &egui::Context,
    properties: &mut Properties,
    fresh: bool,
) -> Option<bool> {
    let (escape, enter) = keys(ctx, !fresh);
    let own = "Printer's own setting";
    let button = plain_window(ctx, "Printer Properties", vec2(340.0, 160.0), |ui| {
        let all = ui.max_rect();
        let (above, foot) = all.split_top_bottom_at_y(all.bottom() - 26.0);
        ui.scope_builder(UiBuilder::new().max_rect(above), |ui| {
            let sides = [
                (Sides::PrinterDefault, own),
                (Sides::One, "One side"),
                (Sides::LongEdge, "Both, long edge"),
                (Sides::ShortEdge, "Both, short edge"),
            ];
            if let Some(picked) = list(ui, "Sides:", true, properties.sides, &sides) {
                properties.sides = picked;
            }
            let colours = [
                (Colour::PrinterDefault, own),
                (Colour::Colour, "Color"),
                (Colour::Grey, "Grayscale"),
            ];
            if let Some(picked) = list(ui, "Color:", true, properties.colour, &colours) {
                properties.colour = picked;
            }
            let qualities = [
                (Quality::PrinterDefault, own),
                (Quality::Draft, "Draft"),
                (Quality::Normal, "Normal"),
                (Quality::Best, "Best"),
            ];
            if let Some(picked) = list(ui, "Quality:", true, properties.quality, &qualities) {
                properties.quality = picked;
            }
        });
        buttons(ui, foot, &["OK", "Cancel"])
    });
    button.map(|at| at == 0).or(escape.then_some(false)).or(enter.then_some(true))
}
