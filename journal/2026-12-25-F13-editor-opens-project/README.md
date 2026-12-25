# F13: Page editor opens a project file

Result: done. `cargo test --test editor_open` passes (7 tests).

- Command line in `src/main.rs`:
  - `openscrap --editor FILE` opens a project file.
  - `openscrap --editor` alone still opens the sample page.
  - A file that cannot be read prints `cannot open the project: <path>: <why>` and exits 1.
  - Usage text updated.
- Opening in `src/editor.rs`:
  - `Editor::open(path, extras)` reads the file (`project::Document`), loads it with `ProjectPages::load`, and shows page 1.
  - `Editor::from_project(pages, folder, extras)` builds it from loaded pages. A project with no pages is refused.
  - The file's folder is kept as `Editor::folder`, so the page renderer (F11) can find pictures in its Resources.
- Page switching:
  - Page tabs above the page, one per page, named as the project names them ("Page 1", ...). `research/ui-inventory.md` says the original has page tabs under the toolbars.
  - Page Up and Page Down show the previous and next page, as the original's Page menu does.
  - API: `page_count`, `page_index`, `page_name`, `show_page`, `next_page`, `previous_page`.
- Each page keeps its own edits, Undo/Redo and extras marks while another page is shown. The selection is cleared on switching.
- `Editor::project()` returns the `ProjectPages` with the shown page's edits in it, ready for saving later.
- Shortcuts check `egui_wants_keyboard_input` now, not any focused widget. A text field being typed in keeps its keys. A clicked page tab no longer swallows Page Down or Ctrl+Z.
- Tests in `tests/editor_open.rs`:
  - The photo sample's first page equals `ProjectPages` page 1. Its "beach day.jpg" photo is found, and a click on its centre hits it.
  - All six samples open with every item on the page. The template sample has an embellishment and text.
  - A missing file names the file.
  - A two-page project (the photo sample plus a page added with `LoadedPage::new`) switches pages, keeping each page's edits and Undo.
  - Through egui_kittest: a click on the "Page 2" tab, a click on its photo, Page Up and Page Down.
  - The binary with a missing file.
  - The original's own two-page project (R12), when it is on the machine: both pages and their names.
  - After the spec review: the sample test compares every item with the project file's, not the page
    with itself.
  - A headless screenshot of the template sample, `target/tmp/editor-shots/template-open.png`, looked at: tab "Page 1" above the page, text and placeholders drawn.
- What failed first: egui_kittest has no `click_at`. A press and release in place (`drag_at`, `drop_at`) is used instead.

## Not verified

- The tabs' look and place against the original's tabs (icon, rename, colours). Not compared: the original under Wine is not activated, and this task did not run it.
- Whether the original keeps Undo per page or across pages. Not checked, same reason. openscrap keeps it per page.
- No fixture in git has more than one page, so the multi-page tests in git build the second page in code.
  A two-page project saved by the original (R12's `context/dumps/r12/r12-pages.sbm`, git-ignored) opens
  and switches in a test that runs only where that file is; it passed here (tabs "Page 1" and "A&B p").
- Pictures still show as placeholders. The page renderer is F11.
- Zoom to fit a large page is not done (not asked). A 12-inch page fits the default window at 40 points per inch.
