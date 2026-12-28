# B20: the system's file window belongs to openscrap's window

## What changed

- The system's file window now belongs to openscrap's window. This covers:
  - Browse in Select A Scrapbook
  - File > Import Template
- On Windows, openscrap takes no clicks until the file window is answered. So nothing can be left behind.
- How: `App::own_file_windows` (`src/app.rs`) runs on the first frame in `run`. It makes the base every file window is made from. The `browse` hooks get it.
- The task names `src/app/new_scrapbook.rs` as opening a file window. It does not. The second file window is in `src/app/templates.rs` (Import Template), and it had the same bug.
- `ui.py` in this folder is the Windows driver. It is T42's, with `rclick` and with owner/enabled in `wins`.

## Why F38's check missed it

- That check only listed and opened fixture projects.
- Its Browse test used a stand-in for the file window.
- Its real-window run on Linux only picked a file. Nobody pressed Cancel in openscrap's own window while the file window was open.

## Before the fix

The check FAILED on main's build (commit 7e847cb), in the Windows VM.

- Browse, then Cancel in Select A Scrapbook: the "Open Scrapbook" file window was still open behind openscrap. Its owner was none.
- Import Template, then Escape in openscrap: "Import" was still open. Its owner was none.

## After the fix

Same steps, same VM.

- The file window's owner is openscrap's window.
- openscrap is disabled.
- A click on Cancel does nothing.
- Cancelling the file window brings the list back. Import works the same way.

## Side effect found and fixed

- With only the owner set, a file picked on Windows opened, but the old page stayed on screen until the mouse moved. The old build did not do this.
- Browse now asks for a redraw when the answer comes.
- The test `browse_opens_a_file_from_elsewhere` now checks the redraw delay is zero.
  - Without the fix it failed: 1799.88 s.
- Seen working on Windows after the fix.

## Linux

- Before: the file window was a separate tiled window.
- After: it floats over openscrap as its child. Picking a file opens it.
- Nothing disables openscrap there, so its own Cancel should still work where the file window does not cover it. Then the file window would stay, in front of openscrap, and its answer be ignored. This is from reading the code: in the run the file window covered Cancel.
- Decision: left so. The task asks that the file window belongs to the window OR closes with it.

## Tests

- New test `the_file_window_of_browse_belongs_to_the_apps_window` covers the handing over. `the_file_window_of_import_belongs_to_the_apps_window` does the same for Import Template. Neither tests the real window, nor the call in `run`: the runs above did.

## What misled

- The first "after" run in the VM used the old program. Cargo saw the copied source tree as the same build, and the upload came before the rebuild.
  - Compare hashes of the two programs first.
- Clicks missed until the window was placed at a fixed spot.

## VM state

- Files, scheduled task, Vulkan driver registry value, openscrap documents and settings folders removed.
- Container stopped, as found.

## Not verified

- macOS. There it should become a sheet on the window, from reading the library. No Mac may be used.
- X11.
- Linux: Cancel in openscrap's window while the file window is open. The file window covered the button.
- The redraw build's owner and Cancel steps were not repeated on Windows after the redraw line was added.
- A Windows 10 or 11 desktop.
