# Gallery, shape masks and object types

Findings from F5 (gallery reader). The file formats are in `content-formats.md`; this note adds what the
reader found and what R3 left open.

## Gallery tree (as `src/gallery.rs` reads it)

- `Gallery/Images/<category>/<set>/<picture>`. Categories: Backgrounds, Embellishments, Paper Scraps, Shapes, Photos.
  The set name is the folder name. No folder deeper than the set in the shipped gallery.
- `Photos` has no sets: its 10 JPEGs sit right in the category folder, and it has no `_sbmax.jpg`.
- Every set folder has one `_sbmax.jpg` (18 in all); category folders have none.
- Pictures (not counting `_sbmax.jpg`): Backgrounds 11 (Crafty Charm 5, Hints of Autumn 6), Embellishments 45 (26, 19),
  Paper Scraps 274 in 12 sets, Shapes 118 (Fancy 56, Objects 62), Photos 10. All 458 decode with the `image`
  crate (PNG and JPEG); the counts in `content-formats.md` include the `_sbmax.jpg` icons.
- Only `.png` and `.jpg` occur. The reader lists `.png`, `.jpg` and `.jpeg` (any letter case) and leaves other files out.

## Shape mask polarity: white keeps

Checked against the original's own rendering: each `.sm2t` template holds `_pgImage_N.jpg`, the page as the
original drew it. In "Hints Of Autumn":

- Page 4 has three paper scraps with `ApplyShape="1" InvertShape="0" ShapeFile="...Mask_Leaf04.png"`. The mask is a
  white maple leaf on black; the page preview shows leaf-shaped paper. So with `InvertShape="0"`, **white = keep,
  black = cut away**.
- Page 1's frames use `photoshape-0030.png` (white square with wavy edges on black); the preview shows wavy-edged frames.
- `Mask_Leaf04.png` is 8-bit **RGB**, not grayscale: a shape file need not be grayscale (brightness is likely what counts).
- `ApplyShape="0"` with a `ShapeFile` set (8 objects) shows no shape: the file is remembered but not applied.
- The shipped gallery shapes follow the same rule: of 118, 100 have a black corner pixel (white shape on black);
  13 are black both at the corner and the centre (rings and outlines) and 6 are white at the corner.

## Object types

`<Object Type>` values seen in the two templates:

| Type | Name prefix in the templates | What it is |
|---|---|---|
| 1 | `Caption` | title text with a fill (Hints of Autumn's "Hints of Autumn" title, filled with `wood-017.jpg`, `FillStyle="1"`) |
| 2 | `Journal Text` | journal text box |
| 3 | `Photo`, `Embellishment`, `Paper Scrap` | a picture object; `<Image Type>` says which |
| 6 | `Ribbon Text` | bendable ribbon text |

`<Image Type>` inside a type 3 object: `0` photo frame (`File=""` until the user picks a photo), `1` paper scrap,
`2` embellishment. Types 0, 4 and 5 of `<Object>` were not seen.

## Not verified

- `InvertShape="1"` was not seen in any template, so the inverted case is inferred (black keeps), not checked.
- Polarity was read from the original's saved page previews, not by applying a shape in the running app (activation
  is not done yet; the previews are the original's own output, so the result should match).
- Whether brightness, red or alpha of an RGB shape file is used: only white/black masks were seen.
- Gallery sort order: the reader sorts sets and pictures by name ignoring case; the order the original's gallery
  shows was not checked. `_sbmax.jpg` as the folder icon is still inferred from its name and size.
- Object types 0, 4 and 5, if they exist, were not seen.
