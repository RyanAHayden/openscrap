# F10: a picture whose file changed saves the new file's size

Made a changed picture file save the new file's pixel size as `SourceWidth`/`SourceHeight`, the same as a new picture gets in `ProjectPages::save_in`. Checked the original's behaviour first.

## What I did

- Checked the original first, under Wine (Scrapbook MAX! 2.0.7), with the same headless setup as T12.
  - Private headless sway (`WLR_BACKENDS=headless WLR_RENDERER=pixman`), rootful Xwayland on `:47`.
  - `wine explorer /desktop=sb,1270x860`, with the exe's full Windows path and the `.sbm` path.
  - Input by python-xlib XTEST.
  - Used a copy of the Wine prefix at `context/wine-f10`.
- Stale size case:
  - Copied R2 `s-photo` and replaced `test-photo.jpg` (300x200) with a 150x400 JPEG of the same name. The file still said 300x200.
  - The original opened it without an error and drew the new picture stretched to the old 3:2 box.
  - File > Save As wrote `SourceWidth="150" SourceHeight="400"`. Nothing else changed.
  - So the original reads the size from the picture file.
- Code, in `src/project_model.rs` (`set_content`):
  - When a picture's file changes, the source size is read from the new file under the project folder (`save_in`).
  - `save()` without a folder writes 0. The original fills that in on open (seen in T12).
  - A file without the size fields (the oldest templates) stays without them.
  - The old size is never kept.
- Compared our save with the original's re-save:
  - Photo1's file changed to a 150x400 `swap.jpg`, saved with `save_in`.
  - The original opened it, and Save As re-saved it. The result is byte for byte the same as ours.
- Tests in `tests/project_model.rs`:
  - `a_picture_whose_file_changed_saves_the_new_files_size` (the task's check).
  - `a_changed_picture_file_saves_as_the_original_saves_it_again_when_present` (compares with the original's re-save in `context/dumps/f10`; skipped when that is absent).
- Notes added to `research/project-writer.md`, section "Changed picture file (F10)".

## What failed or got in the way

- The first launch, `wine explorer /desktop=... "Scrapbook MAX!.exe"` from the program folder, left only an empty Wine desktop. The program never started. Giving the full `C:\` path of the exe worked.
- `cargo fmt` reformatted unrelated files (`src/sbm.rs`, `tests/features.rs`, `tests/sbm_read.rs`). Put those back to main's version.
- Save As writes into the real `~/Documents/Scrapbook MAX! 2.0/Projects`. The prefix's Documents folder links there, and other tasks share it. Moved the two `Copy of stale` and `Copy of ours` folders to `context/dumps/f10/resaved/`.

## Left behind

- `context/wine-f10` (prefix copy, about 940 MB), `context/dumps/f10/` and `context/screenshots/f10/`. All are git-ignored.
- My sway, Xwayland and wineserver are stopped.

## Not verified

- T12's second check: compare new captions and ribbon text with the original's own. Not possible yet. openscrap's page model has one kind of text and makes new text only as journal text, so there is no new caption or ribbon text to compare.
- Changing a picture's file in the original's own UI. Its photo dialog was not driven. Only its open and re-save of a swapped file was checked.
- Picture files other than PNG and JPEG. Their size is not read, so they get 0. Not tried in the original.
