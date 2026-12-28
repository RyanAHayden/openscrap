# F83: Change the menu bar

The menu bar can now be changed, and the changes are kept. Rules are in `research/customize.md`, section
"The menu bar (F83)". No original program was run for this (clean-room). What is not in the research is our
decision, and is marked so there.
Terms are in GLOSSARY.md: Own menu, Command, Customize window, Toolbar, App window.

## What

- Customize window, Commands tab: a last category, New Menu, with one item, New Menu. Drag it to the menu bar or
  into a menu. A box asks for the name. Cancel makes nothing.
- Commands and menus can be dragged in and out of the menus, along them, onto toolbars, or off. Dragging moves
  them. From the Commands tab, dragging adds.
- A menu exists once. A change shows everywhere the menu is: in the menu bar, in menus, and as a menu button on a
  toolbar (including Publish).
- Own menus: Rename... and Delete from a right-click. Delete asks, and so does dragging one off.
- Built-in Menus category brings back a built-in menu, as the person had changed it.
- View > Reset Menu (Ctrl+Alt+R): greyed until something is changed. Asks first. Also Reset... on the Toolbars tab
  with Menu Bar picked.
- The settings file keeps only what differs from the start: the menu bar and each changed or own menu.
- When the titles do not fit, the menu bar uses more rows.

## Code

- `src/app/menus/layout.rs`: what is in the menu bar and in each menu, in order. The built-in menus as they were,
  and the own menus. Also the names and the rules for what can go where.
- `src/app/menus/changing.rs`: the menu bar while the Customize window is open. Clicks, drags, the black mark, and
  opening a menu on a title or a row.
- `src/app/customize/menu_asks.rs`: the questions: the name of a new menu, Rename..., Delete, and Reset Menu.
- `src/app/customize/kept_menus.rs`: the settings lines for the menu bar and the menus.
- Wiring: `src/app/customize.rs` (the New Menu category, Built-in Menus, Menu Bar in the Toolbars tab),
  `src/app/customize/kept.rs`, `src/app/menus.rs`, `src/app/toolbars.rs` and `src/app/view.rs` (Reset Menu).

## Tests

- `tests/app_customize_menus.rs`: 6 tests. One draws the window into `target/tmp/customize-menus-shots`. It skips
  when no GPU adapter is found, unless `OPENSCRAP_REQUIRE_GPU` is set. The pictures there were looked at.
- Unit tests: 5 in `src/app/menus/layout.rs`, 3 in `src/app/customize/kept_menus.rs`.
- `tests/app_menus.rs` used Reset Menu as its example of a command that is not built. It now uses one of its own.

## Notes

- `research/customize.md`: the new section, the settings lines, and the lines that were out of date.
- `research/ui-inventory.md`: Reset Menu ticked. The Commands tab ticked, with its note updated.
- `docs/help.md`: the new topic "Changing the menus", after "Toolbars". The Toolbars bullets on Reset... and on
  dragging into menus are fixed.
- `GLOSSARY.md`: "Own menu" is the term used. Added.
- An open menu can cover a toolbar button one wants to drop on. Close it first by a click on its title.
- Decisions, all marked in the research: the open menu stays open, a name's limits, no limit on own menus, own
  menus are not put on toolbars.

- Found by the review and fixed, each with a test: a drop over the line between two groups now goes at the end of
  the group above it, and a menu taken out of another no longer stops that other one from going into it.

## Not verified

- Not tried by hand in a real window on Linux, Windows or macOS. Only the headless harness was used, driving real
  pointer and key events.
- How the original does this in detail is not known. The rules here are our own decisions, made clean-room.
