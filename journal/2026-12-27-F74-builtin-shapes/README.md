# F74: built-in shapes

openscrap now ships 74 photo shapes in 4 sets, with their icons, in `assets/Gallery/Images/Shapes`. About 1.8 MB. Nothing in the product code changed.

## What

- 4 sets: Basic 17, Fancy 16, Frames 19, Objects 22. Each set has an `_sbmax.jpg` icon.
- Generator: `src/builtin_content/shapes.rs`.
- `tests/builtin_shapes.rs` has 5 checks:
  - The gallery lists every shape in its set.
  - Each set has an icon.
  - Each mask is a 1600 px grey PNG with a black border. It keeps 30% to 99% of a picture, and its edges are crisp.
  - The files equal what the generator draws.
  - Every shape cuts a photo on a page, rendered by the page renderer.
- One ignored test rewrites the files: `cargo test --test builtin_shapes -- --ignored write_the_shapes`.

## Decisions

- The generator is built into the test, by `#[path]`, not into the app. It is a repo tool. `src/builtin_content.rs` (F73) landed on main after this branch began, and this task may not merge main.
- Curves come from kurbo, which vello already uses. A 16-lines-a-pixel painter of our own fills them, so there is no new dependency.
- The Polaroid shape keeps the window and a thin outline of the print.
- Not an Extra. Starter content is part of the standard app.

## Tried and changed

- The first Sparkle kept only 19% of a photo, so it was made fuller.
- The lobed leaf had two tiny holes, so its middle was widened.

## Looked at

- Contact sheets of all 74 masks, and the icons.
- Pages with a photo cut by Heart, Torn Edges, Soft Oval and Ribbon Banner.

## Known

- The test takes about 35 s in a debug build.

## Not verified

- Picking a shape in the app's Custom shape window. That window is not built yet (task F45), so only the page renderer's masking was run.
- The test's GPU part was run on Linux only.
- Windows and macOS were not run.
- The release build that carries the files inside the program was not built. That is F73's code.
