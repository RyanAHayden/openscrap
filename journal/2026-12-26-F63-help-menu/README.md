# F63: the Help menu

`openscrap` now has a working Help menu: a Help window, About, and the User's Guide. The Help window also lists every menu's commands, so it stays up to date.

## What I did

- Help > openscrap Help (F1, and the toolbar's Help button) opens a Help window.
  - Topics are on the left, text on the right.
  - The text is `docs/help.md`, built into the app.
  - After those topics come one topic per menu. Each lists its commands: name, shortcut, help line, and "not built yet" where so.
  - The menu topics are made from the command table, so they cannot go stale.
- Help > About (F12) shows openscrap's name and version, from `Cargo.toml`. It also names who owns the original's name and content.
  - A click anywhere or Escape closes it, as a click does in the original.
- Help > Scrapbook MAX! User's Guide opens `Docs/User Guide.pdf` from the user's own install.
  - It uses the system's PDF program: `xdg-open` on Linux, `open` on macOS, `rundll32` on Windows.
  - It is greyed when there is no install or no guide.
  - If it fails, a message says why.
- Code:
  - `src/app/help.rs`: commands, Help state, About, the guide.
  - `src/app/help/page.rs`: the Help window.
  - `src/app.rs`: App::help.
  - `src/app/icons.rs`: three unused icons removed.
  - `tests/app_help.rs` (7 tests): pictures in `target/tmp/help-shots`.
  - `tests/app_menus.rs`: the expected Help menu and lit commands.

## Decisions

- Buy Online and Ordering Information are left out. openscrap is not sold, and the vendor sells the original.
- Check for Update is left out. It asks the vendor's server for a newer version of the original, not of openscrap.
- Home Page and Online Community stay greyed. The brief does not name them. Where they should lead (the original's site or openscrap's own page) is open.
- The help covers the windows that exist today. Later dialogs are not described yet.
- Help is a window inside the app window. The original uses a separate CHM viewer.
- About dims the app behind it and holds the keyboard until it closes.
- About has no copyright line. The repo has no licence or copyright statement to quote. Its help line no longer promises one (found by the review).
- F1 does not yet open the topic of the dialog in use.

## Checked in the real app

- The built app ran in a private headless sway with a rootful `Xwayland`, driven by `xdotool`, with the full install in `context/wine-full`.
- F1 opened the Help window. Help > Scrapbook MAX! User's Guide was lit, and a click gave the stand-in `xdg-open` the install's `Docs/User Guide.pdf`. F12 showed About with Version 0.1.0.
- Pictures from there and from `tests/app_help.rs` were looked at. The first ones had the Help window over the menu bar, so it now opens in the middle.
- What failed: `wtype` and `swaymsg` clicks, and `xdotool` on sway's own Xwayland, never reached the app. Only the rootful Xwayland did.

## Tests

- `cargo test --workspace`: all pass but the two that B9 is about (no Tahoma or DejaVu Sans on this machine): `new_ribbon_text_in_another_font_gets_the_box_the_original_gives_it_when_present` and `builder_marker_measures_as_the_originals_when_present`.
- After that run only About's help line changed; `tests/app_help.rs` and `tests/app_menus.rs` were run again and pass.
- Follow-up D2: help topics for the windows built later, and F1 in each of them.

## Not verified

- Opening the guide on macOS and Windows. Only Linux was used here.
- The guide in a real PDF reader. A stand-in `xdg-open` was used, so no window opened on the desktop.
- The original's help was not compared side by side. Our help is our own text.
