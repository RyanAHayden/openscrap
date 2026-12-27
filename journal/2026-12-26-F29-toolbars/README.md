# F29: the toolbars

`openscrap` now shows the Standard, Common and Align toolbars under the menu bar. Their buttons run commands from the command table. Most buttons are greyed until a later task builds their command.

## What I did

- The app window has three toolbars, with icons and tooltips.
  - Standard and Common are on at start. Align is off.
  - A button whose command is not built is greyed. It still shows its tooltip.
- The Publish button (and F7) opens the File > Publish To list. Its items are still greyed.
- View > Toolbars > Standard, Common and Align show or hide each toolbar, with ticks.
- A right-click on the toolbars does the same, and also has Customize..., greyed.
- The editor's two text buttons are gone. Their test moved to `tests/app_toolbars.rs`.
- Code:
  - `src/app/toolbars.rs`: STANDARD, COMMON, ALIGN, RIGHT_CLICK, Toolbars, show.
  - `src/app.rs`: App::toolbars, which holds which toolbars are shown.
  - `src/app/commands.rs`: Command::ticked, new.
  - `src/app/menus.rs`: draws a tick as a blue box with a check mark.
  - `src/app/view.rs`: the three View > Toolbars items.
  - `src/editor/add.rs`: the old text buttons are removed.
  - `src/app/icons.rs`: Properties is now a magnifier, as in the original. The other icons are F28's drawings, at 24 points.
- Tests:
  - `tests/app_toolbars.rs` (8 tests): order and tooltips, icons, the buttons that work, Publish by button and F7, Align by right-click, View > Toolbars, a narrow window, and pictures in `target/tmp/toolbar-shots`.
  - `tests/app_menus.rs`: finds menu titles by the topmost button, and lists the three toolbar commands as lit.
- Docs: `research/ui-inventory.md` (ticks and notes), `README.md` (what the window has), `GLOSSARY.md` (Toolbar corrected, App window).

## Decisions

- Tooltips have no shortcut, as in the original. Its "Show shortcut keys in ScreenTips" is unticked. The old buttons showed one.
- Sizes and colours were measured in pixels on R8's `tip.png` and `ovf.png`:
  - A row is 34 pixels high. A button is 30, its icon 24.
  - Each group line takes a 6-pixel gap.
- Common sits beside Standard. It goes under Standard when the window is too narrow.
- Align has a row of its own under the others.
- F7 also works with the Standard toolbar hidden: the list then opens where the toolbars start. The review found that it did not.

## Compared by eye

- Our pictures (`target/tmp/toolbar-shots`, made by `tests/app_toolbars.rs`) against R4's `s1.png` and R8's `m.png`, `ovf.png` and `tooltips.png` (in git-ignored `context/screenshots/`).
- Same: places, groups, blue box, tooltip and ticks.
- Differences: our icons and our font. No chevrons. Unbuilt commands are greyed.

## What failed

- `tests/editor.rs` test `new_ribbon_text_in_another_font_gets_the_box_the_original_gives_it_when_present` fails on this machine. The code it tests is not changed by F29.
- `tests/text_metrics.rs` test `builder_marker_measures_as_the_originals_when_present` fails too, for the same reason. Every other test in `cargo test --workspace` passes.
- Cause: `src/text_metrics.rs` FALLBACK_FAMILIES (Tahoma, DejaVu Sans) supplies the `|` that BuilderMarker lacks. This machine has neither font.
- With a temporary fontconfig file that adds Wine's `share/wine/fonts` folder (`tahoma.ttf`), the test passes for one run.
- Filed as B9 (critical). It breaks the merge gate, `cargo test --workspace`.

## Notes for later tasks

- F62 builds Customize... and the "Add or Remove Buttons" chevrons, which are not drawn yet.
- Which toolbars are shown is not kept after the app closes. The original keeps its layout in a file. F62 covers the settings file.
- The Help button is a plain button. The original's has a drop-down arrow.

## Not verified

- The group lines on the Align toolbar. There is no picture of it, so they follow the Align menu's groups.
- How a button looks while it is held down.
- F7 with the Standard toolbar hidden, in the original.
- Where the original puts Common in a narrow window.
- Clicks in a real window. Only egui_kittest has driven them.
</content>
