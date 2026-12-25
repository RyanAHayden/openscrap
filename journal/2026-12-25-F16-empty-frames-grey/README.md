# F16: empty photo frames drawn grey

An empty photo slot in a template (a Photo with `File=""`) was drawn with the warm placeholder. The original draws it as a grey frame with a prompt to pick a photo. This entry changes the fill to match.

## What I did
- Read the original's page image, `context/dumps/r3/crafty/_pgImage_0.jpg` (136x136 JPEG, 17 px per inch for the 8 in page).
  - Both empty frames are a flat light grey, 201,201,201.
  - Each has a two-line prompt, "Double-click to / select a photo", in mid grey.
  - The darkest JPEG pixel in the prompt is 160,160,160. The true colour is likely darker, blurred by the tiny size.
  - The prompt is centred and level. It is not turned, unlike the diamond-turned frame.
- `src/page_render.rs`:
  - New constant `EMPTY_FRAME` = 201,201,201.
  - A Photo item with an empty source is filled with `EMPTY_FRAME`, turned with its item.
  - A photo whose file is not found keeps the warm `PLACEHOLDER`.
- `tests/page_render_frames.rs`:
  - Renders a page with a turned empty frame and a missing photo, and checks both colours.
  - Renders crafty page 1 at the page image's size and compares three points inside each empty frame with the original's page image. All are within 1 of 255. The test allows 6.
- The prompt text is not drawn by this commit. The page renderer cannot draw text yet. The text comes with F17 (text through vello), in the same session and merge.

## Not verified
- The prompt's exact font, size and colour. The only reference is the 136 px page image.
- No screenshot of the running original at full size was taken. The full app runs under Wine but is not activated yet.
- Whether the original draws an outline or shadow on empty frames. In the crafty page the frames sit under an embellishment border, so their edge cannot be seen.
