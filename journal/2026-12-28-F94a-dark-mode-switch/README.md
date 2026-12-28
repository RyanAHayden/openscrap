# F94a: Dark Mode switch

Dark Mode is an Extra, `dark-mode`, off by default. Turn it on in the settings file, restart, then tick View > Dark Mode under Ruler. The window goes dark: a dark background with light words. Menus and toolbars are not dark yet (see Known gap).

## What I did

- New Extra `dark-mode` in `src/features.rs`. Off until `extras = dark-mode` or `OPENSCRAP_FEATURES=dark-mode`.
- `src/app/colours.rs` (new): a light set and a dark set of colours. `colours::of(ctx)` gives the one in use. Two colours so far: window background (light 255,255,255; dark 32,32,32) and words (light 0,0,0; dark 230,230,230).
- `src/app/view.rs`: View > Dark Mode under Ruler, with a tick and the Extra's outline and badge. No shortcut.
- `src/app/settings.rs`: the line `dark mode = yes`. Unticked is the default, so there is no line.
- `src/app/preferences.rs`: not on the task's file list, but the choice is kept with the other preferences there. It is not in the Preferences window.
- `src/app/contents.rs`, `src/app.rs`: the window's look follows the choice.
- `tests/features.rs`: checks for the new Extra.
- `tests/app_dark_mode.rs` (new): the checks listed below.
- `research/ui-colours.md`, `research/preferences.md`, `README.md`: the decisions and the Extra's name.

## What failed on the way

- Replacing egui's whole dark look also replaced settings the test harness makes, such as the text cursor's blink. The code now changes only the colours of the look that is there, and leaves the rest as egui set it.
- The frame's ui is made before the look is picked. Its style was then the old one, so the first frame had the wrong look. The style is now set again after the look is picked.

## Known gap

- Menus, toolbars, the status bar, the stage and windows still have fixed light colours.
- In dark, the menu titles are black on dark grey and hard to read.
- Words that take egui's own colour are near white in dark, while the windows are still light. Some can be nearly invisible there; the orientation choices in Stock Photo Search are a likely case (found by reading the code, not seen).
- F94b to F94f fix this part by part.

## Checks made

- `tests/app_dark_mode.rs`:
  - Turned on from View. The background is dark.
  - Still on after a restart.
  - With the Extra off, the look is egui's own light look, equal to egui's light look on white.
  - The first frame is in the right look.
  - A saved project file is the same bytes in both looks.
  - Page pixels are the same in both looks.
- Screenshots of the light window, the dark window and the View menu in each. Looked at by hand.

## Not verified

- Pictures exported and pages printed while dark were not made and compared. Read in the code: what draws them is given only the page and its pictures, not the window or its look, so it cannot tell which one is on.
- The real app window on a desktop was not opened. Only the test harness's window was.
