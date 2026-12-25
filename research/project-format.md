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
The journal text and ribbon text were not saved here (the dialog's OK button was off screen); their XML comes from the Crafty Charm
template and from the exe.

## Container: the project folder

```
<Projects>\<name>\
  <name>.sbm              the project (XML)
  thumbnail.dat           JPEG 136x136, project picture for the Open dialog (not read back for the document)
  Pages\page.ptn          JPEG 136x136, thumbnail of page 1 (created on a save after the first; one file per page, naming past page 1 not seen)
  Resources\AutoPlay\Images\   a COPY of every picture the pages use (paper, photo, embellishment), plus an empty Resized\ folder
  Resources\AutoPlay\Audio\    copies of background music (not exercised)
```

- Every file added to a page is **copied** into `Resources\AutoPlay\Images\` by its file name only (`brick-001.jpg`, `test-photo.jpg`,
  `Crafty Charm 012.png`; the file's own date is kept). Name clashes were not tried (see Not verified).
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
- Text content (`Text`, captions) escaping and non-Latin-1 characters were **not tested** (see Not verified).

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
    AudioBGMusic        ShuffleMode (0/1), Tracks (empty in samples; track element shape not seen)
    TemplateName        absolute Windows path of the .sm2t the project started from (the Blank theme gives the Blank Scrapbook path)
    Tags                comma list; a template writes lowercase <tags/>: accept both
  PublishLocations      six path elements (see above); empty until the user publishes
  MasterPipelineSettings  attrs WorldUnits MiterLimit InnerMiterLimit StrokeWidth StrokeStrokeWidth StrokeCap StrokeJoin
                          StrokeInnerJoin ContourWidth ContourJoin ContourInnerJoin (graphics-engine stroke defaults: 0,4,1.01,0,0,0,0,1,0,0,1)
  Page* (one per page, in tab order)
```

### `<Page Name Width Height Thumbnail>`

- `Name`: tab text ("Page 1"). `Width`, `Height`: **pixels** (1600 = 8 in x 200 dpi). `<PageSizeData>` repeats the size in inches plus
  `Resolution` (dpi). Pixels = inches x dpi (checked for 8x8 at 200: 1600). `ResolutionUnit` was 0 and `HeightWidthUnit` 1 in
  every sample (meaning, probably dpi and inches, **not verified**: only one page size was saved).
- `Thumbnail`: **absolute** path to `Pages\page.ptn`. Empty on the first save of a new project; filled on later saves. After Save As
  it can still name the *old* project's folder (seen: `s-paper` pointed into `s-blank\Pages\`). A reader must ignore it and use
  `<project folder>\Pages\page.ptn`; a writer should write it empty or correct.
- `<Background Color ShowImage TileImage ImageFile ImageAlpha>`: page colour RRGGBBAA, optional background picture (not exercised;
  `ImageFile` is presumably relative like object files), tile flag, alpha 0-255.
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
| 30 | group object | Group of objects | **ctor only, no sample** (children layout unknown) |

Types 4, 5 and others were not found (not used by any saved sample; the exe may keep them for retired object kinds).

Child elements common to all objects, in this order: `<Shadow>` first. Then the kind-specific block, then (images and
journal) `<InteractiveRectangle>`.

- `<Shadow Enabled Angle Distance BlurRadius Color>`: the object's own shadow, same fields as `GlobalShadow`. `Enabled="0"` in all
  new objects here; the page-wide one is used while `GlobalShadowEnabled="1"` (exact interplay: **not verified**).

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
  Identity matrix `sx=1 shy=0 shx=0 sy=1 tx=0 ty=0` and Zoom 1, offsets 0, scale 1 in every sample; they change on crop, zoom
  and pan (not exercised here). Matrix attribute meaning follows the usual 2D affine order (sx, shy, shx, sy, tx, ty), as the names say.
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

#### Journal text (Type 2), from the template

`<Text>` (element, text content), `<Fill>`, `<Outline>`, `<Alignment Align="0">` (0 left; centre/right values not seen), `<Spacing CharacterSpacing="1" LineSpacing="1.2"/>`,
`<InteractiveRectangle>` (the box; text wraps inside it), `<Font Typeface Height Width Weight/>` (no CharSet; `Height` is 69.44 in the template; it is not 12 pt x 200 / 72 = 33.3,
so how font height relates to point size is **not verified**).

#### Ribbon text (Type 6), from the template

`<Fill>`, `<Outline>`, then `<InteractiveBendableText Text Spacing DistBelowPath yFontAdjustment PreventOverlapping OverlapMode>` holding `<Font>`
and `<InteractiveSmoothedPolyline Closed="0">` with `<InteractivePolyline>` (3 control points in the sample) and `<SmoothedPolyline Smoothness="1"/>`.
The text follows the smoothed curve through the points.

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

## Open questions (not in the samples)

- Meaning of `ResolutionUnit` / `HeightWidthUnit` values other than 0 / 1; non-square or metric pages.
- Group object children, `Locked`/`Pinned` = 1, page background picture, shape and eraser files, non-neutral crop/zoom/flip/colour adjust, text effects
  (outline visible, gradient fill `FillStyle` values), alignment values, rotation sign convention, music track element, multiple pages
  (`Page` order and `Pages\page.ptn` naming), escaping of `& < > "` and characters above U+00FF in names and text.
- Which of the many `Resources` files the app deletes when objects are removed.

## Not verified

- Only the five samples (and one move) were saved by the original; journal text, ribbon text and group data come from the template or the exe's constructors.
- Float/exponent formatting is read from the samples, not from the exe's formatter.
- `ResolutionUnit`, `HeightWidthUnit`, `Alignment`, `FillStyle`, `Locked`, `Pinned` values other than the ones seen are unknown.
- Name clashes in `Resources\AutoPlay\Images`, text escaping, non-ASCII text and multiple pages were not tried.
- The Ghidra pass looked only at the Object attribute writer, the object constructors and the ProductID check; the full loader (what it does on a
  missing or unknown element) was not followed. The decompile shows no function names, so these are read from strings and constants, not from symbols.
- Screen-to-page scale of the drag was not derived; the window got resized mid-session under Xwayland.
- Photo and paper samples were used with default settings (no shape, no shadow, no rotation).
- The page thumbnail `page.ptn` is a JPEG by `file`; its pixels were not compared with the page.
