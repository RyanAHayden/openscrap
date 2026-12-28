# F94b: Dark Mode for the menus, toolbars and bars

With Dark Mode on, the menus, toolbars, status bar, rulers and the frames of the plain windows are dark too. Their words are light. The icons are drawn with a set of inks for dark. Light stays as it was. The stage, the first screens and what is inside the windows are not dark yet (see Known gap).

## What I did

- `src/app/colours.rs`: a group `bars` in both the light and the dark set. New `colours::of_look(&visuals)` for code that has only an egui style.
- `src/app/colours/bars.rs` (new): the values. Light has exactly the values fixed in the code before. Dark has the new ones, and the icon inks.
- `src/app/menus.rs`, `src/app/menus/changing.rs`: menus take their faces, lines, picked row and greyed words from the set in use. The picked row is darker blue in dark.
- `src/app/toolbars.rs`: toolbar faces, edges, the held and open-menu buttons, and the arrows. The box round a button keeps the light look's blue.
- `src/app/icons.rs`: the same drawings, drawn with the set's inks. Outlines turn light, pale fills turn dark, blue, red and brown are lighter. Lines on a white sheet stay dark. Greyed icons are darker greys.
- `src/app/status_bar.rs`, `src/app/rulers.rs`: faces, words, lines, the zoom arrow and the band that shows the selected object.
- `src/app/plain_window.rs`: the frame, title bar and field edges. `EDGE` stays the light edge for windows that have only the light look.
- `tests/app_dark_mode_bars.rs` (new): the checks listed below.
- `research/ui-colours.md`: the decisions, and what is done and not done.

## What failed on the way

- The first dark blue for the picked row was too close to the blue Undo arrow. The row was made darker, and the icon blue lighter.
- A test step expected a box behind a command dragged from a menu. Only an own menu has one. A toolbar draws the rest with nothing behind it, as before. The test step was corrected to match.

## Known gap

- Done: the menus, toolbars, status bar, rulers and the frames of the plain windows.
- Not done: the stage, the first screens, and what is inside the windows.
- In dark, black words inside plain windows (e.g. Preferences) are on a dark face now. They are hard to read until F94c to F94f land.

## Checks made

- `tests/app_dark_mode_bars.rs`, five tests:
  - Dark tour: every menu, an own menu, a submenu, a tooltip, a held button, Add or Remove Buttons, the zoom list, menus while Customize is open, a dragged menu, the rulers, the status bar and a plain window's frame. Words are checked at 4.5:1 or more against their face.
  - The same tour in light, with the old colours.
  - Icon inks in dark: each icon has an ink of 3:1 or more on every bar face and on the picked row.
  - Icon inks in light.
  - The light lines, edges and arrows have their old values.
- The 24 light pictures were also made with the old menus, toolbars, icons and bars. Compared pixel by pixel: no pixel differs.
- Screenshots in `target/tmp/dark-mode-bars-shots` (light and dark pairs of each part): looked at by hand.

## Not verified

- The real app window on a desktop was not opened. Only the test harness's window was.
- The icons on windows that are still light inside (F94d to F94f) were not looked at one by one.
