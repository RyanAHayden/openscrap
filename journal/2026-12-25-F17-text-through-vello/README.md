# F17: page renderer draws text through vello

The page renderer drew no text. The editor drew text with egui over the page texture, so the text was not part of the rendered page. This entry moves text into the renderer: parley lays out glyph runs and vello draws them, in each item's layer order among the pictures. The editor stops drawing text itself when it has a GPU. The prototype in `research/gui-stack.md` used the same stack (parley with vello 0.12).

## What I did
- `Cargo.toml`: added parley 0.12, the version the `research/gui-stack` prototype used with vello 0.12.
- `src/page_render.rs`:
  - New `TextLayouts`. The parley font context is found once per thread, in a thread_local.
  - `scene()` draws each text item in its layer order, turned with its item.
  - Journal Text is wrapped to its box width, left aligned, with line spacing 1.2 (the original's default). Only lines whose baseline is inside the box are drawn. A clip first left a half fourth line showing. The original's crafty page image shows exactly three whole lines.
  - Caption is one bold line stretched to fill its box.
  - Ribbon Text is one straight line centred in its box. It is not yet along its curve (filed as F20).
  - The font named by the item is asked for first, then the system sans-serif.
  - Empty photo frames (the follow-on from F16): the prompt "Double-click to / select a photo" is drawn level and centred on the frame, mid grey 128, at 26 pt.
    - 26 pt was measured. In the original's 136 px page images of 12 in pages, line one is about 26 px (2.3 in) wide and the two lines are about 8 px (0.7 in) tall. A first try at 14 pt came out half that size.
    - The prompt looks the same size in frames of different sizes on crafty pages 1 to 5, so it is a fixed size.
- `src/editor.rs`: with a GPU, the editor no longer draws text with egui, because vello draws it in the page texture. Without a GPU (tests), egui still draws it. Without a GPU an empty frame is also filled with the grey.
- `tests/page_render_text.rs` (new), checks that:
  - a photo above journal text covers it, so only red shows inside the photo, and the words show beside it;
  - with the text brought to front, the words show over the photo;
  - journal text wraps inside its box;
  - journal text stops at the box's bottom;
  - text turned 90 degrees is tall;
  - a caption fills its box;
  - an empty frame shows its prompt.
- Crafty page 1 against the original's page image (`tests/page_render.rs`): mean difference went from 13 to 11.7 of 255. The editor shot of the crafty template shows journal text with the same three lines as the original's.
- Filed: F20 (ribbon text along its curve) and F21 (fonts from the user's install). The crafty template uses kawoszeh, which is not on this machine, so it falls back to sans-serif.

Check: `cargo test --test page_render_text` renders a page with a photo above a text item and finds the photo's pixels over the text.

## Second session (tick only)
- The first session's commit (7435fa4) was already merged to main; it ended before `done`, so the task stayed open.
  Its leftover branch held only plan lines that were filed since (F20, F21).
- Checked on today's main: `cargo test --test page_render_text` passes on the GPU (`OPENSCRAP_REQUIRE_GPU=1`), and the
  editor still skips egui text when it has a GPU (`src/editor.rs`, `on_gpu`). Since then F22 drew ribbon text on its
  curve and F23 found the install's fonts.

## Not verified
- Fonts: the template's own font (kawoszeh) is not installed here, so every crafty text is drawn in the fallback sans-serif. Arial is not checked to be the font fontique picked.
- The prompt's colour (128 grey) and exact size: only the 136 px page images were compared. There is no full-size screenshot of the running original, which is not activated yet under Wine.
- Journal text alignment (left) and the whole-line rule come from one page image only. The model has no alignment field yet, so centred or right-aligned journal text is drawn left aligned.
- Caption bold: the original's caption default is bold (weight 700). The model keeps no weight, so every caption is drawn bold.
- Ribbon Text is straight, not on its arch (F20).
