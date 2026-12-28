# Project file format (`.sbm`), Scrapbook MAX! 2.0 build 2.0.7.0

Method: saved five small projects from the original under Wine (blank, paper, photo, caption, embellishment), diffed them,
and read the exe's save and load code in Ghidra (headless, 32-bit MFC exe). Dumps are in git-ignored `context/dumps/r2/`
(`s-blank`, `s-paper`, `s-photo`, `s-text`, `s-embel`, `ghidra/`). Short answer: **a project is a plain XML text file plus a folder of
copied pictures. No container, no compression, no encryption, no binary records.** The template XML inside `.sm2t` (see
`content-formats.md`) has the same schema, with a few older spellings (see "Template differences").

## Samples

Each sample adds one thing to the one before (so the diff of two neighbours is that thing). The blank one was written by the New dialog; each later one was made with Save As (new name), then Ctrl+S. Sizes are from the first full save of each; a later Ctrl+S only filled `Thumbnail` and, in `s-text`/`s-embel`, the caption's `Typeface` (see Caption).

| Sample | Size | What was added |
|---|---|---|
| `s-blank` | 1324 B | New > Blank Scrapbook (saved at once by the New dialog). No objects. |
| `s-paper` | 3265 B | Paper scrap `brick-001` (Gallery > Paper Scraps > Brick) |
| `s-photo` | 5076 B | Photo: a 300x200 JPEG gradient from outside the gallery |
| `s-text` | 6557 B | Caption "Hello" (default settings; the Font box was left empty) |
| `s-embel` | 8505 B | Embellishment `Crafty Charm 012` (Crafty Charm theme) |

Extra: `s-embel` saved again after dragging the embellishment, to see how a move is stored (see "Coordinates").

