# Scrapbook MAX! 2: install layout (from the user's 2012 installer, under Wine)

History: openscrap no longer looks for an install (C6a). This file records the original's install.

Status: installed and mapped. **Not activated**: the in-app unlock dialog was not found (see "Activation").
No product key or activation code appears in this file.

## How it was installed

- Installer: `context/installer/full/install-scrapbook-max.exe` (Setup Factory 8, setup engine 8.2.2.0, 74,606,736 bytes, dated 2012-01-21).
  Product reports **Scrapbook MAX! 2.0, version 2.0.7.0** (the updater's `Update.exe` is dated 2011-05-31).
  So the build is already at 2.0.7; no update is needed.
- Silent install works: `wine install-scrapbook-max.exe /S`. It needs a display for Wine to start (see "Wine setup").
- The installer has **no serial-number page** (screens: Welcome, License, Install folder, Shortcut folder, Ready). The serial and activation code are entered inside the app.
- Prefix: `context/wine-full` (64-bit Wine 11, WoW64; `WINEARCH=win32` is refused). The app is a 32-bit exe and runs fine.
- `Key.txt` holds two codes under a title line (read it there, never copy it). The app's unlock dialog asks for "Serial number" and "Activation code" (older text also says name and email), so those two are the likely pair. Not confirmed.

## Wine setup that works (headless desk)

- The desktop session offers Wayland only, and `grim` screenshots hang. Use a private rootful Xwayland and capture it with ImageMagick:
  - `Xwayland :9 -geometry 1280x900 &` (with `WAYLAND_DISPLAY` set), then `DISPLAY=:9 wine ...`.
  - Screenshot: `DISPLAY=:9 import -window root out.png`.
  - Input: python-xlib XTEST (`Xlib.ext.xtest.fake_input`) on `:9`. No `xdotool` here. Nothing touches the real desktop's windows.
- Wine offers to download Gecko the first time the app opens an HTML page (the "Ordering Information" item opens the CHM help instead, and that one needs Gecko). Gecko was installed.
- Wine reports 2026 as the date. The app showed no trial notice, no days-left text and no watermark on print preview.

## Program files (`C:\Program Files (x86)\Scrapbook MAX! 2.0`, 80 MB, 526 files)

- `Scrapbook MAX!.exe` (main app; strings show a trial build: "Trial Version", "%d days left in your trial period", "limited to %d pages", "Saving as a PNG is not available in this version", "Product unlock failed. The program will now be closed.").
- `TemplateImporter.exe` and `TemplateImporterGP.exe` (open `.sm2t` templates and gallery packs).
- DLLs: `libjpg`, `libogg`, `libmpg`, `libmcl`, `libeay32`, `ssleay32`, `ir_sc`, `StarBurn`, `WnASPI32`.
- `Data/`: `_fonts.xml` (font list), `_page_size.xml`, `_res_types.xml`, `_help_map.xml`, `_blank.dat`, `scrsav.dat`, `ssapp.dat`, `wmproj.dat` (screensaver, slideshow and movie shells), `create.izp`, `intro.izp`, `newpage.izp`, `open.izp` (welcome and dialog artwork), `splash.jpi`, `err_dlg.jpi`, `SpellUS.lex`, `Custom.dic`, `HTML_Template/`.
- `Docs/`: `User Guide.pdf`, `sbmax20.chm`. Also `Readme.htm`, `License.txt`, `OFL.txt`.
- `Uninstall/`: `uninstall.xml`, `uninstall.dat`.

## Content (this build ships only a small starter set)

| Folder (under `Gallery/`, `Templates/`) | Files |
|---|---|
| `Images/Backgrounds` (Crafty Charm, Hints of Autumn) | 13 |
| `Images/Embellishments` (same two themes) | 47 |
| `Images/Paper Scraps` (Brick, Canvas, Cloth, Construction Paper, Fancy Mats, Fur, Reptile, Scales, Stone, Swirl, Weave, Wood) | 286 |
| `Images/Shapes` (Fancy, Objects) | 120 |
| `Images/Photos` | 10 (sample `.jpg`, no sets; recounted in F5) |
| `Audio/Music` | 3 (`.ogg`) |
| `Templates` | 3 `.sm2t` (Blank Scrapbook, Crafty Charm, Hints Of Autumn; 6 KB, 12.5 MB, 12.3 MB) |

- Whole install by extension: 297 png, 179 jpg, 9 dll, 5 xml, 5 dat, 4 izp, 4 exe, 3 sm2t, 3 ogg, 3 gif, 3 bmp, 2 txt, 2 jpi, 1 each pdf/lex/ico/html/htm/dic/chm.
- Fonts: about 40 TrueType files go into `C:\windows\Fonts` (named like `author_-_Name.ttf`), registered by the installer; `Data/_fonts.xml` lists 169 lines of font names.
- The New dialog offers 3 themes only. "Get More Themes" and "booster packs" point to scrapbookmax.com (not checked: the site is likely gone).

## File extensions

- `.sbm`: a project (`My Scrapbook.sbm`, next to a `thumbnail.dat` and a `Resources/AutoPlay/{Audio,Images}` folder). Registered as `ScrapbookMAX2.Document`.
- `.sm2t`: a template (`ScrapbookMAX2.Template`, opened by `TemplateImporter.exe`).
- Gallery pack archive: `ScrapbookMAX2.GalleryArchive` (also opened by `TemplateImporter.exe`; extension not read from the registry here, see follow-ups).
- Also seen in app strings: `.izp`, `.jpi`, `.lex`, `.dat` (internal), and export types PNG/TIF/MPG/WMV/AVI/JPG/PDF/HTML.

## Where things live

- Projects: `Documents\Scrapbook MAX! 2.0\Projects\<name>\<name>.sbm`. A project is saved the moment it is created (the New dialog autosaves; a second "My Scrapbook" asks to overwrite).
- User gallery: `Documents\Scrapbook MAX! 2.0\Gallery\{Images,Audio}`.
- Published output: `Documents\Scrapbook MAX! 2.0\Published Files\<name>\Images` (default, Publish To > Images).
- Preferences: `AppData\Roaming\IndigoRose\Scrapbook MAX!\2.0\Preferences.xml` (undo levels 10, autosave 30 min, page size 8x8 in at 200 dpi, publish settings) and `AppData.ini` (update schedule, `[Registration] ShowRegister`).
- Shared: `ProgramData\IndigoRose\Scrapbook MAX!\2.0\` (`sbmax.xml`, `Update.exe`, `Update.dat`, update log).
- Registry: only the uninstall entry (`HKLM\Software\Wow6432Node\Microsoft\Windows\CurrentVersion\Uninstall\Scrapbook MAX! 2.0`) and the three file classes above. **The app writes no key of its own in `user.reg`.** So trial and activation state is not in the registry on this build; it is in a file or in the exe's own state (not found yet).

## What the trial/full UI looks like

- Menus: File, Edit, Align, Page, Object, Effects, View, Help. File has New, Open, Save, Save As, Email, Publish To (Print, Order Prints Online, Images, Movie, Slideshow, Photo CD, Slideshow CD, PDF, HTML, Screensaver), Print Setup/Preview/Print, Export/Import Template.
- Help menu: Help, User's Guide, Ordering Information, Buy Online, Home Page, Online Community, Check for Update, About. **No Unlock or Enter Key item.**
- After the first new project a "Register Scrapbook MAX! online" box appears (Register Now / Register Later / Don't ask me again).
- Check for Update opens an updater wizard (Update.exe 3.5.4.1) that needs the vendor's server (not run).

## Activation

- Result: **not done.** Strings in the exe show an "Unlock Scrapbook MAX!" dialog (serial number + activation code) and an older "Enter Registration Key" one, but no menu item reaches them, and none appeared at start, on New, on Print Preview or Publish To > Images. Probably shown when the trial runs out, or after a trial-only action.
- The task's check ("licensed app starts with no trial nag, and a new project can be saved") is met in part: the app starts, shows only the register box, and saves a project. Whether it is licensed is unknown.

## Follow-ups filed

- R6: find how to open the Unlock dialog and activate.
- R7: map the file formats (`.sbm`, `.sm2t`, `.izp`, `.jpi`, gallery pack).

Also: no "layouts" folder exists in this build (only templates). The exe's strings say "Trial Version", so the
"full" installer may install the same trial-gated build; R6 should settle that.
Side effects in the prefix: Gecko was installed; Print Preview opened the real printer dialog (cancelled, nothing printed).
