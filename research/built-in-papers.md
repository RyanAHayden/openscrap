# Built-in backgrounds and paper scraps: decisions

Scope: the pictures in `assets/Gallery/Images/Backgrounds/` and `assets/Gallery/Images/Paper Scraps/`.
Licence and names: `assets/LICENSES.md`. Generator: `examples/make_papers/`.

## Sizes and format

- Backgrounds are 2400 x 2400 JPEG at quality 85.
  - 2400 px is the 12 inch page at 200 dpi (see `research/content-formats.md`).
- Paper scraps are 800 x 800 JPEG at quality 88, and they tile without a seam.
  - A paper scrap is tiled at its own pixel size at 200 dpi.
  - 800 px keeps the repeats 4 inches apart.
- Icons are 100 x 100 JPEG, the size of the original `_sbmax.jpg` icons.
  - Each icon is a slanted band of each picture of its set, side by side.

## Counts

- 19 backgrounds in 4 sets.
- 36 paper scraps in 12 sets: three pictures per set.
- 16 icons: one per set.
- About 15 MB in all.

## Why the size is kept small

- A release build is to carry this content inside the program.

## Design choices

- Botanical backgrounds keep the middle of the page free for photos, except Winter Snowfall: its flakes cover the page.
  - Leaves and flowers are thick at the edges and thin in the middle.
- The generator is an example, not library code.
  - The app does not carry it.
  - It is run by hand to remake the pictures.
