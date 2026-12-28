# F78: starter themes

openscrap now comes with three starter themes, in `assets/Templates`: Warm Craft, Everyday Bright and Botanical Journal. About 8 MB in all. Blank Scrapbook stays in the app's list.

## What

- Each theme has 4 pages, 12 x 12 inches at 200 dpi.
- Every page has empty photo frames, at least one caption and embellishments. Nearly all have journal text to write over.
- Each file has a 136 x 136 JPEG thumbnail of its first page, and one per page.
- Builder: `src/builtin_content/templates.rs`. The app does not carry it.
- `tests/builtin_templates.rs` has 6 checks:
  - The thumbnails.
  - Every page's contents.
  - A new scrapbook from each theme is drawn, all pages, not only page 1. It matches the thumbnail, and saving and rereading it changes nothing.
  - The New Scrapbook window lists them.
  - Only our pictures and OFL fonts are used.
  - The files equal what the builder lays out. Thumbnails are left out of this compare, because GPUs and the system font differ.
- One ignored test rewrites the files: `cargo test --test builtin_templates -- --ignored write_the_templates`.

## Decisions

- Full reasons are in `research/built-in-themes.md`. The main ones:
  - 12 inch pages, to match the built-in backgrounds.
  - "Optimize embellishment sizes" is off, so pictures can be enlarged.
  - Only OFL fonts. The four Apache-licensed fonts are not used.
  - Fonts are named, not embedded.
- Licences: `assets/LICENSES-templates.md`.

## Tried and changed

- The first thumbnails lost backgrounds and some shapes. The page renderer's atlas was full, so pictures of later pages were left out.
  - One renderer for all 12 pages lost pictures on 4 of 12.
  - The builder now uses a fresh renderer for each page.
  - Filed as a follow-up: the app keeps one renderer, so it may show this too.
- Looking at the pages, three layout faults were fixed: a caption over ferns, stray lace, and a tape strip half hidden.

## Known

- Saving a page does not write a new picture's shape yet. The builder writes it itself.

## Checks

- Gate: passed on Linux with a GPU (all tests, format, clippy).
- A release build, which carries the themes inside the program, builds. It was not started.
- Looked at: all 12 pages, and the New Scrapbook window with the three themes in it.

## Not verified

- Opening the themes in the original app. Clean-room rule: it is not run.
- Windows and macOS were not run.
- No real photo was put into the frames by hand in the running app.
- Whether the running app's own window shows the lost-picture problem. It was only seen with the page renderer in the builder and test.
