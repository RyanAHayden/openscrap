//! The Clipart Search tab of Object > Embellishment: find free clipart on the internet, and put
//! the one clicked on the page. The searching itself is in [`crate::online_search`].

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use egui::{
    Align, Align2, Button, Color32, CornerRadius, FontId, Key, Layout, Rect, RichText, Role,
    ScrollArea, Sense, TextEdit, Ui, UiBuilder, WidgetInfo, pos2, vec2,
};

use super::open::Picture;
use super::picture_loader::{Failed, Loader};
use super::picture_picker::{FILE, Face, SIDE, tile, white};
use super::readable::readable;
use crate::online_search::clipart::{self, More, Part, Services};
use crate::online_search::{Found, Http, SearchError};

/// What the tab is called.
pub(super) const TAB: &str = "Clipart Search";
/// The room for the words, and for what is said under the pictures.
const TOP: f32 = 34.0;
const FOOT: f32 = 28.0;
/// What a picture is called when its title cannot be drawn.
const UNNAMED: &str = "Clipart";

/// What is said while a busy service is waited for.
pub(super) const WAITING: &str = "The online search is busy.\nTrying again for up to a minute...";

/// What is asked of the internet.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Task {
    Search,
    More(More),
    Add(Found),
}

/// What a task gives back.
enum Done {
    Part(Part),
    File(PathBuf),
}

#[derive(Debug, Default)]
struct State {
    /// The words as typed, and those searched for.
    words: String,
    asked: String,
    found: Arc<Vec<Found>>,
    more: Option<More>,
    busy: Option<Task>,
    /// Since when, and whether that waits for a service that is busy.
    since: Option<Instant>,
    waiting: bool,
    failed: Option<(SearchError, Task)>,
    /// The picture that is ready to be put on the page.
    file: Option<PathBuf>,
    /// Counts the tasks: the answer of an older one is not wanted any more.
    turn: u64,
    /// Counts the searches: each list starts at its top.
    list: u64,
    /// Whether the words are to have the keyboard.
    focus: bool,
}

/// The clipart search. What was found stays for the next time the window opens. Copies share it.
#[derive(Debug, Clone)]
pub struct Clipart {
    http: Http,
    services: Services,
    /// Where clipart is downloaded to. A saved scrapbook has its own copy; one that is not saved
    /// yet uses this one.
    folder: PathBuf,
    state: Arc<Mutex<State>>,
    small: Loader,
}

impl Default for Clipart {
    fn default() -> Clipart {
        let folder = format!("{}-clipart-{}", crate::NAME, std::process::id());
        let folder = std::env::temp_dir().join(folder);
        Clipart::new(Http::of_app(), Services::default(), folder)
    }
}

