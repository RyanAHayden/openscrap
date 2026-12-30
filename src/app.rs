//! The app window: the menu bar and the toolbars over the page editor.
//!
//! Every menu item, toolbar button and shortcut is a [`commands::Command`]. Each menu's commands
//! and what they do are in a file of their own; [`commands`] puts them together.
//!
//! This file holds the app's state. `contents` draws it, and `window` opens the system window and
//! starts the renderer.

use eframe::egui_wgpu::wgpu::rwh::{HasDisplayHandle, HasWindowHandle};

use crate::builtin_content::{Content, ContentRoot};
use crate::editor::Editor;
use crate::features::Extras;
use crate::model::{Page, Size};

mod adjust_to_fit;
pub mod align;
mod artwork;
pub mod autosave;
pub mod clipart_search;
mod colour_button;
pub mod colours;
pub mod commands;
mod contents;
pub mod context_menus;
pub mod crash_message;
pub mod customize;
pub mod device;
pub mod drop;
pub mod edit;
pub mod effects;
pub mod eraser;
mod extra_mark;
pub mod file;
mod fill_picker;
pub mod first_frame;
mod font_picker;
mod found_picture;
pub mod help;
pub mod icons;
pub mod image_effects;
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
mod picture_properties;
mod picture_view;
mod plain_window;
pub mod preferences;
pub mod print;
pub mod publish_images;
mod publish_pdf_html;
mod readable;
pub mod recent;
mod red_eye;
mod refusal;
mod remove_background;
pub mod rulers;
pub mod save;
pub mod settings;
mod shadow_settings;
pub mod spelling;
pub mod status_bar;
pub mod stock_photo_search;
pub mod surface;
pub mod templates;
mod text_properties;
pub mod thumbnails;
pub mod toolbars;
pub mod view;
pub mod welcome;
mod window;

pub use window::run;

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
    /// What the right-click menus keep.
    pub context_menus: context_menus::ContextMenus,
    /// What the Customize window keeps.
    pub customize: customize::Customize,
    /// What is set in Edit > Preferences. Changed through [`App::use_preferences`].
    preferences: preferences::Preferences,
    /// The settings file they are kept in.
    pub settings: Option<std::path::PathBuf>,
    /// Making picture files of pages and objects.
    pub publishing: publish_images::Publishing,
    /// The printers, and how pages are printed.
    pub printing: print::Printing,
    /// The copies made of a scrapbook while it is worked on.
    pub autosave: autosave::AutoSave,
    /// The spell checker's dictionaries.
    pub spelling: spelling::Spelling,
    /// What the picture effects keep from one use to the next.
    pub effects: image_effects::Effects,
    /// What the Eraser window works with.
    pub eraser: eraser::Eraser,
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
            context_menus: context_menus::ContextMenus::default(),
            customize: customize::Customize::default(),
            preferences: preferences::Preferences::default(),
            settings: None,
            publishing: publish_images::Publishing::default(),
            printing: print::Printing::default(),
            autosave: autosave::AutoSave::default(),
            spelling: spelling::Spelling::default(),
            effects: image_effects::Effects::default(),
            eraser: eraser::Eraser::default(),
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
        for problem in preferences::load(self).into_iter().chain(customize::load(self)) {
            eprintln!("{problem}");
        }
        if let Some(settings) = &self.settings {
            self.effects = image_effects::Effects::kept_in(settings.with_file_name("effects"));
        }
        spelling::use_system(self);
        self.recent = recent::Recent::for_user();
        if let Some(file) = self.editor.file() {
            self.recent.add(file);
        }
        self.open.originals = open::original_folders(save::user_documents().as_deref());
        self.use_content(Content::find());
    }

    /// Take the papers, embellishments, fonts, themes and dictionaries from these content folders.
    pub fn use_content(&mut self, content: Content) {
        for root in content.roots() {
            // Its fonts are found through this too.
            self.editor.images.add_root(root.path.clone());
        }
        // The first text window needs them at once.
        crate::system_fonts::prepare_beside(self.editor.images.roots().to_vec());
        self.pictures.use_content(&content);
        self.spelling.builtin = content.builtin.as_ref().map(ContentRoot::dictionaries);
        self.content = content;
    }

    /// Make the system's file windows belong to this window, the app's own: they stay in front of
    /// it, and on Windows it takes no clicks until they are answered.
    pub fn own_file_windows(&mut self, window: &(impl HasWindowHandle + HasDisplayHandle)) {
        self.file_window = rfd::AsyncFileDialog::new().set_parent(window);
    }
}
