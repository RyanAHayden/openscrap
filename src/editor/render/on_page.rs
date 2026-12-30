//! An object as the page in the window has it, for its Properties to show until their own preview is
//! drawn.

use egui::{Pos2, TextureId};

use crate::editor::{Editor, geometry};
use crate::model::ItemId;

impl Editor {
    /// The page's texture, and where in it the corners of this object's frame are, clockwise from its
    /// own top-left. `None` when the page does not show all of it: some is out of view or under
    /// another object, or its picture is not drawn yet.
    pub(crate) fn as_on_page(&self, id: ItemId) -> Option<(TextureId, [Pos2; 4])> {
        let at = self.page.items().iter().position(|item| item.id == id)?;
        let place = &self.page.items()[at].placement;
        let [from, to] = geometry::bounds(place);
        let covered = self.page.items()[at + 1..].iter().any(|item| {
            let [start, end] = geometry::bounds(&item.placement);
            start.0 < to.0 && from.0 < end.0 && start.1 < to.1 && from.1 < end.1
        });
        if covered || self.images.item_waits(id) {
            return None;
        }
        let painted = self.painted.as_ref().filter(|painted| painted.is_of(&self.page))?;
        let corners = place.corners().map(|corner| painted.place_in_texture(corner));
        let seen = |at: &Pos2| (0.0..=1.0).contains(&at.x) && (0.0..=1.0).contains(&at.y);
        corners.iter().all(seen).then(|| (painted.texture(), corners))
    }
}
