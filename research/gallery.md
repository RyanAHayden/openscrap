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

### Checked in the running app (T7)

Full install under Wine (headless sway + Xwayland + Wine desktop, the R11 recipe in `research/activation.md`).
New blank scrapbook, toolbar Paper, Cloth > `cloth-aqua`, then in the **Paper Scrap Properties** dialog
(Settings tab, Options box): tick **Custom shape**, **Select...**, Objects > `photoshape-apple`.

- **Custom shape, Invert shape off:** the preview shows an aqua apple on the transparent checkerboard. White keeps,
  black is cut away. Same as the template previews.
- **Invert shape on:** the preview shows an aqua square with an apple-shaped hole. **Black keeps, white is cut
  away.** The page shows the same after OK.
- Saved project: `ApplyShape="1" InvertShape="1" ShapeFile="AutoPlay\Images\photoshape-apple.png"`; the shape
  file is copied into the project's `Resources/AutoPlay/Images/` next to the paper.
- **Grey is partly see-through:** Fancy > `photoshape-0040` (white square with blurred wavy edges) gives soft,
  half-transparent edges, so the mask is a graded alpha, not a black/white threshold.
- Invert shape is greyed out until Custom shape is ticked.
- Screenshots: `context/screenshots/t7/` (git-ignored); saved project: `context/dumps/t7/T7shape/`.

## A shape on a photo, compared with openscrap (T18)

Photo Properties (double-click a photo) has the same Options box as a paper scrap: Custom shape, Select..., Invert shape.
T18 put Objects > `photoshape-arrow23` (white arrow on black, white bars above and below) on a 300 x 200 photo.

- **Invert off:** the photo shows only inside the white arrow; black is cut away, as on a paper scrap (T7). The shape is
  stretched to the photo's frame (the 806 x 606 mask on a 3:2 photo), not cropped.
- **Invert on:** the photo shows everywhere the mask is black, including the corners; the arrow becomes a hole. The white
  bars above and below the arrow in the mask cut thin strips off the photo's top and bottom too.
- The shape is applied after the eraser (the Eraser dialog shows the unshaped photo), turns with the photo, and does **not**
  flip with it (see `research/project-format.md`, T18 findings).
- **openscrap (T18):** the page renderer did not apply shapes then. Opened in `openscrap --editor`, the same saved project
  showed the whole photo rectangle: no shape, no invert, no eraser, and no flips (the turn was right). Screenshots:
  `context/screenshots/t18/` (`06-shape-preview.png`, `08-invert-preview.png`, `19-rotated.png` for the original,
  `20-openscrap.png`; git-ignored).
- **openscrap (F26):** the page renderer now draws each picture's flips, eraser and shape (`PictureLook` on the page item,
  `draw_with_look` in `src/page_render.rs`): the masks are turned into grey by brightness times opacity, stretched over
  the frame, and used as luminance masks. On T18's `5-flipxy` save (both flips, inverted arrow shape, one eraser stroke)
  ours keeps and cuts the photo where the original's 145% screenshot (`15-crop.png`) does at 99.6% of the pixels
  (`tests/page_render_masks.rs`). Paper scraps get the same look.
- **Paper scraps and embellishments in the original (T28, T31):** two hand-made projects opened in the original at 64%
  (`context/dumps/t28/`, screenshots `context/screenshots/t28/`, git-ignored).
  - A shaped paper scrap (Objects > `photoshape-apple`) is cut to the shape, the bricks tiled level inside it.
  - An embellishment is **never cut by a shape**: one saved with `ApplyShape="1"` (plain or inverted) is drawn whole,
    as Embellishment Properties has no Custom shape. openscrap now draws embellishments without their shape too,
    and keeps the shape in the page model so saving writes it back.
  - An embellishment's eraser and Flip Horizontal are drawn, as on a photo.
  - A flipped paper scrap mirrors its tiles in its frame, and its shape is not mirrored (as on a photo).
  - A paper scrap turned 30 degrees tiles from its own corner, the tiles turned with it (B3's guess was right).
  - openscrap matches each of these: mean colour difference 2.3 (turned) and 2.7 (flipped) of 255 against 50 and 32
    when moved half a brick; the shaped scrap and both embellishments are drawn and cut alike at 99.4% or more of
    their pixels (`tests/page_render_tiles.rs`, `tests/page_render_masks.rs`).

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

## Built-in shapes (F74)

openscrap ships its own Shapes set: `Gallery/Images/Shapes` with five sets. Drawn by `src/builtin_content/shapes.rs` (the Faded set by its child module `faded.rs`), licence in `assets/LICENSES-shapes.md`.

- Sets and counts: Basic 17, Fancy 16, Frames 19, Objects 22, Faded 24 (98 shapes). Each set has an icon, `_sbmax.jpg`.
- Each shape is an 8-bit grey PNG. White keeps, black cuts away, as in the shipped gallery.
- The longer side is 1600 px: an 8 inch photo at 200 per inch.
- A 4 px black border, so an edge is never cut off at the picture's edge.
- Fade shapes keep the 4 px black border too, so sides that do not fade are cut 4 px in, crisply, like the other sets.
- Fades use a smoothstep curve (gentle at both ends), so no line shows where a fade begins.
- Fade reach: one-side fades cover half the way across, two-side fades a third each, all-side fades 12%, 26% and 46% of the shorter side.
- Grey is used only on outlines, except the Faded set, Soft Rectangle and Soft Oval (blurred) and the Torn shapes (torn fibres half showing, 45%).
- Icons are 100 x 100 JPEG, showing four shapes of the set.
- Shape names are unique across sets, because a scrapbook keeps its shapes in one Resources folder.
- The shape is stretched to the photo's frame, so some shapes come in wide and tall versions (Oval and Oval Tall, Gift Tag and Gift Tag Tall, and so on).
- `tests/builtin_shapes.rs` checks the set. The keep range is 30% to 99%.

## Not verified

- Whether brightness, red or alpha of an RGB shape file is used: only white, black and grey masks were tried (T7).
- The exact grey-to-alpha curve (linear or not): judged by eye from the dialog preview, not measured.
- The grey-to-alpha curve of openscrap's shape rendering (ours is linear in the mask's brightness) was not measured
  against the original; the shapes compared (T18, T31) are white and black with soft edges only.
- Gallery sort order: the reader sorts sets and pictures by name ignoring case; the order the original's gallery
  shows was not checked. `_sbmax.jpg` as the folder icon is still inferred from its name and size.
- Object types 0, 4 and 5, if they exist, were not seen.
