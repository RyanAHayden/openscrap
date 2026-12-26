# F51a: picture effects, second half

The 17 effects of the second half now exist as plain functions, with tests. Every run matches the original except two: Spin at angle 0 (6 values off, by 24 at most, on the small opaque picture) and Motion Blur Radial on the two photos (132 and 1,984 values off, by 10 and 9 at most).

## What I did

- Code and tests: taken from the saved branch `leftover/F51`, which the F51 session left behind. F51 was ticked without this code landing.
- Checked every checksum in `tests/effects_more.rs` against the original's own pictures in `context/dumps/f51/original`. All are equal except Spin at 0. That checksum is ours.
- Ran 42 photo runs on the Windows VM through the original, 21 on each photo, in `context/dumps/f51/out5`.
  - Also one run on the lake photo with the Spin X offset set, in `context/dumps/f51/out6`.
- Timed a release build on the large photo: all under 1.1 s.
  - Perlin 1.0 s, Motion Blur Radial 0.8 s, Scribble 0.7 s, the rest under 0.4 s.
- Ran rustfmt and clippy, the system ones. No warnings.
- The Windows VM was off at the start. It was started, its settings were put back, and it was stopped again.
- PhotoCraft was not used. Nothing was copied from it.
- Docs:
  - `research/effects.md`: header, settings table, how each effect works, how it was measured, differences left.
  - `research/ui-inventory.md`: Spin's X Center offset is the exception to "settings stay from the last use".

## Decisions

- Checksums are kept in git only. The picture files stay in `context/dumps`, which is git-ignored.
- Noise effects take a noise source. The window (F52) should keep one for the whole program run, and start Random from the clock.
- Settings outside their limits are held to them, as the first half does.

## What failed or misled

- The Spin X offset slip. F51's `Spin-40` run asked for an X offset of -20, but the original used 0. The test had written 0 without a word.
  - The test now says why.
  - Two new runs, `Spin-x` and `Spin-x2`, show the X offset works and match exactly.
  - The lake photo with X -20 matches too (out6).
- An emulator of the original's code disagreed with the real app on Radial (8,396 values). It was not trusted there.

## Difference from the original

Runs are small opaque + see-through + photos. Photos are both photos together.

| Effect | Opaque | See-through | Photos | Difference |
| --- | --- | --- | --- | --- |
| Edge Detector | 6 | 1 | 2 | 0 |
| Elliptical | 7 | 1 | 2 | 0 |
| Gaussian Noise | 3 | 2 | 2 | 0 |
| Halftone | 7 | 2 | 2 | 0 |
| Lens | 4 | 2 | 2 | 0 |
| Motion Blur | 11 | 2 | 6 | Radial on the photos only: lake 132 values, large 1,984 (by 10 and 9 at most); the small pictures are identical |
| Negative Noise | 2 | 1 | 2 | 0 |
| Offset | 7 | 2 | 2 | 0 |
| Perlin | 3 | 1 | 2 | 0 |
| Pinch | 3 | 1 | 2 | 0 |
| Random | 3 | 1 | 2 | 0 |
| Scribble | 11 | 2 | 2 | 0 |
| Spin | 6 | 1 | 4, plus 1 on the lake (X -20) | Spin at 0, opaque: 6 values, by 24 at most (checksum ours) |
| Spin Wave | 3 | 1 | 2 | 0 |
| Stipple | 15 | 1 | 2 | 0 |
| Uniform Noise | 2 | 1 | 2 | 0 |
| Wow | 4 | 1 | 4 | 0 |
| **Total** | **97** | **23** | **42, plus 1** | |

The two differences are in `research/effects.md`, section 7.

## Not verified

- See-through large photos.
- Photos at settings other than those listed.
- The exact cause of the Radial and Spin-0 differences.
- Spin's X offset typed by hand in the window. It was set through the original's settings file instead.
