# F94d: Dark Mode windows

In Dark Mode these windows are now dark with light words: Preferences, Page Settings, the picture picker, Customize, the font list, Image Effects, the Drag and Drop Assistant, and Text Properties (Caption, Ribbon Text, Journal Text). Light is unchanged.

## What I did

- `src/app/colours/windows.rs` (new): a light set and a dark set. `colours::windows::of(ctx)` gives the one in use. Its own module, so it merges cleanly beside F94b (`bars.rs`) and F94e (`text.rs`).
- `words()` in `page_settings.rs` now uses egui's strong text colour. It is black in light and 230 grey in dark (set in `colours.rs`, `darken`). So every window that uses it gets light words in dark without changing its code. That includes Print, Publish and Photo Properties.
- These are shared too, and follow the look: `group`, `tab_button`, the picker's `white` and `tile`, and the effects' `grip` and `working`.
- Decisions:
  - Checkers behind previews stay white and grey in dark. A preview keeps its true colours.
  - Swatches are unchanged.
  - The blue tint over a picked picture is unchanged.
  - A picked row in dark is 20,66,122, the same as F94b's menus.
  - Disabled words are fainter on purpose. They are at least 3:1 contrast. Other words are at least 4.5:1.

## What failed on the way

- Test only: Bold started pressed in a caption.
- Test only: the first font row was under the pointer.
- Test only: the PDF icon's letters were taken for words.

## Checks made

- `tests/app_dark_mode_windows.rs` (new):
  - Contrast in every window named above.
  - Known light colours.
  - Previews and a swatch pixel-equal in both looks.
  - Light values written as numbers.
- F94b's dark window frames are needed. F94b is finished but not on main yet. So dark was checked in a throwaway copy with F94b merged in.
- Screenshots in `target/tmp/dark-mode-windows-shots`. Every window was looked at in dark.
- Light: 34 pictures were compared with the code before the change. 33 are identical. The other one (Look in list) differs only in the temp folder's number.

## Not verified

- The test on this branch alone fails in dark until F94b is on main. The merge queue has F94b ahead.
- The Ribbon Text window was not opened. It is the same code as Caption.
- The "Working..." box and the resize grip under the pointer were not seen in dark. Working's colours are covered by the contrast test.
- Font names drawn in their own letters are pictures. They were looked at by eye, not measured.
- The Spell Checker page in Preferences is F94e's and still has a light list.
- The real desktop window was not opened.
- The two search tabs were seen in dark before a search only. The words during and after one use the same colour.
- The light pictures of the two search tabs were not compared with the old code's. egui's strong colour is black there, as before.

## After the review

- The picker's dark list box left black words in Clipart Search and Stock Photos. Those words now follow the look, and the test opens both tabs.
- "No dictionary was found..." on the Spell Checker page stays black, as its list is still white. F94e makes both follow the look.
