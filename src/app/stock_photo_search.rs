//! The Stock Photos tab of Select Photo: find photos on the internet that are free to use, and put
//! the one clicked on the page or in the empty photo frame. The searching itself is in
//! [`crate::online_search::photos`].

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use egui::{
    Align, Button, Key, Layout, Rect, RichText, Role, ScrollArea, Sense, TextEdit, Ui, UiBuilder,
    WidgetInfo, vec2,
};

use super::clipart_search::{WAITING, draw_badge};
use super::open::Picture;
use super::picture_loader::{Failed, Loader};
use super::picture_picker::{FILE, Face, SIDE, tile, white};
use super::readable::readable;
use crate::online_search::photos::{self, More, Orientation, Part, Photo, Question, Services};
use crate::online_search::{Http, SearchError};

/// What the tab is called.
pub(super) const TAB: &str = "Stock Photos";
/// The room for the words, and for what is said under the photos.
const TOP: f32 = 34.0;
const FOOT: f32 = 28.0;
/// What a photo is called when its title cannot be drawn.
const UNNAMED: &str = "Photo";
/// The room for the orientations, and for the Search button.
const ORIENTATIONS: f32 = 310.0;
const SEARCH: f32 = 84.0;

/// What is asked of the internet.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Task {
    Search(Question),
    More(More),
    Add(Photo),
}

/// What a task gives back.
enum Done {
    Part(Part),
    File(PathBuf),
}

#[derive(Debug, Default)]
struct State {
    /// The words as typed and the orientation picked, and those searched for.
    typed: Question,
    asked: Question,
    found: Arc<Vec<Photo>>,
    more: Option<More>,
    busy: Option<Task>,
    /// Since when, and whether that waits for a service that is busy.
    since: Option<Instant>,
    waiting: bool,
    failed: Option<(SearchError, Task)>,
    /// The photo that is ready to be put on the page.
    file: Option<PathBuf>,
    /// Counts the tasks: the answer of an older one is not wanted any more.
    turn: u64,
    /// Counts the searches: each list starts at its top.
    list: u64,
    /// Whether the words are to have the keyboard.
    focus: bool,
}

/// The stock photo search. What was found stays for the next time the window opens. Copies share it.
#[derive(Debug, Clone)]
pub struct StockPhotos {
    http: Http,
    pub(super) services: Services,
    /// Where photos are downloaded to. A saved scrapbook has its own copy; one that is not saved
    /// yet uses this one.
    folder: PathBuf,
    state: Arc<Mutex<State>>,
    small: Loader,
}

impl Default for StockPhotos {
    fn default() -> StockPhotos {
        let folder = format!("{}-photos-{}", crate::NAME, std::process::id());
        let folder = std::env::temp_dir().join(folder);
        StockPhotos::new(Http::of_app(), Services::default(), folder)
    }
}

