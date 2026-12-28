# F62: Customize window

Toolbars can now be changed and kept. Rules are in `research/customize.md`.

## What

- Add or Remove Buttons: a small arrow at each toolbar's end. Its menu lists the buttons with no room, then
  each toolbar's buttons with ticks, then Customize....
- Reset Toolbar at the end of each toolbar's list, for built-in toolbars only.
- The Customize window, with four tabs and Close:
  - Toolbars: the list with ticks, New..., Rename..., Delete, Reset.... Menu Bar is always ticked.
  - Commands: drag a command onto any toolbar. Drag a button off to hide or remove it.
  - Keyboard: assign, remove and reset shortcuts. Refused keys are named in the rules.
  - Options: Large icons, Show ScreenTips on toolbars, Show shortcut keys in ScreenTips.
- Own toolbars: up to 10. Listed in View > Toolbars and in the toolbars' right-click menu.
- Everything changed is kept in the settings file, at each change. Other lines are kept.
- Not built, and left out on purpose: New Menu, changing the menu bar, the Personalized Menus and
  Toolbars group, and the Menu animation list. Follow-up F83 covers the menu bar.

## Code

- `src/app/customize.rs`: the Customize window and its tabs.
- `src/app/customize/shortcuts.rs`: the shortcut rules, and the look-up of a command's shortcuts.
- `src/app/customize/kept.rs`: the lines of the settings file for the toolbars and shortcuts.
- `src/app/toolbars.rs` and `src/app/toolbars/bars.rs`: the toolbars, Add or Remove Buttons, and own toolbars.
- Wiring: `src/app.rs`, `src/app/commands.rs`, `src/app/contents.rs`, `src/app/help/page.rs`,
  `src/app/menus.rs`, `src/app/view.rs` and `src/editor/clipboard.rs`.

## Tests

- 6 tests in `tests/app_customize.rs`. One of them draws the Customize window with a GPU into
  `target/tmp/customize-shots`. It skips when no GPU adapter is found, unless `OPENSCRAP_REQUIRE_GPU` is set.
- Unit tests in `src/app/customize/shortcuts.rs`, `src/app/customize/kept.rs` and `src/app/toolbars/bars.rs`.
- The pictures in `target/tmp/customize-shots` were looked at by hand.

## Notes

- `research/customize.md`: the rules, decisions, left-out parts and settings lines.
- `research/ui-inventory.md`, section 3: the built bullets are ticked. The Commands tab (New Menu) and the
  Options tab (left-out groups) stay unticked, with notes. The right-click note no longer says Customize... is
  greyed. "Align toolbar" now has the arrow too.
- `GLOSSARY.md`: "Toolbar" updated. "Customize window", "Add or Remove Buttons" and "Shortcut" added.
- `docs/help.md`, "Toolbars": bullets on Add or Remove Buttons, the Customize window and the kept settings.
- Filed F83 (low): change the menu bar itself, with a test that adds a menu, restarts, and resets.
- Tried and failed: a setting named `toolbar tips` was read as a toolbar called "tips". It is now
  `show toolbar tips`.
- Shortcuts are looked up by a command's name and help line, not by its place. Right-click menus hold copies of
  some commands, so a place would miss them.

## Not verified

- Not tried by hand in a real window on Linux, Windows or macOS. Only the headless test harness was used.
- The Mac rule for Control (Control without Command is refused) is not checked on a Mac.
- How the original drags, names and resets toolbars, in detail, is not known. The rules here are our own
  decisions, made clean-room.
