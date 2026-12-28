//! Cut, Copy, Paste and Delete, as the original does them (`research/ui-inventory.md`, "Cut, Copy,
//! Paste, Delete, Arrange and the arrow keys").

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use egui::{Event, Key, KeyboardShortcut, Modifiers};

use super::Editor;
use super::pictures::same_contents;
use crate::app::customize::shortcuts;
use crate::app::edit;
use crate::features::Extra;
use crate::gallery;
use crate::model::ItemId;
use crate::project::{CopiedObjects, Object, read_path, written_path};
use crate::project_model::CopiedItem;

/// How far right and down of the copied item a paste on the same page lands, in page pixels.
pub const PASTE_SHIFT: f64 = 10.0;

/// What Cut or Copy took: the items, bottom first, and where they came from.
#[derive(Debug, Clone)]
pub(super) struct Clipboard {
    /// With each the extras its items use: those of a group's items bottom first.
    items: Vec<(CopiedItem, Vec<Vec<Extra>>)>,
    /// Which of them was the dominant one.
    dominant: usize,
    /// The name of the page they were on.
    page_name: Option<String>,
    /// The project file they were in; `None` when it was never saved.
    project: Option<PathBuf>,
    /// Whether they are from another scrapbook than the one open now, or from another window.
    elsewhere: bool,
    /// The files of the pictures they name, by those names. One that is not found is left out.
    files: BTreeMap<String, PathBuf>,
    /// What the system's clipboard was told, with single line ends.
    text: String,
}

impl Clipboard {
    /// The objects in this text, from another window or the original. `None` when there is none the
    /// page can show. `drives_c` are the folders that are drive C: under Wine.
    fn from_text(text: &str, drives_c: &[PathBuf]) -> Result<Option<Clipboard>, String> {
        let copied = CopiedObjects::parse(text).map_err(|e| e.to_string())?;
        let named = copied.objects.iter().map(|object| object.name == copied.dominant);
        let items = copied.objects.iter().cloned().map(CopiedItem::from_object);
        let items: Vec<_> =
            items.zip(named).filter_map(|(item, dominant)| Some((item?, dominant))).collect();
        let Some(last) = items.len().checked_sub(1) else { return Ok(None) };
        let dominant = items.iter().position(|(_, dominant)| *dominant).unwrap_or(last);
        let items: Vec<_> = items.into_iter().map(|(item, _)| (item, Vec::new())).collect();
        let mut projects = read_path(&copied.project_name, drives_c);
        projects.retain(|file| file.is_absolute());
        let there = projects.iter().position(|file| file.is_file()).unwrap_or(0);
        let project = projects.get(there).cloned();
        let mut files = BTreeMap::new();
        for name in names_in(&items) {
            let told = copied.files.get(&name).map(|file| read_path(file, drives_c));
            let own = project.as_deref().and_then(Path::parent).filter(|_| is_plain(&name));
            let own = own.map(|folder| {
                let parts = name.split(['\\', '/']).filter(|part| !part.is_empty());
                parts.fold(folder.join("Resources"), |path, part| path.join(part))
            });
            // Anything can be on the clipboard: only pictures are taken from the disk.
            let is_picture =
                |file: &PathBuf| file.is_absolute() && gallery::picture_size(file).is_ok();
            if let Some(file) = told.into_iter().flatten().chain(own).find(is_picture) {
                files.insert(name, file);
            }
        }
        Ok(Some(Clipboard {
            items,
            dominant,
            page_name: Some(copied.page_name),
            project,
            elsewhere: true,
            files,
            text: String::new(),
        }))
    }

    /// The text for the system's clipboard. An object no project file can hold is left out.
    fn to_text(&self) -> String {
        let mut dominant = String::new();
        let mut objects: Vec<Object> = Vec::new();
        for (at, (item, _)) in self.items.iter().enumerate() {
            let Some(mut object) = item.object().cloned() else { continue };
            // New objects have no name of their own yet, and the dominant one is told by its name.
            let taken = |name: &str| objects.iter().any(|other| other.name == name);
            if taken(&object.name) {
                let kind = object.name.trim_end_matches(|c: char| c.is_ascii_digit());
                let mut free = (1..).map(|n| format!("{kind}{n}"));
                object.name = free.find(|name| !taken(name)).unwrap_or_default();
            }
            if at == self.dominant {
                dominant.clone_from(&object.name);
            }
            objects.push(object);
        }
        let copied = CopiedObjects {
            page_name: self.page_name.clone().unwrap_or_default(),
            project_name: self.project.as_deref().map(written_path).unwrap_or_default(),
            dominant,
            objects,
            files: self
                .files
                .iter()
                .map(|(name, file)| (name.clone(), written_path(file)))
                .collect(),
        };
        copied.to_xml()
    }
}

/// The names of the pictures in these items.
fn names_in(items: &[(CopiedItem, Vec<Vec<Extra>>)]) -> BTreeSet<String> {
    items.iter().flat_map(|(item, _)| item.picture_names()).collect()
}

