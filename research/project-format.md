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
  `test-photo_1.jpg` and the object's `File` says `AutoPlay\Images\test-photo_1.jpg`. The first copy is untouched. (A third clash would
  presumably be `_2`; not tried.) Importing the very same file twice was not tried either.
- A picture whose file name has a non-ASCII letter (`café.jpg`) is copied under that name (UTF-8 on disk under Wine). In the `.sbm` the name is
  the single Latin-1 byte `E9`, not UTF-8 and not an entity: `AutoPlay\Images\caf<E9>.jpg`.
- Clearing a page's "Background image" tick keeps `ImageFile` and `ImageAlpha` in the XML and keeps the copied file in `Resources`; nothing was
  deleted by that. Which files the app deletes when an object that uses one is removed: not tried (see Open questions).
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
  (`<Text>Journal one &amp; two</Text>`); `<` `>` `"` in element text were not typed there, so unknown (a reader should accept all five
  entities, plus numeric ones). Apostrophe was not tried. The Page name box refuses `\ / : * ? " < > |` with a message; `&` is allowed.
- Characters above U+00FF cannot be stored in this encoding; what the app writes for them was **not tried** (could not type one, see Not verified).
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
  (R12). `GlobalShadowEnabled` stayed `1` either way; exact interplay of the two: **not verified**.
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
  Only a Fancy shape was used; the Objects category was not saved.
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

- Fill styles (R12, caption dialog "Style"): `FillStyle` **0 = Solid Color, 1 = Color Blend** (two colours, `ColorOne` top to `ColorTwo` bottom
  on screen: black to blue by default). The third entry, Image/Pattern, was not saved (its value is probably 2; `PatternImage` holds the path).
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

#### Group (Type 30)

R12 grouped two pictures (Edit > Group): one `<Object Type="30" Name="Group1" ...>` containing `<Shadow>`, an `<InteractiveRectangle>`
(the axis-aligned bounding box of the members' corner points, with `<Handles/>` and `<Segments Closed="1"/>` as for pictures;
`AspectRatio="1"` although the box is 278 x 244, so do not trust it) and `<Children>` holding the member `<Object>` blocks in full, in
the order of the page. Children keep **page coordinates** (not relative to the group). Name counter: `Group1`. A locked object was not
included (see Locked). Where a group sits in the object order, nested groups and ungrouping were not tried.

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
- Page background picture: `Background ImageFile` (relative path, not exercised). Shapes and erasers: `ShapeFile` / `EraserFile` (not
  exercised; the template stores them like `File`).
- Pattern fill of text: `Fill PatternImage` (same kind of path).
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

## Open questions: status after R12

Answered by R12 (sections above, one sample each): `ResolutionUnit`/`HeightWidthUnit` values and non-square, metric pages; group children; `Locked`/`Pinned`;
page background picture; shape mask file; flip matrix; rotation storage; outline and Color Blend fill; alignment
values; music track element; two pages and `.ptn` naming; escaping of `& < > "` in attributes and `&` in element text; name clash in `Resources`;
journal and ribbon text as saved by the app.

Answered in part: crop (what is stored is known, the meaning of the offset `tx` is not); rotation sign (from one sample); font height to point
size (exact at 200 dpi, a guess on the cm page); accented letter (file name only, see below).

Still open, with what was tried:

- Eraser (`ApplyEraser`, `EraserFile`): not saved. Effects > Eraser is a paint-mode tool; the mouse-drag work needed was not tried.
- `InvertShape="1"`, shape from the Objects category, `Alpha` below 255 (Transparency slider on a picture), colour adjust (`AdjustColor` non-neutral),
  Zoom/Offset in `Preadjust`, Grayscale/Sepia/Blur effects: not saved (only Flip Horizontal from the Effects menu was applied; the others were not
  clicked, so what they write is unknown).
- `FillStyle` 2 (Image/Pattern) and `PatternImage`: the item exists in the dropdown; selecting an image was not tried.
- Characters above U+00FF in text, and `é` (U+00E9) inside typed text: **could not be typed** through XTEST (the key had no key code in the private
  Xwayland keymap, and a key code added at run time was ignored by Wine; Alt-code entry was not tried). Only a file name with `é` was saved
  (raw `E9`). `<`, `>`, `"` inside **element** text (journal text) and apostrophes: not typed there.
- Which files the app deletes from `Resources` when an object that uses one is removed or a page is removed: only the background-picture tick was
  tried (nothing deleted). Object delete, page remove and Save As of a changed project were not tried.
- Importing the same file twice (same bytes), a third name clash (`_2`?), and a clash on a gallery file name: not tried (one clash was made, with a
  different file of the same name; that was the whole test).
- Pages beyond two (`page_2.ptn`) and Page > Duplicate / Import / Organize: not tried (the session ran out of its planned list first; only Page > Add
  and Rename were used).
- The `HeightWidthUnit` and `ResolutionUnit` of the Size tab's presets other than 8 x 8 in, and of `Pixels/Inch` with centimeter sizes: not saved
  (only the combinations listed above).
- Nested groups, ungroup and Group of a rotated group; locked or pinned members of a group: not tried (only one Group of two pictures was made; Group
  was never run on an existing group).
- `PublishLocations` filled in (needs a real publish run, e.g. Slideshow OK or Images): not run.

## Not verified

- Eight samples (and one move) were saved by the original (five in R2, three in R12). Everything above that says "R12" was seen in those, each
  case from one sample; the exe was not read again for it. Journal text and ribbon text (R2 only had the template) and group data are now from the app.
- Float/exponent formatting is read from the samples, not from the exe's formatter.
- `Alignment`, `FillStyle`, `ResolutionUnit`, `HeightWidthUnit` values other than the ones listed are unknown; "bold off by default in the journal" and the
  2.5 factor for font height on cm pages are from one sample each.
- Crop: the meaning of the `CropTransform` offset (`tx`) was not derived from one sample. Rotation sign comes from the corner points and one
  screenshot, not from a second sample with the opposite turn.
- The `r12-pic`, `r12-pages` and `r12-text` runs used a private copy of the Wine prefix (`context/wine-r12`, git-ignored) because another
  task was running the app in the shared one; fonts, the gallery and the app are identical copies, so behaviour should match.
- The Ghidra pass looked only at the Object attribute writer, the object constructors and the ProductID check; the full loader (what it does on a
  missing or unknown element) was not followed. The decompile shows no function names, so these are read from strings and constants, not from symbols.
- Screen-to-page scale of the drag was not derived; the window got resized mid-session under Xwayland.
- The R2 photo and paper samples used default settings; shape, rotation, crop and flip were covered only by the R12 samples (default shadow, alpha 255).
- The page thumbnail `page.ptn` is a JPEG by `file`; its pixels were not compared with the page.
