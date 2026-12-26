# T36: picture effects on real photos

Task T36 ran the check that F50 skipped: large real photos, and Sepia with other colours. Every check now matches the original. Three bugs were found and fixed.

## What I did

- Ran Sepia through the original 2.0.7.0 Image Effects window, on a Windows virtual machine, by script:
  - 10 colours on the opaque 120 x 80 test picture.
  - The first 3 of those colours on the see-through test picture.
  - Default was pressed first.
- Ran all 14 effects on two real photos, with the default settings, except Brightness/Contrast at 30 / 70 and Tint at 60 (their defaults change nothing):
  - a 640 x 480 lake photo;
  - a 2880 x 1800 desert photo with a jet.
- On the large photo, also ran Sepia with 00c878, Mosaic 7, Gauze in Desaturated mode, and Watercolor with both boxes ticked.
- Compared every result, value for value, with ours. The 13 Sepia runs and the 32 photo runs are all identical now.
- Added the 13 Sepia checksums to `tests/effects_basic.rs`. The test now runs 74 opaque and 17 see-through results.
- Photo results are not in the tests. The photos and the original's results are not in git.
  - Photo results: `context/dumps/f51/out4`.
  - Sepia results: `context/dumps/f50/original`.
- Timed a release build on the large photo:
  - most effects under 0.2 s;
  - Remove Scratches 0.7 s, Oil Painting 1.1 s, Watercolor 1.2 s;
  - Gauze about 3.5 s.

## What was wrong and is fixed

- Sepia with black as its colour:
  - Before: 7,855 values off, by up to 2.
  - Cause: the original gives black a hue just below zero and uses it, which takes a little green out. Ours did not.
  - Now: 0 off. Grey and white use hue 0.
- Mosaic when the tiles do not fit the picture evenly:
  - Before: the lake photo had 225 values off by 1. The large photo at size 7 had 60,326 values off, by up to 6.
  - Cause: tile edges and averages were worked out a little differently from the original.
  - Now: 0 off.
- Blur behind Gauze and Watercolor:
  - Before: six test runs were off, from 17 to 561 values each. The differences were 1, or up to 4 with the contrast stretched.
  - Cause: the original adds up the blur weights before rounding them. Ours rounded first.
  - Now: 0 off.
  - This also fixes the one-value difference in Gauze 20 / 90 / 10 that F50 noted. Its checksum in the tests is now the original's.

## What failed or misled

- The first photo batch looked badly wrong. Crackle, Emboss and Oil Painting showed the picture unchanged.
  - Cause: the script pressed Apply before the effect had finished.
  - The second batch waited until the app was idle.
- Some jobs in the first batch failed because the app had closed.
- Rustfmt and clippy are missing for the current toolchain.
  - The system rustfmt was used, and clippy from a private copy in the target folder. Clippy has no warnings for the effects.

## Difference from the original

| Check | Runs | Difference now |
| --- | --- | --- |
| Sepia, 10 colours, opaque test picture | 10 | 0 |
| Sepia, 3 colours, see-through test picture | 3 | 0 |
| All 14 effects, 640 x 480 lake photo | 14 | 0 |
| All 14 effects, 2880 x 1800 desert photo | 14 | 0 |
| Large photo extras: Sepia 00c878, Mosaic 7, Gauze Desaturated, Watercolor both boxes | 4 | 0 |
| Mosaic 7, see-through test picture | 1 | 679 alpha values off by 1, kept on purpose (see F50) |

## Not verified

- Photos with settings other than the ones listed above.
- A large see-through photo.