/// Whether this names a file inside the `Resources` folder, not one anywhere on the disk.
fn is_plain(name: &str) -> bool {
    let mut parts = name.split(['\\', '/']);
    !name.starts_with(['\\', '/']) && !parts.any(|part| part == ".." || part.contains(':'))
}

/// A text with single line ends, as egui tells of it.
fn single_line_ends(text: &str) -> String {
    text.replace("\r\n", "\n")
}

impl Editor {
    /// Copy the selected items. Nothing selected: what was copied before stays.
    pub fn copy(&mut self) {
        let ids = self.selected_bottom_first();
        let Some(dominant) = ids.iter().position(|id| Some(*id) == self.selected) else { return };
        let items = ids.iter().filter_map(|id| {
            let uses = self.page.items_of(*id).into_iter().map(|item| self.uses(item)).collect();
            Some((self.copy_item(*id)?, uses))
        });
        let items: Vec<_> = items.collect();
        let page_name = self.page_name(self.page_index());
        let project = self.file().map(Path::to_path_buf);
        let find = |name: String| self.images.resolve(&name).map(|file| (name, file));
        let files = names_in(&items).into_iter().filter_map(find).collect();
        let (elsewhere, text) = (false, String::new());
        let mut clipboard =
            Clipboard { items, dominant, page_name, project, elsewhere, files, text };
        clipboard.text = single_line_ends(&clipboard.to_text());
        self.clipboard = Some(clipboard);
        self.just_copied = true;
    }

    /// Copy the selected items and take them off the page, as one change to undo.
    pub fn cut(&mut self) {
        self.copy();
        self.take_off("cut object(s)");
    }

    /// Whether there is something to paste.
    pub fn can_paste(&self) -> bool {
        self.clipboard.is_some() || self.objects_wait
    }

    /// Paste what the system's clipboard has, when it can be read ([`Editor::paste_text`]), or else
    /// what was last cut or copied here.
    pub fn paste(&mut self) {
        let text = self.system_clipboard.and_then(|read| read());
        self.paste_text(&text.unwrap_or_default());
    }

    /// Paste the objects in this text from the system's clipboard. With any other text, paste what
    /// was last cut or copied here.
    pub fn paste_text(&mut self, text: &str) {
        let text = single_line_ends(text);
        let own = self.clipboard.clone();
        if !CopiedObjects::is_in(&text) || own.as_ref().is_some_and(|own| own.text == text) {
            // It holds more than the text does.
            return own.map(|own| self.paste_from(own)).unwrap_or_default();
        }
        match Clipboard::from_text(&text, &self.drives_c()) {
            Ok(Some(clipboard)) => self.paste_from(clipboard),
            Ok(None) => {}
            Err(why) => self.paste_failure = Some(why),
        }
    }

    /// The `drive_c` folders of the Wine prefixes that the open project and the content folders are
    /// in, and then of the user's own prefix.
    fn drives_c(&self) -> Vec<PathBuf> {
        let folders = self.images.roots().iter().map(PathBuf::as_path).chain(self.folder());
        let is_drive = |folder: &&Path| {
            folder.file_name().is_some_and(|name| name.eq_ignore_ascii_case("drive_c"))
        };
        let drives = folders.filter_map(|folder| folder.ancestors().find(is_drive));
        let drives: BTreeSet<PathBuf> = drives.map(Path::to_path_buf).collect();
        let set = |name| std::env::var_os(name).filter(|v| !v.is_empty()).map(PathBuf::from);
        let prefix = set("WINEPREFIX").or_else(|| Some(set("HOME")?.join(".wine")));
        drives.into_iter().chain(prefix.map(|prefix| prefix.join("drive_c"))).collect()
    }

    /// Put copies of what was cut or copied on top of the page shown and select them: a little
    /// right and down on the page they came from, and in the same place on any other.
    fn paste_from(&mut self, mut clipboard: Clipboard) {
        self.end_drag();
        let mut same_page = clipboard.page_name == self.page_name(self.page_index());
        if clipboard.elsewhere {
            if let Err(why) = self.take_in_pictures(&mut clipboard) {
                self.paste_failure = Some(why);
                return;
            }
            self.make_project();
            same_page &= clipboard.project.as_deref().is_some_and(|file| Some(file) == self.file());
        }
        let before = self.page.clone();
        let shift = if same_page { PASTE_SHIFT } else { 0.0 };
        let mut pasted = Vec::new();
        for (item, uses) in &clipboard.items {
            let id = self.paste_item(item, shift);
            for (item, extras) in self.page.items_of(id).into_iter().zip(uses) {
                extras.iter().for_each(|extra| self.mark_uses(item, *extra));
            }
            pasted.push(id);
        }
        let dominant = pasted.remove(clipboard.dominant);
        pasted.push(dominant);
        self.select(pasted);
        self.remember_as("paste object(s)", before);
    }

