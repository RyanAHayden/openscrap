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
| `_filemap.xml` | `<FileMapItem FileToInclude="AutoPlay\Images\Crafty Charm 020.png"/>` per resource the pages use |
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
Open questions that need the app, not only the files: z-order and the full element list in a rich project.
Shape mask polarity (white keeps) and object type 1 (`Caption`) were settled in F5 from the templates' page previews: see `gallery.md`.

## Not verified

- Hints Of Autumn's `.sbm` and the three `.izp` files other than `create.izp` were listed, not read. They are assumed to match Crafty Charm and `create.izp`.
- Object-type meanings (1, 2, 3, 6) and z-order are read from names in two templates, not checked in the app UI.
- Shape mask polarity was checked against the original's saved page previews (F5), not by applying a shape in the running app;
  `_sbmax.jpg` as the folder icon was not checked in the running app.
- `SpellUS.lex`, `Custom.dic`, `HTML_Template/`, the three `.gif`/`.bmp`/`.ico` files and the `.ogg` audio were not opened (not content for the editor; audio is standard by its extension and `_res_types.xml` only).
- `scrsav.dat` / `ssapp.dat` identified as UPX PE files by `file`, not unpacked.
- Retail booster-pack formats (gallery pack archive, `ScrapbookMAX2.GalleryArchive`) were not seen: no sample on this machine. They are likely ZIP like `.sm2t`.
- Counts of element names come from one template (Crafty Charm); other templates may use more.