R12 added three more projects, saved by the original (dumps in `context/dumps/r12/`, task R12; the first five are R2's):

| Sample | What it holds |
|---|---|
| `r12-text` | Caption `Hello & <b> "q" caf` (typed with `& < > "`), Journal Text `Journal one & two` centred, Ribbon Text `Ribbon <r>` |
| `r12-pic` | Photo with a shape mask (`photoshape-0005`) from a file named `café.jpg`; a flipped, cropped and rotated photo; both in a Group; a second `test-photo.jpg` from another folder (name clash), Locked |
| `r12-pages` | Page 1 at 30 x 20 cm, 78.74 px/cm, tiled background picture; page 2 named `A&B p` in pixels, untiled background at 50% transparency; a Caption with Color Blend fill, shadow, outline and Pin; a right-aligned Journal Text; a music track, Random order |

## Container: the project folder

```
<Projects>\<name>\
  <name>.sbm              the project (XML)
  thumbnail.dat           JPEG 136x136, project picture for the Open dialog (not read back for the document)
  Pages\page.ptn          JPEG 136x136, thumbnail of page 1; page 2 is Pages\page_1.ptn, page 3 would be page_2.ptn (R12: seen for 2 pages)
  Resources\AutoPlay\Images\   a COPY of every picture the pages use (paper, photo, embellishment, shape, page background), plus a Resized\ folder
                               (empty for objects; a page background also gets a copy in Resized\)
  Resources\AutoPlay\Audio\    a copy of each background music track (R12: seen, `Court Composer (short).ogg`)
```

- Every file added to a page is **copied** into `Resources\AutoPlay\Images\` by its file name only (`brick-001.jpg`, `test-photo.jpg`,
  `Crafty Charm 012.png`; the file's own date is kept). Gallery shapes (`photoshape-0005.png`) and page backgrounds
  (`Crafty Charm Bkgd 01.jpg`) are copied the same way.
- **Name clash** (R12): a second, different file with the same name (`clash\test-photo.jpg` after `Documents\test-photo.jpg`) is stored as
  `test-photo_1.jpg` and the object's `File` says `AutoPlay\Images\test-photo_1.jpg`. The first copy is untouched. (R15, one sample: a third
  clash is `test-photo_2.jpg`, so the suffix counts up.) Importing the same file path twice gives one copy; a file with the same bytes from
  another folder also reuses the copy (see R15 findings).
- A picture whose file name has a non-ASCII letter (`café.jpg`) is copied under that name (UTF-8 on disk under Wine). In the `.sbm` the name is
  the single Latin-1 byte `E9`, not UTF-8 and not an entity: `AutoPlay\Images\caf<E9>.jpg`.
- Clearing a page's "Background image" tick keeps `ImageFile` and `ImageAlpha` in the XML and keeps the copied file in `Resources`; nothing was
  deleted by that. Which files the app deletes when an object that uses one is removed: deleting the object did not remove its file at once (R13). Unused files were gone after a later Page > Duplicate, Page > Add and save; which step did it was not isolated (see R13 findings).
- The New dialog writes the folder at once; a second project of the same name asks to overwrite.
- **Save As copies the folder, and the copies share the page-1 picture path of the old name** (see `Thumbnail` below).
  Resource copies made in one project showed up in the other projects of the same session (the app writes the whole resource set again).
  A reader must not assume `Resources` holds only what the project uses.
- `.sm2t` template = ZIP holding the same `.sbm` schema (`_sbm_template.sbm`); see `content-formats.md`.

## The `.sbm` file, byte level

- Encoding ISO-8859-1 (declared in the XML header), **CRLF** line ends, final line ends with CRLF, no BOM, no tabs, no indentation.
- Line 1 is the XML declaration and the root start tag on the **same line**, no space between them:
  `<?xml version="1.0" encoding="iso-8859-1"?><DocumentData>`.
- Written by the app's own XML writer, not a library: one element per line, elements with no children are `<X/>` (no space before `/>`),
  text elements are `<Tag>text</Tag>` on one line, attributes in a fixed order.
- Numbers: integers as `%d`; floats as the shortest round-trip C `%g`-style text with a **three-digit exponent** (MSVC): `4.286263797015737e-014`,
  `6.123233995736766e-015`, `-1.066433084276739e-014`, `7.06858347057703`. Page size inside `<PageSizeData>` is fixed `%f` (6 decimals: `8.000000`).
  Float noise like `399.9999999999999` is real data (rotation maths); a reader must accept any float text, a writer need not copy it.
- Booleans: `0` / `1`.
- Colours: 8 hex digits **RRGGBBAA**, lowercase (`ffffffff` white opaque, `000000bf` black 75%).
- Escaping (R12, seen in `r12-text` and `r12-pages`): in **attribute values** `&` `<` `>` `"` are written `&amp;` `&lt;` `&gt;` `&quot;`
  (caption `Text="Hello &amp; &lt;b&gt; &quot;q&quot; caf"`, page `Name="A&amp;B p"`). In **element text** `&` is `&amp;`
  (`<Text>Journal one &amp; two</Text>`); In element text `<` and `>` are `&lt;` and `&gt;` (R13, one sample), and `"` and `'` are **not** escaped there (R13). A reader should accept all five
  entities, plus numeric ones. The Page name box refuses `\ / : * ? " < > |` with a message; `&` is allowed.
- Characters with no Windows-1252 code never reach the file: the app's text boxes turn them into a best-fit letter or a plain `?`
  as they are typed (R15 `ő` to `o`; F14 `Ω` to `O`, and `Ж`, `中`, `✓` to `?`; see "F14 findings").
  A Latin-1 letter in a file name is written as one raw Latin-1 byte (see "Container").

### Byte account of `s-blank.sbm` (1324 bytes, all accounted for)

| Offset | Bytes | Line | Content |
|---|---|---|---|
| 0 | 59 | 1 | XML declaration + `<DocumentData>` |
| 59 | 42 | 2 | `<ProductVersion>2.0.7.0</ProductVersion>` |
| 101 | 63 | 3 | `<ProductID>{464A3546-6B47-4F3D-B18D-259B29D19F30}</ProductID>` (same GUID as every template; see "Load checks") |
| 164 | 51 | 4 | `<IRProductName>Scrapbook MAX! 2.0</IRProductName>` |
| 215 | 39 | 5 | `<ProductType>Commercial</ProductType>` |
| 254 | 217 | 6-13 | `<ProjectInfo>`: `<AudioBGMusic>` (`<ShuffleMode>0`, `<Tracks/>`), `<TemplateName>` absolute path of the `.sm2t` used, `<Tags/>` |
| 471 | 158 | 14-21 | `<PublishLocations>`: six empty path elements, in order `SSEXE_Filename, PDF_Filename, Images_Folder, SCNSAVER_Filename, HTML_OutputFolder, Video_Filename` |
| 629 | 221 | 22 | `<MasterPipelineSettings .../>` (11 attributes, all constant in every sample) |
| 850 | 62 | 23 | `<Page Name Width Height Thumbnail>` start tag |
| 912 | 196 | 24-30 | `<PageSizeData>`: Height, Width (inches, `%f`), Resolution (dpi), ResolutionUnit, HeightWidthUnit |
| 1108 | 90 | 31 | `<Background .../>` |
| 1198 | 100 | 32 | `<GlobalShadow .../>` |
| 1298 | 9 | 33 | `</Page>` |
| 1307 | 17 | 34 | `</DocumentData>` + CRLF |

(1307 + 17 = 1324; the line table was generated from the file, offsets are exact for line starts.) Every other sample is this
skeleton with `<Object>` blocks inserted between `<GlobalShadow/>` and `</Page>`; the diffs showed **no other change** except the
`Thumbnail` attribute, and `Typeface` in the caption (see below).

## Document structure and fields

```
DocumentData
  ProductVersion        text, "2.0.7.0" (a template says 0.2.2.5 / 2.0.0.0)
  ProductID             text, GUID above
  IRProductName         text, "Scrapbook MAX! 2.0"
  ProductType           text, "Commercial"
  ProjectInfo
    AudioBGMusic        ShuffleMode (0 Sequential, 1 Random), Tracks: one `<Track>AutoPlay\Audio\<file>.ogg</Track>` per track
                        (path relative to Resources\, R12; set in Publish To > Slideshow > Music... and saved with the project even
                        when the Slideshow dialog is cancelled; `PublishLocations` stayed empty)
    TemplateName        absolute Windows path of the .sm2t the project started from (the Blank theme gives the Blank Scrapbook path)
    Tags                comma list; a template writes lowercase <tags/>: accept both
  PublishLocations      six path elements (see above); empty until the user publishes
  MasterPipelineSettings  attrs WorldUnits MiterLimit InnerMiterLimit StrokeWidth StrokeStrokeWidth StrokeCap StrokeJoin
                          StrokeInnerJoin ContourWidth ContourJoin ContourInnerJoin (graphics-engine stroke defaults: 0,4,1.01,0,0,0,0,1,0,0,1)
  Page* (one per page, in tab order)
```

### `<Page Name Width Height Thumbnail>`

- `Name`: tab text ("Page 1"); a second page asks for a name (default "Page 2") and is added with the same size as the previous page.
  `Width`, `Height`: **pixels** (1600 = 8 in x 200 dpi). `<PageSizeData>` repeats the size in the chosen unit plus `Resolution`.
- Units (R12, Page > Settings > Size): `HeightWidthUnit` **0 = pixels, 1 = inches, 2 = centimeters**; `ResolutionUnit` **0 = pixels/inch,
  1 = pixels/centimeter**. `Height`/`Width` inside `PageSizeData` are in that unit (`%f`). Samples: 8 x 8 in at 200 (units 1/0, 1600 px);
  30 x 20 cm at 78.74 px/cm (units 2/1) gave `Width="2362" Height="1575"` (30 x 78.74 = 2362.2 down, 20 x 78.74 = 1574.8 up: **rounded to nearest**); the same page switched to
  Pixels wrote `Height 1575.000000`, `Width 2362.000000`, `HeightWidthUnit 0` and kept `Resolution 78.74`, `ResolutionUnit 1`.
  Non-square pages work (30 x 20). Switching only the size's unit to Pixels left `Resolution` as it was (one switch seen).
- `Thumbnail`: **absolute** path to `Pages\page.ptn`. Empty on the first save of a new project; filled on later saves. After Save As
  it can still name the *old* project's folder (seen: `s-paper` pointed into `s-blank\Pages\`). A reader must ignore it and use
  `<project folder>\Pages\page.ptn`; a writer should write it empty or correct.
- `<Background Color ShowImage TileImage ImageFile ImageAlpha>`: page colour RRGGBBAA, optional background picture (R12: seen),
  tile flag, alpha 0-255. With the picture on: `ShowImage="1"`, `ImageFile="AutoPlay\Images\Crafty Charm Bkgd 01.jpg"` (relative to
  `Resources\`, like object files). `TileImage="1"` repeats the picture at its own size (confirmed on screen); untiled it is stretched to the
  page. The dialog's Transparency 50 wrote `ImageAlpha="127"` (255 = opaque; 255 x (1 - 50/100) = 127.5, cut to 127). Unticking the picture
  sets `ShowImage="0"` but leaves `ImageFile`/`ImageAlpha` as they were.
- Several pages: one `<Page>` after the other, in tab order, each with its own `PageSizeData`, `Background`, `GlobalShadow` and objects
  (R12, two pages). A page's `Thumbnail` is the absolute path of its `Pages\page.ptn` (page 2: `page_1.ptn`).
- `<GlobalShadow Enabled Angle Distance BlurRadius Color>`: the page-wide shadow that objects with `GlobalShadowEnabled="1"` use.
  Defaults: enabled, angle `7.06858347057703` (= 2.25 pi: radians, 405 degrees = 45), distance 10 px, blur 8 px, colour `000000bf`.
- Then `<Object>` elements, **first in file = back, last = front** (confirmed on screen: later objects draw over earlier ones).

### `<Object Type Name Locked Pinned GlobalShadowEnabled>`

Order of attributes is fixed (from the save code: Type, Name, Locked, Pinned, GlobalShadowEnabled). `Name` is the default name plus a
counter: `Paper Scrap1`, `Photo1`, `Caption1`, `Embellishment1`, `Journal Text1`, `Ribbon Text1`.

`Type` is the object class id (1, 2, 6 and 30 read from the constructors in the exe, which name the classes; 3 inferred from the samples):

| Type | Class (from the exe) | Meaning | Seen in |
|---|---|---|---|
| 1 | text object | Caption (stretchable text) | `s-text` |
| 2 | paragraph object | Journal Text (wrapped paragraph in a box) | Crafty Charm template |
| 3 | image object | Photo, Paper Scrap, Embellishment (told apart by `Image Type`) | `s-paper`, `s-photo`, `s-embel`, templates |
| 6 | ribbon text object | Ribbon Text (text on a curve) | Crafty Charm template |
| 30 | group object | Group of objects | `r12-pic` (see "Group") |

Types 4, 5 and others were not found (not used by any saved sample; the exe may keep them for retired object kinds).

Child elements common to all objects, in this order: `<Shadow>` first. Then the kind-specific block, then (images and
journal) `<InteractiveRectangle>`.

- `<Shadow Enabled Angle Distance BlurRadius Color>`: the object's own shadow, same fields as `GlobalShadow`. `Enabled="0"` in all
  new objects here; ticking "Shadow" in the caption dialog wrote `Enabled="1"` with the same default angle/distance/blur/colour
  (R12). With `GlobalShadowEnabled="1"` and the object's own `Enabled="0"`, the page draws no shadow: only the object's own `<Shadow>` is drawn (see `research/picture-look.md`).
- `Locked` and `Pinned` (R12): Edit > Lock wrote `Locked="1"` on that object; Edit > Pin wrote `Pinned="1"`. Everything else on the object
  was unchanged. A locked object is skipped by Select All, so it is not pulled into a Group made from a Select All.

#### Picture objects (Type 3)

```
<Image Type File Alpha ApplyShape InvertShape ShapeFile ApplyEraser InvertEraser EraserFile>
  <ImageTransforms FlipX FlipY BGColor SourceWidth SourceHeight> <Preadjust Zoom OffsetX OffsetY PatternScaleX PatternScaleY><Matrix/></Preadjust> <CropTransform ScaleX ScaleY><Matrix/></CropTransform> </ImageTransforms>
  <EraserTransforms ...same shape...>   (SourceWidth/Height 0 when unused)
  <ShapeTransforms  ...same shape...>
</Image>
<AdjustColor Enabled Hue RelativeHue Saturation RelativeSaturation Lightness/>
<InteractiveRectangle> <Points> 4x <Point x y/> </Points> <Handles/> <Segments Closed="1"/> <RectangleSettings AspectRatio MaintainAspectRatio/> </InteractiveRectangle>
```

- `Image Type`: **0 photo, 1 paper scrap, 2 embellishment** (from the three samples). Empty photo frames in templates use `Type="0"` with `File=""`.
- `File`: path **relative to `Resources\`**, with backslashes: `AutoPlay\Images\brick-001.jpg`. Never absolute in these samples.
- `Alpha`: 0-255 opacity (255 = opaque; the dialog's Transparency 0 slider gives 255). `ApplyShape/InvertShape/ShapeFile` mask (shape from
  Gallery > Shapes), `ApplyEraser/InvertEraser/EraserFile` an erase mask (new in 2.0.7 compared with the template, which has no eraser fields).
- `ImageTransforms`: `SourceWidth/SourceHeight` are the picture's own pixel size (100x100 paper, 300x200 photo, 400x390 embellishment).
  Identity matrix `sx=1 shy=0 shx=0 sy=1 tx=0 ty=0` and Zoom 1, offsets 0, scale 1 in every sample before R12. Matrix attribute meaning
  follows the usual 2D affine order (sx, shy, shx, sy, tx, ty), as the names say.
- Flips are drawn from the Preadjust matrix, not from `FlipX`/`FlipY` alone: see `research/picture-look.md`.
- **Flip** (R12, Effects > Flip Horizontal): `ImageTransforms FlipX="1"` and the `Preadjust` matrix becomes `sx="-1" shy="-0" shx="0" sy="1"
  tx="<SourceWidth>" ty="0"` (300 for a 300-wide picture): the flip is mirrored about the picture's own width. Note the text `-0`.
- **Crop** (R12, Crop button in the Photo dialog, one corner dragged in): the corner points of the object become the new frame and
  `CropTransform ScaleX/ScaleY` plus its `Matrix` (`sx`, `sy` = the scale, `tx`/`ty` an offset in source pixels) change, e.g.
  `ScaleX="0.7762863534675546" ScaleY="0.7762863534675616"`, `Matrix sx=0.7762863534675617 sy=0.7762863534675616 tx=67.11409395973149 ty=0`.
  The frame was 233 x 155 px against a 300 x 200 source (ratio 0.776 = the scale), aspect ratio still 1.5 (Keep aspect on). How `tx` relates to
  the amount cut off was not worked out from one sample: a reader needs crop-with-offset samples to be sure. `Preadjust` (Zoom, Offset) stayed
  at defaults.
- **Rotation** (R12): there is no angle field. Rotating by dragging just outside a corner handle only moves the four
  `InteractiveRectangle` points: they stay in the order top-left, top-right, bottom-right, bottom-left **of the unrotated frame**.
  Sample: `(-22.53,61.15) (185.11,-44.32) (255.42,94.11) (47.78,199.57)`; the top edge runs by (207.6, -105.5), so the angle is
  `atan2(dy, dx) = -26.9 degrees` in page coordinates (y down), which on screen is **counter-clockwise** (the picture visibly tilted up to the
  right). So: angle (clockwise positive on screen) = `atan2(P2.y - P1.y, P2.x - P1.x)`. Points may lie outside the page (negative x, y).
  Size = distance between corners (233 x 155 here); no rounding to the page grid.
- **Shape mask** (R12, "Custom shape" > Select...): `ApplyShape="1"`, `ShapeFile="AutoPlay\Images\photoshape-0005.png"` (the Gallery file, copied
  into `Resources`), and `ShapeTransforms SourceWidth/SourceHeight` = the mask's pixel size (500 x 500, the Fancy shapes). `InvertShape` stayed 0
  (the "Invert shape" tick was not used). The photo itself (here 120 x 80) keeps its own rectangle; the mask is stretched over it.
  R13 saved an Objects shape and `InvertShape="1"`: see the R13 findings.
- A photo with a `File` name from another folder keeps only its name (see "Container"); `Alpha` stayed 255.
- `AdjustColor`: neutral values `Enabled=0 Hue=0 RelativeHue=1 Saturation=0 RelativeSaturation=1 Lightness=0`.
- `RectangleSettings AspectRatio` = width / height of the rectangle (1, 1.5 = 300/200, 1.0256 = 400/390).
  `MaintainAspectRatio="1"` is on for pictures.

#### Caption (Type 1)

```
<Fill ColorOne ColorTwo FillStyle PatternImage> <Transforms ...> </Fill>     colour or pattern fill (FillStyle 0 = solid in samples)
<Outline Color Thickness Visible/>                                             "ff99ccff", 0.05, 0
<InteractiveStretchableText Text Spacing DistBelowPath yFontAdjustment Baseheight TextWidth RectangleMode StretchTextToFit PreserveXScale>
  <Font Typeface Height Width Weight CharSet/>
  <Poly1 Closed="0"> <InteractivePolyline> <Points>2x Point</Points> <Handles/> <Segments/> </InteractivePolyline> <SmoothedPolyline Smoothness="1"/> </Poly1>   top line of the text box
  <Poly2 ...same...>                                                                                                                                          bottom line
  <Handles/> <Segments Closed="1"/> <RectangleSettings AspectRatio/>
</InteractiveStretchableText>
```

- Sample: `Text="Hello"`, `Font Height="100"` (px at page resolution), `Weight="700"` (bold is on by default in the caption dialog), `CharSet="1"`
  (DEFAULT_CHARSET), `Baseheight=96`, `TextWidth=247`, `yFontAdjustment=23`. Poly1 runs (0,0)-(247,0), Poly2 (0,96)-(247,96): **the
  text box is two horizontal lines, top and bottom, and the text is stretched between them**. `AspectRatio` = 247/96 = 2.5729.
- `Typeface` was `""` when the Font box was empty and `"Arial"` on the next save (the font box fell back to Arial; Arial is not installed
  under Wine, which caused a "font not found" warning on each open). Fonts are referenced by family name only; nothing is embedded.
- The caption has no `<Alignment>`/`<Text>` element: its text is an attribute here.
- F46: a caption's outline width is `Thickness` x the font `Height` in px. It is part of the font height, not of the box.
  `ContourWidth` in `OutlinePipeline` does not change a caption. It matters for journal and ribbon text only.
- F46: `Font` may carry `Italic="1"`, `Underline="1"` and `Strikeout="1"` when those are on.
- F46: `FillStyle` 2 is the image fill, for captions too. See `research/text-look.md`.

- Fill styles (R12, caption dialog "Style"): `FillStyle` **0 = Solid Color, 1 = Color Blend** (two colours, `ColorOne` top to `ColorTwo` bottom
  on screen: black to blue by default). The third entry, Image/Pattern, is `FillStyle` 2 (R13, one sample; `PatternImage` holds the path).
- Outline (R12, Advanced tab > Show outline): `<Outline Visible="1">` with `Thickness` unchanged (0.05) and a new element after
  the text block: `<OutlinePipeline WorldUnits="1" ContourWidth="5" ContourJoin="2" ContourInnerJoin="3"/>` (ContourWidth = the dialog's Thickness 5.0).
  Without an outline this element is absent.
- Text width follows the text (R12): "Fill" gave `TextWidth 146`, `Hello & <b> "q" caf` gave 916 (both `Baseheight 96`, font Height 100).

#### Journal text (Type 2)

R12 saved one (`r12-text`): `<Text>` (element, text content, `&amp;` escaped), `<Fill>`, `<Outline>`, `<Alignment Align>`, `<Spacing CharacterSpacing="1" LineSpacing="1.2"/>`,
`<InteractiveRectangle>` (the box; text wraps inside it, here 579 x 26.66 for one line), `<Font Typeface Height Width Weight CharSet/>`.

- `Alignment Align`: **0 = left, 0.5 = centre, 1 = right** (the three buttons under the text box; seen 0.5 and 1).
- `Font Height` is the point size converted at the page's resolution: 12 pt at 200 dpi gave `33.33333333333334` (= 12 x 200 / 72), so the template's 69.44
  is 25 pt. Weight 400 (bold is off by default here, unlike the caption's 700). On the 78.74 px/cm page the same 12 pt gave 32.81 =
  12 x (78.74 x 2.5) / 72: that fits a 2.5 cm-per-inch factor instead of 2.54, from one sample only; treat as unproven.
- The default box was 579 px wide (the page was 1600): a new object is not scaled to the page; the box height is the text height. The last
  corner has `-5.96e-015` noise, like the 6e-015 noise elsewhere.

#### Ribbon text (Type 6)

R12 saved one (`r12-text`): `<Fill>`, `<Outline>`, then `<InteractiveBendableText Text Spacing DistBelowPath yFontAdjustment PreventOverlapping OverlapMode>` holding `<Font>`
and `<InteractiveSmoothedPolyline Closed="0">` with `<InteractivePolyline>` (3 control points) and `<SmoothedPolyline Smoothness="1"/>`.
The text follows the smoothed curve through the points. New defaults: `Spacing 1`, `DistBelowPath -3`, `yFontAdjustment 0`, font 24 pt = `Height 66.67`,
`Weight 400`, points `(11.1,96.7) (177.8,63.3) (344.4,96.7)` (a shallow arch). No `<Alignment>`. `Text="Ribbon &lt;r&gt;"` (attribute escaping).

#### What `Font Height` means: the em size (R20)

**The saved `Font Height` is the em size in page pixels, not the Windows cell height (ascent + descent).** `Height / dpi x 72` is the point size and the font is drawn at that many points.

- Test: `context/dumps/r20.sbm` (git-ignored) opened in the original (Wine, private prefix copy `context/wine-r20`): a Journal text and a straight Ribbon text, both "HHHH" in `kawoszeh`, `Height="150"`, on the 200 dpi page.
  Screenshot: `context/screenshots/r20/kawoszeh-test.png`.
- kawoszeh (units per em 1000): capital H is 660 high, advance 604, ink from 18 to 550; hhea/win ascent 1018, descent 260 (cell 1.278 em); typo ascender 740.
- Measured at the view's zoom (0.718, from the box's left edge and the ribbon's baseline): H ink 71-72 screen px high and the four letters 255 px wide. Both give 109 screen px per em, which is 152 page px: **em = Height (150)** within 1-2%.
  A cell-height rule would give em = 150 / 1.278 = 117 and 84 screen px per em; the letters would be 77% of the measured size. Rejected.
- Journal and ribbon draw the same ink (same rows, columns 92 to 346), so both use the same size rule and the same advances (no extra letter gap at `Spacing 1`).
- Journal text: the baseline is 110 page px below the box's top at 150 em, i.e. about 0.74 em (kawoszeh's typo ascender is 0.74; its hhea/win ascent is 1.018, which would be 153 px). One sample; the rule for the first baseline is not settled.
- Crafty template's ribbon (`kawoszeh`, `Height 166.67` = 60 pt, path x 1439 to 2237): the 48% screenshot (`context/screenshots/f24/crafty-48.png`) has its ink from page x 1446 to 2194 (748 px; screen scale 0.48 assumed, page edge at screen x 17). Our render draws it at 60 pt and gets 1482 to 2224 (742 px). **The sizes agree (within 1%); the F23 gap is where the text starts.**
  The original starts the words at the path's first point (ink starts 7 px after it, the R's left bearing); we centre them on the path. One template, so treat "starts at the first point, not centred" as likely, not proven (the path is shorter than the words along the curve, which hides the difference; a longer path or an `Alignment` would settle it).
- The template's page image (136 px wide, columns 83 to 122) is not the same render as the running original's (columns 82 to 124 at the same scale); it is not a reference for sizes.

#### Group (Type 30)

R12 grouped two pictures (Edit > Group): one `<Object Type="30" Name="Group1" ...>` containing `<Shadow>`, an `<InteractiveRectangle>`
(the axis-aligned bounding box of the members' corner points, with `<Handles/>` and `<Segments Closed="1"/>` as for pictures;
`AspectRatio="1"` although the box is 278 x 244, so do not trust it) and `<Children>` holding the member `<Object>` blocks in full, in
the order of the page. Children keep **page coordinates** (not relative to the group). Name counter: `Group1`. A locked object was not
included (see Locked). Nested groups, ungroup depth and pinned or locked members: see "R18 findings" and "F14 findings".

- F33: `AspectRatio` is 1 until the group is resized or turned. After that it is width / height. openscrap does the same.
- F33: the group's `<Shadow>` is the page's, with `Enabled="0"`. The group has `GlobalShadowEnabled="1"` and `MaintainAspectRatio="1"`.
- F33: the name is `GroupN`, the lowest N that no object outside any group has. Names inside the group are kept.

## Coordinates and units

- **Everything is in page pixels** at the page's resolution (`Resolution`, 200 dpi here): origin **top-left of the page, x right, y down**.
  Points of a picture's `<InteractiveRectangle>` are the four corners in order top-left, top-right, bottom-right, bottom-left,
  so position, size and **rotation** are all in the corner points; there is no separate x/y/width/height/angle.
  A rotated object has corners that are not axis-aligned (the 6.1e-015 noise in samples is a rotation by a multiple of 90 or 0 done in floats).
- New objects: the paper scrap came in at 800x800 (half of the 1600 page; the 100x100 source was scaled 8x), the photo and embellishment at their
  **native pixel size**, all at (0,0). The caption at (0,0) with font height 100.
- A move changes only the four corner points: dragging `s-embel`'s embellishment changed
  `(0,0)-(400,390)` to `(554.28,412.49)-(954.28,802.49)` and nothing else (size kept: 400 x 390).
  So translation is **baked into the points**; the `Matrix` elements stay identity (they hold crop/zoom/flip, not placement).
  (The drag distance on screen did not map to a constant scale in my try, so the screen-to-page factor is not derived here.)
- Page `Width`/`Height` attributes are pixels; `PageSizeData` is inches + dpi. The preferences default is 8x8 in at 200 dpi.
  Other sizes live in the original's `Data\_page_size.xml` (see `page-geometry.md`).

## How content is referenced

- Pictures: `File` relative to the project's `Resources\` (always `AutoPlay\Images\<name>`), file already **copied** into the project, so a
  project is self-contained: no reference back to the gallery. Photos from anywhere are copied the same way.
- Page background picture: `Background ImageFile` (relative path, not exercised). Shapes and erasers: `ShapeFile` / `EraserFile` (R12 Fancy shape; R13 Objects shape and an eraser; the template stores them like `File`).
- Pattern fill of text: `Fill PatternImage` (same kind of path; R13: `AutoPlay\Images\brick-009.jpg`).
- Template: `TemplateName` is an absolute path on the author's machine and is information only (the project does not need it to open).
- Music: `AudioBGMusic Tracks` (empty in samples) and `Resources\AutoPlay\Audio\`.
- Fonts: by name, from the machine.

## Load checks found in the exe

- The loader compares `ProductID` with the Scrapbook MAX! 2.0 GUID; on a mismatch it shows a message box (text not read) and does **not**
  open the file as is. A writer must keep that GUID. (Seen in the load path; the box text and the next step were not read.)
- Before reading pages the loader checks the file is the right root element and resolves fonts; missing fonts only give the
  "following fonts ... could not be found" warning (seen live).
- The save path writes `Object` attributes in the order above (read in the exe), then lets each object class write its own children.

## Template differences (same schema, older writer)

- Image objects have `<Transforms>` instead of `<ImageTransforms>` and no `EraserTransforms`/`ShapeTransforms`, no `ApplyEraser` fields, and the `Image Type`
  distinction is the same. Pages have `<Shadow>` instead of `<GlobalShadow>` in the project form and carry no `PublishLocations`/`MasterPipelineSettings`.
  The reader must accept both element names (`Transforms`/`ImageTransforms`, `GlobalShadow`/`Shadow` on `Page`).
  (Statement from `content-formats.md` and checked here only against the Crafty Charm journal/ribbon objects: `Transforms` appears in Fill in both.)

## Open questions: status after R13

Answered by R12 (sections above, one sample each): `ResolutionUnit`/`HeightWidthUnit` values and non-square, metric pages; group children; `Locked`/`Pinned`;
page background picture; shape mask file; flip matrix; rotation storage; outline and Color Blend fill; alignment
values; music track element; two pages and `.ptn` naming; escaping of `& < > "` in attributes and `&` in element text; name clash in `Resources`;
journal and ribbon text as saved by the app.

Answered by R13 (sections below, one sample each unless said): `InvertShape="1"` (white is removed from the mask); an Objects-category shape saved like a Fancy shape; `Alpha` from the Transparency box; non-neutral `AdjustColor` (hue in degrees / 360, saturation and lightness in percent / 100); Grayscale and Sepia values; the eraser (`ApplyEraser`, `EraserFile`, a grayscale PNG); `FillStyle` 2 (image or pattern); rotation sign, now from two samples with opposite turns (R12 counter-clockwise, R13 clockwise); `"`, `'`, `<`, `>` in element text; the page names from Page > Duplicate and Page > Add, and the thumbnails `page.ptn`, `page_1.ptn`, `page_2.ptn`; the size of a template page (2400 x 2400); a pinned group; a Bendable caption. Resources cleanup: partly answered (unused files went after a later Duplicate, Add and save; see below).

Answered in part: crop (`tx` answered by R15, `ty` of a top crop not tested); font height to point
size (exact at 200 dpi, a guess on the cm page); accented letter (typed and saved in R15, see below).

Answered by R15 (sections below, one sample each): the meaning of the crop `tx` (pixels cut off the left edge); a third name clash (`_2`) and
the same file imported twice (one copy); Save As as the step that drops unused `Resources` files; typed `é`, `€` and `ő` and their saved bytes
(Windows-1252); Flip Vertical as `FlipY` plus a Preadjust matrix; Blur as a new file; Pixels as a page unit.

Answered by R19 (sections below, one sample each): top crop `ty`; `PublishLocations` after a real Images and PDF publish; the page size presets and the Pixels/cm resolution unit; Preadjust Zoom/Offset (no UI, always default). Nested groups were already answered by R18 and F14 and were not re-run.

Still open, with what was tried:

- ~~Blur on a photo, and Flip Vertical: not tried.~~ Answered by R15: Blur writes a new `_1` file that `File` points to; Flip Vertical is `FlipY="1"`
  with a Preadjust matrix.
- ~~Nested groups, and locked or pinned members of a group: not done. R13 could not put a group into a second group (Group stayed greyed).
  R15 did not retry.~~ Answered by R18 (one sample each): a group can hold a group; grouping clears a member's pin; a locked object cannot be
  picked up by Ctrl+click or rubber-band, so no group with a locked member was made. F14 found the route (Edit > Select > Inverse):
  grouping clears a member's lock, so a saved member always has `Locked="0"` (see "F14 findings").
- ~~Which step removes unused `Resources` files (Save, Duplicate or Add): not isolated in R13.~~ Answered by R15: Save As drops them; Save,
  Add page and delete do not. Whether Duplicate does too is not compared.
- ~~`é` (U+00E9) and characters above U+00FF typed into text: **not typed**.~~ Answered by R15: `é`, `€` and `ő` typed by remapping a real key
  (Alt codes and spare keycodes did not work). Characters with no Windows-1252 code, other than `ő`, were not tried. F14 tried
  `Ж`, `Ω`, `中` and `✓` in a caption and a journal box: `Ω` became `O`, the others `?` (see "F14 findings").
- ~~Crop: the meaning of the `CropTransform` offset (`tx`).~~ Answered by R15 for the left edge. ~~Still open: `ty` of a top crop (R15 had `ty` 0
  and did not test a top cut).~~ Answered by R19: `ty` is the source pixels cut off the top (one sample).
- ~~`PublishLocations` filled in (needs a real publish run, e.g. Slideshow OK or Images): not run.~~ Answered by R19 for Images and PDF; Slideshow, HTML, Screensaver, Movie, Photo CD, Slideshow CD not run.
- ~~A third name clash (`_2`?), and the same file imported twice: not tried.~~ Answered by R15 (one sample each, see above).
- `HeightWidthUnit` and `ResolutionUnit` of the Size tab's other presets: Pixels is answered by R15 (`HeightWidthUnit` 0, `ResolutionUnit` 0, 1600 x 1600).
  ~~Still open: the Pixels/cm resolution unit and the other presets, not saved. R13's 12 x 12 in page came from a template, not from the Size tab.~~ Answered by R19: the 13 presets from Data/_page_size.xml, and Pixels/cm saved once.
- ~~Zoom and Offset in `Preadjust`: not changed in any sample. R15 found no UI control for them in the photo dialog.~~ Answered as "no UI control found; default in every sample" by R19 (still unknown how a non-default value gets written).
- Blur strength variants: not tried (R15 ran one Blur only).
- ~~Whether R13's Duplicate cleanup differs from Save As: not compared.~~ Answered by R18 (one sample): Duplicate with a Save kept an unused
  picture, while Save As drops it (R15), so they differ.

## T18 findings: shape, eraser, flips and a turn on one photo, read by openscrap

T18 drove the original (2.0.7.0 under Wine, R11 recipe) on one 300 x 200 photo (`test-photo.jpg`, a copy of T21's `s-photo`
project) and saved after each step: `1-shape` (Custom shape, Objects > `photoshape-arrow23`), `2-invert` (Invert shape), `3-eraser`
(Effects > Eraser, one drag), `4-flipx` (Flip Horizontal), `5-flipxy` (then Flip Vertical), `6-rotated` (moved, then turned clockwise
by dragging just outside the top-right handle). Dumps: `context/dumps/t18/` (git-ignored). openscrap's reader (`src/project.rs`) reads
all six; `tests/project_saved_by_app.rs` checks the values below (on a hand-written copy always, on the real saves when
`OPENSCRAP_SAVED_BY_APP` names the folder), and the last save writes back to the same model.

### Eraser (answers T8's by-hand check)

- Before: `ApplyEraser="0" InvertEraser="0" EraserFile=""` and `EraserTransforms ... SourceWidth="0" SourceHeight="0"`.
- After one drag and OK, only two things change: `ApplyEraser="1" EraserFile="AutoPlay\Images\eraser_976f9e6f.png"` (`eraser_` plus 8
  hex digits, as R13) and `EraserTransforms SourceWidth="300" SourceHeight="200"` (the photo's pixel size). `InvertEraser` stays 0.
- The file is an 8-bit grayscale PNG of 300 x 200, white (255) where kept, black (0) along the stroke, all 256 greys at the soft
  edge (brush Softness 40 %). Same as R13's embellishment sample: white keeps.
- The Eraser dialog shows the photo **without** its shape; the shape is applied on top of the erased photo on the page.
- In openscrap: `Image::eraser` (`apply`, `invert`, `file`) and `Image::eraser_transforms` hold all of it. The page renderer draws it since F26 (`PictureLook::eraser`).

### Flips (answers T3's open point)

- Flip Horizontal: `ImageTransforms FlipX="1"`, Preadjust matrix `sx="-1" shy="-0" shx="0" sy="1" tx="300" ty="0"` (as R12).
- Then Flip Vertical: `FlipX="1" FlipY="1"`, matrix `sx="-1" shy="-0" shx="-0" sy="-1" tx="300" ty="200"`: both flips in one matrix,
  each mirrored about the source size.
- **The eraser flips with the photo:** `EraserTransforms` gets the same flags and the same matrix at each step.
- **The shape does not flip:** `ShapeTransforms` stays `FlipX="0" FlipY="0"` with an identity matrix; on screen the arrow keeps
  pointing left while the photo and the erased stroke turn over.
- **A flip does not touch the corner points.** The four `InteractiveRectangle` points are the same before and after both flips, so
  the corner order (top-left first, clockwise, of the unturned frame) does not depend on flips.

### Turn

- Turned clockwise after both flips: points `(1026.72,858.87) (1260.38,1047.02) (1134.95,1202.80) (901.28,1014.64)`. Sides stay 300
  and 200; the top edge is at +38.84 degrees (y down), so clockwise is a positive angle, as R13. `AspectRatio` became
  `1.499999999999999` (float noise). openscrap's page model (`ProjectPages::load`) reads the turn as 38.84 degrees.
- The first try at the turn, with the photo's corner on the page's top edge, did nothing; dragging outside a corner that sits on the
  page worked.

### Shape copy sizes

- `ShapeFile="AutoPlay\Images\photoshape-arrow23.png"`: the 806 x 606 gallery file is copied into `Images\`, and a 640 x 481 copy into
  `Images\Resized\`. `ShapeTransforms SourceWidth="640" SourceHeight="481"` names the resized copy's size.
- Invert shape changes only `InvertShape` (0 to 1).

## R19 findings: publish locations, crop, size presets, Preadjust

R19 drove the original (2.0.7.0, under Wine) with a copy of R15's "Copy of My Scrapbook" (3 pages, 6 photos on page 1), published it,
cropped a photo and changed a page size. Dumps are in git-ignored `context/dumps/r19/` (`pub-1.sbm`, `pub-2.sbm`, `crop-top.sbm`,
`crop-left.sbm`, `pxcm.sbm`). **Each fact is from one sample**, unless the line says otherwise.

### PublishLocations

- File > Publish To > Images (default folder `Documents\Scrapbook MAX! 2.0\Published Files\<project>\Images`, Preset Full Size, JPG,
  quality 90) wrote one JPG per page: `<project>-000-Page-1.jpg`, `-001-Page-2.jpg`, `-002-Page-3.jpg`. Then a box "Publish completed
  successfully!" with "Open output folder" checked.
- Save stayed greyed out right after the publish dialog. After the completion box was closed, File > Save was enabled: publishing
  marks the project changed.
- After Save, `Images_Folder` held `C:\users\<user>\Documents\Scrapbook MAX! 2.0\Published Files\r19-work\Images` (Windows path, no
  trailing backslash). The other five elements stayed empty (`pub-1.sbm`).
- Publish To > PDF (default file `...\Published Files\<project>\<project>.pdf`, Print resolution default) wrote the pdf; its box also
  has "Open PDF file". After Save, `PDF_Filename` held the full path of the pdf and `Images_Folder` was kept (`pub-2.sbm`). So each
  publish type sets its own element and keeps the others.
- The value is written only on Save after the publish. The path is the one in the dialog at OK.
- Not run: Slideshow (`SSEXE_Filename`), Screensaver (`SCNSAVER_Filename`), HTML (`HTML_OutputFolder`), Movie (`Video_Filename`),
  Photo CD, Slideshow CD. Expected to fill the element with the same name (by element name only); not seen.

### Top crop (`ty`)

- Photo 640 x 512, Object > Properties > Settings > Crop (Keep aspect on), top-middle handle dragged down 56 of 224 preview pixels.
  Saved `CropTransform` `ScaleX` = `ScaleY` = 0.74944, Matrix `sx` = `sy` = 0.74944, `tx` = 0, `ty` = 128.286 (0.25056 x 512).
  So `ty` is the source pixels cut off the top, and the scale is the kept fraction (1 - 128.286 / 512 = 0.74944). The preview scale is
  approximate (168 / 224 would give 0.75).
- The box also shrank from the right (Keep aspect); the left edge stayed. The kept edges are opposite the dragged handle: bottom and
  left for the top crop, right and top for the left crop.
- Check in source pixels: the top crop covers x 0 to 479.6 (0.74944 x 640) and y 128.29 to 512 (128.29 + 0.74944 x 512 = 512).
  So the matrix maps object coordinates to source pixels: source = scale x object + (`tx`, `ty`).
- On the same project, the left-handle crop (80 of 279 preview pixels) gave `sx` = `sy` = 0.71365, `tx` = 183.266, `ty` = 0 (same as
  R15). Check: 183.266 + 0.71365 x 640 = 640, the right edge.
- **Correction to R15**: in both new samples the object's `InteractiveRectangle` stayed 640 x 512, the full source size. The cropped
  region is enlarged to fill the object frame. So R15's object size of 456.73 x 365.39 for the left crop is not reproduced. R15's size
  was probably changed after the crop (not known).
- A writer should store the crop as scale plus (`tx`, `ty`) in source pixels, and keep the object frame at the user's object size.
- Right-edge and bottom-edge crops were not run (inferred: `tx` = `ty` = 0, scale only).
- Dragging the top handle on the page (not in the dialog) does not crop: it squashes the photo (resize with changed aspect).
  Ctrl+Z restores it.

### Page size presets and Pixels/cm

- `Data/_page_size.xml` of the install lists 13 presets. All have `Resolution` 200, `ResolutionUnit` 0 (Pixels/Inch) and
  `HeightWidthUnit` 1 (Inches): Large Scrapbook - Square (12 x 12), Regular Scrapbook - Square (8 x 8), Brag Book - Square (6 x 6),
  Letter - Tall (8.5 x 11), Letter - Wide (11 x 8.5), Large Photo - Tall (8 x 10), Large Photo - Wide (10 x 8 inches), Medium Photo -
  Tall (5 x 7), Medium Photo - Wide (7 x 5), Small Photo - Tall (4 x 6), Small Photo - Wide (6 x 4), Photo Card - Tall (4 x 8), Photo
  Card - Wide (8 x 4). So no preset uses Pixels/cm or a non-inch size; a preset only sets width, height and the name.
- Read from the file, not saved from the UI one by one. The Size tab list was seen only for the first entry.
- Size tab, Resolution unit combo: items "Pixels/Inch" and "Pixels/Centimeter". Choosing Pixels/Centimeter turned 200 into 78.74
  (= 200 / 2.54) and the preset into "Custom". After OK (No to "change the layout of your objects"), Save wrote for that page
  `<Resolution>78.740000</Resolution>`, `<ResolutionUnit>1</ResolutionUnit>`, `HeightWidthUnit` 1 and Height/Width 8.000000. The
  `<Page Width Height>` attributes stayed 1600 (the pixel size did not change). Other pages stayed 200 / 0.
- So `ResolutionUnit`: 0 = Pixels/Inch, 1 = Pixels/Centimeter. A reader treats `Resolution` as pixels per unit, and the `Page`
  Width/Height attributes as pixels.
- Not saved: Size unit Centimeters together with Pixels/cm (R12 already has a metric page); a size change with Yes to relayout.

### Preadjust Zoom and Offset

- `Zoom="1" OffsetX="0" OffsetY="0" PatternScaleX="1" PatternScaleY="1"` in every Preadjust of all about 50 saved projects in
  `context/dumps` (R2 to R19, including R13's pattern fill and flips). No sample has a non-default value.
- No control for them was found. The photo dialog has Settings (Crop, Keep aspect, Change Picture, Transparency, Custom shape,
  Invert shape, Shadow) and Advanced (Adjust color only). The Effects menu (and the Advanced... dialog, Blur etc.) bakes effects into
  a new file instead. The exe has no UI string called Preadjust.
- Status: unknown how a non-default value is produced. A reader should accept any value and apply zoom and offset to the fill
  (a guess, untested). A writer writes the defaults.
- F84 (openscrap): a paper scrap's pattern place is kept in the Matrix, and these five fields stay as read. See `research/picture-properties.md`, "A paper scrap's pattern (F84)".

### Nested groups

- Already answered by R18 and F14, not re-run.

## F14 findings: locked members, characters with no Windows-1252 code

F14 drove the original (2.0.7.0, under Wine, in a Wine virtual desktop) and saved one project, `flocked`, 6 times. Dumps are in
git-ignored `context/dumps/f14/` (`flocked-1.sbm` to `flocked-6.sbm`). **Each fact is from one sample**, unless the line says otherwise.
The Resources cleanup step (Save As) and nested groups were already answered by R15 and R18 and were not run again.

### Selecting a locked object

- Edit > Select has All (Ctrl+A), Deselect (Ctrl+Shift+A), Inverse, Next Object Below (Tab) and Next Object Above (Shift+Tab).
- Select All and Tab **skip** a locked object (Tab went from Caption3 to Caption1 past the locked Caption2).
- **Select > Inverse does pick up a locked object.** With Caption1 selected, Inverse selected the locked Caption2 and Caption3, and
  Group was enabled. A Ctrl+click on an unlocked object then adds it to that selection.

### Locked member of a group

- Grouping **clears a member's lock**: the locked Caption2, grouped with Caption3 through Inverse, was saved inside `Group1` with
  `Locked="0"` (`flocked-2`).
- Lock on a group (Edit > Lock, Ctrl+L) sets `Locked="1"` on the group only; its children stay `Locked="0"` (`flocked-3`), as Pin does
  (R18).
- A locked group put into a new group (Inverse, then Ctrl+click Caption1, then Group) was saved as `Group2` holding `Group1` with
  `Locked="0"` (`flocked-4`). So that is two samples of grouping clearing a member's lock.
- Ungroup (Ctrl+Shift+G) on `Group2` left `Group1` with `Locked="0"`: the old lock does not come back (`flocked-5`).
- So the app never writes a member with `Locked="1"`. A reader should still accept one (a hand-edited file), and a writer that copies the
  app sets a member's `Locked` to `0` when it groups.

### Characters with no Windows-1252 code

- Typed `x`, `Ж` (U+0416), `Ω` (U+03A9), `中` (U+4E2D), `✓` (U+2713), `y` by the R15 real-key remap, once into a caption and once into a
  journal box.
- Both text boxes showed `x?O??y` **while typing**, before OK: the conversion happens at input, not at save.
- Saved as `Text="x?O??y"` (caption, `flocked-1`) and `<Text>x?O??y</Text>` (journal, `flocked-6`), plain ASCII bytes `3F` and `4F`.
- So: a letter with a best-fit match becomes that letter (`Ω` to `O`, as R15 `ő` to `o`); anything else becomes `?`. The file never
  holds a character outside Windows-1252, and the lost character cannot be told from a typed `?`.

### Reopened in the original (T20)

T20 opened all six F14 saves (`flocked-1` to `flocked-6`) in the original again (2.0.7.0, Wine virtual desktop, a private prefix copy),
each from its own copy of the project folder, from the command line. Screenshots are in git-ignored `context/screenshots/t20/`, the
re-saved files in `context/dumps/t20/in/`.

- **Every file opened with no error.** The only message was "Missing Fonts: Arial". That comes from the Wine prefix having no Arial
  font, not from the files.
- Every object was drawn where the file puts it. The `x?O??y` caption and journal text showed as `x?O??y`.
- `flocked-3` (the group with `Locked="1"`, members `Locked="0"`): dragging the group did nothing. Dragging the unlocked `aaa` moved
  it. So the lock is read back, and it acts on the whole group.
- `flocked-2` and `flocked-4` (a member that was locked before grouping, saved `Locked="0"`): one click selected the whole group
  (`Group2` holds `Group1` in `flocked-4`). The group moved as one. So the cleared member lock stays cleared after a reopen.
- Each file was moved and the move undone, then saved again with File > Save (Save is greyed out until something changes). The
  re-save matched F14's save byte for byte, except for:
  - the page `Thumbnail` path, which is the new folder
  - an empty `Typeface=""`, which becomes `Arial`, as T12 saw
- So `Locked`, the group nesting and the `?`/`O` bytes all come back as they were saved.

## R18 findings: nested groups, pinned and locked members, Duplicate

R18 drove the original (2.0.7.0, under Wine) and saved one project, `r18-nest`, 4 times. Dumps are in git-ignored `context/dumps/r18/`.
**Each fact below is from one sample**, unless the line says otherwise.

### Nested groups (Type 30)

- A group selected together with another object (Ctrl+click on the second object while the group is selected) enables Group in the
  right-click menu (opened by right-clicking on the group). In R13 Group stayed greyed. With only one group selected, Group is greyed.
- Result saved as `<Object Type="30" Name="Group2">`, whose `<Children>` hold `<Object Type="30" Name="Group1">` (itself with its own
  `<InteractiveRectangle>` and `<Children>` of Caption1 and Caption4), followed by the other members, all in full, with page coordinates.
- Group2's `<InteractiveRectangle>` is the bounding box of all descendants (225.855,194.738 to 553.865,545.593 in that sample).
- Both groups have `Shadow Enabled="0"`, `Locked="0"`, `Pinned="0"`.
- Name counter: it reuses a free number. After Ungroup the next group was again `Group2` (Group1 still existed). Names within a
  project: GroupN.
- Ungroup removes only the outer group level: ungrouping Group2 left Group1 as a group (still ungroupable), and its former members as
  plain objects.
- Pin on a group: sets `Pinned="1"` on the group object only; the children's flags are unchanged (all `Pinned="0"`).

### Pinned and locked members

- Pinned member: an object pinned (right-click > Pin, `Pinned="1"`), then grouped by a rubber-band selection (drag from an empty page
  area around it and a group), was saved inside the group with `Pinned="0"`. After grouping, Unpin is greyed. So grouping clears a
  member's pin. (One sample.)
- A Ctrl+click on a pinned or locked object did **not** add it to the selection (Group stayed greyed). A rubber-band selection did add
  the pinned object, but not the locked one.
- Correction (F31): a Ctrl+click on a pinned object did add it; the outline was drawn round both objects. Group staying greyed is not proof.
- Locked member: a locked object (`Locked="1"`) is not picked up by Ctrl+click or by rubber-band selection, so it could not be put in a
  group. It stayed outside as `Locked="1"` (Caption3) at page level. A saved group with a locked member was therefore not produced by
  this route. The `Locked` attribute of member objects exists in the format, but the UI route to one was not found.

### Duplicate and Resources

- A photo from the gallery was placed and saved. The file `Resources\AutoPlay\Images\bunny.jpg` appeared at the first Save, not on
  placing.
- The photo was deleted from the page, then Page > Duplicate, then Save: `bunny.jpg` was still there, and `Pages\page_1.ptn` was added.
- So Duplicate (with Save) does not drop an unused `Resources` file. With R15 (Save, Page > Add and delete did not drop files; Save As
  did), only Save As is known to drop. Duplicate was checked once.

### Already answered in R15, not re-run

- Typed `é`, `€` and `ő` (Windows-1252), Flip Vertical (`FlipY="1"` and a Preadjust matrix) and Blur on a photo (a new `_1` file) were
  answered by R15 and were not run again in R18.
- Characters above U+00FF that have no Windows-1252 code were not tried (a real-key remap would be needed, as in R15).
- Typed text in the samples was lowercase, because the helper sent unshifted keys. This is irrelevant to the format.

## R15 findings: gaps closed by more saved projects

R15 drove the original (2.0.7.0, under Wine) and saved two small projects, `r15-main.sbm` and `r15-copy.sbm`. Dumps are in git-ignored `context/dumps/r15/`.
**Each fact below is from one sample**, unless the line says otherwise.

### Photo crop with an offset (Type 3)

- A 640 x 512 photo, left handle dragged right by 80 of 279 preview pixels (Keep aspect on). Saved `CropTransform` with ScaleX and ScaleY
  0.7136. Matrix sx = sy = 0.7136, tx = 183.27, ty = 0. Object size 456.73 x 365.39 (= 640 x 512 x 0.7136).
- (R19 note: two later samples kept the object at 640 x 512 after a crop, so the object size above was probably changed after the crop;
  see "R19 findings".)
- So `tx` is the pixels cut off the left edge, in source pixels (80 / 279 x 640 = 183.5). The scale is the kept fraction (199 / 279 = 0.713).
- The crop box in source pixels runs from `tx` to `tx + SourceWidth x scale` (183.27 + 456.73 = 640, the right edge).
- `ty` should be the top cut. It was 0 here, and a top cut was not tested.

### Picture files and name clashes

- Three different files named `test-photo.jpg`, from folders a, b and c: the copies are `test-photo.jpg`, `test-photo_1.jpg` and
  `test-photo_2.jpg`. The suffix counts up.
- The same file path imported twice gave **one** copy in `Resources`. Both objects point at it.
- A fourth file, from folder d, with bytes identical to the existing `test-photo.jpg`, reused that copy (no new file). So the check is by
  content, not only by path. One pair of files only.
- The gallery photo `bunny.jpg`, imported 3 times: one `bunny.jpg` copy.
- An empty folder `Resources\AutoPlay\Images\Resized\` was created.
- Files are copied when the object is added, not only on Save (in one run, before the next Save wrote the .sbm).

### Resources cleanup

- Delete key, then Save: the object left the XML and its file stayed in `Resources` (`test-photo_2.jpg` stayed).
- Page > Add, and a further Save: the file still stayed.
- **File > Save As** (the copy "Copy of My Scrapbook") copied only the files still in use: `bunny.jpg`, `test-photo.jpg` and
  `test-photo_1.jpg`. `test-photo_2.jpg` was dropped. The original project folder still had it.
- So Save As is the step that drops unused files. Save, Page > Add and delete do not. R13 saw cleanup after Duplicate, Add and a save;
  R15 did not re-check that case.
- Save As wrote the `Pages\` thumbnails later, not at the time of the copy.

### Pages

- Page > Add twice (Blank Page theme) gave Page 1, Page 2 and Page 3, with thumbnails `Pages\page.ptn`, `page_1.ptn` and `page_2.ptn`.
  The `Thumbnail` attribute holds the full Windows path of the file.

### Typing accents and symbols

- XTEST keys that were mapped on the fly to a spare keycode (247) were dropped. Alt+numpad codes (Alt+0233) typed nothing.
- What worked: remap a **real** key's keycode (here the `;` key, keycode 47) to the wanted keysym with `XChangeKeyboardMapping`, wait
  about 1.5 s so Wine reads the mapping change, press the key, then restore it. This typed `é` (U+00E9), `€` (U+20AC) and `ő` (U+0151).
- Saved text bytes in the .sbm (declared iso-8859-1):
  - `é` is the raw byte `E9`.
  - `€` is the raw byte `80`. That is the Windows-1252 byte, not valid Latin-1.
  - `ő` is a plain `o` (best-fit conversion). Characters outside the ANSI code page are lost.
- The text preview font showed `€` as an empty box (the glyph is missing in the caption font). The text field showed it.
- So a loader must read the file as Windows-1252, and a writer must write cp1252 with best-fit fallback, not UTF-8.

### Flip and Blur on a photo

- **Flip Vertical**: `ImageTransforms FlipY="1"`. The Preadjust matrix is sx = 1, shy = 0, shx = "-0", sy = -1, tx = 0, ty = 512 (= SourceHeight).
  FlipX stayed 0.
- **Effects > Blur** wrote a **new** file, `bunny_1.jpg`, into `Resources` (640 x 512, 384,667 bytes). The data is a PNG even though the
  name ends `.jpg`. The original `bunny.jpg` was kept. The object's `File` points at `AutoPlay\Images\bunny_1.jpg`.
- The flip stayed in `ImageTransforms`. So effects are baked into a file, and a flip stays a transform.
- The new file name uses the same `_1` clash rule.

### Page size (Page > Settings > Size tab)

- The presets list starts with "Regular Scrapbook - Square (8 x 8)". The unit combo has Pixels, Inches and Centimeters.
- Choosing Pixels switched the preset to "Custom" and saved `Width` = `Height` = 1600.000000, `HeightWidthUnit` 0 (Inches is 1) and
  `ResolutionUnit` 0 (Pixels/Inch, 200).
- Changing the size showed the box "Would you like Scrapbook MAX! to change the layout of your objects to fit the new page size?" with
  Yes, No and Cancel.
- Not saved: the other presets, and the Pixels/cm resolution unit.

### Already answered in R13, not re-run

Eraser, invert shape, picture Transparency, Adjust Color and pattern fill (`FillStyle` 2) were answered by R13 and were not run again in R15.

## R13 findings: a rich project saved by the original

R13 drove the original (2.0.7.0, under Wine) and saved one rich project, `r13-rich`, 8 times. Dumps are in git-ignored `context/dumps/r13/`.
**Each fact below is from one sample**, unless the line says otherwise.

### Photo (Type 3, `Image Type="0"`, `bunny.jpg`, 640 x 512)

- **Transparency** 30 wrote `Alpha="178"`: 255 x 0.70 = 178.5, cut down to 178. Transparency 0 gave 255.
- **Shape from the Objects category** (`photoshape-apple.png`, 663 x 606) is saved the same way as a Fancy shape: `ApplyShape="1"`,
  `ShapeFile="AutoPlay\Images\photoshape-apple.png"`, and `ShapeTransforms SourceWidth="663" SourceHeight="606"`.
- **Invert shape** ticked wrote `InvertShape="1"`. The dialog preview showed the apple (the white part of the mask) cut out, and the photo kept
  outside it. So with Invert off, white keeps. With Invert on, white is removed. This comes from the preview only, not from a rendered export.
- **Advanced tab, Adjust color**: Hue 20, Saturation 10, Lightness 5 wrote
  `<AdjustColor Enabled="1" Hue="0.05555555555555555" RelativeHue="1" Saturation="0.1" RelativeSaturation="1" Lightness="0.05"/>`.
  Hue is degrees / 360. Saturation and Lightness are percent / 100. The two Relative ticks stayed on.
- **Rotation dragged clockwise** (R12 was counter-clockwise). Corners: `(71.15,-69.59) (692.27,84.69) (568.85,581.59) (-52.27,427.31)`.
  `atan2(dy, dx)` of the top edge is +13.95 degrees. With y down, a clockwise turn is positive. So the R12 formula holds for the opposite
  turn too, and the sign now has two samples. Size stayed 640 x 512 (`AspectRatio` 1.25).
- **Lock** (right-click > Lock) wrote `Locked="1"` on that object, with `Pinned="0"`.
- **Pin** on a paper scrap wrote `Pinned="1" Locked="0"`.
- **Pinned group** (Type 30): `Pinned="1"` on the Group object.
- Right-click menu entries seen: Properties, Cut, Copy, Delete, Align, Arrange, Effects, Group, Ungroup, Lock, Pin, Unpin, Clear image,
  Restore aspect, Save As PNG. Text objects add a "Bendable" tick.

### Caption (Type 1), "Gradient test"

- **Fill Style Color Blend** with the defaults: `FillStyle="1" ColorOne="000000ff" ColorTwo="0000ffff"` (black at the top, blue at the bottom).
- **Character spacing** 2.5: `Spacing="2.5"`. `TextWidth` became 623 (wider, because of the spacing).
- **Bendable** ticked: `RectangleMode="0"` (unticked it is `1`). Poly1 and Poly2 each have **three** points (start, middle, end) instead
  of two. The three points seen in this sample: (693.5,138.7) (1005.0,138.7) (1316.5,138.7). Smoothness 0.5 wrote
  `<SmoothedPolyline Smoothness="0.5"/>` (default `1`).
- **Font** box left empty: `Typeface=""`, `Height="100"`, `Weight="700"`.
- **Outline** unticked: `<Outline Color="ff99ccff" Thickness="0.05" Visible="0"/>` (defaults).

### Ribbon text (Type 6), "Ribbon thirteen"

- Size 36 gave `Font Height="100"`: 36 x 200 / 72 = 100. This fits the point-to-pixel formula (R12 saw it at 12 pt).
- **Fill Style Image/Pattern** with `brick-009.jpg`: `FillStyle="2" PatternImage="AutoPlay\Images\brick-009.jpg"`. The Fill has
  `Transforms SourceWidth="100" SourceHeight="100"`. `ColorOne` and `ColorTwo` stayed `000000ff` and `0000ffff`. The file was copied into
  `Resources\AutoPlay\Images\`.
- So `FillStyle` is: **0 = solid, 1 = colour blend, 2 = image or pattern.**
- F46: `Closed="1"` on the `InteractiveSmoothedPolyline` joins the curve's last point to its first.

### Journal text (Type 2)

- Typed `Say "hi" to <b> and it's 5 > 3 & done`. Saved as `<Text>Say "hi" to &lt;b&gt; and it's 5 &gt; 3 &amp; done</Text>`.
  In element text, `"` and `'` are **not** escaped. `<`, `>` and `&` are.
- Centre button: `<Alignment Align="0.5"/>`.
- Colour Blend fill: `FillStyle="1"`.
- Size 12: Font Height 33.333, as before.

### Embellishment (Type 3, `Image Type="2"`, Crafty Charm 018, 394 x 400)

- **Shadow** ticked, with the dialog set to angle 90, distance 20, transparency 50, blur 4, and Global unticked:
  - `GlobalShadowEnabled="0"` on the object (default `1`).
  - `<Shadow Enabled="1" Angle="3.141592653589793" Distance="20" BlurRadius="4" Color="0000007f"/>`.
  - Stored angle = (dialog degrees + 90) x pi / 180. The default dialog angle, 315, gives 7.0685834 rad (= 405 degrees). Dialog 90 gives pi.
  - Colour alpha = 255 x (1 - transparency / 100). 25% gives `bf`, 50% gives `7f`.
  - The page's own `GlobalShadow` stayed at the default.
- **Effects > Grayscale**: `<AdjustColor Enabled="1" Hue="0" RelativeHue="1" Saturation="0" RelativeSaturation="0" Lightness="0"/>`
  (saturation absolute, 0).
- **Effects > Sepia**, applied after and replacing the Grayscale: `Hue="0.1027777777777778" RelativeHue="0" Saturation="0.25"
  RelativeSaturation="0" Lightness="-0.1"` (hue 37 degrees, absolute).
- **Effects > Blur** is destructive. The app wrote a new file, `Crafty Charm 018_1.png`, into Resources (187,621 B; the old file was
  121,345 B; 394 x 400 RGBA, interlaced). `File` became `AutoPlay\Images\Crafty Charm 018_1.png`. The original file stayed in Resources
  until a later cleanup. The sepia adjustment stayed.
- **Effects > Eraser** opens a large dialog with a brush: Size 50 px, Softness 40 %, Transparency 0 %, and Save, Load and Reset buttons.
  Two strokes, then OK, wrote `ApplyEraser="1" InvertEraser="0" EraserFile="AutoPlay\Images\eraser_ba20ba4a.png"` (`eraser_` plus 8 hex
  digits) and `EraserTransforms SourceWidth="394" SourceHeight="400"` (the picture's pixel size).
- The eraser file is an 8-bit grayscale PNG the size of the picture. 255 = kept, 0 = erased. This is the same polarity as shapes: white keeps.

### Group (Type 30)

- Two objects were selected with **Ctrl+click**. Shift+click did not add to the selection.
- Caption and Ribbon Text grouped: `<Object Type="30" Name="Group1" Locked="0">`, with a `Pinned` attribute too. It holds `<Shadow>`,
  an `<InteractiveRectangle>` (the union box, `AspectRatio` 6.796), and `<Children>`. The children are Caption1, then Ribbon Text1, in that
  order. Each child keeps its own `Locked`, `Pinned` and page coordinates.
- Ungroup is in the same menu.
- A group could not be put into a second group. Group stayed greyed with the group selected, and adding the journal text to the selection
  did not work. **Nested groups were not tried successfully.**

### Delete and Resources

- Delete key: the object left the XML on the next save. Its files stayed in `Resources\AutoPlay\Images` after that save.
- After Page > Duplicate, Page > Add (a template page) and a save, the unused files were gone: `Crafty Charm 018_1.png`, the eraser file
  and the old copies. So the app removes unused Resources files at some step. Which step (Save, Duplicate or Add) was not isolated.
  Deleting an object does not do it by itself.

### Pages

- **Page > Duplicate**: `Name="Page 2"` (the next number). It copies every object with the same names (`Photo1` and so on) and the
  same `Locked` and `Pinned` flags. Thumbnails: the first page is `Pages\page.ptn`, then `page_1.ptn`, then `page_2.ptn`.
- **Page > Add** opens a "Select a Theme" box (Blank Page, Crafty Charm Page 1 to 5, Hints of Autumn Page 1 and 2, and more), then a
  name box (default "Page 3"). I chose Crafty Charm Page 5:
  - The new page is `Width="2400" Height="2400"`: 12 x 12 in at 200 dpi (`ResolutionUnit` 0, `HeightWidthUnit` 1). The template page brings
    its own size. The project's other pages stayed at 1600.
  - `Background ShowImage="1" TileImage="0" ImageFile="AutoPlay\Images\Crafty Charm Bkgd 03.jpg"`. The picture was also copied into
    `Resources\AutoPlay\Images\Resized\`.
  - 11 objects. Template photo frames are `Type="3"` with `Image Type="0"` and `File=""`, named `Photo7` and `Photo5`. Other template parts
    are named `Photo2` to `Photo4`, `Photo6`, `Embellishment1` and `Embellishment2`, and are `Image Type="2"`. Then Journal Text1, then
    Ribbon Text1 (fill `ColorOne="800080ff"`, `FillStyle` 0, shadow `Enabled="1"`), then `Photo1` last (`Image Type="2"`).
  - So an object's **name does not say** whether it is a photo. Use `Image Type`.
  - Z-order is file order, as noted before.

## Not verified

- Eight samples (and one move) were saved by the original (five in R2, three in R12). Everything above that says "R12" was seen in those, each
  case from one sample; the exe was not read again for it. Journal text and ribbon text (R2 only had the template) and group data are now from the app.
- Float/exponent formatting is read from the samples, not from the exe's formatter.
- `Alignment`, `FillStyle`, `ResolutionUnit`, `HeightWidthUnit` values other than the ones listed are unknown; "bold off by default in the journal" and the
  2.5 factor for font height on cm pages are from one sample each.
- Crop: the meaning of the `CropTransform` offset (`tx`) was not derived from one sample.- The `r12-pic`, `r12-pages` and `r12-text` runs used a private copy of the Wine prefix (`context/wine-r12`, git-ignored) because another
  task was running the app in the shared one; fonts, the gallery and the app are identical copies, so behaviour should match.
- The Ghidra pass looked only at the Object attribute writer, the object constructors and the ProductID check; the full loader (what it does on a
  missing or unknown element) was not followed. The decompile shows no function names, so these are read from strings and constants, not from symbols.
- Screen-to-page scale of the drag was not derived; the window got resized mid-session under Xwayland.
- The R2 photo and paper samples used default settings; shape, rotation, crop and flip were covered only by the R12 samples (default shadow, alpha 255).
- The page thumbnail `page.ptn` is a JPEG by `file`; its pixels were not compared with the page.
- R13: one rich project (`r13-rich`, 8 saves) by the original. Every R13 fact is from one sample. Ctrl+S did not always save under the
  XTEST input; the toolbar Save button did. The private prefix copy is `context/wine-r13` (git-ignored). The exe was not read again for R13.
- F14: one project (`flocked`, 6 saves). The locked-member facts are from two groupings; the rest from one sample each. T20 reopened all 6
  saves in the app (see "Reopened in the original (T20)"); Unlock All and Select > Inverse on a reopened file were not tried. Only 4 characters with no Windows-1252 code were tried, in one caption and one journal box; Word Art
  text, page names and file names were not tried. The exe was not read for F14.
- T18: one project (`t18-shape`, 6 saves), one photo, one eraser stroke, one turn: each fact from one sample. InvertEraser (the
  eraser's own invert) was not found in the Eraser dialog and not tried. Flips on a turned photo (flip after the turn) were not tried;
  the flips here came before the turn. The saved files were not reopened in the app.
