# F64b: Remove Background

Effects > Remove Background, an extra that hides the background of the selected photo or embellishment. It uses the cut-out function from F64a. The result is an Eraser mask. Rules are in `research/effects.md`, section 11.

## What

- An extra named `remove-background`, off by default. Turn it on with `extras = remove-background` in the settings file, then restart. For tests: `OPENSCRAP_FEATURES=remove-background`.
- Off, it is not in the Effects menu, the right-click menu, the toolbars, the Customize window or the Help window's Effects menu topic. A place given to it on a toolbar or menu is kept.
- On, its command, its box and the object it worked on are marked with the accent outline and the "Extra" badge.
- Works on the selected photo or embellishment. Greyed otherwise.
- The subject is found off the UI thread. A box says "Processing image..." with Cancel (Escape too). Cancel stops the work and changes nothing.
- The result is written as an Eraser mask: `eraser_` + 8 hex digits .png, 8-bit grey, the picture's size, `InvertEraser` 0. The picture file is never changed.
- An eraser already there is combined by taking the darker value at each pixel.
- One Undo step. Undo and Redo also take away and give back the Extra mark.
- Help topic `## Remove Background` in `docs/help.md`, and one bullet in `## Image Effects`.

## Code

- `src/app/remove_background.rs`: the work and its box.
- `src/app/extra_mark.rs`: whether an extra's command is shown, and its outline and badge.
- `Command::extra` in `src/app/commands.rs`.
- `tests/app_remove_background.rs`: the tests.
- `src/cutout.rs`: the subject finder, from F64a.
- `src/features.rs` needed no change: `remove-background` was listed there already by F3.

## Touched files

Touched beyond the task's files, because AGENTS.md wants extras shown only while on and always marked:

- `src/app/menus.rs`, `src/app/menus/layout.rs`, `src/app/menus/changing.rs`: menu items hidden while off, marked while on.
- `src/app/toolbars.rs`, `src/app/customize.rs`: the same for toolbars and the Customize window.
- `src/app/help.rs`, `src/app/help/page.rs`, `src/app/help/topics.rs`: the Help window and its topics.
- `src/app/save.rs`, `src/app/eraser.rs`: two helpers shared with the Eraser window.
- `src/app/image_effects.rs`: one constant opened.
- `src/editor.rs`, `src/editor/pages.rs`, `src/editor/picture_effects.rs`: the Extra mark, and its undo. Undo steps now hold the page's extras marks.
- `src/app.rs`, `src/app/effects.rs`: module lines, and the Remove Background command in the Effects menu.
- `tests/app_help.rs`: the "every command is in the help" check now expects an extra's command to be absent while off.
- Docs: `docs/help.md`, `research/effects.md`, `GLOSSARY.md` (the Cut-out entry).

## Decisions

- The rules are in `research/effects.md`, section 11.
- The cut-out looks at the whole picture file. It does not use the crop, Adjust Color or what was erased before. In a crop that leaves out the main subject, the part shown may be erased whole. Undo brings it back.
- The Extra mark is not saved in the project file. The mask is.
- Eraser > Reset + OK takes the mark off too.
- Messages, each ending "Nothing was changed.": "No clear subject was found in this picture."; "The background of this picture is removed already."; "Everything but the background is erased from this picture already."

## What failed

- The test for the Help window first did not scroll to its topic.
- The spec review found that a picture erased whole, or but for faint traces, got the wrong message or none. Fixed, with a test.

## The look check

- Headless pictures were written to `target/tmp/remove-background-shots`: the menu, the toolbar, the page after, the message, the Customize window and the Help window. They were looked at.
- The message's outline was not as wide as its box. Fixed, and looked at again.

## Not verified

- That the original program opens a scrapbook saved after this. The original is not run (clean-room rule). The file is the same kind the Eraser writes, whose format is from `research/project-format.md`.
- Real photos through the menu item. The tests use made pictures.
- The cut-out on real photos: F64a tried it on the install's ten sample photos and on made pictures, not on other people's photos. See `journal/2026-12-26-F64a-cut-out-function`. Photos with no clear subject can still get a poor mask there (R21).
- Windows and Mac.
