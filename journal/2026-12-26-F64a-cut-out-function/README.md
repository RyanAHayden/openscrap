# F64a: cut-out function

Task F64a adds a function that takes a picture and returns a mask of its subject, or none. It is done. The app cannot use it yet: F64b adds the Remove Background command. Photos with no clear subject get a poor mask instead of none. Follow-up R21 covers that.

## What I did

- Copied the subject cut-out from PhotoCraft's Select Subject (github.com/storytold/photocraft, commit 3f0f2be1e4a9a596791a318ee94b9f6b81182415).
  - It takes an `image` RgbaImage and returns a GrayImage mask.
  - The MIT licence text and the source commit are in `src/cutout/LICENSE-photocraft`.
  - No new dependency, model or network use.
- Where the parts went:
  - `src/cutout.rs`: the picture types, mask clean-up and the full-size outline cut (from segment.rs).
  - `src/cutout/subject.rs`: the subject finder, the superpixels (slic) and the sharpness map (focus).
  - `src/cutout/grabcut.rs`: GrabCut and the colour models (gmm).
  - `src/cutout/maxflow.rs`: the min cut, only the Boykov-Kolmogorov solver. Select Subject does not use the push/relabel one.
- PhotoCraft runs parts in parallel with rayon. Ours runs on one thread, to avoid a dependency.
- Checked against PhotoCraft itself:
  - Built its own crate at that commit in a scratch folder and ran both on the same pixels.
  - 17 pictures: the install's 10 sample photos; bunny and dachshund blown up to 4000 x 3000; two rectangles; noise; faint noise; a gradient.
  - All 17 masks are the same, byte for byte.
  - The comparison program was throwaway and is not in git.
- Tests in `tests/cutout.rs`:
  - A disc on a noisy background, at 240 x 180 and 900 x 700. The overlap is at least 0.75, a corner is hidden and the centre is shown.
  - No mask for three flat pictures and for tiny ones.
  - Stops when cancelled at the first, middle and last ask, and does not ask again.
  - A sixth test is ignored by default. It writes the sample photos cut out on magenta to `context/dumps/f64a`, for a look by eye: `cargo test --release --test cutout -- --ignored --nocapture`.
- Timed a release build, one run each on this machine:
  - About 0.2 to 0.8 s for the sample photos (640 wide).
  - 0.7 s and 0.9 s for the two 4000 x 3000 pictures.
- Looked at the cut-outs (in `context/dumps/f64a`, not in git):
  - bunny: the whole animal, both ears, nose and back. A few blades of grass in front stay at the bottom. A thin green rim shows behind the neck.
  - dachshund: the whole puppy, with ears, face and front paws. A patch of blanket between and beside the front legs stays. The ear outlines are a bit stepped, without the fine hairs.
  - hibiscus, rudbeckia, sunflower, yellow flower: the flower is cut out. Some blurred flowers or leaves next to it come along.
  - Photos with no clear subject go wrong instead of giving none:
    - hydrangea keeps one small leaf (0.7% of the picture);
    - lake-louise keeps a cloud patch and the lake;
    - river-bend keeps everything except the foreground;
    - wave-watching keeps the sea, the beach and part of the sky.
  - A smooth colour gradient gives a mask of 97%.
  - PhotoCraft gives the same masks, so this was kept as copied. Follow-up R21 covers it.

## What failed or misled

- A `find -L` followed Wine's `z:` link out of the repo. I had to stop it.

## Difference from the original

- No original comparison. Scrapbook MAX! 2 has no such feature.

## R21: can a test on the mask spot photos with no subject?

Only partly. A share limit catches hydrangea and the gradient, and refuses no good sample. The fix is filed as B17. Nothing tried separates lake-louise, river-bend or wave-watching.

- Share limit: return none when the mask shows under 2% or over 95% of the picture.
- lake-louise sits among bunny and dachshund on share and edge.
- river-bend and wave-watching differ from sunflower by only about 4-6 points of outer edge (57.9 and 60.0 against 53.7). A made grey gradient reaches 64.5 and a mirrored sunflower 45.9. That is too thin to build on.
- Colour model gap, colour overlap and saliency gap overlap between good and bad. Otsu's share of variance is 0.69-0.86 for all.

| Picture | Kind | Shown % | Outer edge shown % | Sides touched (of 4) | Colour model gap | Colour overlap | Saliency gap |
|---|---|---|---|---|---|---|---|
| bunny | good | 34.1 | 16.2 | 2 | 18.5 | 0.26 | 0.49 |
| dachshund | good | 28.9 | 8.5 | 1 | 13.4 | 0.31 | 0.35 |
| hibiscus | good | 21.3 | 0.0 | 0 | 80.3 | 0.21 | 0.51 |
| rudbeckia | good | 53.8 | 14.8 | 3 | 11.1 | 0.50 | 0.28 |
| sunflower | good | 60.0 | 53.7 | 3 | 104.8 | 0.23 | 0.32 |
| yellow-flower | good | 38.1 | 3.9 | 1 | 78.7 | 0.17 | 0.52 |
| hydrangea | no subject | 0.7 | 0.0 | 0 | 22.5 | 0.25 | 0.35 |
| lake-louise | no subject | 27.5 | 15.6 | 1 | 17.0 | 0.45 | 0.25 |
| river-bend | no subject | 68.5 | 57.9 | 3 | 43.3 | 0.47 | 0.29 |
| wave-watching | no subject | 68.9 | 60.0 | 3 | 69.8 | 0.45 | 0.36 |
| F64a gradient | no subject | 97.4 | 85.7 | 4 | 143.8 | 0.22 | 0.46 |

Columns:

- Shown = share of pixels the mask shows (over half).
- Outer edge = share of the picture's one-pixel border shown. A side counts as touched above 2%.
- Colour model gap = how much better each side's final GrabCut colour model explains its own pixels than the other's. It is the mean log-likelihood margin of shown plus that of hidden, on the small copy. Bigger = further apart.
- Colour overlap = Bhattacharyya coefficient of 8x8x8 RGB histograms of shown and hidden pixels. 1 = same colours.
- Saliency gap = mean saliency inside minus outside.

Held-out tries:

- Each good sample mirrored, then cropped to its subject with 15% and 0% margin: shown 21-68%, colour model gap down to 8.0.
- 24 backgrounds from the install (no photos): several give none. Those with masks show 14-61%, so the share limit does not catch them.
- Made gradients (horizontal, vertical, diagonal; 640x480): diagonals give none, the others 56-84% shown.

How: a temporary print in the code and a throwaway test. Both removed before commit.

## Not verified

- Other people's photos. Only the install's ten samples were tried.
- How long a cancel takes to be heeded. It was not timed. It is asked for each superpixel, in each min cut and between the other steps, more often than in PhotoCraft.
- Times on a slower computer.
