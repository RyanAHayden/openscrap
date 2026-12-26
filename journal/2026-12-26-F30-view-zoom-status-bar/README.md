# F30: view, zoom, status bar and rulers

The App window now zooms, scrolls, and shows the status bar and the rulers. The View menu's zoom, status bar and ruler items work.

## What was built

- Files:
  - `src/app/view.rs`: the zoom commands and their ticks.
  - `src/app/status_bar.rs`: the status bar and its zoom list.
  - `src/app/rulers.rs`: the rulers.
  - `src/editor/zoom.rs`: zoom levels and steps.
  - `src/editor/scroll.rs`: scrolling and the scroll bars.
  - `src/editor/geometry.rs`: `lay_out_stage`, `fit_scale`, `bounds`.
  - `src/editor/render.rs`: renders only the part of the page in view.
- Tests: `tests/app_view.rs` (13 tests).

## Decisions

- 100% means one page pixel per screen pixel, also on dense screens.
- Wheel zoom is bounded from 1% to 3200%. The original has no bounds and reaches 0%.
- The page renderer draws only the part in view. A page at 400% is bigger than a GPU texture can be.
- Short ruler marks are exact. They do not drift as the original's do.
- The page editor on its own, without the App window, stays at 40 points per inch until a zoom is picked. The App picks Fit All.
- egui's own Ctrl+0, plus and minus zoom is off in the App.
- Scroll bars appear only when needed.
- `Command::ticked` has the name and shape F29 uses. Its tick drawing is the same text as F29's, so the merge is small.
- `status_bar::explain(&response, command)` shows a command's help in the status bar. A toolbar button will call it too. The toolbar follow-up is F65.

## How the original was measured

- A copied Wine prefix is at `context/wine-f30`. It is git-ignored and was left behind.
- Run on a private headless sway with Xwayland. `xdotool` sent the input.
- Pictures were compared by eye. Ours are in `target/tmp/view-shots`.

## What failed

- egui smooths wheel scrolling. The tests step 20 frames to get past it.
- The scroll bar arrows answered only a quick click at first. They now answer the press.
- Our window cannot run under nested Xwayland, because there is no DRI3. It ran on headless sway directly.
- sway's cursor commands did not reach it there, as that desk has no pointer. A small virtual mouse program (not kept) did.

## Checks

- rustfmt and clippy were missing from this machine's Rust 1.99.1 toolchain.
- Private copies were made in a temp folder and used. Only F30's files were formatted.
- Full test run: two failures, both about the BuilderMarker font.
  - `new_ribbon_text_in_another_font_...` in `tests/editor.rs`. It also fails on the base commit.
  - `builder_marker_measures_...` in `tests/text_metrics.rs`. It fails on the base commit too: the font is found and the caption measures right, but the ribbon text is 99 high where the original's is 101.
  - Both are covered by the follow-up B10.

## Not verified

- Dragging, the scroll bars and the zoom list in our real window: only egui_kittest drove them. In the real window, with the crafty template: Ctrl + wheel zoomed 37% to 60% in ten notches about the pointer, the wheel scrolled, and Ctrl+0 went back to Fit All.
- Trackpad and pinch zoom.
- Dense screens. They were tested only in tests, at 2 pixels per point.
- The original on Windows. Only Wine was used.
- The zoom between 20% and 25% where the original's ruler goes from every 2 inches to every inch. Ours changes at 22.5%.
- Whether the original keeps the scroll place per page.
- Holding a scroll bar arrow does not repeat in ours. The original was not checked.
