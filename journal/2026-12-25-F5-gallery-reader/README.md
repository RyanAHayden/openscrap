# F5 Gallery reader

The app can now read the install's gallery. It lists the categories and the sets, and it decodes the
pictures. The shape polarity and the object types from R3 are checked against the original's own page
previews. Details are in `research/gallery.md`, and one line in `research/content-formats.md` changed.

## What I did
- `src/gallery.rs`: scans `Gallery/Images` into categories (Backgrounds, Embellishments, Paper Scraps,
  Shapes, Photos). Folder names match ignoring case. A missing category is left out.
- Each folder in a category is a gallery set. The set name is the folder name.
- `_sbmax.jpg` (any case) is kept as the set's icon. It is not listed as a picture.
- Pictures right in a category folder stay on the category. Photos has no sets, so its pictures sit there.
- Only `.png`, `.jpg` and `.jpeg` are listed. Other files, such as `Thumbs.db`, are left out.
- Names sort ignoring case.
- Linked (symlinked) folders are not followed, so a link loop cannot hang the scan.
- Pictures decode with the `image` crate. I added it to `Cargo.toml` with only the png and jpeg features.
- `Gallery::from_install` loads the gallery. `Gallery::report` prints the counts.
- `tests/gallery_scan.rs`: builds a small fixture tree in a temp folder. It checks sets, files, icons,
  formats, decoding, a broken file, a missing gallery, case, and a link loop.
- `real_gallery_when_given` runs only when `OPENSCRAP_REAL_INSTALL` is set.
- Real run on `context/wine-full`: all 458 pictures decode. Counts: Backgrounds 11, Embellishments 45,
  Paper Scraps 274 in 12 sets, Shapes 118, Photos 10, plus 18 `_sbmax.jpg` icons.
- `research/gallery.md`: shape polarity and object types from R3, now checked.
  - Polarity: the leaf mask (white leaf on black, InvertShape 0) shows leaf-shaped paper on page 4 of
    Hints Of Autumn. So white keeps the shape. `Mask_Leaf04.png` is RGB, not grayscale.
  - 100 of the 118 gallery shapes are white on black.
  - Object types: 1 Caption (filled title text, newly seen), 2 Journal Text, 3 picture (Image Type 0 is a
    photo frame, 1 a paper scrap, 2 an embellishment), 6 Ribbon Text.
- `research/content-formats.md`: one line updated to match.
- Glossary: added the term "Gallery set".

## What I tried that failed
- Nothing failed.
- The Crafty Charm template has no applied shapes. Hints Of Autumn has 12, so I used that one.

## Not verified
- `InvertShape="1"` never appears in the templates. The inverted case is inferred, not checked.
- Polarity comes from the original's saved page previews. I did not apply a shape in the running app,
  because activation is not done yet.
- Which channel of an RGB shape file counts. I have only seen pure white and black masks.
- The gallery sort order the original shows.
- `_sbmax.jpg` as the folder icon is inferred from its name and size only.
- Object types 0, 4 and 5 were not seen.
