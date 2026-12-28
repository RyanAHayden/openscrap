//! What the Properties windows of a caption, ribbon text and journal text give it, in one step, and
//! the frame its words get.
//!
//! The rules are in `research/text-properties.md`.

use std::path::PathBuf;

use super::Editor;
use super::add::{CAPTION_WORDS, measured, new_caption_box, ribbon_box};
use super::pictures::{Read, read};
use crate::model::{ItemId, ItemKind, Placement, Shadow, Size, TextItem, TextKind};
use crate::page_render::{journal_height, text_fits};

/// How wide new journal text is, in inches: the original's 579 pixels at 200 to the inch.
const JOURNAL_WIDTH: f64 = 579.0 / 200.0;
/// A little more room than journal text needs, so that rounding never drops its last line.
const SPARE: f64 = 0.005;
/// How much longer a ribbon's curve is made each time its words do not fit, and how often at most.
const LONGER: f64 = 1.03;
const MOST_TIMES: usize = 200;

/// What Properties gives a text.
#[derive(Debug, Clone, PartialEq)]
pub struct TextProperties {
    pub text: TextItem,
    /// The file of a newly picked fill picture, to be copied into the project. The text's style gets
    /// its name.
    pub image: Option<PathBuf>,
    pub shadow: Shadow,
    /// Shadow Settings was answered: a global shadow's style goes to every other one, too.
    pub shadow_set: bool,
}

impl Editor {
    /// The dominant object, when it is a text that is not locked.
    pub fn text_selected(&self) -> Option<ItemId> {
        self.selected.filter(|id| {
            let text = self.page.get(*id).is_some_and(|i| matches!(i.kind, ItemKind::Text(_)));
            text && !self.page.is_locked(*id)
        })
    }

    /// The frame this text gets as a new item.
    pub fn new_text_frame(&self, text: &TextItem) -> Placement {
        self.use_install_fonts();
        match text.kind {
            // Its size to the last digit is known.
            TextKind::Caption if *text == TextItem::caption(CAPTION_WORDS) => new_caption_box(),
            TextKind::Caption => {
                let (width, height) = measured(text).filter(|size| size.0 > 0.0).unwrap_or({
                    let Size { width, height } = new_caption_box().size;
                    (width, height)
                });
                Placement::new(0.0, 0.0, width, height)
            }
            TextKind::Ribbon => self.with_room(text, ribbon_box(text)),
            TextKind::Journal => {
                let height = journal_height(text, JOURNAL_WIDTH, &self.images) + SPARE;
                Placement::new(0.0, 0.0, JOURNAL_WIDTH, height)
            }
        }
    }

    /// The frame an item of the page gets when it has this text instead of its own. A pinned one keeps
    /// its frame.
    pub fn changed_text_frame(&self, id: ItemId, text: &TextItem) -> Option<Placement> {
        let item = self.page.get(id)?;
        let ItemKind::Text(was) = &item.kind else { return None };
        let frame = item.placement;
        if self.page.is_pinned(id) || !sets_letters_anew(was, text) {
            return Some(frame);
        }
        self.use_install_fonts();
        if text.kind != TextKind::Caption {
            return Some(self.with_room(text, frame));
        }
        // Its height stays, and its letters stay as wide for it as they were.
        let shape = |text: &TextItem| {
            measured(text).map(|(width, height)| width / height).filter(|shape| *shape > 0.0)
        };
        let wider = shape(text).zip(shape(was)).map_or(1.0, |(now, was)| now / was);
        let Size { width, height } = frame.size;
        Some(from_corner(frame, Size::new(width * wider, height)))
    }

    /// The frame, made larger when the words do not all fit in it: a box for journal text gets higher,
    /// a ribbon's curve longer in the same shape.
    fn with_room(&self, text: &TextItem, frame: Placement) -> Placement {
        let mut size = frame.size;
        if text_fits(text, size, &self.images) {
            return frame;
        }
        if text.kind == TextKind::Journal {
            size.height = journal_height(text, size.width, &self.images) + SPARE;
        } else {
            for _ in 0..MOST_TIMES {
                size = Size::new(size.width * LONGER, size.height * LONGER);
                if text_fits(text, size, &self.images) {
                    break;
                }
            }
        }
        from_corner(frame, size)
    }

    /// Put a new text on the page with these properties, on top of the others, and select it. One
    /// change to undo. When its picture cannot be read or copied, nothing changes.
    pub fn add_text_with(&mut self, mut given: TextProperties) -> Result<ItemId, String> {
        self.end_drag();
        self.take_in_fill(&mut given)?;
        let frame = self.new_text_frame(&given.text);
        let id = self.add_item(ItemKind::Text(given.text), frame);
        // The step to undo is the page before the item was there.
        self.give_shadow(id, given.shadow, given.shadow_set);
        Ok(id)
    }

    /// Give a text of the page these properties. One change to undo. When its picture cannot be read or
    /// copied, nothing changes.
    pub fn set_text_properties(
        &mut self,
        id: ItemId,
        mut given: TextProperties,
    ) -> Result<(), String> {
        self.end_drag();
        let Some(frame) = self.changed_text_frame(id, &given.text) else {
            return Err("the object is no longer on the page".to_string());
        };
        self.take_in_fill(&mut given)?;
        let before = self.page.clone();
        if let Some(kind) = self.page.kind_mut(id) {
            *kind = ItemKind::Text(given.text);
        }
        if self.page.placement(id) != Some(frame) {
            self.place(id, frame);
        }
        self.give_shadow(id, given.shadow, given.shadow_set);
        self.remember_as("change properties", before);
        Ok(())
    }

    /// Copy a newly picked fill picture into the project, and name it in the text's style.
    fn take_in_fill(&mut self, given: &mut TextProperties) -> Result<(), String> {
        if let Some(file) = &given.image {
            let Read { picture, .. } = read(file)?;
            given.text.style.fill_image = self.take_in(file, picture)?;
        }
        Ok(())
    }

    fn give_shadow(&mut self, id: ItemId, shadow: Shadow, set: bool) {
        let Some(mut look) = self.page.get(id).map(|item| item.look.clone()) else { return };
        look.shadow = shadow;
        // It was found above.
        let _ = self.page.set_look(id, look);
        if set {
            let _ = self.page.set_shadow(id, shadow);
        }
    }
}

/// Whether the letters of one text take another room than those of the other.
fn sets_letters_anew(was: &TextItem, now: &TextItem) -> bool {
    let parts = |text: &TextItem| {
        let style = &text.style;
        let spacing = (style.character_spacing, style.line_spacing);
        let curve = (style.smoothness, style.closed, style.prevent_overlapping);
        let words = (text.text.clone(), text.font.clone(), text.point_size);
        (words, style.bold, style.italic, spacing, curve, style.overlap_mode)
    };
    parts(was) != parts(now)
}

/// This frame with another size: its own top-left corner stays, whichever way it is turned.
fn from_corner(frame: Placement, size: Size) -> Placement {
    let (x, y) = frame.corners()[0];
    let turn = frame.rotation.to_radians();
    let half = (size.width / 2.0, size.height / 2.0);
    let middle = (
        x + half.0 * turn.cos() - half.1 * turn.sin(),
        y + half.0 * turn.sin() + half.1 * turn.cos(),
    );
    let to = Placement::new(middle.0 - half.0, middle.1 - half.1, size.width, size.height);
    to.rotated(frame.rotation)
}
