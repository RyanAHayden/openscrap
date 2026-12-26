# File formats map (Scrapbook MAX! 2.0, build 2.0.7.0)

Builds on `content-formats.md` (R3, per-file detail) and `install-layout.md`. This note is the map: one row per extension,
what it really is, and what a reader needs. Method: `file`, `unzip -l`, `strings` on the exe, the Wine registry, reading XML.
Source: the user's install in `context/wine-full`, plus the saved blank project in `context/dumps/r2/s-blank`.

## Extension map

| Extension | Registered as | Real format | Notes |
|---|---|---|---|
| `.sbm` | `ScrapbookMAX2.Document` | XML text, ISO-8859-1 | project, and the pages inside a template |
| `.sm2t` | `ScrapbookMAX2.Template` | ZIP, no password | a template (2.0) |
| `.smt` | `ScrapbookMAX2.Template` | not seen; same class as `.sm2t` | older Scrapbook MAX! template (version 1 name, assumed) |
| **`.smb`** | `ScrapbookMAX2.GalleryArchive` | ZIP with `install.ini` (from hand-made packs; no vendor pack seen) | **Gallery pack archive** ("Scrapbook MAX! Gallery Pack") |
| `thumbnail.dat` | none | JPEG 136x136 (density 300) | beside a saved `.sbm`, and inside every `.sm2t` |
| `.izp` | none | ZIP of PNG/JPG UI art | dialog skins in `Data/` |
| `.jpi` | none | an image: JPEG or PNG by content | `splash.jpi` is JPEG 750x550, `err_dlg.jpi` is PNG 485x54 |
| other `.dat` | none | sniff: PNG 136x136 (`_blank.dat`, `wmproj.dat`), UPX .exe (`scrsav.dat`, `ssapp.dat`) | |

## Gallery pack archive extension: `.smb`

- The registry has `.sm2t` and `.smt` -> `ScrapbookMAX2.Template`, `.smb` -> `ScrapbookMAX2.GalleryArchive`, `.sbm` -> `ScrapbookMAX2.Document`.
- `TemplateImporter.exe` and `TemplateImporterGP.exe` both hold the strings `.sm2t`, `.smt`, `.smb` and "Scrapbook MAX! Gallery Pack".
  The main exe's import file dialog is `Template Files (*.sm2t,*.smt)|...|Gallery Packs (*.smb)|...|All files`. So a pack is `.smb`.
- No vendor `.smb` exists on this machine. The inside is a ZIP with an `install.ini`: `[Information]` (Format is required), `[GalleryFiles]`
  (`<spec in ZIP> = <destination folder>`, a wildcard on one folder level, files land flat), `[Fonts]`. Checked by importing packs made by hand.
  Details: `research/templates.md`.

## `.sbm` project

Full element list is in `content-formats.md`. New from the saved project (`s-blank.sbm`, 1324 bytes, a project made from "Blank Scrapbook"):

- Root `<DocumentData>` with `ProductVersion` 2.0.7.0, `ProductID` `{464A3546-...}` (same GUID in templates), `IRProductName`, `ProductType`.
- `<ProjectInfo>` (`AudioBGMusic`, `TemplateName` = absolute path to the template used, `Tags`), `<PublishLocations>` (SSEXE, PDF, Images, SCNSAVER,
  HTML, Video: six empty outputs), `<MasterPipelineSettings>`, then one `<Page>` per page.
- A blank page: 1600x1600 px = 8x8 in at 200 dpi (`HeightWidthUnit` 1 = inches, `ResolutionUnit` 0), white background `ffffffff`,
  `<GlobalShadow Enabled=1 Angle=7.07 Distance=10 BlurRadius=8 Color=000000bf>`, and no objects.
- A project is a folder: `<name>.sbm`, `thumbnail.dat` (JPEG), `Resources/AutoPlay/{Audio,Images,Images/Resized}`. `thumbnail.dat`
  was seen as JPEG in the saved project and in `.sm2t` files, but as **PNG** in the Blank template's dump, so sniff by header, not by name.
