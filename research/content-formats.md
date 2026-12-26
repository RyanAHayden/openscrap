# Content file formats (Scrapbook MAX! 2.0, build 2.0.7.0)

Source: the user's install under Wine (`context/wine-full/.../Scrapbook MAX! 2.0`). Method: `file`, `od`, `unzip`, reading the XML.
Dumps are in git-ignored `context/dumps/r3/`. Short answer: **nothing in the content is a secret format.** Images are PNG/JPEG,
archives are ZIP, documents are XML text. Only the extensions are renamed.

## Summary

| Kind | Extension | Real format | Where |
|---|---|---|---|
| Paper scraps (textures) | `.jpg`, a few `.png` | standard JPEG / PNG, mostly 100x100 px swatches (a few 400x400 up to 510x470) | `Gallery/Images/Paper Scraps/<set>/` |
| Backgrounds | `.jpg` | standard JPEG, 2400x2400 at 200 dpi (the 12 in page) | `Gallery/Images/Backgrounds/<theme>/` |
| Embellishments | `.png` | standard PNG, 8-bit RGBA (sizes vary: 66x66 to 650x1111), some interlaced | `Gallery/Images/Embellishments/<theme>/` |
| Shapes (masks) | `.png` | standard PNG, 8-bit **grayscale** (500x500, 800x800, 806x606, ...) | `Gallery/Images/Shapes/{Fancy,Objects}/` |
| Photos (samples) | `.jpg` | standard JPEG | `Gallery/Images/Photos/` |
| Folder icon | `_sbmax.jpg` | standard JPEG 100x100, one per folder | in every gallery folder |
| Music | `.ogg` | standard Ogg Vorbis | `Gallery/Audio/Music/` |
| Template | `.sm2t` | **ZIP** (not encrypted; `_sbm_template.sbm` stored deflated) | `Templates/` |
| Project | `.sbm` | **XML text**, ISO-8859-1, CRLF | user's Projects folder |
| Project thumbnail | `thumbnail.dat` | JPEG or PNG 136x136 (sniff) | beside the `.sbm`, inside a `.sm2t` |
| Dialog artwork | `.izp` | **ZIP** of PNG/JPG button states | `Data/` |
| Splash / error art | `.jpi` | JPEG (`splash.jpi`, 750x550) or PNG (`err_dlg.jpi`, 485x54): the extension does not say which | `Data/` |
| Small icon art | `_blank.dat`, `wmproj.dat` | PNG 136x136 (RGB / RGBA) | `Data/` |
| Shell programs | `scrsav.dat`, `ssapp.dat` | UPX-packed Windows .exe (screensaver and slideshow players; the app copies and appends data) | `Data/` |
| Font list, page sizes, resource types, help map | `_fonts.xml`, `_page_size.xml`, `_res_types.xml`, `_help_map.xml` | plain XML | `Data/` |
| Spell check | `SpellUS.lex`, `Custom.dic` | not opened (see Not verified) | `Data/` |

## Gallery (papers, backgrounds, embellishments, shapes)

- **No catalog or index file.** The gallery is the folder tree: category folder, then a theme or set folder, then the images.
  The set name is the folder name. Each set folder has an `_sbmax.jpg` (100x100 JPEG): the icon the gallery shows for that folder
  (not checked against the UI; inferred from its name and size).
- `Data/_res_types.xml` lists the image types the app accepts when importing: bmp jpg pcx png tga tif wmf apm emf psd pcd gif;
  audio: wav ogg mp3. The gallery shipped by the app only uses jpg, png and ogg.
