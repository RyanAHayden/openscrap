# B34: Command on a Mac, not Ctrl

On a Mac, shortcuts were written "Ctrl+" where Command must be held. Fixed in the app's text. Other systems are unchanged. macOS itself was not run.

## What changed

- On a Mac, shortcuts now say "Command+" in:
  - the Customize window's shortcut box
  - Key assignments
  - menus
  - ScreenTips
  - the Help window's command lists (same function)
- Other systems still show "Ctrl+".
- The settings file keeps "Ctrl+" everywhere.
- src/app/commands.rs: `shortcut_text` takes the OS. Callers pass egui's `Context::os()`, the same value that decides which key is Command.
- `Command::shortcut_text()` has no context, so it uses the OS of the build.
- research/customize.md updated.
- Alt and Shift keep their names on a Mac. The task asked for Command only, and a Mac's key says Option. Words, not the Mac symbols.

## Tests

- Before the fix, on main's code:
  - `cargo test --test app_customize_mac`: `a_mac_shows_command_and_keeps_ctrl_in_the_settings_file ... FAILED`. "Key assignments, Mac" showed "Ctrl+4" in Caption's row, not "Command+4".
  - `other_systems_show_ctrl` passed. It guards what must not change.
- After the fix: both pass. `app_customize`, `app_menus` and `app_help` pass too.
- The first version of the new test also failed on Linux. "Show shortcut keys in ScreenTips" is off by default, so the test turns it on.
- Why F28's check missed it:
  - tests/app_menus.rs compares every shortcut with "Ctrl+..." text.
  - It runs only as Linux, where egui's OS was never set to Mac.
  - So it accepted the wrong Mac text by never looking there.
  - F28's journal listed macOS shortcuts as not verified.
  - T50 was the first to set the OS to Mac, and it found this.
- Looked at pictures of the Align menu and the Keyboard tab with the OS set to Mac. They came from a temporary test that was not kept. The longest text, Command+Alt+Shift+Down Arrow, fits.

## Follow-up

- B38 (low): docs/help.md's text still says Ctrl on a Mac, for example "Caption (Ctrl+4)" and "Ctrl+drag".

## Not verified

- macOS itself. No Mac was used. The MacBook is off limits to agents. The OS was set to Mac in egui on Linux.
