//! The app window: the menu bar and the toolbars over the page editor.
//!
//! Every menu item, toolbar button and shortcut is a [`commands::Command`]. Each menu's commands
//! and what they do are in a file of their own; [`commands`] puts them together.

use eframe::egui_wgpu::wgpu::rwh::{HasDisplayHandle, HasWindowHandle};

use crate::builtin_content::Content;
use crate::editor::Editor;
use crate::features::Extras;
use crate::model::{Page, Size};

pub mod align;
mod artwork;
pub mod autosave;
pub mod clipart_search;
mod colour_button;
pub mod commands;
pub mod drop;
pub mod edit;
pub mod effects;
pub mod file;
pub mod help;
pub mod icons;
mod import_pages;
mod menus;
pub mod new_scrapbook;
pub mod object;
pub mod open;
pub mod page;
mod page_dialogs;
pub mod page_settings;
mod picture_loader;
pub mod picture_picker;
mod plain_window;
pub mod preferences;
pub mod recent;
mod refusal;
pub mod rulers;
pub mod save;
pub mod settings;
pub mod status_bar;
pub mod stock_photo_search;
pub mod templates;
pub mod thumbnails;
pub mod toolbars;
pub mod view;
pub mod welcome;

/// The app's state: what its window shows.
#[derive(Debug, Clone)]
pub struct App {
    /// Whether the status bar is shown.
    pub status_bar: bool,
    /// Whether the rulers are shown.
    pub rulers: bool,
    /// The page editor under the menus.
    pub editor: Editor,
    /// Which toolbars are shown.
    pub toolbars: toolbars::Toolbars,
    /// What the Help menu has open.
    pub help: help::Help,
    /// Where scrapbooks are saved, and what is asked about saving.
    pub save: save::Save,
    /// Where the Open window finds scrapbooks.
    pub open: open::Open,
    /// The projects opened and saved last.
    pub recent: recent::Recent,
    /// Whether the page renderer could not start, so pictures are drawn as plain stand-ins.
    pub no_pictures: bool,
    /// Exporting and importing templates.
    pub templates: templates::Templates,
    /// The pictures of theme pages and imported pages, until a save copies them into the scrapbook.
    theme_pictures: Option<page_dialogs::ThemePictures>,
    /// The built-in content and the user's own.
    pub(crate) content: Content,
    /// Where pictures to add are looked for.
    pub pictures: picture_picker::Pictures,
    /// The picture files dropped on the window.
    pub drops: drop::Drops,
    /// What is set in Edit > Preferences. Changed through [`App::use_preferences`].
    preferences: preferences::Preferences,
    /// The settings file they are kept in.
    pub settings: Option<std::path::PathBuf>,
    /// The copies made of a scrapbook while it is worked on.
    pub autosave: autosave::AutoSave,
    /// What each of the system's file windows is made from.
    file_window: rfd::AsyncFileDialog,
}

impl App {
    /// The app on this page editor.
    pub fn new(editor: Editor) -> App {
        App {
            status_bar: true,
            rulers: false,
            editor,
            toolbars: toolbars::Toolbars::default(),
            help: help::Help::default(),
            save: save::Save::default(),
            open: open::Open::default(),
            recent: recent::Recent::default(),
            no_pictures: false,
            templates: templates::Templates::default(),
            theme_pictures: None,
            content: Content::default(),
            pictures: picture_picker::Pictures::default(),
            drops: drop::Drops::default(),
            preferences: preferences::Preferences::default(),
            settings: None,
            autosave: autosave::AutoSave::default(),
            file_window: rfd::AsyncFileDialog::new(),
        }
    }

    /// The app on one empty page of the original's default size, 8 by 8 inches.
    pub fn blank(extras: Extras) -> App {
        App::new(Editor::new(Page::new(Size::new(8.0, 8.0)), extras))
    }

    /// Take up what this user has: their preferences and recent projects, the original's scrapbooks
    /// in their documents, and the built-in content and their own.
    pub fn load_user(&mut self) {
        self.save.restore();
        self.settings = crate::features::settings_path();
        for problem in preferences::load(self) {
            eprintln!("{problem}");
        }
        self.recent = recent::Recent::for_user();
        if let Some(file) = self.editor.file() {
            self.recent.add(file);
        }
        self.open.originals = open::original_folders(save::user_documents().as_deref());
        self.use_content(Content::find());
    }

