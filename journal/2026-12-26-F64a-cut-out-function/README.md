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

## Not verified

- Other people's photos. Only the install's ten samples were tried.
- How long a cancel takes to be heeded. It was not timed. It is asked for each superpixel, in each min cut and between the other steps, more often than in PhotoCraft.
- Times on a slower computer.
