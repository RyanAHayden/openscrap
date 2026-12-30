# B75: A slow project file is read beside the window, with a box to cancel

Result: a slow project file no longer freezes the window. It is read on a thread of its own. If it takes more than 50 ms, an "Opening Scrapbook" box with a Cancel button shows. Checks pass on Linux. Windows with an online-only file is not checked again after the fix.

## Found

- The B44b remark in the task does not apply, as the task says itself. B44b was about Properties for a photo.
- Opening a scrapbook whose project file is slow to read (online-only in OneDrive, slow disk, network folder) froze the window until the file was read.
- Reproduced first, on main's code with only the new test file `tests/app_open_slow.rs` added:
  - `cargo test --test app_open_slow` FAILED on main, before the fix, 4 of 4.
  - `the_window_answers_while_a_slow_project_file_is_read` failed with "the window gave no answer for 5.993421803s". On Windows, T81 saw 5.8 s with a 6 s download.
  - The slow file is a pipe (mkfifo). It gives its bytes when the test lets go, or after 6 s.

## Fix

- New `src/app/save/opening.rs`. `src/app/save.rs` calls it for `Next::Open`.
- `src/app/open.rs` has the wait (`at_once`, 50 ms).
- If the read is not done within 50 ms, the "Opening Scrapbook" box shows `Opening "NAME"...` with a Cancel button.
- The 50 ms is there because most files are read by then. The box would only flash.
- Escape is Cancel. Enter is not, since it may be the Enter that picked the scrapbook.
- Cancel keeps the scrapbook that was open, with its unsaved changes. From the Welcome screen, it goes back there.
- A cancelled scrapbook never opens later and is not put in the recent list.
- The read cannot be stopped. It, and OneDrive's download, goes on in the background and its result is dropped.
- A failed read gives the same Notice as before.
- The check whether a missing file should leave the recent list also runs off the window's thread.

## Tests changed

- The tests that open scrapbooks (`app_open`, `app_save`, `app_paste_large_picture`, `editor_system_clipboard`) set `at_once` to 60 s, so a busy machine cannot make them fail.
- `app_open_slow` has a fifth test: changes not saved are still there after Cancel.

## Checks

- `app_open_slow` after the fix: 5 of 5, five runs in a row, 0.33 s each.
- The review found a flaw: closing the window while the box showed, then Cancel at "Save changes?", lost the opening without a word. Now the box comes back. A sixth test failed before that change and passes after it.
- Also run and passed: `app_open`, `app_save`, `app_new`, `app_help`, `app_paste_large_picture`, `editor_system_clipboard`, `app_dark_mode_start`.
- Clippy passes.
- `cargo check` for `x86_64-pc-windows-gnu` passes.

## Misled

- The first box came up about 500 points tall. A rendered picture of it showed the title of the Select A Scrapbook window, "Open Scrapbook". egui keeps a box's size by its title.
- The box got a title of its own, "Opening Scrapbook". The test now checks that the box is small.
- Looked at again: small and centred.

## Left as is

- `openscrap --editor FILE` reads its file before there is a window, so no window freezes.
- File > Open's list of scrapbooks, and New, are still made on the window's thread.

## Not verified

- Windows with a real or stand-in online-only file (T81's set-up) after the fix. Only compiled for Windows. Filed as T91.
- A real slow network folder.
- macOS.