    /// Copy the pictures of objects from another scrapbook into this one, and give them the names
    /// they have here. One that is not found stays so: it gets the name of no other picture.
    fn take_in_pictures(&mut self, clipboard: &mut Clipboard) -> Result<(), String> {
        let mut new = BTreeMap::new();
        let (found, missing): (Vec<String>, _) = names_in(&clipboard.items)
            .into_iter()
            .partition(|name| clipboard.files.get(name).is_some_and(|file| file.is_file()));
        for name in found {
            let file = &clipboard.files[&name];
            let here = self.images.resolve(&name).filter(|_| is_plain(&name));
            if here.is_some_and(|here| same_contents(&here, file)) {
                continue;
            }
            let (source, outside) = self.copy_in(file)?;
            self.images.file_added(&source, outside);
            new.insert(name, source);
        }
        for name in missing {
            let last = name.rsplit(['\\', '/']).next().unwrap_or_default();
            let plain =
                if is_plain(&name) { name.clone() } else { format!("AutoPlay\\Images\\{last}") };
            let (stem, end) = match plain.rsplit_once('.') {
                Some((stem, end)) if !end.contains(['\\', '/']) => (stem, format!(".{end}")),
                _ => (plain.as_str(), String::new()),
            };
            let numbered = (1..).map(|n| format!("{stem}_{n}{end}"));
            let mut names = std::iter::once(plain.clone()).chain(numbered);
            let free = names.find(|name| self.images.resolve(name).is_none());
            new.insert(name, free.unwrap_or_default());
        }
        clipboard.items.iter_mut().for_each(|(item, _)| item.rename_pictures(&new));
        Ok(())
    }

    /// Give what was cut or copied to the editor of another scrapbook, which is shown in place of
    /// this one.
    pub(super) fn hand_clipboard_to(&mut self, other: &mut Editor) {
        other.just_copied = self.just_copied;
        other.system_clipboard = self.system_clipboard;
        other.objects_wait = self.objects_wait;
        other.was_active = self.was_active;
        let Some(mut clipboard) = self.clipboard.take() else { return };
        if !clipboard.elsewhere {
            // A save since the copy can have moved the pictures.
            for name in names_in(&clipboard.items) {
                if let Some(file) = self.images.resolve(&name) {
                    clipboard.files.insert(name, file);
                }
            }
            clipboard.project = self.file().map(Path::to_path_buf);
            clipboard.elsewhere = true;
        }
        other.clipboard = Some(clipboard);
    }

    /// Why the last Paste could not be done, once.
    pub(crate) fn take_paste_failure(&mut self) -> Option<String> {
        self.paste_failure.take()
    }

    /// Read the system's clipboard with this: Edit > Paste then pastes what is on it.
    pub fn read_system_clipboard_with(&mut self, read: fn() -> Option<String>) {
        self.system_clipboard = Some(read);
    }

    /// When the window becomes the active one, see whether objects were copied in another.
    pub(super) fn look_at_system_clipboard(&mut self, ctx: &egui::Context) {
        let active = ctx.input(|input| input.focused);
        if active
            && !self.was_active
            && let Some(read) = self.system_clipboard
        {
            self.objects_wait = read().is_some_and(|text| CopiedObjects::is_in(&text));
        }
        self.was_active = active;
    }

    /// Paste when Ctrl+V was pressed, which egui tells of with what is on the system's clipboard.
    pub(super) fn handle_paste(&mut self, ctx: &egui::Context) {
        // Ctrl+V may be another command's, or none's.
        let paste = shortcuts::of(ctx, &edit::PASTE);
        if !paste.contains(&KeyboardShortcut::new(Modifiers::COMMAND, Key::V)) {
            return;
        }
        let mut pasted = Vec::new();
        ctx.input_mut(|input| {
            input.events.retain(|event| {
                let text = match event {
                    Event::Paste(text) => text.as_str(),
                    Event::PasteImage(_) => "",
                    _ => return true,
                };
                let takes = self.clipboard.is_some() || CopiedObjects::is_in(text);
                if takes {
                    pasted.push(text.to_string());
                }
                !takes
            });
        });
        pasted.iter().for_each(|text| self.paste_text(text));
    }

    /// Take the selected items off the page. Nothing is selected then.
    pub fn delete(&mut self) {
        self.take_off("delete object(s)");
    }

    /// Delete the selected items, as a change with this name.
    fn take_off(&mut self, name: &'static str) {
        self.end_drag();
        let (before, selection) = (self.page.clone(), self.selection());
        for id in &selection {
            self.page.remove_object(*id);
        }
        self.deselect();
        self.remember_change_to(name, before, selection);
    }

    /// After a Cut or Copy, put the objects on the system's clipboard, as the original's text.
    pub(super) fn tell_system_clipboard(&mut self, ctx: &egui::Context) {
        if std::mem::take(&mut self.just_copied)
            && let Some(clipboard) = &self.clipboard
        {
            ctx.copy_text(clipboard.text.clone());
        }
    }

    /// End a drag in progress, with what it changed so far as a change to undo.
    pub(crate) fn end_drag(&mut self) {
        let name = self.drag_name();
        self.gesture = None;
        if let Some(before) = self.before_gesture.take() {
            self.remember_as(name, before);
        }
    }

    /// The ids of the selected items, bottom first.
    pub(super) fn selected_bottom_first(&self) -> Vec<ItemId> {
        let selection = self.selection();
        self.page.objects().into_iter().filter(|id| selection.contains(id)).collect()
    }
}
