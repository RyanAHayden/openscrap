//! A picture that was just picked to fill a text's letters: its file is read once, beside the
//! window, for the preview and, by [`Preview::whole`], for the page at OK.

use std::path::Path;

use super::{AT_ONCE, Preview};
use crate::editor::Editor;
use crate::gallery;
use crate::model::{Page, Size};

impl Preview {
    /// A preview of a text whose letters are filled with the picture in this file, which its style
    /// calls by that name. What this one drew last stays until the new one is drawn. A large picture
    /// is read beside the window. An error when the file is seen to be no picture before that.
    pub(in crate::app) fn with_fill(
        &self,
        ctx: &egui::Context,
        editor: &Editor,
        name: &str,
        file: &Path,
    ) -> Result<Preview, String> {
        let (width, height) = gallery::picture_size(file).map_err(|why| why.to_string())?;
        // One of its own: what is still being read for this one is of no use to it.
        let preview = Preview::default();
        preview.use_fonts_of(editor);
        {
            let mut state = preview.state();
            state.fill = Some(name.to_string());
            // The first drawing reads the fonts, too.
            state.slow = true;
            // As of an empty page: it is never taken for what is to be drawn.
            let last = self.state().shown.clone();
            state.shown =
                last.map(|(_, texture)| ((Page::new(Size::new(0.0, 0.0)), 0, 0), texture));
        }
        if u64::from(width) * u64::from(height) <= AT_ONCE {
            preview.read_file(file)?;
        } else {
            preview.read_beside(ctx, file);
        }
        Ok(preview)
    }
}
