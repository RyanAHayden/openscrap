# F50: picture effects

The 14 effects of the Image Effects window and menu now exist as plain functions. They are not wired to any menu yet.

## What I did

- Code:
  - `src/effects.rs`: the steps several effects share (lay on white, alpha, window sums, mixing).
  - `src/effects/basic.rs`: the 14 effects, each with its settings, defaults and limits.
  - `src/lib.rs`: lists the new module.
- Tests: `tests/effects_basic.rs` runs 64 results on an opaque picture and 14 on a see-through one, against checksums. 76 are of the original's results. Two are of ours (`o-gauze-20-90-10` and `a-mosaic-7`, see the table below), so the test does not catch those two differences.
- Research: `research/effects.md`. It says how a project stores an effect, the settings, how each effect works, and how it was measured.
  - Storage finding: an effect writes a new picture file, and its settings are not kept.
  - Grayscale and Sepia from the menu only set the colour adjustment.
- Docs: `research/ui-inventory.md` (Oil Painting blend setting, and a note on remembered settings and the see-through refusal). GLOSSARY.md (Picture effect added).

## Decisions

- Settings outside their range are held to it, as the window does.
- Blend edges is ticked by default. The UI inventory had it unticked. That was a remembered state.
- Oil Painting and Watercolor, given a see-through picture, return an opaque picture on white. The caller must refuse first, as the original does.
- Checksums are in git, not the test pictures. The pictures are git-ignored in `context/dumps/f50/original`.
- One rounding slip of the original is not copied (Mosaic 7 on the see-through picture, alpha of fully opaque tiles stays 255).

## What failed or misled

- Apply hangs under Wine, so the results came from a Windows VM.
- A first VM batch broke off when the window opened slowly. It was run again.
- The first runs' "defaults" were remembered settings, so the results looked wrong until Default was pressed.
- Clippy and rustfmt were missing for the current toolchain. The checks used a private copy under the worktree's target folder.
- PhotoCraft was not read. Nothing was copied from it. The functions match the original on our own runs, except the two differences below.

## Difference from the original

Runs are opaque + see-through.

| Effect | Runs | Difference |
| --- | --- | --- |
| Blur | 6 + 1 | 0 |
| Brightness/Contrast | 7 + 1 | 0 |
| Crackle | 8 + 1 | 0 |
| Emboss | 3 + 1 | 0 |
| Gauze | 7 + 2 | Gauze 20/90/10: one of 28,800 colour values off by 1 |
| Grayscale | 1 + 1 | 0 |
| Mosaic | 4 + 2 | Mosaic 7 on the see-through picture: 679 alpha values, each off by 1 |
| Oil Painting | 8 + 0 | 0 |
| Remove Scratches | 4 + 1 | 0 |
| Sepia | 1 + 1 | 0 |
| Sharpen | 4 + 1 | 0 |
| Solarize | 1 + 1 | 0 |
| Tint | 4 + 1 | 0 |
| Watercolor | 6 + 0 | 0 |

## Not verified

- Large real photos through the original. Only the 120 x 80 test pictures were run.
- Sepia with another colour than the default. That only its hue counts was read in the program, not compared.
- See-through pictures at settings other than the default, for most effects.
- Whether an alpha channel without any see-through pixels is also refused by Oil Painting and Watercolor.
- Whether menu Blur is 20 or 21 (the same picture either way).
- Speed on full-size photos.