impl Clipart {
    /// A search that asks these services and downloads to this folder.
    pub fn new(http: Http, services: Services, folder: PathBuf) -> Clipart {
        let asked = http.clone();
        let small = Loader::trying_again(http.pause, move |address, side| {
            asked.small(&address.to_string_lossy(), side).map_err(|why| match why {
                // It was asked several times already.
                SearchError::Busy => Failed::ForGood,
                _ => Failed::TryAgain,
            })
        });
        Clipart { http, services, folder, state: Arc::default(), small }
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The tab is opened.
    pub(super) fn open(&self) {
        self.state().focus = true;
    }

    /// The tab is left: what was clicked is not put on the page any more, and no search goes on.
    pub(super) fn leave(&self) {
        let mut state = self.state();
        state.file = None;
        if let Some(stopped) = state.busy.take() {
            state.turn += 1;
            state.waiting = false;
            if stopped == Task::Search {
                // Nothing was found, but not because there is nothing.
                state.asked.clear();
            }
        }
    }

    /// The downloaded picture to put on the page, once.
    pub(super) fn take_file(&self) -> Option<PathBuf> {
        self.state().file.take()
    }

    /// Where the rest of what was found is.
    pub(super) fn more(&self) -> bool {
        let state = self.state();
        state.more.is_some() && state.busy.is_none()
    }

    pub(super) fn load_more(&self, ctx: &egui::Context) {
        let more = self.state().more;
        if let Some(more) = more {
            self.start(ctx, Task::More(more));
        }
    }

    /// Do this on a thread of its own. It takes the place of what is still being done.
    fn start(&self, ctx: &egui::Context, task: Task) {
        let mut state = self.state();
        if task == Task::Search {
            let words = state.words.trim().to_string();
            if words.is_empty() {
                return;
            }
            state.asked = words;
            state.found = Arc::default();
            state.more = None;
            state.list += 1;
            self.small.start_over();
            self.small.forget_missing();
        }
        state.turn += 1;
        state.failed = None;
        state.busy = Some(task.clone());
        state.since = Some(Instant::now());
        state.waiting = false;
        let (turn, words) = (state.turn, state.asked.clone());
        drop(state);
        let (all, ctx) = (self.clone(), ctx.clone());
        std::thread::spawn(move || {
            let wanted = |waiting| {
                let mut state = all.state();
                if state.turn != turn {
                    return false;
                }
                if state.waiting != waiting {
                    state.waiting = waiting;
                    drop(state);
                    ctx.request_repaint();
                }
                true
            };
            let part =
                |from| clipart::search_while(&all.http, &all.services, &words, from, &wanted);
            // A drawing that cannot be drawn must not leave the window waiting.
            let done = catch_unwind(AssertUnwindSafe(|| match &task {
                Task::Search => part(None).map(Done::Part),
                Task::More(more) => part(Some(*more)).map(Done::Part),
                Task::Add(found) => all.http.download(found, &all.folder).map(Done::File),
            }));
            let broken = |_| Err(SearchError::Broken("The picture cannot be read.".to_string()));
            let done = done.unwrap_or_else(broken);
            let mut state = all.state();
            if state.turn != turn {
                return;
            }
            state.busy = None;
            state.waiting = false;
            match done {
                Ok(Done::Part(part)) => {
                    Arc::make_mut(&mut state.found).extend(part.found);
                    state.more = part.more;
                }
                Ok(Done::File(file)) => state.file = Some(file),
                Err(why) => state.failed = Some((why, task)),
            }
            drop(state);
            ctx.request_repaint();
        });
    }
}

/// Draw the tab.
pub(super) fn view(ui: &mut Ui, clipart: &Clipart) {
    let all = ui.max_rect();
    let (top, below) = all.split_top_bottom_at_y(all.top() + TOP);
    let (list, foot) = below.split_top_bottom_at_y(below.bottom() - FOOT);
    let mut task = words(ui, top.with_max_y(top.bottom() - 10.0), clipart);

    let state = clipart.state();
    let (found, asked, list_number) = (state.found.clone(), state.asked.clone(), state.list);
    let (busy, failed) = (state.busy.clone(), state.failed.clone());
    // A busy service is often waited for only shortly, and that is not worth a word. This is 5 s
    // with the app's pause.
    let quiet = clipart.http.pause * 5 / 2;
    let quiet = quiet.saturating_sub(state.since.map_or(Duration::ZERO, |since| since.elapsed()));
    let waiting = state.waiting && quiet.is_zero();
    if state.waiting && !waiting {
        ui.ctx().request_repaint_after(quiet);
    }
    drop(state);

    let inside = white(ui, list);
    let again = |ui: &mut Ui| ui.button("Try Again").clicked();
    if found.is_empty() {
        let says = match (&busy, &failed) {
            (Some(_), _) if waiting => WAITING.to_string(),
            (Some(_), _) => format!("Searching for \"{asked}\"..."),
            (_, Some((why, _))) => why.to_string(),
            _ if asked.is_empty() => "Type what you are looking for, such as flower or star, \
                and press Enter.\nAll clipart found here is free to use.\n\
                The words are sent to Wikimedia Commons, or to Openverse when that is busy."
                .to_string(),
            _ => format!("Nothing was found for \"{asked}\".\nTry another word, in English."),
        };
        let place = Rect::from_center_size(inside.center(), vec2(inside.width() - 40.0, 100.0));
        ui.scope_builder(UiBuilder::new().max_rect(place), |ui| {
            ui.vertical_centered(|ui| {
                ui.label(RichText::new(says).size(13.0).strong());
                if let Some((_, failed)) = failed
                    && again(ui)
                {
                    task = Some(failed);
                }
            });
        });
    } else {
        let adding = matches!(busy, Some(Task::Add(_)));
        if let Some(clicked) = pictures(ui, inside, clipart, &found, list_number, !adding) {
            task = Some(Task::Add(clicked));
        }
        let says = match (&busy, &failed) {
            (Some(Task::Add(one)), _) => {
                format!("Adding \"{}\"...", readable(ui, &one.title, UNNAMED))
            }
            (Some(_), _) if waiting => WAITING.replace('\n', " "),
            (Some(_), _) => "Loading more...".to_string(),
            (_, Some((why, _))) => why.to_string().replace('\n', " "),
            _ => format!("{} found. Click one to add it to the page.", found.len()),
        };
        ui.scope_builder(UiBuilder::new().max_rect(foot.with_min_y(foot.top() + 4.0)), |ui| {
            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                if let Some((_, failed)) = failed
                    && again(ui)
                {
                    task = Some(failed);
                }
                let says = RichText::new(says).size(12.0).strong();
                ui.add(egui::Label::new(says).truncate());
            });
        });
    }
    if let Some(task) = task {
        clipart.start(ui.ctx(), task);
        ui.ctx().request_repaint();
    }
}

