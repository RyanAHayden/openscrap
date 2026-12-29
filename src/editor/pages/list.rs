//! Changes to the list of pages itself, not to what is on one: adding, removing, renaming,
//! duplicating and reordering. Each is one step of the same Undo history as the changes on the
//! pages, and an Undo or Redo of one shows the page it is about, as in the original
//! (`research/page-tabs.md`, The Page menu).

use super::super::{Editor, Step};
use super::{OpenProject, PageState};
use crate::project_model::LoadedPage;

/// The most pages a scrapbook can have, as in the original.
pub const MAX_PAGES: usize = 250;

/// One change to the list of pages. Places count from 0, in the list as it is before the change.
#[derive(Debug, Clone)]
pub(in crate::editor) enum PageChange {
    /// Put a page in at this place, and show it.
    Put {
        at: usize,
        page: Box<LoadedPage>,
        state: PageState,
        /// Whether taking it out again goes back to the page shown before it was put in.
        returns: bool,
    },
    /// Take out the page at this place. Then the page at `show` is shown, or with none the page
    /// that was, or the one that took its place.
    Take { at: usize, show: Option<usize> },
    /// Give the page at this place this name, and show it.
    Name { at: usize, name: String },
    /// Put the pages in this order: which page comes to each place. Then show the one at `show`.
    Order { order: Vec<usize>, show: usize },
}

impl PageChange {
    /// The page this change would bring back.
    pub(in crate::editor) fn page(&self) -> Option<&LoadedPage> {
        match self {
            PageChange::Put { page, .. } => Some(page),
            _ => None,
        }
    }
}

impl Editor {
    /// Whether the scrapbook has as many pages as it can.
    pub fn is_full(&self) -> bool {
        self.page_count() >= MAX_PAGES
    }

    /// The place of the page with this name, whatever its capitals.
    pub fn page_named(&self, name: &str) -> Option<usize> {
        let name = name.to_lowercase();
        (0..self.page_count())
            .find(|at| self.page_name(*at).is_some_and(|other| other.to_lowercase() == name))
    }

    /// The name a new page is offered: "Page N", with the lowest number no page has.
    pub fn new_page_name(&self) -> String {
        let names = (1..).map(|n| format!("Page {n}"));
        names.into_iter().find(|name| self.page_named(name).is_none()).unwrap_or_default()
    }

    /// Add this page after the last one and show it. Returns false when the scrapbook is full.
    pub fn add_page(&mut self, page: LoadedPage) -> bool {
        self.finish_pastings();
        self.add_page_as("add page", page)
    }

    fn add_page_as(&mut self, name: &'static str, page: LoadedPage) -> bool {
        if self.is_full() {
            return false;
        }
        let (at, page) = (self.page_count(), Box::new(page));
        let state = PageState::default();
        self.change_and_remember(name, PageChange::Put { at, page, state, returns: true });
        true
    }

    /// Add an empty white page of the size of the scrapbook's largest page, as the original does.
    /// Returns false when the scrapbook is full.
    pub fn add_blank_page(&mut self, name: &str) -> bool {
        self.finish_pastings();
        let pages = self.as_project().pages;
        // The first of those that are equally large.
        let largest = pages.iter().rev().max_by(|a, b| a.area().total_cmp(&b.area()));
        largest.is_some_and(|largest| self.add_page(LoadedPage::blank_like(name, largest)))
    }

    /// Add a copy of the page shown after the last page and show it. Returns false when the
    /// scrapbook is full.
    pub fn duplicate_page(&mut self) -> bool {
        self.finish_pastings();
        self.end_drag();
        let (name, shown) = (self.new_page_name(), self.page_index());
        let mut pages = self.as_project().pages;
        let mut copy = pages.swap_remove(shown);
        copy.set_name(&name);
        copy.forget_thumbnail();
        let uses = self.uses.clone();
        if !self.add_page_as("duplicate page", copy) {
            return false;
        }
        self.uses = uses;
        true
    }

    /// Remove the page shown; the next one is shown then, or the last. Returns false, with nothing
    /// done, for the only page.
    pub fn remove_page(&mut self) -> bool {
        self.finish_pastings();
        if self.page_count() < 2 {
            return false;
        }
        let change = PageChange::Take { at: self.page_index(), show: None };
        self.change_and_remember("remove page", change);
        true
    }

    /// Give the page shown this name.
    pub fn rename_page(&mut self, name: &str) {
        let at = self.page_index();
        if self.page_name(at).as_deref() != Some(name) {
            let change = PageChange::Name { at, name: name.to_string() };
            self.change_and_remember("rename page", change);
        }
    }

    /// Put the pages in this order: which page comes to each place. The page shown stays shown.
    /// Returns false, with nothing done, when that is no other order of all the pages.
    pub fn order_pages(&mut self, order: Vec<usize>) -> bool {
        self.finish_pastings();
        let mut sorted = order.clone();
        sorted.sort_unstable();
        let all = (0..self.page_count()).eq(sorted.iter().copied());
        if !all || sorted == order {
            return false;
        }
        let show = order.iter().position(|page| *page == self.page_index()).unwrap_or(0);
        self.change_and_remember("organize pages", PageChange::Order { order, show });
        true
    }

    fn change_and_remember(&mut self, name: &'static str, change: PageChange) {
        self.end_drag();
        if self.project.is_none() {
            let kept = vec![PageState::default()];
            let pages = self.as_project();
            self.project = Some(OpenProject { pages, folder: None, file: None, current: 0, kept });
        }
        if let Some(back) = self.change_pages(change) {
            self.remember_step(Step::List(name, back));
        }
    }

    /// Make this change and show its page. Gives back the change that reverses it; `None`, with
    /// nothing done, on a lone page, which has no list.
    pub(in crate::editor) fn change_pages(&mut self, change: PageChange) -> Option<PageChange> {
        self.put_away_page();
        let open = self.project.as_mut()?;
        let shown = open.current;
        let pages = &mut open.pages.pages;
        let (back, show) = match change {
            PageChange::Put { at, page, state, returns } => {
                pages.insert(at, *page);
                open.kept.insert(at, state);
                (PageChange::Take { at, show: returns.then_some(shown) }, at)
            }
            PageChange::Take { at, show } => {
                let (page, state) = (Box::new(pages.remove(at)), open.kept.remove(at));
                let stays = if shown > at { shown - 1 } else { shown }.min(pages.len() - 1);
                let returns = show.is_some();
                (PageChange::Put { at, page, state, returns }, show.unwrap_or(stays))
            }
            PageChange::Name { at, name } => {
                let old = pages[at].name().to_string();
                pages[at].set_name(&name);
                (PageChange::Name { at, name: old }, at)
            }
            PageChange::Order { order, show } => {
                let mut back = vec![0; order.len()];
                order.iter().enumerate().for_each(|(to, from)| back[*from] = to);
                *pages = order.iter().map(|from| pages[*from].clone()).collect();
                open.kept = order.iter().map(|from| open.kept[*from].clone()).collect();
                (PageChange::Order { order: back, show: shown }, show)
            }
        };
        self.take_out_page(show);
        Some(back)
    }
}
