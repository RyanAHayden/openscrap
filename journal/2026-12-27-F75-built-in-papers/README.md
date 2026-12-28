# F75: built-in backgrounds and paper scraps

The repo now has its own backgrounds and paper scraps, in `assets/`. Our own program made them, and they carry a CC0 licence.

## What was done

- 19 backgrounds in 4 sets, 2400 x 2400 pixels.
- 36 paper scraps in 12 sets, 800 x 800 pixels, tiled without a seam.
- 16 set icons, 100 x 100 pixels.
- `examples/make_papers/`: the generator that makes every picture from numbers. Run it with `cargo run --release --example make_papers`.
- `tests/builtin_papers.rs`: decodes every picture and checks:
  - the sizes,
  - the icons,
  - the seams on the paper scraps,
  - that each picture and set name is written in `assets/LICENSES.md`.
- `assets/LICENSES.md`: provenance, licence and the names of every picture.
- `research/built-in-papers.md`: the decisions on size, quality and counts.

## Checked by looking

- Contact sheets of all pictures.
- 1:1 crops, to see the grain and the edges.
- Paper scraps rolled by half, to see the seams.

## Not verified

- The pictures were not seen in the running app. The app reads `assets/` only once F73 (the built-in content loader) lands.
- Not printed on paper.
