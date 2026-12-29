//! The editor's pages: a project file's pages, which one is shown, and the page tabs.

use std::path::{Path, PathBuf};

use super::zoom::Look;
use super::{Editor, Step};
use crate::app::colours::page_editor;
use crate::features::{Extra, Extras};
use crate::model::{ItemId, Page};
use crate::project::{Document, PublishLocations};
use crate::project_model::{CopiedItem, LoadedPage, ProjectPages};

mod list;
pub use list::MAX_PAGES;
pub(super) use list::PageChange;

/// A project file open in the editor: its pages, the folder it is kept in, and which page is shown.
#[derive(Debug, Clone)]
pub(super) struct OpenProject {
    /// The project's pages. The shown page lives in [`Editor::page`] while it is shown, so its
    /// entry here is out of date until the page is switched or [`Editor::project`] is asked.
    pages: ProjectPages,
    /// The folder that holds the project file and its `Resources`.
    folder: Option<PathBuf>,
    /// The project file itself, once it was opened from one or saved to one.
    file: Option<PathBuf>,
    /// The index of the page shown.
    current: usize,
    /// Each page's extras marks and selection, kept while another page is shown. Undo and Redo
    /// are not kept here: they are one history for the whole project ([`Editor::undo`]).
    kept: Vec<PageState>,
}

/// What the editor keeps for a page that is not shown.
#[derive(Debug, Clone, Default)]
pub(super) struct PageState {
    uses: Vec<(ItemId, Extra)>,
    /// The page's selected items, selected again when the page is shown, as the original keeps
    /// them. An Undo or Redo made while the page was not shown selects the items it put back
    /// (research/page-tabs.md, Undo across pages).
    selection: Vec<ItemId>,
    /// The page's zoom and scroll; `None` until the page was shown once.
    look: Option<Look>,
}

/// The name of a scrapbook's first page.
pub(super) const FIRST_PAGE: &str = "Page 1";

/// Each page as it is now, with its name, to tell later what changed.
fn names_and_pages(pages: &ProjectPages) -> Vec<(String, Page)> {
    pages.pages.iter().map(|page| (page.name().to_string(), page.page.clone())).collect()
}

/// The objects to select after an Undo or Redo; `None` leaves the selection as it is. They are
/// those of the objects the change was made to (`made_to`, in that order) that are not the same on
/// the page it replaced (moved, resized, turned or changed) or that the replaced page lacks. When
/// there is none of them, the first such object of the restored page. When only the layers' order,
/// pins or locks changed, the objects the change was made to, but for those that are locked again.
fn restored_objects(restored: &Page, replaced: &Page, made_to: &[ItemId]) -> Option<Vec<ItemId>> {
    let mut selection = Vec::new();
    for id in made_to {
        // A group stands for its members on the page where it is taken apart, the lowest one
        // dominant, and they for the group where it is not.
        let members = replaced.group(*id).map(|group| group.members.iter().rev().copied());
        let there: Vec<ItemId> = match (restored.object_of(*id), members) {
            (Some(object), _) => vec![object],
            (None, Some(members)) => members.filter_map(|id| restored.object_of(id)).collect(),
            (None, None) => Vec::new(),
        };
        for id in there {
            selection.retain(|other| *other != id);
            selection.push(id);
        }
    }
    let objects = restored.objects();
    let same = |id: &ItemId| {
        let parts = restored.with_contents(*id);
        replaced.object_of(*id) == Some(*id)
            && parts.iter().all(|part| {
                restored.get(*part) == replaced.get(*part)
                    && restored.group(*part) == replaced.group(*part)
            })
    };
    let changed: Vec<ItemId> = objects.iter().copied().filter(|id| !same(id)).collect();
    if changed.is_empty() {
        let marks_changed = objects.iter().any(|id| {
            restored.is_pinned(*id) != replaced.is_pinned(*id)
                || restored.is_locked(*id) != replaced.is_locked(*id)
        });
        let order_changed = restored.len() == replaced.len() && restored.ids() != replaced.ids();
        selection.retain(|id| !restored.is_locked(*id) || replaced.is_locked(*id));
        return (marks_changed || order_changed).then_some(selection);
    }
    selection.retain(|id| changed.contains(id));
    Some(if selection.is_empty() { changed.into_iter().take(1).collect() } else { selection })
}

