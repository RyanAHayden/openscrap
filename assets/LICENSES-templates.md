# Licence and provenance: built-in themes

These themes come with openscrap. They are the `.sm2t` files in `Templates/`.

## Licence

- The layouts are made for openscrap.
- Dedicated to the public domain under CC0 1.0: https://creativecommons.org/publicdomain/zero/1.0/
- Anyone may copy, change and use them, for any purpose.
- The pictures are the built-in gallery's own pictures, kept byte for byte.
  - Each one keeps the licence it has in `LICENSES.md`, `LICENSES-embellishments.md` or
    `LICENSES-shapes.md`.
- The fonts are named in the themes. They are not stored in the files.
  - Each font's licence is the SIL Open Font License 1.1.
  - Its licence text is in `Fonts/`.

## Themes

- Warm Craft (`Warm Craft.sm2t`)
- Everyday Bright (`Everyday Bright.sm2t`)
- Botanical Journal (`Botanical Journal.sm2t`)

Each theme has 4 pages, 12 x 12 inches at 200 dpi. Each file is 2.5 to 3 MB, about 8 MB in all.
Blank Scrapbook is not a file. The app always lists it.

## Fonts named

- Amatic SC
- Patrick Hand
- Bubblegum Sans
- Lato
- Great Vibes
- Crimson Text

## Where they came from

- `src/builtin_content/templates.rs` lays out each theme.
  - It uses the app's own export code, so each file is what Export Template writes.
- No photos went in. Pictures come only from `assets/Gallery`.
- No clipart went in.
- No AI image generator output went in.
- The layout code was written by Claude, an AI coding agent, for this project.
- Nothing was copied or traced from Scrapbook MAX! 2.
- No Scrapbook MAX! 2 template was used to make them.
- Nothing was looked at in Scrapbook MAX! 2 to make them.

## How to redraw

- Redraw every theme and its thumbnails:
  - `cargo test --test builtin_templates -- --ignored write_the_templates`
- The thumbnails need a GPU.
