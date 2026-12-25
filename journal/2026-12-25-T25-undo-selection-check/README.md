# T25 Undo across pages and the selection, checked in the original

## What
- Ran the check F27 skipped: compared openscrap's selection after an Undo made on another page with the original (Scrapbook MAX! 2.0.7 under Wine).
- Findings are in research/page-tabs.md, section "Selection across pages (T25)".

## How
- Recipe as T22: private headless sway (pixman), rootful Xwayland on :73, `wine explorer /desktop=sb,1270x860` with the project on the command line.
- Wine prefix copy context/wine-t25 (from wine-t22); project copy context/dumps/t25/t22-pages.
- Input by python-xlib XTEST; screenshots with `import -window root` into context/screenshots/t25/.

## Found in the original
- Each page keeps its own selection while another page is shown (selected stays selected, nothing selected stays so).
- Undo from Page 2 selects the item it put back on Page 1 even when nothing was selected there before; it stays selected after leaving and coming back again.
- Redo from Page 2 also selects the item it moved on Page 1.
- Two Undos from Page 2: the last Undo's item is selected (openscrap already did this).

## Changed (openscrap differed in three ways)
- src/editor/pages.rs: a page's kept state holds its selection; `show_page` keeps the page left's selection and gives the page shown its own back (before, a switch cleared it, and F27's selection was given once only).
- `Editor::note_undo` renamed `note_restored`; `Editor::redo` in src/editor.rs calls it too, so a Redo made on another page selects its item.
- tests/editor_open.rs: `going_back_to_the_page_an_undo_changed_selects_the_restored_item` now deselects before leaving and expects the selection to stay after a second round trip; new test `each_page_keeps_its_selection_and_a_redo_elsewhere_selects_its_item`; the first switching test checks the selection comes back.
- research/page-tabs.md updated.

## What failed
- Nothing failed. The pids saved from `setsid … &` were those of the wrappers; the real sway and Xwayland were stopped by their own pids after checking their start time matched.

## Left behind
- context/wine-t25 (about 940 MB), context/dumps/t25, context/screenshots/t25. All git-ignored. Wine, Xwayland and sway are stopped.

## Not verified
- Undo or Redo of the page shown (no page switch): whether the original selects the restored item there was not checked; openscrap leaves the selection as it was.
- Kinds of change other than moves (add, delete, properties) across pages: only moves were tested.
- Real Windows: only Wine was used; the selection logic is the app's own, so Wine should not change it.