impl Editor {
    /// An editor on a project file's first page, nothing selected. The file's folder is kept
    /// ([`Editor::folder`]): it holds the `Resources` the pictures are copied into.
    pub fn open(path: &Path, extras: Extras) -> Result<Editor, String> {
        // Saved to later, from whatever folder the app is in then.
        let path = &std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf());
        let document = Document::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
        let folder = path.parent().map(Path::to_path_buf);
        let mut editor = Editor::from_project(ProjectPages::load(&document), folder, extras)
            .map_err(|e| format!("{}: {e}", path.display()))?;
        if let Some(open) = &mut editor.project {
            open.file = Some(path.to_path_buf());
        }
        Ok(editor)
    }

    /// An editor on a project's first page, nothing selected. `folder` is the folder that holds
    /// the project file, when there is one. A project with no pages cannot be shown.
    pub fn from_project(
        pages: ProjectPages,
        folder: Option<PathBuf>,
        extras: Extras,
    ) -> Result<Editor, String> {
        let Some(first) = pages.pages.first() else {
            return Err("the project has no pages".to_string());
        };
        let mut editor = Editor::new(first.page.clone(), extras);
        if let Some(folder) = &folder {
            editor.images.add_project(folder);
        }
        let kept = vec![PageState::default(); pages.pages.len()];
        editor.saved = names_and_pages(&pages);
        editor.saved_places = pages.publish_locations().cloned().unwrap_or_default();
        editor.project = Some(OpenProject { pages, folder, file: None, current: 0, kept });
        Ok(editor)
    }

    /// The project file the editor's pages are kept in; `None` until they are saved.
    pub fn file(&self) -> Option<&Path> {
        self.project.as_ref()?.file.as_deref()
    }

    /// The scrapbook was published: note where, for its file to say from the next save on.
    pub fn published(&mut self, note: impl FnOnce(&mut PublishLocations)) {
        self.make_project();
        if let Some(open) = &mut self.project {
            note(open.pages.publish_locations_mut());
        }
    }

    /// Whether a page, its name, the pages' order or where the scrapbook was published is not as it
    /// was when opened or last saved. A change that was undone is none, and a paste that waits for its
    /// pictures is one.
    pub fn changed(&self) -> bool {
        if !self.pastings.is_empty() {
            return true;
        }
        let Some(open) = &self.project else {
            return !matches!(&self.saved[..], [(_, page)] if *page == self.page);
        };
        let pages = open.pages.pages.iter().enumerate();
        let mut now =
            pages.map(|(i, p)| (p.name(), if i == open.current { &self.page } else { &p.page }));
        let same = |(name, page): &(String, Page)| now.next() == Some((name.as_str(), page));
        let places = open.pages.publish_locations().cloned().unwrap_or_default();
        places != self.saved_places
            || self.saved.len() != self.page_count()
            || !self.saved.iter().all(same)
    }

    /// The pages as a project: the one that is open, or a new one with the lone page. Saving it
    /// measures its new captions, so the content folders' fonts are used for that from now on.
    pub fn as_project(&self) -> ProjectPages {
        self.use_install_fonts();
        self.project().unwrap_or_else(|| {
            let mut pages = ProjectPages::load(&Document::new_blank(""));
            pages.pages = vec![LoadedPage::new(FIRST_PAGE, self.page.clone())];
            pages
        })
    }

    /// The pages Undo and Redo can bring back.
    pub(crate) fn pages_in_history(&self) -> impl Iterator<Item = &Page> {
        self.undo.iter().chain(&self.redo).filter_map(|step| match step {
            Step::Page { page, .. } => Some(&**page),
            Step::List(_, change) => change.page().map(|page| &page.page),
        })
    }

    /// The pages were saved to this project file: it is the open one from now on, and its folder
    /// is where pictures are looked for. Undo, Redo and the selection go on.
    pub fn saved_to(&mut self, file: &Path) {
        let folder = file.parent().map(Path::to_path_buf);
        let old = self.folder().map(Path::to_path_buf);
        if old != folder
            && let Some(folder) = &folder
        {
            self.images.move_project(old.as_deref(), folder);
        }
        let pages = self.as_project();
        self.saved = names_and_pages(&pages);
        self.saved_places = pages.publish_locations().cloned().unwrap_or_default();
        let file = Some(file.to_path_buf());
        match &mut self.project {
            Some(open) => (open.folder, open.file) = (folder, file),
            None => {
                let kept = vec![PageState::default()];
                self.project = Some(OpenProject { pages, folder, file, current: 0, kept });
            }
        }
    }

    /// Show another scrapbook's editor in place of this one, with this one's page renderer, the
    /// install's folders its pictures are looked up in, the preferences, To Page, and what was cut or
    /// copied.
    pub fn show_instead(&mut self, mut other: Editor) {
        let own = self.folder().map(|folder| [folder.join("Resources"), folder.to_path_buf()]);
        for root in self.images.roots() {
            if !own.as_ref().is_some_and(|own| own.contains(root)) {
                other.images.add_root(root.clone());
            }
        }
        self.hand_clipboard_to(&mut other);
        other.align_to_page = self.align_to_page;
        other.set_preferences(self.preferences);
        other.view = self.view.take();
        other.forget_drawn_page();
        let old = std::mem::replace(self, other);
        // Giving back the memory of many large photos takes long. Without a thread it is done here.
        let _ = std::thread::Builder::new().name("closing".into()).spawn(move || drop(old));
    }

    /// The project open in the editor, with the shown page's edits in it; `None` on a lone page.
    pub fn project(&self) -> Option<ProjectPages> {
        let open = self.project.as_ref()?;
        let mut pages = open.pages.clone();
        pages.pages[open.current].page = self.page.clone();
        Some(pages)
    }

    /// The folder that holds the open project file, when there is one.
    pub fn folder(&self) -> Option<&Path> {
        self.project.as_ref()?.folder.as_deref()
    }

    /// How many pages there are to switch between: the project's pages, or 1 on a lone page.
    pub fn page_count(&self) -> usize {
        self.project.as_ref().map_or(1, |p| p.pages.pages.len())
    }

    /// The index of the page shown, from 0.
    pub fn page_index(&self) -> usize {
        self.project.as_ref().map_or(0, |p| p.current)
    }

    /// A page's tab text ("Page 1"), as the project names it.
    pub fn page_name(&self, index: usize) -> Option<String> {
        match &self.project {
            Some(p) => p.pages.pages.get(index).map(|lp| lp.name().to_string()),
            None => (index == 0).then(|| FIRST_PAGE.to_string()),
        }
    }

    /// Put this page in place of page `index` of the project (the shown page, or one kept while
    /// another is shown) and give back the page that was there. Undo and Redo use it to change a
    /// page without showing it. On a lone page, every index is the page shown.
    pub(super) fn swap_page(&mut self, index: usize, mut page: Page) -> Page {
        let there = match self.project.as_mut() {
            Some(open) if index != open.current && index < open.pages.pages.len() => {
                &mut open.pages.pages[index].page
            }
            _ => &mut self.page,
        };
        page.keep_ids_of(there);
        std::mem::replace(there, page)
    }

    /// The same for the extras marks of page `index`.
    pub(super) fn swap_uses(
        &mut self,
        index: usize,
        uses: Vec<(ItemId, Extra)>,
    ) -> Vec<(ItemId, Extra)> {
        let there = match self.project.as_mut() {
            Some(open) if index != open.current && index < open.kept.len() => {
                &mut open.kept[index].uses
            }
            _ => &mut self.uses,
        };
        std::mem::replace(there, uses)
    }

    /// The project's page that is shown, with its edits in it; `None` on a lone page.
    fn shown_loaded_page(&mut self) -> Option<&mut LoadedPage> {
        let open = self.project.as_mut()?;
        let shown = open.pages.pages.get_mut(open.current)?;
        shown.page = self.page.clone();
        Some(shown)
    }

    /// A copy of an object of the page shown, with what its project file says of it.
    pub(super) fn copy_item(&mut self, id: ItemId) -> Option<CopiedItem> {
        let shown = self.shown_loaded_page().cloned();
        let shown = shown.unwrap_or_else(|| LoadedPage::new(FIRST_PAGE, self.page.clone()));
        shown.copy_item(id, &|name| self.images.resolve(name))
    }

    /// Make a lone page the only page of a project that is in no file yet: a project's pages keep
    /// what the page model does not show of their objects.
    pub(super) fn make_project(&mut self) {
        if self.project.is_none() {
            let (pages, kept) = (self.as_project(), vec![PageState::default()]);
            self.project = Some(OpenProject { pages, folder: None, file: None, current: 0, kept });
        }
    }

    /// Put a copied object on top of the page shown, this many page pixels right and down of where
    /// it was.
    pub(super) fn paste_item(&mut self, copied: &CopiedItem, shift: f64) -> ItemId {
        let Some(shown) = self.shown_loaded_page() else {
            let dpi = self.page.dpi();
            return copied.paste_on(&mut self.page, dpi, shift);
        };
        let id = shown.paste_item(copied, shift);
        self.page = shown.page.clone();
        id
    }

    /// An Undo or Redo put `restored` in place of `replaced` on page `index`, taking back or
    /// doing again a change made to the items `made_to`. The items it put back become that page's
    /// selection, as the original does: selected at once on the page shown (or a lone page), and
    /// when the page is shown again on any other page.
    pub(super) fn note_restored(
        &mut self,
        index: usize,
        restored: &Page,
        replaced: &Page,
        made_to: &[ItemId],
    ) {
        let Some(items) = restored_objects(restored, replaced, made_to) else { return };
        match self.project.as_mut() {
            Some(open) if index != open.current => {
                if let Some(state) = open.kept.get_mut(index) {
                    state.selection = items;
                }
            }
            _ => self.select(items),
        }
    }

    /// Show another page of the project. The shown page's edits and selection are kept for when
    /// it is shown again, and the page shown gets back its own selection, as the original keeps
    /// them; Undo and Redo go on across pages. Returns false when there is no such page.
    pub fn show_page(&mut self, index: usize) -> bool {
        self.finish_pastings();
        let Some(open) = &self.project else { return index == 0 };
        if index >= open.pages.pages.len() {
            return false;
        }
        if index == open.current {
            return true;
        }
        self.put_away_page();
        self.take_out_page(index);
        true
    }

    /// Put the page shown back among the project's, with its edits, its selection and how it is
    /// looked at, before another one is shown.
    fn put_away_page(&mut self) {
        let (look, selection) = (Some(self.look()), self.selection());
        let Some(open) = self.project.as_mut() else { return };
        open.pages.pages[open.current].page = self.page.clone();
        let uses = std::mem::take(&mut self.uses);
        open.kept[open.current] = PageState { uses, selection, look };
    }

    /// Show this page of the project; the one shown before was put away.
    fn take_out_page(&mut self, index: usize) {
        let Some(open) = self.project.as_mut() else { return };
        self.page = open.pages.pages[index].page.clone();
        self.images.another_page();
        self.double_clicked = None;
        let state = std::mem::take(&mut open.kept[index]);
        self.uses = state.uses;
        open.current = index;
        self.select(state.selection);
        self.select(self.selection());
        self.look_as(state.look);
        self.gesture = None;
        self.before_gesture = None;
    }

    /// Show the next page (Page Down). Returns false on the last page.
    pub fn next_page(&mut self) -> bool {
        let next = self.page_index() + 1;
        next < self.page_count() && self.show_page(next)
    }

    /// Show the previous page (Page Up). Returns false on the first page.
    pub fn previous_page(&mut self) -> bool {
        let i = self.page_index();
        i > 0 && self.show_page(i - 1)
    }
}

