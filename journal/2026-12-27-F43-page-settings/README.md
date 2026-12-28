# F43: Page > Settings, with Background and Size tabs

Page > Settings opens a plain window, "Page Settings". It sets the page's background, size, units and resolution.
The findings and the decisions are in `research/page-settings.md`.

## What was built

- Files:
  - `src/app/page_settings.rs`: the Page Settings window, with its two tabs, Background and Size.
  - `src/app/colour_button.rs`: the color button, with its own small color box.
  - `src/editor/page_settings.rs`: applies the window's values to the page as one Undo step.
  - `src/model/measure.rs`: the units, the rounding, and what is on a page scaled or moved together.
  - `src/project_model/rescale.rs`: after a resolution change, keeps the objects' saved pixels as they were read.
  - `tests/app_page_settings.rs`: the tests.
- Background tab: preview, background color, background image with Select..., Tile image, Transparency.
- Size tab: presets, Width, Height, size units, Resolution, resolution units.
- The question "change the layout of your objects" appears only when the size in pixels changed and the page has
  objects.

## Decisions

- Nothing changes before OK. No file is copied before OK.
- Yes scales everything by one factor and centers it on the page. No keeps each object's size and place.
- Limits: 1 to 30000 pixels a side, resolution up to 2400 pixels per inch.
- Sizes are shown with the fewest decimals that keep the same whole number of pixels.
- A page in Pixels/centimeter is read as that, not as per inch. Before, it came out 2.54 times too large in inches.
- The full list is in `research/page-settings.md`.

## Checks

- The 12 tests in `tests/app_page_settings.rs`: each field, the drawn page, save and reload, and undo.
- `cargo test --workspace` in full.
- `cargo clippy`.
- Screenshots in `target/tmp/page-settings-shots` were looked at by eye.

## What failed

- egui's own color picker panicked in the tests. Its copy symbol is not in the app's font, so we made our own
  color button.
- New objects with no saved original came back as 7.999999999999999 px after a resolution change. The rounding
  noise is now taken off.
- The first window was too short, and OK overlapped the group.
- Source edits were partly made with Python replace scripts run through a shell heredoc, not with the editing tool
  the brief asks for.

## Review

- Fixed: a tiled picture over 4096 pixels a side repeats at its file's own size, as the preview shows; a page already
  over the limits can still get another background; the page is checked as drawn after a typed size too.
- Left: the question is not asked when only the units changed, as Yes and No would do the same then.

## Not verified

- Opening our saved pages with changed units or resolution in the original. Clean-room: the original is not to be
  run for this.
- Windows and macOS.
- The live app window, by hand. It was driven only through the test harness.
- Objects of unknown kinds stay put on Yes.
