# B29: A page with too many big pictures loses some

A page whose own pictures are too big for the graphics card's atlas was drawn without some of them. It happened on screen and in exports, with no error.

## What was wrong

- vello packs a page's pictures into one atlas of at most 8192 x 8192 pixels.
- A page whose pictures do not fit together leaves some out, silently.
- Example: six photos of 4096 x 4096 pixels, and only four fit.
- B23 fixed pictures lost to earlier drawings. It did not fix a page that does not fit even a new renderer.
- Why F24 did not catch it: F24 is about the prompt in empty photo frames. It never touched the atlas, and its check drew no big pictures.
- B23's test `a_drawing_too_big_for_the_atlas_does_not_spoil_the_next` expects the loss for a raw scene.

## What was built

- `src/page_render/copies.rs` (new): makes a page's scene. If a new atlas would not hold its pictures, it makes the scene again with the biggest pictures replaced by scaled-down copies.
- `src/page_render/atlas.rs`: `fits` and `side_that_fits`. They run vello's own placing code with pictures of the right sizes and no pixels.
- `src/page_render.rs`, `pictures.rs`, `text.rs`, `shadow.rs`: every place that draws a picture asks for the picture or its copy, and scales its place to match. This covers photos, embellishments, papers, backgrounds, shapes, erasers, text fills and shadows.
- Test: `tests/page_render_gpu_full_page.rs` (new), 3 tests.

## How it works

- One longest side is chosen for the page. It starts at the largest and shrinks 5% at a time until every picture fits.
- Only pictures longer than that side are scaled. Six 4096 pixel pictures come out at about 2700 pixels.
- Copies are kept in Images. A page drawn again (scrolled, item dragged) reuses them.
- Copies are dropped when another overfull page needs its own.
- Pages whose pictures fit are drawn exactly as before.
- Copies are mixed by opacity, so the colour of clear pixels does not show at edges.

## Decisions

- Done where the page's scene is made, not in `Gpu::render` as the task's files suggested. A finished vello scene cannot have a picture swapped for one of another size without rewriting its transforms.
- So a raw scene given straight to `Gpu::render` can still lose pictures. The app never does that.
- One limit for all pictures, not one per picture by how big it is shown. Simple, and steady while zooming.

## Cost

- Scaling one 4096 pixel picture took 0.41 s in a release build, and 9 s in a debug build. Four are scaled side by side, only the first time.
- An overfull page's scene is made twice each time it changes.
- Kept copies take up to about 256 MB of memory.
- Found in the spec review, left as it is:
  - A text's shadow is a new picture each time the page's scene is made. One longer than the limit, on an overfull page, is scaled again (twice) at each change.
  - Going back and forth between two overfull pages makes their copies again each time.
  - If no size fits, pictures are still left out. That takes a huge number of pictures.

## Tried

- The image crate's faster `thumbnail` (0.18 s release) was not used. It is rougher when the size changes little.
- The first version of the placement test failed because its turned items reached into the next square. The test was wrong, not the code.
- Some small mechanical edits were made with a script instead of the edit tool, against the brief. The diff was checked by formatter, compiler and tests.

## Checked

- Reproduced before the fix, on main's code, with `OPENSCRAP_REQUIRE_GPU=1`:
  - `six_of_the_biggest_photos_on_one_page_are_all_drawn` FAILED: "photo 4 at 25,25: [255, 0, 255, 255], not [140, 60, 40, 255]".
  - Photo 5 failed the same way (counted from 0, so the fifth and sixth photos). The bare page showed where they should be.
- After the fix, the same test passes. The 3 tests in `page_render_gpu_full_page` pass:
  - All six photos drawn, twice in a row.
  - Copies kept, and none made for four photos that fit.
  - Each of seven items looks on the overfull page as it does alone, each turned by another angle. At most 60 of 10000 pixels differ. The items: a cropped and flipped photo, a shape, an eraser, a shadow, an embellishment with clear parts, a repeated paper, and text filled with a picture.
- The 4 tests of `page_render_gpu_atlas` still pass.

## Not verified

- By hand in the running app's window. The tests use the same scene and page renderer code as the window.
- Windows and macOS.
- The wait on first opening an overfull page in a release build of the app. Only the scaling itself was timed.
- A shadow or background picture that is itself scaled down. They go through the same function, but no test makes one that big.
