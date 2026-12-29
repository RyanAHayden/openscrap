//! Before a picture goes to the page: whether the scrapbook has its file already is found out beside
//! the window, as both files are read for that.

use std::path::Path;

use super::Preview;
use crate::editor::Editor;

impl Preview {
    /// Whether the editor can take this file in without holding the window up. When not, the long
    /// files are compared on a thread of their own, and then the window is drawn again.
    pub(super) fn is_compared(&self, ctx: &egui::Context, editor: &Editor, file: &Path) -> bool {
        let others = editor.not_compared(file);
        if others.is_empty() {
            return true;
        }
        self.state().comparing = true;
        let (preview, ctx, file) = (self.clone(), ctx.clone(), file.to_path_buf());
        std::thread::spawn(move || {
            for other in others {
                Editor::compare_files(&file, &other);
            }
            preview.state().comparing = false;
            ctx.request_repaint();
        });
        false
    }
}
