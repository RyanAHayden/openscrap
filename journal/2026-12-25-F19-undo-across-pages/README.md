# F19 Undo and Redo as one history for the project

## What I did

- `src/editor.rs`: Undo and Redo entries are now `(page index, page)`. `remember` records the
  shown page's index. Undo and Redo put the page back on the page it belongs to, through the new
  `Editor::swap_page` (src/editor/pages.rs). The page shown does not change.
- `src/editor/pages.rs`: `PageState` keeps only the extras marks per page. Undo and Redo are no
  longer swapped in and out on a page switch.
- `tests/editor_open.rs`: the old `switching_pages_keeps_each_pages_edits_and_undo` is now
  `switching_pages_keeps_each_pages_edits_and_one_undo_for_the_project` (Undo stays on after the
  switch). New test `undo_on_page_2_takes_back_a_move_made_on_page_1` follows the sequence T22 ran
  in the original: move on Page 1, Undo on Page 2 (Page 1 restored, Page 2 still shown), Redo on
  Page 1, a move on Page 2, two Undos on Page 2 in reverse order, then two Redos.
- `research/page-tabs.md`: updated the openscrap section.

## What failed

- Nothing.

## Not verified

- Not re-run against the original: I relied on T22's notes in research/page-tabs.md for its
  behaviour, as this task changes no look.
- The original selects the restored item when you go back to its page; openscrap still clears the
  selection on every page switch. Not done here (not asked).
- Removing a page (none of the editor's commands do yet) would leave Undo entries pointing at a
  wrong index; nothing can remove a page now, so not handled.
