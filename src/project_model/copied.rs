//! Copied objects from another scrapbook, or another window: made from an object of a project file,
//! and with the pictures they name given other names.

use std::collections::{BTreeMap, BTreeSet};

use super::{CopiedItem, LoadedPage};
use crate::model::{ItemKind, Paper};
use crate::project::{Object, Page};

impl CopiedItem {
    /// A copy of an object as a project file has it. `None` when it is nothing the page model shows.
    pub fn from_object(object: Object) -> Option<CopiedItem> {
        // Only its pixels count when it is pasted: any size and resolution of the page does.
        let mut loaded = LoadedPage::load(&Page::new("", 1.0, 1.0, super::DEFAULT_DPI));
        loaded.add_tree(&object)?;
        Some(CopiedItem { dpi: loaded.dpi(), page: loaded.page, object: Some(object) })
    }

    /// The object as a project file has it; `None` for one no file can hold.
    pub fn object(&self) -> Option<&Object> {
        self.object.as_ref()
    }

    /// The names of the pictures it shows, is cut by and is filled with.
    pub fn picture_names(&self) -> BTreeSet<String> {
        let mut names = BTreeSet::new();
        self.clone().each_picture_name(|name| {
            names.insert(name.clone());
        });
        names.remove("");
        names
    }

    /// Give the pictures it names the names they have in `new`.
    pub fn rename_pictures(&mut self, new: &BTreeMap<String, String>) {
        self.each_picture_name(|name| {
            if let Some(new) = new.get(name) {
                name.clone_from(new);
            }
        });
    }

    fn each_picture_name(&mut self, mut each: impl FnMut(&mut String)) {
        self.object.iter_mut().flat_map(Object::picture_names).for_each(&mut each);
        for id in self.page.ids() {
            match self.page.kind_mut(id) {
                Some(ItemKind::Photo { source } | ItemKind::Embellishment { source }) => {
                    each(source);
                }
                Some(ItemKind::Paper { paper: Paper::Image(source) }) => each(source),
                Some(ItemKind::Text(text)) => each(&mut text.style.fill_image),
                Some(ItemKind::Paper { paper: Paper::Solid(_) }) | None => {}
            }
            let Some(mut look) = self.page.get(id).map(|item| item.look.clone()) else { continue };
            let masks = [&mut look.shape, &mut look.eraser];
            masks.into_iter().flatten().for_each(|mask| each(&mut mask.source));
            let _ = self.page.set_look(id, look);
        }
    }
}
