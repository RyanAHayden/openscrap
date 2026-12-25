# F9: Load and save the page model through the project file

- `src/project_model.rs` (new): `ProjectPages::load(&Document)` gives one `LoadedPage` per project page:
  a `model::Page` (inches, placement, clockwise rotation) plus what the page model lacks, kept aside by
  item id. `ProjectPages::save()` gives the `Document` back.
  - Photos, paper scraps, embellishments: `ItemKind::Photo`, `Paper { Paper::Image }`, `Embellishment`.
  - Captions, journal text, ribbon text: `ItemKind::Text` (words, font family, size in points from the font's
    pixel height, fill colour). Caption box: ends of top and bottom lines. Ribbon box: unrotated bounds of
    its curve.
  - Groups: members laid out flat in the page model; groups listed by `LoadedPage::groups()`, boxes moved
    with `place_group`. Saved back inside the group at its lowest member's layer; box refitted when a member
    moved. Empty groups (the template sample's `Group2`) are kept.
  - Unknown object kinds (`Mystery1`): kept, saved above the item that was below them.
  - Untouched items write their object exactly as read: that is how the bytes stay the same. A moved item
    gets all its points mapped from the old box to the new one (a plain shift adds whole pixels, so no float
    noise). Changed text writes only the fields that changed.
  - New items get new objects with free names (`Photo2`, `Journal Text1`); new text becomes journal text. A
    paper scrap of plain colour is refused (`SaveError::SolidPaperScrap`): the file has no such object.
  - Page size and background changes, and new pages (`LoadedPage::new`), are saved too.
- `tests/project_model.rs`: 14 tests. Each of the 6 samples loads and saves to the same bytes; kinds and
  inch placements of each object kind; moves, turns, resizes, text edits, layer order, removal, new items,
  groups (refit, place, drop), page size, background and a new page.
- First run: a 1-inch move wrote `320.00000000000006`; fixed by the plain-shift path.
- T6 ran first in this session (accent colour check), its own commit.

## Not verified

- Against the original: no project saved by openscrap here was opened in Scrapbook MAX! 2. Round trips are
  only checked on the hand-written samples, and edits only by reading our own output back.
- New objects' defaults (journal text line spacing 1, outline colour, no picture source size) are copied from
  the samples, not from a save by the original of a freshly added object.
- Whether the original refits a group's box when a member moves, or keeps rotated group boxes rotated.
- Font heights below zero (Windows character height): handled by keeping the sign, but no sample has one.
- Page sizes in units other than inches: the page model reads size from the page's pixel width and
  resolution, which holds whatever the unit; on save a size change writes inches.
