//! A shape that was just picked: its file is read once, beside the window, for the preview and for
//! the page at OK.

use std::panic::catch_unwind;
use std::path::{Path, PathBuf};

use vello::peniko::ImageData;

use super::{AT_ONCE, Preview, SHAPE, Stamp, smaller, stamp};
use crate::editor::Editor;
use crate::gallery;
use crate::page_render::{self, Picture};

/// A mask, and its halves for the page's first drawing.
type Whole = (Picture, Vec<ImageData>);

/// What is known of the shape's file.
#[derive(Default)]
pub(super) struct ShapeFile {
    /// Counts the readings: what an earlier one finds is of no use any more.
    readings: u64,
    /// It is being read, beside the window.
    pub(super) reading: bool,
    /// Why it could not be read.
    broken: Option<String>,
    whole: Option<Masks>,
}

/// What was read from the file.
struct Masks {
    /// The mask as it is, and inverted.
    whole: [Whole; 2],
    /// Smaller copies of them, for the preview.
    small: [Picture; 2],
    /// How the file was then.
    stamp: Stamp,
}

impl Masks {
    fn read(file: &Path) -> Result<Masks, String> {
        // Before the reading: a change during it is seen, too.
        let stamp = stamp(file)?;
        let mask = page_render::read_mask(file, false)?;
        let inverted = page_render::inverted_mask(&mask);
        let whole = [mask, inverted].map(|mask| {
            let halves = page_render::all_halves(&mask.data);
            (mask, halves)
        });
        let small = whole.each_ref().map(|(mask, _)| smaller(mask));
        Ok(Masks { whole, small, stamp })
    }
}

impl Preview {
    /// Cut the picture by the shape in this file, as its [`SHAPE`]. A large one is read beside the
    /// window. An error when the file is seen to be no picture before that.
    pub(in crate::app) fn use_shape(&self, ctx: &egui::Context, file: &Path) -> Result<(), String> {
        let (width, height) = gallery::picture_size(file).map_err(|why| why.to_string())?;
        if u64::from(width) * u64::from(height) > AT_ONCE {
            self.read_shape_beside(ctx, file);
        } else {
            let read = Masks::read(file)?;
            self.shape_read(self.start_shape(), Ok(read));
        }
        Ok(())
    }

    /// The mask of the shape in this file, for the page, as [`Preview::whole`] gives the picture:
    /// `None` while it is being read, compared or copied, and the editor's images get its halves.
    /// `picture` is the file of the new picture that goes to the page with it.
    pub(in crate::app) fn whole_shape(
        &self,
        ctx: &egui::Context,
        file: PathBuf,
        invert: bool,
        picture: Option<&Path>,
        asked: bool,
        editor: &mut Editor,
    ) -> Option<Result<(PathBuf, Picture), String>> {
        let state = self.state();
        if state.shape.reading || state.taking_in {
            return None;
        }
        if let Some(why) = state.shape.broken.clone().filter(|_| asked) {
            return Some(Err(why));
        }
        let now = match stamp(&file) {
            Ok(now) => now,
            Err(why) => return Some(Err(why)),
        };
        if let Some(read) = state.shape.whole.as_ref().filter(|read| read.stamp == now) {
            let (mask, halves) = &read.whole[usize::from(invert)];
            let (mask, halves) = (mask.clone(), halves.clone());
            drop(state);
            if let Err(why) = self.can_take_in(ctx, editor, &file, asked)? {
                return Some(Err(why));
            }
            if picture.is_some_and(|other| !self.can_take_in_both(ctx, editor, &file, other)) {
                return None;
            }
            editor.images.halves_made(&mask.data, halves);
            return Some(Ok((file, mask)));
        }
        drop(state);
        self.read_shape_beside(ctx, &file);
        None
    }

    fn read_shape_beside(&self, ctx: &egui::Context, file: &Path) {
        let reading = self.start_shape();
        let (reader, ctx, file) = (self.clone(), ctx.clone(), file.to_path_buf());
        std::thread::spawn(move || {
            // A broken file must not leave the window waiting.
            let read = catch_unwind(|| Masks::read(&file));
            let read = read.unwrap_or_else(|_| Err("the file is broken".to_string()));
            reader.shape_read(reading, read);
            ctx.request_repaint();
        });
    }

    /// A reading starts. Gives back its number.
    fn start_shape(&self) -> u64 {
        let shape = &mut self.state().shape;
        *shape = ShapeFile { readings: shape.readings + 1, reading: true, ..ShapeFile::default() };
        shape.readings
    }

    /// The reading of this number is done: draw with what it found.
    fn shape_read(&self, reading: u64, read: Result<Masks, String>) {
        let mut state = self.state();
        if state.shape.readings != reading {
            return;
        }
        state.shape.reading = false;
        let small = read.as_ref().ok().map(|read| read.small.clone());
        match read {
            Ok(read) => state.shape.whole = Some(read),
            Err(why) => state.shape.broken = Some(why),
        }
        state.changes.push(Box::new(move |images| images.masks_read(SHAPE, small)));
        // The first drawing with it.
        state.slow = true;
    }
}
