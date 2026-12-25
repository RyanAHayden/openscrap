# F27 Undo across pages selects the restored item

## What I did

- `src/editor/pages.rs`: a page's kept state now also holds the item an Undo put back while the
  page was not shown. `Editor::note_undo` finds it: the first item of the restored page that
  differs from the page it replaced. `show_page` selects it when the page is shown again, once.
- `src/editor.rs`: `Editor::undo` calls `note_undo`.
- `tests/editor_open.rs`: new test `going_back_to_the_page_an_undo_changed_selects_the_restored_item`
  (Undo on Page 2, show Page 1, the moved item is selected; leave and come back, nothing is).
  `undo_on_page_2_takes_back_a_move_made_on_page_1` also checks the selection.
- `research/page-tabs.md`: openscrap section updated.

## What failed

- Nothing.

## Not verified

- Not re-run against the original: relied on T22's notes (research/page-tabs.md). This task
  changes no look.
- Redo made on another page: the original was not checked for it, so Redo selects nothing on
  return (unchanged).
- Several Undos on page 1 from page 2: the last one's item is selected. Not checked in the
  original (T22 did one Undo per page).
- Whether the original selects a second time after leaving and coming back again: not checked;
  openscrap selects once.
