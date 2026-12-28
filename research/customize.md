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
- Reset... asks first. It is for built-in toolbars, and for Menu Bar (see "The menu bar (F83)").
- At most 10 own toolbars.
- A name is up to 40 characters. It is unique, whatever the letter case. It holds none of `=`, `#`, `,`
  or a control character. Decision: these would break the settings file.
- Own toolbars are also listed in View > Toolbars and in the toolbars' right-click menu.
- An own toolbar sits beside the last toolbar when there is room. Otherwise it goes on a new row.

### Commands tab

- Categories: File, Edit, Align, Page, Object, Effects, View, Help, All Commands, Built-in Menus,
  New Menu.
- Drag a command onto any toolbar, or into a menu. A black mark shows where it goes.
- While the window is open, toolbar buttons and menu items do not run their commands.
- Drag a button along its toolbar, to another toolbar, or off.
  - A built-in toolbar's button dragged off is only hidden. Add or Remove Buttons brings it back.
  - Any other button dragged off is removed.
- A toolbar holds each command once. Dropping a command again moves it.
- A command with no icon shows its name on its button.
- A line is drawn only between two buttons that are both shown.
- All Commands lists single commands, including the ones inside submenus.
- Submenus are under Built-in Menus. Decision: the original listed submenu names in All Commands.
- Category "New Menu" holds one item, New Menu, which makes a menu. See "The menu bar (F83)".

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
- On a Mac, shortcuts are written with "Command+" for "Ctrl+" (B34): in the box, Key assignments, menus,
  ScreenTips and the Help window's command lists. Alt and Shift keep their names.
  The Help window's own text says Command for Ctrl there too (B38a), changed as it is drawn; docs/help.md is always written with Ctrl.
  Decision: the settings file has "Ctrl+" on every system, so one file works on all of them.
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
- `menus = menu File, hidden menu Edit, menu Mine, ...`: the menu bar, in order. `hidden ` in front of a
  built-in menu takes it off the bar.
- `menu File = File > New, |, menu Publish To, recent projects, ...`: a menu's items, in order.
- `menu Mine = Edit > Undo, ...`: one of the person's own menus, or a built-in menu that was changed.
  Only menus that differ from the start are written.
- A bad line is reported on stderr. The other lines still count.
- A `shortcut` line for a command this version does not have stays in the file: it may be a later version's.
  What else cannot be read goes at the next change to the toolbars or shortcuts.
- A built-in button or menu item missing from a line is taken as new in this version. It is shown after its
  neighbour.
- If the file cannot be written, a message says so. The changes hold for this run only.
- Decision: the ScreenTips setting is `show toolbar tips`. A line `toolbar tips = no` would read as a toolbar
  called "tips". This was tried and failed.

## Left out, and why

- "Personalized Menus and Toolbars" group: Always show full menus, the short delay, and Reset usage data.
  openscrap's menus always show everything.
- "Menu" animation list. openscrap's menus have no animation.
- Group lines cannot be added by hand, in toolbars or in menus.

## Decisions (research was silent)

- Menu Bar cannot be unticked. See the Toolbars tab.
- A built-in toolbar's button dragged off is hidden, not removed. Add or Remove Buttons brings it back.
- Own toolbars are limited to 10.
- Escape closes the window. There is no Cancel, because each change is already in force.
- The menu bar rules (F83) are all decisions. See "The menu bar (F83)".

## The menu bar (F83)

Research was silent on all of this. Every rule here is our decision, made clean-room. The original was not run.
Terms are in GLOSSARY.md: Own menu, Command, Customize window.

### Making a menu

- Commands tab: the last category is New Menu. It holds one item, New Menu.
- Drag New Menu to the menu bar, or into a menu. A box asks "Menu name:". It offers "New Menu", then
  "New Menu 2", and so on.
- Cancel makes nothing.
- A name is up to 40 characters. It is unique, whatever the letter case, and also against built-in menus.
- A name holds none of `=`, `#`, `,` or a control character. Decision: these would break the settings file.
- No limit on how many own menus there are. Decision: none set.

### Moving commands and menus

- While the Customize window is open, a click on a menu title opens that menu. It stays open until it is
  clicked again, or another menu is opened. Decision.
- A click on a menu's row opens the menu beside it.
- Nothing in the menus runs while the window is open.
- Dragging over a menu title or a menu's row opens that menu.
- A black mark shows where a drop goes. Over the line between two groups, the upper half is the end of the
  group above it, the lower half the start of the one below.
- Commands can be dragged from the Commands tab, a toolbar, or another menu.
  - Dropped into a menu, or along a menu, the command moves there.
  - Dropped on a toolbar, it moves there.
  - Dropped anywhere else, it is taken off.
  - From the Commands tab, dragging adds the command. From a toolbar or a menu, it moves. Nothing is copied.
- A command dropped on a menu's title goes at the end of that menu. Decision.
- A menu holds each command once. Dropping it again moves it.
- Menus can be moved along the menu bar, into a menu, or off the bar.
- The menu bar holds only menus. A command dropped on its empty part changes nothing.
- A menu dropped into itself, at any depth, changes nothing.
- A line is drawn only between two rows. Lines cannot be moved or added.
- The recent projects list (File) and the own toolbars list (View > Toolbars) cannot be moved. They show as
  grey rows, "Recent projects" and "Your own toolbars".
- The Built-in Menus category brings back a built-in menu, with its content as the person had changed it.
- A command taken off all menus still works by its shortcut and its toolbar button.
- Right-click menus and the status bar's zoom list do not change.

### Where a menu shows

- A menu exists once. A change to it is seen everywhere it is shown: in the menu bar, in menus, and as a
  menu button on a toolbar (including Publish).
- When the titles do not fit the window's width, the menu bar uses more rows. This also happens for a narrow
  window with nothing changed.

### Own menus

- Right-click an own menu while the Customize window is open: Rename... or Delete.
- Delete asks first. Dragging an own menu off the bar asks too.
- An own menu's own menus go with it.
- An own menu cannot go on a toolbar. Dropping it there counts as taking it off, so it asks whether to delete
  it. Decision.
- Built-in menus cannot be renamed.

### Reset

- View > Reset Menu (Ctrl+Alt+R) is greyed until something was changed.
- It asks first, because own menus are deleted. It puts the menu bar and all menus back.
- Toolbars tab: pick Menu Bar, then Reset.... It does the same.
- Menu Bar still cannot be unticked.

### Settings file

- Only what differs from the start is written. Each change writes the file at once.
- `menus = menu File, hidden menu Edit, menu Mine, ...` is the menu bar, in order.
- `menu File = File > New, |, menu Publish To, recent projects, ...` and `menu Mine = Edit > Undo, ...` are
  menus.
- Items: a command's path, `|` a line, `menu X` a menu, `recent projects`, `own toolbars`.
- `hidden ` in front of an item marks a built-in menu's own item that was taken off.
- A built-in item missing from a line is taken as new in this version. It is shown after its neighbour.
- An own menu that no menu holds is dropped.
- A bad item is reported on stderr. The rest counts.
- If two lines name one menu, the last counts.