/// The box for the words, and the Search button.
fn words(ui: &mut Ui, at: Rect, clipart: &Clipart) -> Option<Task> {
    let mut state = clipart.state();
    let mut words = state.words.clone();
    let focus = std::mem::take(&mut state.focus);
    drop(state);
    let (field, button) = at.split_left_right_at_x(at.right() - 84.0);
    let edit = TextEdit::singleline(&mut words)
        .id_salt("clipart words")
        .hint_text("Search for clipart")
        .char_limit(100)
        .align(egui::Align2::LEFT_CENTER);
    let field = ui.put(field.with_max_x(field.right() - 8.0), edit);
    let entered = field.lost_focus() && ui.input(|input| input.key_pressed(Key::Enter));
    if focus || entered {
        field.request_focus();
    }
    if field.changed() {
        clipart.state().words = words;
    }
    let clicked = ui.put(button, Button::new("Search")).clicked();
    (clicked || entered).then_some(Task::Search)
}

/// The pictures found, in rows. Gives back the one clicked.
fn pictures(
    ui: &mut Ui,
    inside: Rect,
    clipart: &Clipart,
    found: &[Found],
    list: u64,
    enabled: bool,
) -> Option<Found> {
    let mut clicked = None;
    let mut inner = ui.new_child(UiBuilder::new().max_rect(inside));
    let ui = &mut inner;
    if !enabled {
        ui.disable();
    }
    ui.set_clip_rect(inside.intersect(ui.clip_rect()));
    ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
    let columns = ((inside.width() - 12.0) / FILE).floor().max(1.0) as usize;
    let area = ScrollArea::vertical().id_salt(("clipart", list)).auto_shrink(false);
    area.show_rows(ui, FILE, found.len().div_ceil(columns), |ui, shown| {
        for row in shown {
            let size = vec2(ui.available_width(), FILE);
            let (row_at, _) = ui.allocate_exact_size(size, Sense::hover());
            for (column, one) in found.iter().skip(row * columns).take(columns).enumerate() {
                let at = row_at.min + vec2(column as f32 * FILE, 0.0);
                let at = Rect::from_min_size(at, vec2(FILE, FILE));
                let small = &clipart.small;
                let (picture, contrast) =
                    small.get_with_contrast(ui.ctx(), one.small.as_ref(), SIDE as u32);
                let missing = if picture == Picture::Missing { ", no preview" } else { "" };
                let id = ("clipart", row * columns + column);
                let face = Face::Found(picture, contrast);
                let title = readable(ui, &one.title, UNNAMED);
                let response = tile(ui, at, id, &title, &face, false, false);
                let badge = one.license.badge();
                let name = format!("{}, {badge}{missing}", one.title);
                response.widget_info(|| WidgetInfo::labeled(Role::Button, enabled, &name));
                draw_badge(ui, at, badge);
                if response.clicked() {
                    clicked = Some(one.clone());
                }
                let by = one.creator.as_ref().map(|by| readable(ui, by, ""));
                let by = by.filter(|by| !by.is_empty());
                let by = by.map(|by| format!("By {by}\n")).unwrap_or_default();
                let about = format!("{title}\n{by}{}\nFrom {}", one.license.name(), one.source);
                response.on_hover_text(about);
            }
        }
    });
    clicked
}

/// The license, in the lower right corner of the small picture in this tile.
pub(super) fn draw_badge(ui: &Ui, tile: Rect, text: &str) {
    let corner = pos2(tile.center().x.floor() + SIDE / 2.0, tile.top() + 5.0 + SIDE);
    let words =
        ui.painter().layout_no_wrap(text.to_string(), FontId::proportional(10.0), Color32::WHITE);
    let place =
        Align2::RIGHT_BOTTOM.anchor_size(corner - vec2(2.0, 2.0), words.size() + vec2(8.0, 2.0));
    ui.painter().rect_filled(place, CornerRadius::same(3), Color32::from_rgb(40, 110, 60));
    ui.painter().galley(place.min + vec2(4.0, 1.0), words, Color32::WHITE);
}