impl StockPhotos {
    /// A search that asks these services and downloads to this folder.
    pub fn new(http: Http, services: Services, folder: PathBuf) -> StockPhotos {
        let asked = http.clone();
        let small = Loader::trying_again(http.pause, move |address, side| {
            asked.small(&address.to_string_lossy(), side).map_err(|why| match why {
                // It was asked several times already.
                SearchError::Busy => Failed::ForGood,
                _ => Failed::TryAgain,
            })
        });
        StockPhotos { http, services, folder, state: Arc::default(), small }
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
            if matches!(stopped, Task::Search(_)) {
                // Nothing was found, but not because there is nothing.
                state.asked.words.clear();
            }
        }
    }

    /// The downloaded photo to put on the page, once.
    pub(super) fn take_file(&self) -> Option<PathBuf> {
        self.state().file.take()
    }

    /// Whether there is more of what was found.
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
        if let Task::Search(question) = &task {
            state.asked = question.clone();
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
        let (turn, question) = (state.turn, state.asked.clone());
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
                |from| photos::search_while(&all.http, &all.services, &question, from, &wanted);
            // A photo that cannot be read must not leave the window waiting.
            let done = catch_unwind(AssertUnwindSafe(|| match &task {
                Task::Search(_) => part(None).map(Done::Part),
                Task::More(more) => part(Some(*more)).map(Done::Part),
                Task::Add(photo) => {
                    photos::download(&all.http, &all.services, photo, &all.folder).map(Done::File)
                }
            }));
            let broken = |_| Err(SearchError::Broken("The photo cannot be read.".to_string()));
            let done = done.unwrap_or_else(broken);
            let mut state = all.state();
            if state.turn != turn {
                return;
            }
            state.busy = None;
            state.waiting = false;
            match done {
                Ok(Done::Part(part)) => {
                    Arc::make_mut(&mut state.found).extend(part.photos);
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

/// Draw the tab. `frame`: the photo is for an empty photo frame.
pub(super) fn view(ui: &mut Ui, stock: &StockPhotos, frame: bool) {
    let all = ui.max_rect();
    let (top, below) = all.split_top_bottom_at_y(all.top() + TOP);
    let (list, foot) = below.split_top_bottom_at_y(below.bottom() - FOOT);
    let mut task = question(ui, top.with_max_y(top.bottom() - 10.0), stock).map(Task::Search);

    let state = stock.state();
    let (found, asked, list_number) = (state.found.clone(), state.asked.clone(), state.list);
    let (busy, failed, more) = (state.busy.clone(), state.failed.clone(), state.more.is_some());
    // A busy service is often waited for only shortly, and that is not worth a word. This is 5 s
    // with the app's pause.
    let quiet = stock.http.pause * 5 / 2;
    let quiet = quiet.saturating_sub(state.since.map_or(Duration::ZERO, |since| since.elapsed()));
    let waiting = state.waiting && quiet.is_zero();
    if state.waiting && !waiting {
        ui.ctx().request_repaint_after(quiet);
    }
    drop(state);

    let inside = white(ui, list);
    let again = |ui: &mut Ui| ui.button("Try Again").clicked();
    if found.is_empty() {
        let words = &asked.words;
        let says = match (&busy, &failed) {
            (Some(_), _) if waiting => WAITING.to_string(),
            (Some(_), _) => format!("Searching for \"{words}\"..."),
            (_, Some((why, _))) => why.to_string(),
            _ if words.is_empty() => format!(
                "Type what you are looking for, such as beach or birthday, and press Enter.\n\
                All photos found here are free to use.\n{}",
                goes_to(&stock.services)
            ),
            _ if more => {
                format!("No such photo of \"{words}\" yet.\nPress Load More to look further.")
            }
            _ => format!("Nothing was found for \"{words}\".\nTry another word, in English."),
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
        if let Some(clicked) = tiles(ui, inside, stock, &found, list_number, !adding) {
            task = Some(Task::Add(clicked));
        }
        let does = if frame { "put it in the photo frame" } else { "add it to the page" };
        let says = match (&busy, &failed) {
            (Some(Task::Add(one)), _) => {
                format!("Adding \"{}\"...", readable(ui, &one.found.title, UNNAMED))
            }
            (Some(_), _) if waiting => WAITING.replace('\n', " "),
            (Some(_), _) => "Loading more...".to_string(),
            (_, Some((why, _))) => why.to_string().replace('\n', " "),
            _ => format!("{} found. Click one to {does}.", found.len()),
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
        stock.start(ui.ctx(), task);
        ui.ctx().request_repaint();
    }
}

/// Who gets to see the words.
fn goes_to(services: &Services) -> String {
    let names: Vec<&str> = services.in_turn().into_iter().map(|one| one.name()).collect();
    let (first, rest) = names.split_first().expect("two need no key");
    format!(
        "The words are sent to {first}, or to {} when that is busy or finds none.",
        rest.join(" or ")
    )
}

/// The box for the words, the orientations and the Search button. Gives back what to search for.
fn question(ui: &mut Ui, at: Rect, stock: &StockPhotos) -> Option<Question> {
    let mut state = stock.state();
    let (mut typed, asked) = (state.typed.clone(), state.asked.words.clone());
    let focus = std::mem::take(&mut state.focus);
    drop(state);
    let (rest, button) = at.split_left_right_at_x(at.right() - SEARCH);
    let (field, orientations) = rest.split_left_right_at_x(rest.right() - ORIENTATIONS);
    let edit = TextEdit::singleline(&mut typed.words)
        .id_salt("photo words")
        .hint_text("Search for photos")
        .char_limit(100)
        .align(egui::Align2::LEFT_CENTER);
    let field = ui.put(field, edit);
    let entered = field.lost_focus() && ui.input(|input| input.key_pressed(Key::Enter));
    if focus || entered {
        field.request_focus();
    }
    let before = typed.orientation;
    let row = orientations.with_min_x(orientations.left() + 12.0);
    ui.scope_builder(UiBuilder::new().max_rect(row), |ui| {
        ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
            for one in Orientation::EACH {
                ui.radio_value(&mut typed.orientation, one, one.name());
            }
        });
    });
    let clicked = ui.put(button, Button::new("Search")).clicked();
    stock.state().typed = typed.clone();

    // Another orientation is searched for at once, if anything was.
    let turned = typed.orientation != before && !asked.is_empty();
    let mut words = typed.words.trim().to_string();
    if turned && words.is_empty() {
        words = asked;
    }
    let wanted = (clicked || entered || turned) && !words.is_empty();
    wanted.then_some(Question { words, ..typed })
}

/// The photos found, in rows. Gives back the one clicked.
fn tiles(
    ui: &mut Ui,
    inside: Rect,
    stock: &StockPhotos,
    photos: &[Photo],
    list: u64,
    enabled: bool,
) -> Option<Photo> {
    let mut clicked = None;
    let mut inner = ui.new_child(UiBuilder::new().max_rect(inside));
    let ui = &mut inner;
    if !enabled {
        ui.disable();
    }
    ui.set_clip_rect(inside.intersect(ui.clip_rect()));
    ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
    let columns = ((inside.width() - 12.0) / FILE).floor().max(1.0) as usize;
    let area = ScrollArea::vertical().id_salt(("photos", list)).auto_shrink(false);
    area.show_rows(ui, FILE, photos.len().div_ceil(columns), |ui, shown| {
        for row in shown {
            let size = vec2(ui.available_width(), FILE);
            let (row_at, _) = ui.allocate_exact_size(size, Sense::hover());
            for (column, photo) in photos.iter().skip(row * columns).take(columns).enumerate() {
                let one = &photo.found;
                let at = row_at.min + vec2(column as f32 * FILE, 0.0);
                let at = Rect::from_min_size(at, vec2(FILE, FILE));
                let small = &stock.small;
                let (picture, contrast) =
                    small.get_with_contrast(ui.ctx(), one.small.as_ref(), SIDE as u32);
                let missing = if picture == Picture::Missing { ", no preview" } else { "" };
                let id = ("photo", row * columns + column);
                let face = Face::Found(picture, contrast);
                let title = readable(ui, &one.title, UNNAMED);
                let response = tile(ui, at, id, &title, &face, false, false);
                let badge = one.license.badge();
                let name = format!("{}, {badge}{missing}", one.title);
                response.widget_info(|| WidgetInfo::labeled(Role::Button, enabled, &name));
                draw_badge(ui, at, badge);
                if response.clicked() {
                    clicked = Some(photo.clone());
                }
                // One whose name cannot be drawn is not unknown: nothing is said then.
                let by = readable(ui, one.creator.as_deref().unwrap_or("someone unknown"), "");
                let by = if by.is_empty() { by } else { format!("Photo by {by}\n") };
                let about = format!("{title}\n{by}{}\nFrom {}", one.license.name(), one.source);
                response.on_hover_text(about);
            }
        }
    });
    clicked
}
