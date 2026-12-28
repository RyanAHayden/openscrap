# B28: File > New moves the replaced folder to the trash

File > New over a taken name used to delete the old scrapbook's whole folder for good. Now it follows Save As: the old folder goes whole to the system's trash.

## The problem

- File > New (Create New Scrapbook) with a taken name, answered Yes, deleted the old scrapbook's whole folder for good.
- Other scrapbooks and photos kept in that folder were lost too.
- B13a fixed this for Save As only and filed B28.

## Why the old test missed it

- `a_taken_name_asks_and_no_goes_back` in `tests/app_new.rs` only checked that the new scrapbook was in place.
- It never checked where the old files went.

## Reproduced first

Before the fix, with only the new tests added, on main's code (9314134):

- `cargo test --test app_new`: 14 passed, 2 failed.
- `what_else_a_replaced_folder_held_is_in_the_trash`: the trash was `[]`, and the test wanted `["Zoo (replaced)"]`.
- `a_folder_the_trash_refuses_is_not_replaced`: no "The scrapbook could not be made." Notice was shown.
- That second test also had a slip of its own, found after the fix. It pressed "OK", but two OK buttons exist: the Notice's and the theme window's behind it. It now answers with Enter.

## What changed

- New now uses the same trash step as Save As.
- Once the new scrapbook is in place, the old folder goes whole to the trash as "<name> (replaced)".
- If the trash refuses, the old folder gets its name back and nothing is made.
- A Notice says why, and the window comes back.
- Files:
  - `src/app/new_scrapbook.rs`: New's path.
  - `src/app/save/files.rs` and `src/app/save.rs` (one line): the shared trash step.
  - `tests/builtin_templates.rs` and `tests/page_render_gpu_atlas.rs`: one call each, because making a scrapbook now needs to be told the trash.
- Docs: `docs/help.md`, `research/new-scrapbook.md`.

## Decisions

- The question keeps its words ("will delete the existing project"), as in Save As.
- Auto-save copies are still deleted for good. That is documented.
- The tests of New now use a trash folder of their own, so they never touch the real trash.

## Results after the fix

- `app_new`: 16 passed.
- `app_save`: 19 passed.
- `app_new_themes`: 8 passed.
- `builtin_templates`: 6 passed, 1 ignored (it writes files).
- `page_render_gpu_atlas`: 4 passed.
- Clippy and format check: clean.

## Real trash check

- New over a taken name was run once with the real trash code on Linux, its data folder pointed at a scratch folder.
- "My Scrapbook (replaced)" arrived whole in `Trash/files`: the old project, a second project and a photo.

## Not verified

- New over a taken name on Windows and macOS: this machine runs Linux only.
- The whole test suite was not run here. The runner runs it at the merge.
