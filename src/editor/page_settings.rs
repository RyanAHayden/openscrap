//! Page > Settings: the background, size and resolution of the page shown, changed in one step.

use std::path::PathBuf;

use super::Editor;
use crate::model::{Resolution, Rgba, SizeUnit};
use crate::page_render::{self, Picture};

/// A background picture picked for a page.
#[derive(Debug, Clone, PartialEq)]
pub enum BackgroundPicture {
    /// The one the page names already.
    Own(String),
    /// A file, to be copied into the project.
    File(PathBuf),
}

/// What Page Settings gives a page.
#[derive(Debug, Clone, PartialEq)]
pub struct PageSettings {
    pub colour: Rgba,
    /// The background picture, and whether it is shown.
    pub picture: Option<BackgroundPicture>,
    pub shown: bool,
    pub tiled: bool,
    /// 1 is solid, 0 fully see-through.
    pub opacity: f64,
    /// Width and height in pixels.
    pub pixels: (f64, f64),
    pub size_unit: SizeUnit,
    pub resolution: Resolution,
    /// Make what is on the page fit its new size.
    pub fit: bool,
}

impl Editor {
    /// The width and height of the page shown, in its pixels.
    pub fn page_pixels(&self) -> (f64, f64) {
        let (size, dpi) = (self.page.size, self.page.dpi());
        ((size.width * dpi).round(), (size.height * dpi).round())
    }

    /// Give the page shown these settings, as one change to undo. `read` is what was read from the
    /// background's file; without it the file is read now. When the picture cannot be read or
    /// copied, nothing changes.
    pub fn set_page_settings(
        &mut self,
        settings: PageSettings,
        read: Option<Picture>,
    ) -> Result<(), String> {
        self.end_drag();
        let picture = match settings.picture {
            None => None,
            Some(BackgroundPicture::Own(source)) => Some(source),
            Some(BackgroundPicture::File(file)) => {
                let read = read.map_or_else(|| page_render::read_picture(&file), Ok)?;
                Some(self.take_in(&file, read)?)
            }
        };
        let before = self.page.clone();
        let sized = self.page_pixels() != settings.pixels;
        let page = &mut self.page;
        page.set_background(settings.colour, picture, settings.shown);
        page.background_look.opacity = settings.opacity;
        page.background_tiled = settings.tiled;
        page.size_unit = settings.size_unit;
        if sized || page.resolution != settings.resolution {
            let (width, height) = settings.pixels;
            page.set_pixels(width, height, settings.resolution, settings.fit);
        }
        self.remember_as("change page settings", before);
        Ok(())
    }
}
