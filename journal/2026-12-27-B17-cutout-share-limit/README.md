# B17: cut-out gives none when the mask shows almost nothing or almost everything

## What changed

- `cut_out_subject` in `src/cutout.rs` now returns none when the mask shows under 2% or over 95% of the picture.
- A shown pixel is one over 127.
- The limits come from R21's table in the F64a journal. Good samples and their close crops show 21-68%.
- New test `keeps_a_small_subject`: a dot that is 3% of the picture still gives a mask.
- The ignored sample-photo test now prints the percent shown.

## Before the fix

The check FAILED on main's code, before the fix.

- Command: `cargo test --release --test cutout -- --include-ignored --nocapture`
- Run with the new tests and the old `src/cutout.rs`: 8 passed, 2 failed.
- `finds_nothing_when_almost_nothing_would_show`: a made 400x300 picture with an orange dot of radius 17 on plain blue-green gave a mask showing 0.74%. The test wanted none.
- `finds_nothing_when_almost_everything_would_show`: a 400x300 smooth colour blend gave a mask showing 97.99%. The test wanted none.
- Sample photo hydrangea gave a mask showing 0.7%.

## After the fix

- Same command: 10 passed.
- hydrangea: no subject.
- The six good ones still give a mask, with the same share as before:
  - bunny 34.1%
  - dachshund 28.9%
  - hibiscus 21.3%
  - rudbeckia 53.8%
  - sunflower 60.0%
  - yellow-flower 38.1%
- `keeps_a_small_subject` passes on the old code too. It guards the lower limit from creeping up.

## Why F64a's check missed it

- F64a's made pictures were a disc of clear size (about 17-18% of the picture), flat pictures and noise.
- None led to a tiny or near-full mask.
- No test looked at how much a mask shows.
- By eye, F64a only required bunny and dachshund, and both are good.
- F64a did see hydrangea and the gradient go wrong and wrote it down. It kept the masks as copied from PhotoCraft and left it to R21, which filed B17.

## Known and accepted

- A real subject under 2% of the picture is refused.
- lake-louise (27.5%), river-bend (68.5%) and wave-watching (68.9%) still give a poor mask, as the task says.
- The sample-photo test only writes files for pictures with a mask. An old `hydrangea-cut.png` and `hydrangea-mask.png` from F64a's run may remain in `context/dumps/f64a` (git-ignored).

## Not verified

- Photos other than the ten samples.
- A real photo with a subject near 2% or a mask near 95%. Only made pictures were tried at the limits.
- Nothing in the app uses the cut-out yet, so nothing was looked at on screen.