- Not found: any other saved project. No "My Scrapbook" folder exists in the Wine user profile; the saved file we have is the blank one only.
- Object type numbers (from Hints Of Autumn, 78 objects, 5 pages): `1` caption (text with `<Fill>`, `<Outline>`, pattern image), `2` journal text,
  `3` picture / embellishment (71). With Crafty Charm: `6` ribbon text. `Image Type` is `0` empty photo frame, `1` an image with a shape mask
  (`ApplyShape=1`, `ShapeFile=...photoshape-NNNN.png`), `2` embellishment. Names `Caption1` etc. give the type labels.
- Versions: templates say 0.2.2.1 / 0.2.2.5 / 2.0.0.0 (authoring builds), projects 2.0.7.0. Do not reject by version.

## `.sm2t` template (ZIP)

Entries: `_sbm_template.sbm`, `_pagemap.xml`, `_filemap.xml`, `_sbm_author_info`, `_pgImage_N.jpg`, `thumbnail.dat`,
`Resources/AutoPlay/Images/*`. Checked on Hints Of Autumn too: `thumbnail.dat` is JPEG 136x136 and `_sbm_template.sbm` has the same schema. Detail in `content-formats.md`.
- `_filemap.xml` lists only the files the pages use. An item may hold `<FileMapsTo>` with the name the pages use, when the ZIP name
  differs. Export and import of templates: `research/templates.md`.

## `.izp` (ZIP of UI art)

All four are plain ZIP (`file` calls two of them "Microsoft OOXML" because of entry names; `unzip` works on all):

- `create.izp`, `open.izp`: `bg.jpg` plus `ok_/cancel_` x `norm/over/down/disabled` PNG (create also has `more_*`).
- `newpage.izp`: `bg.jpg`, `bg_import.jpg`, same `ok_`/`cancel_` states.
- `intro.izp`: `background.png`, `create_` and `open_` x `norm/high/down` (the start screen buttons).
- Entry dates run 2006-2009. Only matters for matching the original's look; openscrap has no need to read them.

## `.jpi`, `.dat`

