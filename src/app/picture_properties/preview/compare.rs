//! Before a picture goes to the page: whether the scrapbook has its file already is found out beside
//! the window, as both files are read for that. A long file it does not have is copied there, too.

use std::path::{Path, PathBuf};

use super::Preview;
use crate::editor::{Copied, Editor};

/// The copies made for the page, or why one could not be made, each by the file it is of.
pub(super) type Copies = Vec<(PathBuf, Result<Copied, String>)>;

impl Preview {
    /// Whether the editor can take this file in without holding the window up. When not (`None`), the
    /// long files are compared, or this one is copied, on a thread of their own, and then the window
    /// is drawn again. An error when it could not be copied since `asked` for before; asked for anew,
    /// that is tried again.
    pub(super) fn can_take_in(
        &self,
        ctx: &egui::Context,
        editor: &Editor,
        file: &Path,
        asked: bool,
    ) -> Option<Result<(), String>> {
        let others = editor.not_compared(file);
        if !others.is_empty() {
            let of = file.to_path_buf();
            self.take_in_beside(ctx, move |_| {
                for other in others {
                    Editor::compare_files(&of, &other);
                }
            });
            return None;
        }
        let Some(folder) = editor.folder_to_copy_to(file) else { return Some(Ok(())) };
        let mut state = self.state();
        if let Some(at) = state.copies.iter().position(|(of, _)| of == file) {
            match &state.copies[at].1 {
                Ok(copied) if copied.is_of(file, &folder) => return Some(Ok(())),
                Err(why) if asked => return Some(Err(why.clone())),
                _ => drop(state.copies.swap_remove(at)),
            }
        }
        drop(state);
        let file = file.to_path_buf();
        self.take_in_beside(ctx, move |preview| {
            let copied = Copied::new(&file, &folder);
            preview.state().copies.push((file, copied));
        });
        None
    }

    /// Do this on a thread of its own, then have the window drawn again.
    fn take_in_beside(&self, ctx: &egui::Context, work: impl FnOnce(&Preview) + Send + 'static) {
        self.state().taking_in = true;
        let (preview, ctx) = (self.clone(), ctx.clone());
        std::thread::spawn(move || {
            work(&preview);
            preview.state().taking_in = false;
            ctx.request_repaint();
        });
    }
}
