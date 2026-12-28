# B38a: Help says Command on a Mac, not Ctrl

On a Mac, the Help window's text said "Ctrl" where Command must be held. Fixed in the Help window's drawing. docs/help.md is unchanged. Other systems still say Ctrl. macOS itself was not run.

## What changed

- src/app/help/page.rs: each help line replaces "Ctrl" with "Command" as it is drawn, when egui's `Context::os()` is Mac. That is the same value the menus' shortcuts use.
- Examples on a Mac: "Caption (Command+4)", "Command+drag", "Command+wheel", "Command-click".
- Checked in the code: the mouse holds named in the help (crop box drag and wheel, fill picture drag and wheel, picking pages in Import) all go by egui's `command`. So Command is right for each.
- Alt and Shift keep their names, as B34 decided.
- docs/help.md is unchanged. It is always written with Ctrl.
- B38's session ended before it finished. Its uncommitted work was kept on branch leftover/B38 (commit 2d75295). This task took that work, checked it and ran it.
- research/customize.md: one sentence added under the Keyboard tab (B34 bullet) saying the Help window does the same.

## Tests

- New test file tests/app_help_mac.rs. It opens every help topic and every menu topic with the OS set to Mac, Linux and Windows.
- Before the fix (main's src, commit fd08884): `cargo test --test app_help_mac`:
  - `a_mac_says_command ... FAILED`. "Getting started, Mac: no "Add text to a page ... Caption (Command+4) ..."".
  - `other_systems_say_ctrl` passed. It guards what must not change.
- After the fix: both pass. The tests of app_help pass too.
- Why F28's check missed it:
  - tests/app_menus.rs looks at menus and their shortcuts only. It never looks at the Help window's text.
  - It runs only as Linux, where Ctrl is right.
  - F28's journal listed macOS shortcuts as not verified.

## Not verified

- macOS itself. The real app was not run on a Mac. A Mac was only simulated by setting egui's OS to Mac on Linux, as this machine is not a Mac.
