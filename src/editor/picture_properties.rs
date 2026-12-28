//! What the Properties windows of a photo, an embellishment and a paper scrap give it, in one step.

use std::path::{Path, PathBuf};

use super::Editor;
use super::pictures::{Read, read};
use crate::model::{ItemId, ItemKind, Mask, Paper, PictureLook, Placement, Size};
use crate::page_render::Picture;
use crate::project::PictureKind;

/// What Properties gives a picture.
#[derive(Debug, Clone, PartialEq)]
pub struct PictureProperties {
    pub look: PictureLook,
    /// The file of a newly picked shape, to be copied into the project. The look's shape gets it.
    pub shape: Option<PathBuf>,
    /// Shadow Settings was answered: a global shadow's style goes to every other one, too.
    pub shadow_set: bool,
    /// The frame's size, in inches.
    pub size: Size,
}

impl Editor {
    /// The dominant object, when it is a picture whose properties can be changed: not locked, and no
    /// plain colour.
    pub fn picture_selected(&self) -> Option<ItemId> {
        self.selected.filter(|id| {
            let kind = self.page.get(*id).and_then(|item| PictureKind::of(&item.kind));
            kind.is_some() && !self.page.is_locked(*id)
        })
    }

    /// Put this picture file on the page as a new item with these properties. `picture` is what was
    /// read from it. One change to undo. When a file cannot be read or copied, nothing changes.
    pub fn add_picture_with(
        &mut self,
        kind: PictureKind,
        file: &Path,
        picture: Picture,
        mut given: PictureProperties,
    ) -> Result<ItemId, String> {
        self.end_drag();
        self.take_in_shape(&mut given)?;
        let id = self.add_read_picture(kind, file, picture.into(), None)?;
        // The step to undo is the page before the item was there.
        self.give(id, given);
        // In the page's corner, as every new one.
        let _ = self.page.move_to(id, 0.0, 0.0);
        Ok(id)
    }

    /// Give a picture these properties, and another picture: its file, to be copied into the
    /// project, and what was read from it. One change to undo. When a file cannot be read or copied,
    /// nothing changes.
    pub fn set_picture_properties(
        &mut self,
        id: ItemId,
        other: Option<(&Path, Picture)>,
        mut given: PictureProperties,
    ) -> Result<(), String> {
        self.end_drag();
        let Some(item) = self.page.get(id) else {
            return Err("the object is no longer on the page".to_string());
        };
        let mut kind = item.kind.clone();
        if let Some((file, picture)) = other {
            let source = self.take_in(file, picture)?;
            match &mut kind {
                ItemKind::Photo { source: own }
                | ItemKind::Embellishment { source: own }
                | ItemKind::Paper { paper: Paper::Image(own) } => *own = source,
                ItemKind::Paper { .. } | ItemKind::Text(_) => {}
            }
        }
        self.take_in_shape(&mut given)?;
        let before = self.page.clone();
        if let Some(own) = self.page.kind_mut(id) {
            *own = kind;
        }
        self.give(id, given);
        self.remember_as("change properties", before);
        Ok(())
    }

    /// Copy a newly picked shape into the project, and name it in the look.
    fn take_in_shape(&mut self, given: &mut PictureProperties) -> Result<(), String> {
        let Some((file, shape)) = given.shape.as_ref().zip(given.look.shape.as_mut()) else {
            return Ok(());
        };
        let Read { picture, .. } = read(file)?;
        *shape = Mask { source: self.take_in(file, picture)?, invert: shape.invert };
        Ok(())
    }

    fn give(&mut self, id: ItemId, given: PictureProperties) {
        let Some(now) = self.page.placement(id) else { return };
        if now.size != given.size {
            let Size { width, height } = given.size;
            // Its middle stays.
            let (x, y) = now.centre();
            let to = Placement::new(x - width / 2.0, y - height / 2.0, width, height);
            self.place(id, to.rotated(now.rotation));
        }
        let shadow = given.look.shadow;
        // It was found above.
        let _ = self.page.set_look(id, given.look);
        if given.shadow_set {
            let _ = self.page.set_shadow(id, shadow);
        }
    }
}

impl PictureKind {
    /// Which kind of picture an item is. `None` for a text and a plain colour.
    pub fn of(kind: &ItemKind) -> Option<PictureKind> {
        match kind {
            ItemKind::Photo { .. } => Some(PictureKind::Photo),
            ItemKind::Embellishment { .. } => Some(PictureKind::Embellishment),
            ItemKind::Paper { paper: Paper::Image(_) } => Some(PictureKind::PaperScrap),
            ItemKind::Paper { paper: Paper::Solid(_) } | ItemKind::Text(_) => None,
        }
    }
}
