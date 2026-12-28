# Customize window (F62)

Findings and decisions from F62. No original program was run for this (clean-room). Known facts come from
`research/ui-inventory.md` section 3, "Toolbars". What is not in there is our decision, and is marked so below.
Terms are in GLOSSARY.md: Toolbar, Customize window, Add or Remove Buttons, Shortcut, Command, Preferences,
App window.

## Add or Remove Buttons

- A small arrow sits at the end of each toolbar. Its tooltip is "Add or Remove Buttons".
- Its menu, top to bottom:
  - the buttons with no room, when the window is narrow;
  - a list for each toolbar in the same row (Standard, Common, ...). Each item has a tick, its icon and its
    shortcut. The list ends with Reset Toolbar. Standard and Common are both there in a narrow window too,
    when they are in two rows;
  - Customize....
- Reset Toolbar is for built-in toolbars only. It asks no question.
- The list stays open after a click.

## The Customize window

- Opened from Add or Remove Buttons, or from a toolbar's right-click menu: Customize....
- Four tabs, then a Close button: Toolbars, Commands, Keyboard, Options.
- Changes are in force at once. There is no Cancel.
- While it is open, the rest of the app gets no keys. The page still takes the mouse.
- Escape closes it.

### Toolbars tab

- A list with ticks: Menu Bar, Standard, Common, Align, then the person's own toolbars.
- Menu Bar is always ticked and greyed. Decision: without it most commands could not be reached.
- New... offers the name "Custom 1".
- Rename... and Delete are for the person's own toolbars. Delete asks first.
- Reset... asks first. It is for built-in toolbars only.
- At most 10 own toolbars.
- A name is up to 40 characters. It is unique, whatever the letter case. It holds none of `=`, `#`, `,`
  or a control character. Decision: these would break the settings file.
- Own toolbars are also listed in View > Toolbars and in the toolbars' right-click menu.
- An own toolbar sits beside the last toolbar when there is room. Otherwise it goes on a new row.

### Commands tab

- Categories: File, Edit, Align, Page, Object, Effects, View, Help, All Commands, Built-in Menus.
- Drag a command onto any toolbar. A black mark shows where it goes.
- While the window is open, toolbar buttons do not run their commands.
- Drag a button along its toolbar, to another toolbar, or off.
  - A built-in toolbar's button dragged off is only hidden. Add or Remove Buttons brings it back.
  - Any other button dragged off is removed.
- A toolbar holds each command once. Dropping a command again moves it.
- A command with no icon shows its name on its button.
- A line is drawn only between two buttons that are both shown.
- All Commands lists single commands, including the ones inside submenus.
- Submenus are under Built-in Menus. Decision: the original listed submenu names in All Commands.
- Category "New Menu" is not built. See "Left out".

### Keyboard tab

- Parts: a Category list, Commands, Key assignments, a "Press new shortcut key:" box, Assign, Remove,
  Reset All (asks first), and Description.
- A command can have several shortcuts. The first one is shown in menus and help.
- The tab says which command the pressed keys belong to now. Assign takes the keys from that command.
- Refused keys:
  - plain or Shift arrow keys, because they move objects;
  - plain or Shift Escape, Enter and Space;
  - Control without Command on a Mac.
    Checked in T50 with a Mac's keys on Linux (tests/app_customize_mac.rs), not on macOS itself.
    Shortcuts are still written "Ctrl+" on a Mac: follow-up B34.
- Tab can be assigned.
- Escape leaves the box.
- Publish (F7) is listed under File, not under All Commands. The original's All Commands has it neither.
  Decision: it has a key, so it is listed under File.
- Shortcuts are found by a command's name and help line, not by its place in a menu. Right-click menus hold
  copies of some commands.

### Options tab

Group "Other" only:

- Large icons: off. When on, icons are 32 points instead of 24.
- Show ScreenTips on toolbars: on.
- Show shortcut keys in ScreenTips: off.

## The settings file

- Same file as Preferences. See `research/preferences.md`.
- Only the settings that differ from the defaults are written. Each change writes the file at once.
- Other lines in the file are kept.
- Lines:
  - `toolbar Standard = hidden File > New, File > Open, |, Publish, ...`: a toolbar's buttons, in order. The
    path is the menus. `|` is a line. `hidden ` in front of a button hides it. `menu Arrange` is a menu button.
  - `toolbar My tools = ...`: an own toolbar, with the same kind of list.
  - `toolbars shown = Standard, Common`: which toolbars are shown. It is kept also when changed from View >
    Toolbars.
  - `large toolbar icons = yes`
  - `show toolbar tips = no`
  - `shortcuts in toolbar tips = yes`
  - `shortcut Edit > Undo = Ctrl+Z, Ctrl+U`: the shortcuts of a command. Empty means none.
- A bad line is reported on stderr. The other lines still count.
- A `shortcut` line for a command this version does not have stays in the file: it may be a later version's.
  What else cannot be read goes at the next change to the toolbars or shortcuts.
- A built-in button missing from a line is taken as new in this version. It is shown after its neighbour.
- If the file cannot be written, a message says so. The changes hold for this run only.
- Decision: the ScreenTips setting is `show toolbar tips`. A line `toolbar tips = no` would read as a toolbar
  called "tips". This was tried and failed.

## Left out, and why

- "Personalized Menus and Toolbars" group: Always show full menus, the short delay, and Reset usage data.
  openscrap's menus always show everything.
- "Menu" animation list. openscrap's menus have no animation.
- Category "New Menu", and changing the menu bar. Not built. It is the follow-up below.
- View > Reset Menu (Ctrl+Alt+R) stays greyed, as the menu bar cannot be changed yet.
- Group lines cannot be added by hand.

## Decisions (research was silent)

- Menu Bar cannot be unticked. See the Toolbars tab.
- A built-in toolbar's button dragged off is hidden, not removed. Add or Remove Buttons brings it back.
- Own toolbars are limited to 10.
- Escape closes the window. There is no Cancel, because each change is already in force.

## Follow-up

- F83 (low, after F62): change the menu bar itself. The Customize window's New Menu category, menus made by
  the person, commands dragged in and out of menus, and View > Reset Menu putting the menu bar back.
- Its check: a test that adds a menu, restarts, finds it kept, then resets.
