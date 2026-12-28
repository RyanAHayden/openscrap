# F73: built-in content, found without an install

openscrap now finds its built-in content and your own content with no install. An install, if there is one, still works beside them. C6a removes it.

## What was built

- Built-in content is found and used with no install. Your own content is found too, in `Documents/openscrap/{Gallery,Templates,Fonts}`.
- Files:
  - `src/builtin_content.rs`: finds the built-in content and your own, and unpacks the built-in content.
  - `build.rs`: puts `assets/` inside release builds.
  - `assets/README.md`: the layout and the rules for the content.
  - `src/gallery.rs`: `scan_galleries` treats several gallery folders as one.
  - `src/app.rs`: `use_content`, called at startup.
  - `src/app/picture_picker.rs`, `src/app/templates.rs`, `src/app/save.rs`: use your own content. `user_documents` is visible in the crate.
  - `tests/builtin_content.rs`: 9 tests.
  - `src/app/new_scrapbook.rs`: Rename and Delete are refused for built-in themes.
  - `GLOSSARY.md`: the term Built-in content.

## Decisions

- Search order for the built-in content:
  - `assets` beside the program.
  - `share/openscrap` beside its `bin`.
  - The repo's `assets`, in debug builds only.
  - Else the copy inside the program. It is unpacked to `<user data folder>/openscrap/content`. It is unpacked again only when the content changes.
- Only release builds carry the content inside. Otherwise about 50 test programs would each carry a copy.
- No new dependency. `build.rs` writes the list of files.
- `src/page_render/fonts.rs` is not changed. The page renderer already loads the `Fonts` folder of every folder that pictures are looked up in. Adding the content folders there is enough for drawing, measuring and small pictures.
- If you change or delete a file in the unpacked folder, it comes back when a new version changes the content.
- Files dropped from a later version are removed from the unpacked folder. Files the user put there stay.
- Built-in themes cannot be renamed or deleted: a new version would bring them back. The user's own can.
- If two folders have a set with the same name, both are listed.
- `assets/` has its README and the fonts of F77 for now. The other content comes with F74 to F78.

## Checked

- 9 tests in `tests/builtin_content.rs`. They use small made-up content, and they also read whatever is in `assets/`.
- A release build, copied elsewhere and started with an empty home, no display and a probe file in `assets/Fonts`: it unpacked the probe to `~/.local/share/openscrap/content`. The probe is gone again. It stopped there, as it had no display to open a window on.

## What failed

- The review found that built-in themes could be renamed and deleted in place, and that files a later version dropped lingered. Both are fixed and tested.

## Not verified

- Windows and macOS.
- Real built-in pictures and themes: there are none yet, so their look in the windows was not seen (F74 to F78 bring them).
