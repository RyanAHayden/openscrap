//! The editor's pages: a project file's pages, which one is shown, and the page tabs.

use std::path::{Path, PathBuf};

use super::Editor;
use crate::features::{Extra, Extras};
use crate::model::{ItemId, Page};
use crate::project::Document;
use crate::project_model::ProjectPages;

/// A project file open in the editor: its pages, the folder it is kept in, and which page is shown.
#[derive(Debug, Clone)]
pub(super) struct OpenProject {
    /// The project's pages. The shown page lives in [`Editor::page`] while it is shown, so its
    /// entry here is out of date until the page is switched or [`Editor::project`] is asked.
    pages: ProjectPages,
    /// The folder that holds the project file and its `Resources`.
    folder: Option<PathBuf>,
    /// The index of the page shown.
    current: usize,
    /// Each page's Undo, Redo and extras marks, kept while another page is shown.
    kept: Vec<PageState>,
}

/// What the editor keeps for a page that is not shown.
#[derive(Debug, Clone, Default)]
pub(super) struct PageState {
    undo: Vec<Page>,
    redo: Vec<Page>,
    uses: Vec<(ItemId, Extra)>,
}

impl Editor {
    /// An editor on a project file's first page, nothing selected. The file's folder is kept
    /// ([`Editor::folder`]): it holds the `Resources` the pictures are copied into.
    pub fn open(path: &Path, extras: Extras) -> Result<Editor, String> {
        let document = Document::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
        let folder = path.parent().map(Path::to_path_buf);
        Editor::from_project(ProjectPages::load(&document), folder, extras)
            .map_err(|e| format!("{}: {e}", path.display()))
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
        editor.project = Some(OpenProject { pages, folder, current: 0, kept });
        Ok(editor)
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
            None => (index == 0).then(|| "Page 1".to_string()),
        }
    }

    /// Show another page of the project. The shown page's edits, Undo and Redo are kept for when
    /// it is shown again; the selection is cleared. Returns false when there is no such page.
    pub fn show_page(&mut self, index: usize) -> bool {
        let Some(open) = self.project.as_mut() else { return index == 0 };
        if index >= open.pages.pages.len() {
            return false;
        }
        if index == open.current {
            return true;
        }
        let leaving = open.current;
        open.pages.pages[leaving].page =
            std::mem::replace(&mut self.page, open.pages.pages[index].page.clone());
        open.kept[leaving] = PageState {
            undo: std::mem::take(&mut self.undo),
            redo: std::mem::take(&mut self.redo),
            uses: std::mem::take(&mut self.uses),
        };
        let shown = std::mem::take(&mut open.kept[index]);
        (self.undo, self.redo, self.uses) = (shown.undo, shown.redo, shown.uses);
        open.current = index;
        self.selected = None;
        self.gesture = None;
        self.before_gesture = None;
        true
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

impl Editor {
    /// The page tabs above the page, one per page of the project, named as the project names
    /// them ("Page 1", "Page 2"...), as in the original. A click on a tab shows its page.
    pub(super) fn page_tabs(&mut self, ui: &mut egui::Ui) {
        let mut pick = None;
        ui.horizontal(|ui| {
            for i in 0..self.page_count() {
                let name = self.page_name(i).unwrap_or_default();
                if ui.selectable_label(i == self.page_index(), name).clicked() {
                    pick = Some(i);
                }
            }
        });
        if let Some(i) = pick {
            self.show_page(i);
        }
    }
}