/// The page tab strip's look, as the original draws it under Wine (T22, measured on its
/// screenshot): a light strip; the shown tab white, raised by two pixels and open to the page
/// area; the other tabs flat on a dark baseline, each closed by a grey line on its right; a page
/// icon before each name. The colours of all but the icon are in [`page_editor`].
mod tab_look {
    use egui::Color32;

    /// Tab height without the shown tab's raise, in points.
    pub const HEIGHT: f32 = 20.0;
    /// How much higher the shown tab stands.
    pub const RAISE: f32 = 2.0;
    /// Space left and right inside a tab, and between the icon and the name.
    pub const PAD: f32 = 6.0;
    /// The page icon's size.
    pub const ICON: egui::Vec2 = egui::vec2(11.0, 14.0);
    /// The page icon's outline, its blue-grey fill, its light right edge and the
    /// white line at its top.
    pub const ICON_LINE: Color32 = Color32::from_rgb(122, 137, 171);
    pub const ICON_FILL: Color32 = Color32::from_rgb(181, 192, 219);
    pub const ICON_LIGHT: Color32 = Color32::from_rgb(234, 245, 251);
    pub const ICON_TOP: Color32 = Color32::WHITE;
}

impl Editor {
    /// The page tabs above the page, one per page of the project, named as the project names
    /// them ("Page 1", "Page 2"...), with a page icon, drawn as the original draws them. A click on
    /// a tab shows its page.
    pub(super) fn page_tabs(&mut self, ui: &mut egui::Ui) {
        use egui::{CornerRadius, FontId, Rect, Sense, Stroke, StrokeKind, pos2, vec2};
        use tab_look::*;

        let colours = page_editor::of(ui.ctx());
        let font = FontId::proportional(12.0);
        let shown = self.page_index();
        let width = ui.available_width();
        let (strip, _) = ui.allocate_exact_size(vec2(width, HEIGHT + RAISE + 2.0), Sense::hover());
        // The strip, and the item spacing under it down to the stage: light, as in the original,
        // closed by a grey line just above the stage.
        let gap =
            Rect::from_min_size(strip.left_bottom(), vec2(width, ui.spacing().item_spacing.y));
        ui.painter().rect_filled(gap, CornerRadius::ZERO, colours.strip);
        ui.painter().hline(gap.x_range(), gap.bottom() - 0.5, Stroke::new(1.0, colours.separator));
        let painter = ui.painter_at(strip);
        painter.rect_filled(strip, CornerRadius::ZERO, colours.strip);
        // The baseline and its light line run the whole strip; the shown tab covers them.
        let base_y = strip.bottom() - 1.5;
        painter.hline(strip.x_range(), base_y - 1.0, Stroke::new(1.0, colours.baseline));
        painter.hline(strip.x_range(), base_y, Stroke::new(1.0, colours.under_baseline));

        let mut pick = None;
        let mut x = strip.left() + 5.0;
        for i in 0..self.page_count() {
            let name = self.page_name(i).unwrap_or_default();
            let galley = painter.layout_no_wrap(name.clone(), font.clone(), colours.tab_words);
            let w = PAD + ICON.x + PAD * 0.6 + galley.size().x + PAD;
            let is_shown = i == shown;
            let top = if is_shown { strip.top() + 1.0 } else { strip.top() + 1.0 + RAISE };
            let rect = Rect::from_min_max(pos2(x, top), pos2(x + w, base_y + 0.5));
            let response =
                ui.interact(rect, ui.make_persistent_id(("page tab", i)), Sense::click());
            response
                .widget_info(|| egui::WidgetInfo::selected(egui::Role::Tab, true, is_shown, &name));
            if response.clicked() {
                pick = Some(i);
            }

            if is_shown {
                painter.rect_filled(rect, CornerRadius::ZERO, colours.shown_tab);
                painter.vline(
                    rect.left() + 0.5,
                    rect.y_range(),
                    Stroke::new(1.0, colours.tab_edge),
                );
                painter.hline(rect.x_range(), rect.top() + 0.5, Stroke::new(1.0, colours.tab_edge));
                painter.vline(
                    rect.right() - 1.5,
                    rect.y_range(),
                    Stroke::new(1.0, colours.baseline),
                );
                painter.vline(
                    rect.right() - 0.5,
                    rect.y_range(),
                    Stroke::new(1.0, colours.separator),
                );
            } else {
                let sides = (rect.top() + 2.0)..=(base_y - 2.0);
                painter.vline(rect.right() - 0.5, sides, Stroke::new(1.0, colours.separator));
            }

            // The page icon: a page with a blue-grey face and a light right edge.
            let mid = (rect.top() + base_y) / 2.0;
            let icon =
                Rect::from_min_size(pos2(rect.left() + PAD, (mid - ICON.y / 2.0).round()), ICON);
            painter.rect_filled(icon, CornerRadius::ZERO, ICON_FILL);
            painter.vline(icon.right() - 1.5, icon.y_range(), Stroke::new(1.0, ICON_LIGHT));
            painter.hline(icon.x_range(), icon.top() + 2.5, Stroke::new(1.0, ICON_TOP));
            painter.rect_stroke(
                icon,
                CornerRadius::ZERO,
                Stroke::new(1.0, ICON_LINE),
                StrokeKind::Inside,
            );

            let text_at = pos2(icon.right() + PAD * 0.6, mid - galley.size().y / 2.0);
            painter.galley(text_at, galley, colours.tab_words);
            x += w;
        }
        if let Some(i) = pick {
            self.show_page(i);
        }
    }
}