- `.jpi`: not a format, a renamed image. Sniff: `FF D8` JPEG, `89 50 4E 47` PNG.
- `_blank.dat`, `wmproj.dat`: PNG 136x136 (project thumbnail placeholders; `wmproj` has alpha).
- `scrsav.dat`, `ssapp.dat`: UPX-packed Windows executables (screensaver and slideshow players). The exe also refers to `\Data\vid.dat`
  and `\Data\ppdata.dat` and `cmdbars.dat` (a toolbar layout, in the user's data folder); none of the three exist in the install, so they are created or optional.
- `*.xml` in `Data/`: `_fonts.xml` (`<FontList><SBMAX><FontName>`), `_page_size.xml` (`PageSizeData` presets with `PageSizeName`),
  `_res_types.xml`, `_help_map.xml` (`<Topic><ID><Path>` into `sbmax20.chm`).
- User settings: `AppData/Roaming/IndigoRose/Scrapbook MAX!/2.0/` holds `Preferences.xml` (XML: undo levels, autosave interval 30, content filters), `AppData.ini`, `Custom.dic`.

## Reader plan

Ordinary crates cover it: `zip`, an XML parser (accept ISO-8859-1 and mixed tag case), `image` (sniff the header, never trust the
extension). Writing `.sbm` should keep ISO-8859-1 and CRLF to stay readable by the original.

## R10: `.smb` search and a rich saved project (2026-12-25)

**`.smb` pack: none exists on this machine.** Searched the whole home folder (not Steam, Games, caches) and `context/` for `*.smb`, `*.smt`,
`*.sm2t`: only the three shipped `.sm2t` templates turned up (in `wine-full` and `wine-r12`). The "2012 backup" that is here is
`context/installer/full/` (the installer and `Key.txt`), which holds no pack. `Documents/Scrapbook MAX! 2.0/Gallery/` is the app's own folder tree.
At R10 the `.smb` inside stayed **unknown**. Later, hand-made packs were imported in the original (see the `.smb` section above). A real vendor pack would still settle it; the user has to supply one (or the backup's gallery folder).

**Rich project: `r12-text` (saved by the original under Wine, build 2.0.7.0, 5460 B) compared with the Crafty Charm template.** It holds a
caption (Type 1), a journal text (Type 2) and a ribbon text (Type 6). **No shape was saved** (`r12-pic` has the page and no objects), so shapes
are still only known from the template (`ApplyShape`/`ShapeFile`). Findings:

- **Same schema as the template** for journal (Type 2) and ribbon (Type 6): same child order (`Shadow`, `Text` for journal, `Fill`/`Transforms`,
  `Outline`, then `Alignment`+`Spacing`+`InteractiveRectangle`+`Font`, or `InteractiveBendableText` with `Font` and `InteractiveSmoothedPolyline`).
  This confirms the earlier "from the template" description of both with a file the app wrote itself.
- Difference 1: saved `Font` has `CharSet="1"`; the template's journal/ribbon `Font` has no `CharSet`. Readers treat it as optional.
- Difference 2: `Font Typeface=""` when the Font box was left empty (the template names `Arial`, `kawoszeh`). Resolve an empty name to a default.
- `Alignment Align`: **0.5** was saved for a centred journal (the template has 0 = left). So the value is a fraction of the box width (0, 0.5, and by
  extension 1 for right; 1 is inferred, not saved).
- Journal box: saved `InteractiveRectangle` is 579 x 26.66 px with `AspectRatio` 21.71 (= width / height); a new journal box is sized to its text
  (one line, font height 33.33); the font-height-to-point-size link is **still not verified**.
- Ribbon text: three control points, default at x 11.1 / 177.8 / 344.4 and y 96.7 / 63.3 / 96.7 (a shallow arch, 333 px wide); `DistBelowPath` -3,
  `yFontAdjustment` 0, `Height` 66.67. Same attributes as the template.
- Caption (Type 1) uses `InteractiveStretchableText` (attrs `Text Spacing DistBelowPath yFontAdjustment Baseheight TextWidth RectangleMode
  StretchTextToFit PreserveXScale`), two polylines `Poly1` (top edge) and `Poly2` (bottom edge, y = `Baseheight` 96), `Handles`, `Segments Closed="1"`,
  `RectangleSettings AspectRatio` (= `TextWidth` / `Baseheight` = 916 / 96 = 9.54). `TextWidth` grows with the text.
- **Escaping:** text `Hello & <b> "q" caf...` is written `Hello &amp; &lt;b&gt; &quot;q&quot; caf`: `& < "` are escaped in attributes (and `&amp;` in element
  text, journal). The one non-ASCII character typed after `caf` (an `e` with acute, U+00E9) is **missing** in the file: either the automation did not type it
  or the app dropped it. Which one was not checked, so non-ASCII text round trip is open.
- Page: this project's page carries `Thumbnail="C:\users\...\Pages\page.ptn"` (first save) and `page_1.ptn` later; `Pages/` holds 1872 B and 951 B files.
  An empty project (`r12-pic`) has an empty `Pages/` folder.
- Autosave files: **not seen**. No autosave file exists next to the projects or in the user profile (interval is 30 in `Preferences.xml`); the app was not left running long enough.

## Follow-ups

- Needs the user: a real `.smb` pack, or the gallery folder of the 2012 backup. Queued as a person-only check (see the journal).
- Save a project with a shape applied (Gallery > Shapes on a photo or paper), a non-ASCII caption, two pages, and one left running 30+ minutes for autosave.

## Not verified

- `.smb`: no vendor pack seen. The ZIP and `install.ini` layout comes from the original's importer on hand-made packs, not from a real one.
- `.smt`: only its registration and the dialog filter were read. openscrap reads it like `.sm2t`; no `.smt` file was tested.
- That `.smb` is the pack extension is read from the registry and exe strings, and the original's import dialog takes hand-made packs with it.
- `intro.izp`, `newpage.izp`, `open.izp` were listed, not extracted or viewed.
- `vid.dat`, `ppdata.dat`, `cmdbars.dat`: only seen as strings in the exe; their format is unknown.
- Object type labels 1, 2, 3, 6 come from element names and one or two templates, not from the app's UI.
- (Settled by R10 for text, journal and ribbon: `r12-text` was compared. Still open: shapes, groups, multiple pages.)
- R10: the `r12-text` file was read, not re-saved by me; how the missing U+00E9 got lost, and the meaning of `Align` 1, were not tested. No `.smb` found, so nothing about it changed.