- Embellishments carry real alpha (RGBA PNG). A theme folder can also hold a paper `.jpg` (Crafty Charm has `Crafty Charm Paper 04.jpg`).
- Shapes are grayscale PNG masks. The template XML has `ApplyShape`, `InvertShape` and `ShapeFile` on every picture frame, so a
  shape is a mask applied to a photo (Hints of Autumn's embellishment folder also holds `photoshape-NNNN.png` files).
  White keeps, black is cut away (checked in F5 against the templates' page previews: see `gallery.md`). File names run `photoshape-0005.png` to `photoshape-0158.png`, plus names like `photoshape-airplane.png`.
- Counts: 13 backgrounds, 47 embellishments, 286 paper scraps, 120 shapes (see `install-layout.md`).
  The trial/full installer ships only a starter set; the retail booster packs are gone (see follow-ups).

## `.sm2t` template = ZIP

Opened with `unzip`. Entries, for "Crafty Charm" (12.5 MB, 5 pages) and "Hints Of Autumn" (same shape):

| Entry | What it holds |
|---|---|
| `_sbm_template.sbm` | the pages, as XML (same schema as a project, see below). One `<Page>` per template page |
| `_pagemap.xml` | one `<PageTemplate TemplateName="Crafty Charm Page 1" Thumbnail="_pgImage_0.jpg" PageName="Page 1"/>` per page (links a page to its thumbnail) |
| `_pgImage_N.jpg` | page thumbnails, JPEG 136x136 |
| `_filemap.xml` | `<FileMapItem FileToInclude="AutoPlay\Images\Crafty Charm 020.png"/>` per resource the pages use. When the name in the pages differs from the ZIP name, the item holds `<FileMapsTo>` with the page name; identical files are stored once. See `templates.md` |
| `_sbm_author_info` | `<AuthorInfo Copyright=".." Designer=".." Email="" Website=".."/>` (Crafty Charm: designer credited, (c) 2009 Indigo Rose) |
| `thumbnail.dat` | 136x136 picture (the template's picture in the New dialog): JPEG in Crafty Charm and Hints Of Autumn, **PNG** in Blank Scrapbook; sniff it |
| `Resources/AutoPlay/Images/*` | the pictures the template pages use (PNG/JPG, copied from the gallery) |

- "Blank Scrapbook" (6.7 KB) has the same layout with an empty `<FileMap/>`, one page of 1600x1600 (8 in at 200 dpi) and no `_pagemap.xml`.
- `_pagemap.xml`'s root element is `<FileMap>` too (not `<PageMap>`); read the `<PageTemplate>` children. Blank Scrapbook's `_filemap.xml`
  and `_sbm_author_info` have no `<?xml?>` line. Reader: `src/template.rs`.
- The first entries are stored, the rest deflated. No encryption, no password, standard ZIP (works with `unzip`, 7-Zip).
- "Layouts": the build has no separate layout format. A layout is a template page: a `<Page>` whose pictures are empty frames
  (`Object Type="3" Name="Photo1"`, `File=""`) and fixed embellishments.

## `.sbm` project / template XML (the main format)

Same schema for a saved project and for the page data inside a template. Root is `<DocumentData>`:

- `ProductVersion` (a template says 0.2.2.5 / 2.0.0.0, a project saved here says 2.0.7.0), `ProductID` (a GUID, the same in all samples),
  `IRProductName`, `ProductType` (`Commercial`).
- `<ProjectInfo>`: `<AudioBGMusic>` (`ShuffleMode`, `<Tracks>`), `<TemplateName>` (an absolute Windows path to the `.sm2t` used),
  `<Tags>` (comma list, e.g. "Feminine, Anniversary, Home"; the Blank template writes lowercase `<tags/>`: the reader must accept both).
- A saved project also has `<PublishLocations>` (six output paths) and `<MasterPipelineSettings>` (stroke/miter numbers). Templates have neither.
- `<Page Name Width Height Thumbnail>` (width and height in pixels) holding:
  - `<PageSizeData>`: Width, Height (inches), Resolution (dpi), `ResolutionUnit`, `HeightWidthUnit`. Presets are in `Data/_page_size.xml` (12x12 and 8x8 at 200 dpi, others).
  - `<Background Color="ffffffff" ShowImage TileImage ImageFile ImageAlpha>` (colour is RRGGBBAA hex).
  - `<GlobalShadow Enabled Angle Distance BlurRadius Color>` (in the project it is `<Shadow>`).
  - `<Object Type="N" Name Locked Pinned GlobalShadowEnabled>` repeated, in z-order (first = back, assumed).
- Object types seen in the Crafty Charm template: `3` picture frame or embellishment (80 of 85; `<Image Type="0">` with `File=""` is an empty photo frame,
  `<Image Type="2" File="AutoPlay\Images\...png">` is an embellishment); `2` journal text; `6` ribbon (bendable) text.
  Other types exist (the app has more tools) and were not seen.
- A picture object holds `<Shadow>`, `<Image ... File Alpha ApplyShape InvertShape ShapeFile>`, `<Transforms FlipX FlipY BGColor SourceWidth SourceHeight>` with
  `<Preadjust Zoom OffsetX OffsetY PatternScaleX PatternScaleY>` and `<CropTransform ScaleX ScaleY>` each with a 2D affine `<Matrix sx shy shx sy tx ty>`,
  `<AdjustColor Enabled Hue RelativeHue Saturation RelativeSaturation Lightness>`, and `<InteractiveRectangle>` (`<Points>` four corners in page pixels,
  `<Handles/>`, `<Segments Closed>`, `<RectangleSettings AspectRatio MaintainAspectRatio>`). The four points, not x/y/w/h, give position and rotation.
- Text and ribbon objects add `<Font>`, `<Fill ColorOne ColorTwo FillStyle PatternImage>`, `<Outline>`, `<Text>`, `<Spacing>`, `<Alignment>`,
  and for ribbon text `<InteractiveBendableText>`, `<InteractivePolyline>`, `<InteractiveSmoothedPolyline>`, `<SmoothedPolyline>`.
- Paths: `File` values are relative with backslashes (`AutoPlay\Images\x.png`), resolved against the project's `Resources/` folder.
  A new project folder holds `Resources/AutoPlay/{Audio,Images,Images/Resized}`; a project is the `.sbm`, `thumbnail.dat` and that folder.

## `.izp`, `.jpi`, `.dat` (internal)

- `.izp`: plain ZIP of UI images. `create.izp` holds `bg.jpg` and per-button state PNGs (`ok_norm/over/down/disabled.png`, `cancel_*`, `more_*`).
  Not content; useful only if the UI skin is ever to be matched. `intro.izp`, `newpage.izp`, `open.izp` are the same kind (not unpacked).
- `.jpi`: an image with a changed extension; sniff the first bytes (JPEG `FF D8`, PNG `89 50 4E 47`).
- `.dat`: sniff each. Seen: PNG, JPEG, and UPX-packed Windows executables.

## What a reader needs

Everything above is readable with ordinary crates (`image` for PNG/JPEG, `zip`, an XML parser). No custom codec, no decryption.
R13 saved a rich project from the app (see `project-format.md`, R13 findings), so the element list and the z-order check now come from the app's saves. Open items: `project-format.md`, Open questions.
Shape mask polarity (white keeps) and object type 1 (`Caption`) were settled in F5 from the templates' page previews: see `gallery.md`.

## R9 findings: Hints Of Autumn and the other archives

Read from `Hints Of Autumn.sm2t` (5 pages, 78 objects, the richest file on this install) and the three other `.izp` files.

- **Schema is identical to Crafty Charm.** Same element set (no new element names). Every `Page` has `<Background ShowImage="1" TileImage="0" ImageFile="AutoPlay\Images\BG_*.jpg" ImageAlpha="255" Color="ffffffff">`: a page background picture, not tiled.
  All pages 5 x `ResolutionUnit` 0 and `HeightWidthUnit` 1. `<Tracks/>` empty. No `Locked`/`Pinned` = 1 anywhere (78 x `0`/`0`).
- **Object types in this file:** 71 x type 3, 6 x type 2 (journal), 1 x type 1 (caption, with `<InteractiveStretchableText>`). No type 6 (ribbon), no 30 (group), no 4/5.
  The only types seen in any file on this machine stay 1, 2, 3, 6. Type 3 splits by `Image Type`: **0 photo** (13, always `File=""`), **1 paper scrap** (17), **2 embellishment** (44): confirms the R2 table.
- **Z-order: first in file = back, last = front, consistent with the templates' design.** Per page the order is: paper scraps, then photo frames, then embellishments (frames, eyelets, brads, ribbons), then journal text and brads last.
  Frames and eyelets always come after the photos they surround. Not proved on screen here (R2's live check already did: later draws over earlier).
  Page 5 (index 4) starts with two photo frames before its paper scrap: a photo can sit behind a paper.
- **Shape masks apply to photos and paper scraps, not only photos:** 12 of 71 images have `ApplyShape="1"` (3 photos, 9 paper scraps). `InvertShape` is `0` in all 71.
  Shape files are `AutoPlay\Images\photoshape-0030.png` (12 uses), `photoshape-0009.png` (3), `photoshape-0102.png`, `Mask_Leaf04.png` (3), `Mask_QuarterRound_LL.png`. The `Mask_*` shapes are RGB PNG, not grayscale; the `photoshape-*` ones read as RGB too. Convert to luminance before use.
- **Mask polarity, third look:** `photoshape-0030` and `Mask_Leaf04` are black at the corners and white in the middle; `Mask_QuarterRound_LL` is mostly white (mean 200 of 255), white at the sampled corner and centre, so it also cuts away only a small black part. Every sample has its shape as the white region, so "white keeps". Matches F5. `InvertShape="1"` is now seen (R13, one sample): it removes the white part of the mask, so it flips the polarity.
- **Alignment** values seen: `Align` 0, 0.5, 1. `0.5` is centre, confirmed by the Centre button (R13). 0 and 1 (left, right) are still inferred. **`FillStyle`** 0 = solid (`ColorTwo` is then an unused default `0000ffff`), 1 = colour blend (`ColorOne`/`ColorTwo` differ; R13 confirmed it on a caption), 2 = image or pattern (`PatternImage` holds the path; R13, one sample).
- **Author info** (Hints Of Autumn): designer credited, (c) 2009 Indigo Rose, same shape as Crafty Charm.
- **`.izp` files:** `intro.izp` (7 entries: `background.png`, `create_/open_` x norm/high/down PNG), `newpage.izp` (10: `bg.jpg`, `bg_import.jpg`, `ok_*` and `cancel_*` x norm/over/down/disabled), `open.izp` (9: `bg.jpg`, `ok_*`, `cancel_*`). All plain ZIP of images, no other content type. Button state names are not uniform: `intro` uses `high`, the dialogs use `over`.
- **No rich saved project existed on the Wine install before R13.** Searched the Wine prefix (`users`, `ProgramData`, the app folder): there are no `.sbm` files, only the three templates. The richest project was therefore the Hints Of Autumn template. R13 made one with the running app: `r13-rich`, 8 saves, dumps in git-ignored `context/dumps/r13/`. It has ribbon text, a group, a shape, rotation, locks and an eraser (see `project-format.md`, R13 findings).

## Not verified

- Object-type meanings (1, 2, 3, 6) and z-order are read from names and file order in three templates (now including Hints Of Autumn), not checked in the app UI beyond R2's samples.
- Hints Of Autumn's `.sbm` was read by grep/regex counts, not by a full parse; the `.izp` files were listed, not unpacked or viewed.
- `Align` 0 and 1 (left, right) are inferred from values. `Align` 0.5 (centre) and `FillStyle` 0, 1, 2 were checked in the app by R13, one sample each. `InvertShape="1"` inverts the mask: R13, one sample, read from the dialog preview.
- Shape mask polarity was checked against the original's saved page previews (F5). R13 read the polarity in the app's dialog preview (one sample);
  `_sbmax.jpg` as the folder icon was not checked in the running app.
- `SpellUS.lex`, `Custom.dic`, `HTML_Template/`, the three `.gif`/`.bmp`/`.ico` files and the `.ogg` audio were not opened (not content for the editor; audio is standard by its extension and `_res_types.xml` only).
- `scrsav.dat` / `ssapp.dat` identified as UPX PE files by `file`, not unpacked.
- Gallery pack archive (`.smb`, `ScrapbookMAX2.GalleryArchive`): no vendor pack seen. It is a ZIP with `install.ini`, as the original's importer reads it on hand-made packs. See `research/templates.md`.
- Counts of element names come from one template (Crafty Charm); other templates may use more.
- R13 facts (`project-format.md`, R13 findings) are from one sample each. That includes the eraser file (`eraser_` + 8 hex digits, 8-bit grayscale), the Blur copy (`_1.png`) and the shadow angle formula.
- The app's reading of the R13 file (reopen) was not checked. The exe was not read again for R13.
