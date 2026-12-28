# Built-in themes: decisions

Scope: the three themes in `assets/Templates/`.
Licence and names: `assets/LICENSES-templates.md`. Builder: `src/builtin_content/templates.rs`.

## What they are

- Three themes: Warm Craft, Everyday Bright and Botanical Journal. Each is a `.sm2t` file.
- Each has 4 pages, 12 x 12 inches at 200 dpi.
- Each page has empty photo frames, at least one caption and embellishments.
- Nearly every page has journal text to write over.
- Each file has a 136 x 136 JPEG thumbnail of its first page, and one per page.
- Each file is 2.5 to 3 MB. All three are about 8 MB.
- Blank Scrapbook sits beside them. The app always lists it.

## Decisions

- 12 inch pages.
  - The built-in backgrounds are made for 12 inches at 200 dpi (see `research/built-in-papers.md`).
  - Blank Scrapbook is 8 inches.
- "Optimize embellishment sizes" is off.
  - Pictures stay the gallery's own, so they can be enlarged.
- Three pages use a paper scrap tiled as the background, to save space.
- Captions are bold only where the font has a bold file.
- Fonts are named, not embedded.
- The four bundled Apache-licensed fonts are not used: Chewy, Permanent Marker, Satisfy and Special Elite.
  - The task asks for open fonts under the OFL.
- The builder is a repo tool. It is built into the test by `#[path]`, not into the app.
- The builder uses the app's own export code, so the files are what Export Template writes.

## Found: the page renderer loses pictures

- The first thumbnails lost backgrounds and some shapes.
- Cause: vello keeps pictures in one atlas of at most 8192 x 8192 pixels.
  - It holds the pictures of the last few drawings.
  - A picture of the next page that does not fit is left out, with no error.
- One renderer for all 12 pages lost pictures on 4 of 12.
- The builder now uses a fresh renderer for each page.
- One theme's 4 pages, drawn in order with one renderer, were all right.
- The app keeps one renderer for its whole life.
  - Going between scrapbooks or pages with big pictures may show this.
  - Filed as a follow-up. Not fixed here.

## Known gap: picture shapes on save

- Saving a page does not write a new picture's shape yet.
  - The known gap is noted at the top of `src/project_model.rs`.
- The builder writes the shape itself.

## Fixed after looking

- A caption lay over ferns.
- Stray lace showed.
- A tape strip was half hidden.

## How to remake

- Redraw the themes and thumbnails:
  - `cargo test --test builtin_templates -- --ignored write_the_templates`
- The thumbnails need a GPU.