    /// Take the papers, embellishments, fonts and themes from these content folders.
    pub fn use_content(&mut self, content: Content) {
        for root in content.roots() {
            // Its fonts are found through this too.
            self.editor.images.add_root(root.path.clone());
        }
        self.pictures.use_content(&content);
        self.content = content;
    }

    /// Make the system's file windows belong to this window, the app's own: they stay in front of
    /// it, and on Windows it takes no clicks until they are answered.
    pub fn own_file_windows(&mut self, window: &(impl HasWindowHandle + HasDisplayHandle)) {
        self.file_window = rfd::AsyncFileDialog::new().set_parent(window);
    }

    /// Draw the window's contents into this UI, and run what is picked, pressed and dragged.
    pub fn ui(&mut self, ui: &mut egui::Ui) {
        ui.ctx().options_mut(|options| {
            // Ctrl+0 is Fit All, not egui's own zoom of the whole window.
            options.zoom_with_keyboard = false;
            // One notch of the wheel scrolls as far as in the original.
            options.input_options.line_scroll_speed = 72.0;
        });
        // The original has one look, a light one.
        ui.ctx().set_theme(egui::Theme::Light);
        ui.painter().rect_filled(ui.max_rect(), egui::CornerRadius::ZERO, egui::Color32::WHITE);
        help::hold_keys(self, ui.ctx());
        save::watch_close(self, ui.ctx());
        drop::take(self, ui.ctx());
        let held = save::hold_keys(self, ui.ctx());
        crate::editor::keep_tab(ui.ctx());
        commands::run_app_shortcuts(self, ui.ctx());
        let picked = ui.scope(|ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            let menu = menus::bar(self, ui);
            menu.or(toolbars::show(self, ui))
        });
        if let Some(command) = picked.inner {
            command.run(self);
        }
        self.editor.fit_all_at_first();
        self.editor.ruler_room = if self.rulers { rulers::WIDTH } else { 0.0 };
        let mut room = ui.available_rect_before_wrap();
        let mut foot = None;
        if self.status_bar {
            let (above, bar) = room.split_top_bottom_at_y(room.bottom() - status_bar::HEIGHT);
            room = above;
            foot = Some(bar);
        }
        ui.scope_builder(egui::UiBuilder::new().max_rect(room), |ui| {
            self.editor.ui(ui);
            if self.rulers {
                rulers::draw(&self.editor, ui);
            }
        });
        if let Some(why) = self.editor.take_paste_failure() {
            self.save.notice(&format!("The objects could not be pasted.\n{why}"), None);
            ui.ctx().request_repaint();
        }
        if let Some(frame) = self.editor.take_clicked_frame() {
            picture_picker::fill(self, frame);
            ui.ctx().request_repaint();
        }
        if let Some(command) = foot.and_then(|bar| status_bar::show(self, ui, bar)) {
            command.run(self);
            ui.ctx().request_repaint();
        }
        help::show(self, ui.ctx());
        save::show(self, ui.ctx(), held);
        autosave::watch(self, ui.ctx());
    }
}

/// The text on the system's clipboard, if it can be read.
fn system_clipboard_text() -> Option<String> {
    arboard::Clipboard::new().ok()?.get_text().ok()
}

/// Open the app's window. Returns when it closes.
pub fn run(mut app: App) -> Result<(), String> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title(crate::NAME)
            .with_inner_size([1000.0, 720.0]),
        ..Default::default()
    };
    app.editor.read_system_clipboard_with(system_clipboard_text);
    app.load_user();
    let mut tried_gpu = false;
    eframe::run_ui_native(crate::NAME, options, move |ui, frame| {
        if !tried_gpu {
            tried_gpu = true;
            match frame.wgpu_render_state() {
                Some(rs) => {
                    if let Err(e) = app.editor.attach_gpu(rs) {
                        eprintln!("the page renderer cannot start, pictures are not shown: {e}");
                    }
                }
                None => eprintln!("no GPU renderer: pictures are not shown"),
            }
            app.no_pictures = !app.editor.on_gpu();
            app.drops.listen(frame, ui.ctx());
            app.own_file_windows(frame);
        }
        egui::CentralPanel::default().frame(egui::Frame::NONE).show(ui, |ui| app.ui(ui));
    })
    .map_err(|e| e.to_string())
}
