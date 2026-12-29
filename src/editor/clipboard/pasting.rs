//! Pasting objects from another scrapbook: their pictures are copied into this one first, and long
//! files must not hold the window up: they are compared with those that are here, and copied, on a
//! thread of their own. The objects are on the page once all is there: at once when no file is long.

use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Weak};

use super::super::pictures::copy;
use super::super::{Editor, compared};
use super::{Clipboard, is_plain, names_in};

/// A paste whose pictures are being taken in.
#[derive(Debug, Clone)]
pub(in crate::editor) struct Pasting {
    clipboard: Clipboard,
    /// Where the top-left corner goes, in inches; `None`: where the objects were.
    pub(in crate::editor) at: Option<(f64, f64)>,
    /// The pictures still to be taken in, the next one last.
    left: Vec<String>,
    /// Those that are not found.
    missing: Vec<String>,
    /// The names the pictures get here, by those they had.
    new: BTreeMap<String, String>,
    /// The copy that was made of the next picture.
    part: Option<Arc<Part>>,
    /// A thread that compares or copies files for it has the other end.
    working: Weak<()>,
}

/// A copy of a picture in the folder it will be in, until it gets its name there. It is gone when
/// nobody wants it any more.
#[derive(Debug)]
struct Part(PathBuf);

impl Drop for Part {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

/// How far a paste is.
enum Step {
    /// All its pictures are here.
    Done,
    /// This long file has to be copied there first.
    Copy(PathBuf, Arc<Part>),
    /// This file has to be compared with these first.
    Compare(PathBuf, Vec<PathBuf>),
}

impl Pasting {
    fn new(clipboard: Clipboard) -> Pasting {
        let (mut left, missing): (Vec<String>, _) = names_in(&clipboard.items)
            .into_iter()
            .partition(|name| clipboard.files.get(name).is_some_and(|file| file.is_file()));
        left.reverse();
        let (new, part, working) = (BTreeMap::new(), None, Weak::new());
        Pasting { clipboard, at: None, left, missing, new, part, working }
    }
}

impl Editor {
    /// Paste objects from another scrapbook, now or after those that wait.
    pub(super) fn paste_from_elsewhere(&mut self, clipboard: Clipboard) {
        self.pastings.push_back(Pasting::new(clipboard));
        if self.pastings.len() == 1 {
            self.step_pasting();
        }
    }

    /// Once a frame: go on with the pastes that wait for their pictures.
    pub(in crate::editor) fn go_on_pasting(&mut self, ctx: &egui::Context) {
        let Some(pasting) = self.pastings.front() else { return };
        if pasting.working.strong_count() > 0 {
            // The thread has the window drawn again.
            return;
        }
        let step = self.step_pasting();
        let Some(pasting) = self.pastings.front_mut() else { return };
        let work: Box<dyn FnOnce() + Send> = match step {
            Some(Step::Compare(file, others)) => {
                Box::new(move || others.iter().for_each(|o| Editor::compare_files(&file, o)))
            }
            Some(Step::Copy(file, part)) => {
                pasting.part = Some(part.clone());
                Box::new(move || drop(copy(&file, &part.0)))
            }
            // Another paste is next.
            Some(Step::Done) | None => return ctx.request_repaint(),
        };
        let running = Arc::new(());
        pasting.working = Arc::downgrade(&running);
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            work();
            drop(running);
            ctx.request_repaint();
        });
    }

    /// Finish the pastes that wait, however long that takes: what is done next goes by the page they
    /// are for, or by all there is in the scrapbook.
    pub(crate) fn finish_pastings(&mut self) {
        while let Some(pasting) = self.pastings.front_mut() {
            if pasting.working.strong_count() > 0 {
                // It may be half a copy.
                pasting.part = None;
            }
            match self.step_pasting() {
                Some(Step::Compare(file, others)) => {
                    others.iter().for_each(|other| Editor::compare_files(&file, other));
                }
                Some(Step::Copy(file, part)) => {
                    let _ = copy(&file, &part.0);
                    if let Some(pasting) = self.pastings.front_mut() {
                        (pasting.part, pasting.working) = (Some(part), Weak::new());
                    }
                }
                Some(Step::Done) | None => {}
            }
        }
    }

    /// Take the first paste as far as it goes now. What it waits for; `None` when it is over.
    fn step_pasting(&mut self) -> Option<Step> {
        let mut pasting = self.pastings.pop_front()?;
        match self.take_in_pictures(&mut pasting) {
            Ok(Step::Done) => {
                self.finish_pasting(pasting);
                None
            }
            Ok(step) => {
                self.pastings.push_front(pasting);
                Some(step)
            }
            Err(why) => {
                self.paste_failure = Some(why);
                None
            }
        }
    }

    /// Copy the pictures of objects from another scrapbook into this one, as far as that goes now, and
    /// note the names they have here.
    fn take_in_pictures(&mut self, pasting: &mut Pasting) -> Result<Step, String> {
        while let Some(name) = pasting.left.last() {
            let file = &pasting.clipboard.files[name];
            let file = std::path::absolute(file).unwrap_or_else(|_| file.clone());
            let here = self.images.resolve(name).filter(|_| is_plain(name));
            match here.map(|here| (compared::known(&file, &here), here)) {
                Some((Some(true), _)) => {
                    // A copy of it is of no use, least of all to the next one.
                    pasting.part = None;
                    pasting.left.pop();
                    continue;
                }
                Some((None, here)) => return Ok(Step::Compare(file, vec![here])),
                Some((Some(false), _)) | None => {}
            }
            let others = self.not_compared(&file);
            if !others.is_empty() {
                return Ok(Step::Compare(file, others));
            }
            let part = pasting.part.take();
            let folder = self.pictures_folder().filter(|_| part.is_none());
            if let Some(folder) = folder.filter(|_| compared::is_long(&file)) {
                static MADE: AtomicU32 = AtomicU32::new(0);
                let made = MADE.fetch_add(1, Ordering::Relaxed);
                let name = format!(".openscrap-paste-{}-{made}.part", std::process::id());
                return Ok(Step::Copy(file, Arc::new(Part(folder.join(name)))));
            }
            let (source, outside) = self.copy_in_by(&file, |file, to| {
                // One that could not be copied is tried again here, to tell why.
                let named = part.as_ref().is_some_and(|part| fs::rename(&part.0, to).is_ok());
                if named { Ok(()) } else { copy(file, to) }
            })?;
            self.images.file_added(&source, outside);
            pasting.new.insert(name.clone(), source);
            pasting.left.pop();
        }
        Ok(Step::Done)
    }

    /// Put the objects on the page, now that their pictures are here. One that is not found stays so:
    /// it gets the name of no other picture.
    fn finish_pasting(&mut self, pasting: Pasting) {
        let Pasting { mut clipboard, at, missing, mut new, .. } = pasting;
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
        let before = self.page.ids();
        self.put_on_page(clipboard);
        if let Some(point) = at {
            self.move_pasted_to(&before, point);
        }
    }
}
