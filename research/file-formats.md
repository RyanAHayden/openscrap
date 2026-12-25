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
| **`.smb`** | `ScrapbookMAX2.GalleryArchive` | not seen; most likely ZIP | **Gallery pack archive** ("Scrapbook MAX! Gallery Pack") |
| `thumbnail.dat` | none | JPEG 136x136 (density 300) | beside a saved `.sbm`, and inside every `.sm2t` |
| `.izp` | none | ZIP of PNG/JPG UI art | dialog skins in `Data/` |
| `.jpi` | none | an image: JPEG or PNG by content | `splash.jpi` is JPEG 750x550, `err_dlg.jpi` is PNG 485x54 |
| other `.dat` | none | sniff: PNG 136x136 (`_blank.dat`, `wmproj.dat`), UPX .exe (`scrsav.dat`, `ssapp.dat`) | |

## Gallery pack archive extension: `.smb`

- The registry has `.sm2t` and `.smt` -> `ScrapbookMAX2.Template`, `.smb` -> `ScrapbookMAX2.GalleryArchive`, `.sbm` -> `ScrapbookMAX2.Document`.
- `TemplateImporter.exe` and `TemplateImporterGP.exe` both hold the strings `.sm2t`, `.smt`, `.smb` and "Scrapbook MAX! Gallery Pack".
  The main exe's import file dialog is `Template Files (*.sm2t,*.smt)|...|Gallery Packs (*.smb)|...|All files`. So a pack is `.smb`.
- No `.smb` or `.smt` exists on this machine, so the inside is **not verified**. Expect ZIP (every other archive here is), with the
  gallery folder tree (`Images/<category>/<set>/...`) and probably a manifest. Needs a real pack to confirm.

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

## Follow-ups

- Get a real `.smb` pack (the user's 2012 backup may have one) and list it.
- Save a rich project in the app (text, ribbon text, shapes) to learn the rest of the object types and the autosave files.

## Not verified

- `.smb` contents: no sample. ZIP is a guess. `.smt` likewise (only its registration and the dialog filter were read).
- That `.smb` is the pack extension is read from the registry and exe strings, not by importing a pack in the app.
- `intro.izp`, `newpage.izp`, `open.izp` were listed, not extracted or viewed.
- `vid.dat`, `ppdata.dat`, `cmdbars.dat`: only seen as strings in the exe; their format is unknown.
- Object type labels 1, 2, 3, 6 come from element names and one or two templates, not from the app's UI.
- The saved project is the blank one: no objects, so object serialization of a saved project was not compared with the template's.
