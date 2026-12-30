# Scrapbook MAX! 2: UI inventory (checklist for openscrap)

Source: the full installer's build (2.0.7.0, the same exe family as the trial; R1 saw the same trial strings in it) running under Wine, plus its own help (`Docs/sbmax20.chm`, `Docs/User Guide.pdf`)
and the exe's string table. R4 took its screenshots in git-ignored `context/screenshots/R4/` (never in git).
On 2026-12-25 R8 opened almost every dialog under Wine. Tooltips now work (mouse moved in small steps, about 2.5 s dwell).
R8's screenshots are in git-ignored `context/screenshots/R8/`.
Tick a box when openscrap has the same thing. Legend: **[seen]** confirmed on screen under Wine (R4, or R1 for print preview);
**[seen R8]** confirmed on screen under Wine by R8; **[help]** from the original's help only; **[exe]** only a string/command name found in the exe (not seen on screen).
No product key or login appears here.
On 2026-12-28 T35 went through every box. A box with no tick is left out on purpose or is a gap: its `[openscrap T35: ...]` note gives
the reason or the task. Older notes such as "greyed until built" say how it was at that task; a later note, or the tick, wins.

The UI is built on the Codejock Xtreme Toolkit (menus with icons and a customizable toolbar/shortcut system,
see "Customize" in section 3). Page size default 8 x 8 in at 200 dpi; a project has up to 250 pages.

## 1. Window layout [seen]

- [x] Menu bar: File, Edit, Align, Page, Object, Effects, View, Help (eight top-level menus, in that order). [openscrap F28: the eight menus, in that order; most items are greyed until built]
- [x] Standard toolbar, then Common toolbar (both on by default); Align toolbar (off by default). [openscrap F29: the three rows sit under the menu bar; Standard and Common on, Align off; their buttons are in section 3]
- [x] Page tabs under the toolbars: one tab per page, named "Page 1", "Page 2"... (renamable), with a page icon. [openscrap T35: seen, with the page icon; a page was renamed]
- [x] Design area: grey stage around one white page; scrollbars when the page is bigger than the view. [openscrap F30: the stage and page; scroll bars only when needed; see "Zoom, scrolling and rulers" below]
- [x] Status bar (on by default) with a clickable zoom level that opens the zoom list. [seen R8] [openscrap F30: the bar and its zoom list; see below]
- [x] Rulers (View > Ruler, off by default). [seen R8] [openscrap F30: built; see "Zoom, scrolling and rulers" below]
- [x] Welcome screen at start: "Create a New Scrapbook" and "Open a Saved Scrapbook" (artwork screen, not a normal dialog). [openscrap F39: built, titled "Welcome to openscrap", with no advert line; rules in research/new-scrapbook.md]
- [x] Create New Scrapbook screen: theme thumbnails (Blank Scrapbook, plus installed themes), name box (default "My Scrapbook"), OK, Cancel, "Get More Themes >" link. Right-click a theme: Delete, Rename. [seen/help] [openscrap F39: built, without the "Get More Themes >" link (it leads to the vendor's site); right-click Delete and Rename are not built, as they would change the user's install; rules in research/new-scrapbook.md] [openscrap T35: F69 built right-click Rename and Delete since; checked by tests/app_new_themes.rs, not by hand]
- [x] Overwrite prompt when a project of that name exists ("Do you want to overwrite the existing scrapbook?" Yes/No). [seen] [openscrap F39: built; rules in research/new-scrapbook.md]
- [ ] "Register Scrapbook MAX! online" box after the first new project (Register Now / Register Later / Don't ask me again). [per R1] [openscrap T35: left out: openscrap has nothing to register]

## 2. Menus (all [seen] unless marked; shortcut in brackets; the dialogs behind the items are in section 5)

Status-bar help texts were read from the exe's string table by F28, and openscrap's table (src/app/commands.rs and the menu files) holds them. The table has no text for Adjust Color, Reset Menu and the three Toolbars items, so those are our own words; a few others are lightly reworded (grammar).

### File
- [x] New (Ctrl+N): opens Create New Scrapbook. With unsaved changes it asks "Save changes to <name>.sbm?" Yes / No / Cancel. [seen R8] [openscrap F39: built; it asks about unsaved changes, then opens Create New Scrapbook; rules in research/new-scrapbook.md]
- [x] Open... (Ctrl+O): Select A Scrapbook dialog (section 5) [seen R8]. Right-click a thumbnail: Delete. [help] [openscrap F38: built; rules in research/opening.md]
- [x] Save (Ctrl+S): greyed while nothing has changed. [seen R8] [openscrap F37: built; rules in research/saving.md]
- [x] Save As...: new folder, copies project files, new `.sbm`. [help] Dialog in section 5. [seen R8] [openscrap F37: built; rules in research/saving.md]
- [ ] Email...: sends all pages as images (max 800 px) via MAPI client, Gmail or SMTP. [help] Dialogs in section 5. [seen R8] [openscrap T35: left out: openscrap sends no email; publish to PDF or images and attach those; C8 took the greyed menu item out of the menus]
- [x] Publish To > (the same list as the Publish button on the Standard toolbar, F7) [seen R8] [openscrap T35: seen; it has Print, Images, PDF and HTML; what is left out has its reason below]
  - [x] Print... (no shortcut shown) [openscrap F57: built; see research/printing.md]
  - [ ] Order Prints Online... (opens a web page; not opened) [openscrap T35: left out: it is the vendor's paid service; C8 took the greyed menu item out of the menus]
  - [x] Images... [openscrap F55: built; see research/publishing-images.md]
  - [ ] Movie... [openscrap leaves this out (C6b)] [openscrap T35: left out: openscrap has no movie, slideshow, screensaver or CD publishing]
  - [ ] Slideshow... [openscrap leaves this out (C6b)] [openscrap T35: left out: openscrap has no movie, slideshow, screensaver or CD publishing]
  - [ ] Photo CD... [openscrap leaves this out (C6b)] [openscrap T35: left out: openscrap has no movie, slideshow, screensaver or CD publishing]
  - [ ] Slideshow CD... [openscrap leaves this out (C6b)] [openscrap T35: left out: openscrap has no movie, slideshow, screensaver or CD publishing]
  - [x] PDF... [openscrap F56: built; see research/publishing-pdf-html.md]
  - [x] HTML... [openscrap F56: built; see research/publishing-pdf-html.md]
  - [ ] Screensaver... [openscrap leaves this out (C6b)] [openscrap T35: left out: openscrap has no movie, slideshow, screensaver or CD publishing]
- [x] Print Setup... (section 5) [seen R8] [openscrap F57: built; see research/printing.md]
- [x] Print Preview (full-window preview, not a dialog) [seen R8] [openscrap F57: built; see research/printing.md]
- [x] Print... [openscrap F57: built; see research/printing.md]
- [ ] Order Prints Online... [openscrap T35: left out: it is the vendor's paid service; C8 took the greyed menu item out of the menus]
- [x] Export Template... (section 5) [seen R8] [openscrap T35: a template was exported (F60); see research/templates.md]
- [x] Import Template... (`.sm2t`/`.smt` templates; gallery packs via the "Files of type" list) [seen R8] [openscrap T35: a template was imported and seen in Add Page (F60); see research/templates.md]
- [x] Recent projects list (one item seen: `1 C:\users\...\My Scrapbook.sbm`; it holds 10) [openscrap F38: built; rules in research/opening.md]
- [x] Exit (Ctrl+Q) [openscrap F37: built; rules in research/saving.md]

### Edit
- [x] Undo (Ctrl+Z), Redo (Ctrl+Y). Undo levels set in Preferences (10 by default per R1). [openscrap F28: both work on the page editor; Ctrl+Shift+Z is kept as a second Redo key]
- [x] Cut (Ctrl+X), Copy (Ctrl+C), Paste (Ctrl+V), Delete (Del) [openscrap F32: built; rules in "Cut, Copy, Paste, Delete, Arrange and the arrow keys" below]
- [x] Select > [openscrap F31: all five built. All, Inverse and Tab grey on an empty page; the original's greying was not checked. Locked objects: All and Tab skip them, Inverse takes them, as in the original (F33).]
  - [x] All (Ctrl+A)
  - [x] Deselect (Ctrl+Shift+A)
  - [x] Inverse
  - [x] Next Object Below (Tab)
  - [x] Next Object Above (Shift+Tab)
- [x] Arrange > [openscrap F32: built; rules in "Cut, Copy, Paste, Delete, Arrange and the arrow keys" below]
  - [x] Bring to Front (Ctrl+Shift+Up)
  - [x] Bring Forward (Ctrl+Up)
  - [x] Send Backward (Ctrl+Down)
  - [x] Send to Back (Ctrl+Shift+Down)
- [x] Group (Ctrl+G), Ungroup (Ctrl+Shift+G) [openscrap F33: built; rules in "Groups, locks and pins" below]. The help says a group cannot be resized. The original resizes and turns it, and so does openscrap.
- [x] Lock (Ctrl+L) [openscrap F33: built; rules in "Groups, locks and pins" below]. A click goes through a locked object. The help says a single object is unlocked from its right-click menu (an Unlock item that I did not see, since I only right-clicked an unlocked object; **not verified**).
- [x] Unlock All (Ctrl+Shift+L) [openscrap F33: built; rules in "Groups, locks and pins" below]
- [x] Pin (Ctrl+P) [openscrap F33: built; rules in "Groups, locks and pins" below]. A pinned object cannot move, resize or turn. It can still be selected.
- [x] Unpin (Ctrl+Shift+P) [openscrap F33: built; rules in "Groups, locks and pins" below]
- [x] Preferences... (see section 5) [seen R8] [openscrap F49, F61: built with six of the eight pages; only Performance and Email are not here, see research/preferences.md]

### Align (every item acts on the "dominant" object: the last one selected, drawn with a solid box) [openscrap F35: built; rules in research/align.md]
- [x] Left (Ctrl+Alt+1)
- [x] Center Horizontal (Ctrl+Alt+2)
- [x] Right (Ctrl+Alt+3)
- [x] Top (Ctrl+Alt+4)
- [x] Center Vertical (Ctrl+Alt+5)
- [x] Bottom (Ctrl+Alt+6)
- [x] Distribute Vertical (Ctrl+Alt+7)
- [x] Distribute Horizontal (Ctrl+Alt+8)
- [x] Make Same Width, Make Same Height, Make Same Size (no shortcut)
- [x] To Page (Ctrl+Alt+9): makes the alignment items use the page instead of the dominant object. [openscrap F35: a switch, off at each start]

### Page
- [x] Add (Ins): Add Page dialog (section 5) [seen R8, opened from the menu]. The Ins key itself did not reach the page under XTEST (see Not verified). [openscrap F40: built, see research/page-tabs.md]
- [x] Remove (Ctrl+Del) [openscrap F40: built, see research/page-tabs.md]
- [x] Rename... (section 5) [seen R8] [openscrap F40: built, see research/page-tabs.md]
- [x] Import...: pages from another scrapbook (Ctrl-click for several). [help] Dialog in section 5. [seen R8] [openscrap T35: a page was imported (F41); see research/import-pages.md]
- [x] Duplicate (Ctrl+Shift+D) [openscrap F40: built, see research/page-tabs.md]
- [x] Organize...: list of pages with Move Up / Move Down. [help] Dialog in section 5. [seen R8] [openscrap F40: built, see research/page-tabs.md]
- [x] Save As Image...: current page to JPG/PNG/TIF. [help] Dialog in section 5. [seen R8] [openscrap F55: built; see research/publishing-images.md]
- [x] Settings...: Page Settings window (section 5). [openscrap F43: built, see research/page-settings.md]

### Object
- [x] Photo (Ctrl+1) [openscrap F42: built; opens the Picture picker, then the Properties window; OK adds the item; see research/adding-pictures.md and research/picture-properties.md]
- [x] Embellishment (Ctrl+2) [openscrap F42: built; as Photo; see research/adding-pictures.md]
- [x] Paper Scrap (Ctrl+3) [openscrap F42: built; as Photo; see research/adding-pictures.md]
- [x] Caption (Ctrl+4) [openscrap F18: adds it with the defaults; no Properties dialog yet] [openscrap F47: built; the Caption Properties window opens first; see research/text-properties.md]
- [x] Ribbon Text (Ctrl+5) [openscrap F18: same] [openscrap F47: built; the Ribbon Text Properties window opens first; see research/text-properties.md]
- [x] Journal Text (Ctrl+6) [openscrap F47: built; the Journal Text Properties window opens first; see research/text-properties.md]
- [x] Properties (Ctrl+Enter): greyed out with no selection. [seen R8] [openscrap F45: built for a photo, embellishment or paper scrap; greyed for a text and a locked object; a text's Properties is not built yet; see research/picture-properties.md] [openscrap F47: now for texts too; see research/text-properties.md]

Photo and Paper Scrap first open the Select dialog, then that object's Properties dialog (section 5). [seen R8] Embellishment did the same in the help; the Select Embellishment dialog itself was not opened by R8.

### Effects (greyed out unless a photo or embellishment is selected; effects work only on those two)
- [x] Red Eye Removal... (section 5) [seen R8] [openscrap F54: built; see research/effects.md section 9]
- [x] Remove Scratches [openscrap F52: built; makes a new picture file; see research/effects.md]
- [x] Eraser (E): opens the Eraser dialog (section 5) [seen R8] [openscrap F53: built; see research/effects.md section 10]. Also the toolbar button.
- [x] Flip Horizontal, Flip Vertical [openscrap F52: built; see research/effects.md]
- [x] Adjust Color (= Advanced tab of Photo Properties, section 5) [seen R8], Grayscale, Sepia [openscrap F52: built; Grayscale and Sepia are color settings; see research/effects.md]
- [x] Blur, Sharpen [openscrap F52: built; see research/effects.md]
- [x] Crackle, Emboss, Gauze, Mosaic, Oil Painting, Solarize, Watercolor [openscrap F52: built; see research/effects.md]
- [x] Advanced...: Image Effects dialog (section 5) [seen R8] [openscrap F52: built; see research/effects.md]

### View
- [x] Zoom In, Zoom Out (also Ctrl + mouse wheel) [openscrap F30: both menu items step the zoom; the wheel is in section 6]
- [x] Zoom Level >: Fit All (Ctrl+0, default, ticked), 10%, 20%, 25%, 50%, 75%, 100%, 150%, 200%, 300%, 400% [openscrap F30: the list, with Fit All ticked by default; Ctrl+0 is Fit All]
- [x] Toolbars >: Standard (ticked), Common (ticked), Align (unticked) [openscrap F29: each item shows or hides its toolbar, with ticks as in the original]
- [x] Status Bar (ticked by default) [openscrap F30: built, with its tick]
- [x] Ruler (unticked by default) [openscrap F30: built, with its tick]
- [x] Reset Menu (Ctrl+Alt+R): restores the menu bar if it is not visible. [openscrap F83: greyed until something is changed; asks first, as own menus are deleted; puts the menu bar and all menus back; rules in research/customize.md]
- [x] Previous Page (Page Up), Next Page (Page Down): greyed on a one-page project. [openscrap F28: both work on the page editor; they are lit on every page of a multi-page project]
- Previous Page and Next Page are both lit on page 1 of a project with several pages (R8's picture m.png).

### Help
- [x] Scrapbook MAX! Help (CHM help file), F1 [seen R8] [openscrap F63: a Help window with topics on the left and text on the right; the topics are docs/help.md, then one per menu from the command table]
- [ ] Scrapbook MAX! User's Guide (PDF) [openscrap leaves this out (C6b)] [openscrap T35: left out: it is the original's own document; openscrap has its Help window]
- [ ] Ordering Information (help topic) [openscrap F63: left out; openscrap is not sold and the vendor sells the original] [openscrap T35: stays left out, for the reason before this]
- [ ] Buy Online [openscrap F63: left out, as Ordering Information] [openscrap T35: stays left out, for the reason before this]
- [ ] Home Page, Online Community (open a web browser) [openscrap F63: greyed; where they should lead is open] [openscrap T35: left out: they are the vendor's web pages; C8 took the greyed menu items out of the menus]
- [ ] Check for Update... (separate updater program, needs the vendor's server) (first page seen, section 5) [seen R8] [openscrap F63: left out; it asks the vendor's server for a newer version of the original, not of openscrap] [openscrap T35: stays left out, for the reason before this]
- [x] About Scrapbook MAX! (version and copyright), F12 [seen R8] [openscrap F63: shows openscrap's name and version, and who owns the original's name and content; a click or Escape closes it]

## 3. Toolbars [seen R8: tooltips and shortcuts; icons seen by R4]

Tooltip texts are as shown on screen. Shortcuts come from the overflow lists (see "Add or Remove Buttons" below).

### Standard toolbar, left to right [seen R8]
- [x] New, Open, Save (Ctrl+N, Ctrl+O, Ctrl+S) [openscrap F29: three buttons with these tooltips and our icons; each is greyed until its command is built]
- [x] Publish (printer icon): tooltip "Publish", command name "Popup", key F7. It opens the same list as File > Publish To. [openscrap F29: the button and F7 open the list; F7 also with the Standard toolbar hidden; the list's items are greyed]
- [x] Undo (Ctrl+Z), Redo (Ctrl+Y) [openscrap F29: both work from their buttons]
- [x] Bring To Front (Ctrl+Shift+Up Arrow), Bring Forward (Ctrl+Up Arrow), Send Backward (Ctrl+Down Arrow), Send To Back (Ctrl+Shift+Down Arrow) [openscrap F29: four buttons with these tooltips; F32 made them work]
- [x] Chevron at the end: the overflow menu (below) [openscrap F62: built; the arrow at the end of the row, see Add or Remove Buttons below; rules in research/customize.md]

### Common toolbar, left to right [seen R8]
- [x] "Add a Photo to the page" (Ctrl+1) [openscrap F29: button with this tooltip and our icon] [openscrap F42: built; works from the button; see research/adding-pictures.md]
- [x] "Add an Embellishment to the page" (Ctrl+2) [openscrap F29: as Photo] [openscrap F42: built; see research/adding-pictures.md]
- [x] "Add a Paper Scrap to the page" (Ctrl+3) [openscrap F29: as Photo] [openscrap F42: built; see research/adding-pictures.md]
- [x] "Add a Caption to the page" (Ctrl+4) [openscrap F29: works from its button]
- [x] "Add Ribbon Text to the page" (Ctrl+5) [openscrap F29: works from its button]
- [x] "Add Journal Text to the page" (Ctrl+6) [openscrap F29: button with this tooltip; greyed until built] [openscrap F47: built; the Journal Text Properties window opens first; see research/text-properties.md]
- [x] "View the selected object's properties" (Properties, Ctrl+Enter; magnifier/hand icon, greyed with no selection) [openscrap F29: button with this tooltip. Our own magnifier icon, no hand] [openscrap F45: built for a picture; greyed for a text and a locked object; a text's Properties is not built yet; see research/picture-properties.md] [openscrap F47: now for texts too; see research/text-properties.md] [openscrap F100: since F100 its icon is a sheet with three sliders, so it differs from the zoom magnifier]
- [x] "Erase portions of the selected object's image" (Eraser, E) [openscrap F29: button with this tooltip; built in F53, see research/effects.md section 10]
- [x] Add Page (Ins), Remove Page (Ctrl+Del), Page Settings (no shortcut), Help (F1; blue ? with a drop-down arrow) [openscrap F29: three buttons, greyed until built; Help is a plain button with the tooltip "Help" and no drop-down arrow yet]
- [x] Chevron at the end: the overflow menu (below) [openscrap F62: built; the arrow at the end of the row, see Add or Remove Buttons below; rules in research/customize.md]

### Align toolbar [seen R8]
- [x] Off by default. Show it with View > Toolbars > Align, or right-click the toolbar area and tick Align. It docks as a second row under the Standard row. [openscrap F29: off by default; when on, it has a row of its own under the Standard and Common rows; the group lines follow the Align menu's groups, not checked against the original]
- [x] 12 icons, tooltips in order: Align Left | Align Center Horizontal | Align Right | Align Top | Align Center Vertical | Align Bottom | Distribute Vertical | Distribute Horizontal | Make Same Width | Make Same Height | Make Same Size | To Page (the last icon has a chevron too) [openscrap F29: the 12 buttons in this order, with these tooltips; F35 built them, and they grey with their commands; F62: the arrow at the end of this row is built, see Add or Remove Buttons below]

### Overflow chevrons [seen R8]
- [x] Both chevrons (the end of the Standard row and the end of the Common row) are the toolbar overflow. Tooltip: "Add or Remove Buttons". [openscrap F62: built; an arrow at the end of each toolbar, with this tooltip; rules in research/customize.md]
- [x] Menu: Standard (a list with ticks and a shortcut column, ending with Reset Toolbar), Common (the same kind of list, ending with Reset Toolbar), Customize... [openscrap F62: built; first the buttons with no room, then a list per toolbar, then Customize...; the list stays open after a click; Reset Toolbar is for built-in toolbars and asks no question; rules in research/customize.md]

### Other toolbar behaviour
- [x] Right-click the toolbar area: menu Standard (ticked), Common (ticked), Align (unticked), separator, Customize... [seen R8] [openscrap F29: the same menu, with ticks; F62: Customize... opens the Customize window, see research/customize.md]
- [x] Customize dialog [seen R8]. Opened from the chevron > Customize... or right-click > Customize.... It is a small dialog with four tabs and a Close button. [openscrap F62: built as the Customize window; changes are in force at once, so there is no Cancel; rules in research/customize.md]
  - [x] Toolbars tab: list with ticks: Menu Bar (ticked), Standard, Common, Align (unticked). Buttons New..., Rename..., Delete, Reset... Rename and Delete are greyed for the built-in bars. [openscrap F62: built; Menu Bar is always ticked and greyed, our decision; own toolbars are New..., Rename..., Delete (asks first); Reset... asks first and is for built-in ones; rules in research/customize.md]
  - [x] Commands tab: text "To add a command to a toolbar: select a category and drag the command out of this dialog box to a toolbar." Categories: File, Edit, Align, Page, Object, Effects, View, Help, All Commands, Built-in Menus, New Menu. A commands list with icons. [openscrap F62: built; F83: category New Menu is built, and commands and menus can be dragged in and out of menus; rules in research/customize.md]
  - [x] Keyboard tab: Category drop-down, Commands list, "Key assignments:" box, buttons Assign / Remove / Reset All, "Press new shortcut key:" box, Description text (for New: "Create a new scrapbook"; other descriptions not seen). [openscrap F62: built; a command can have several shortcuts; refused keys and the Tab rule are in research/customize.md]
  - [x] Options tab: [openscrap F62: partly built; group "Other" is built, the rest is left out (the Personalized Menus and Toolbars group and the Menu animation list); see research/customize.md] [openscrap T35: seen; the parts left out have no meaning here, as menus always show everything and have no animation]
    - group "Personalized Menus and Toolbars": "Always show full menus" (unticked); "Show full menus after a short delay" (ticked; a sub-option of the first); button "Reset menu and toolbar usage data".
    - group "Other": "Large icons" (unticked); "Show ScreenTips on toolbars" (ticked); "Show shortcut keys in ScreenTips" (unticked); "Menu" animation drop-down: (System default), Random, Unfold, Slide, Fade, None.
  - [x] All Commands list (alphabetical; read by scrolling; complete as far as seen): About Scrapbook MAX!, Add, Adjust Color, Advanced..., Arrange, Blur, Bottom, Buy Online, Caption, Center Horizontal, Center Vertical, Check for Update..., Copy, Crackle, Cut, Delete, Distribute Horizontal, Distribute Vertical, Duplicate, Email..., Embellishment, Emboss, Eraser, Exit, Export Template..., Flip Horizontal, Flip Vertical, Gauze, Grayscale, Group, Home Page, Import Template..., Import..., Journal Text, Left, Lock, Make Same Height, Make Same Size, Make Same Width, Mosaic, New, Next Page, Oil Painting, Online Community, Open..., Order Prints Online..., Ordering Information, Organize..., Paper Scrap, Paste, Photo, Pin, Preferences..., Previous Page, Print Preview, Print Setup..., Print..., Properties, Publish To, Recent File, Red Eye Removal..., Redo, Remove, Remove Scratches, Rename..., Reset Menu, Ribbon Text, Right, Ruler, Save, Save As Image..., Save As..., Scrapbook MAX! Help, Scrapbook MAX! User's Guide, Select, Sepia, Settings..., Sharpen, Solarize, Status Bar, To Page, Toolbars, Top, Undo, Ungroup, Unlock All, Unpin, Watercolor, Zoom In, Zoom Level, Zoom Out. [openscrap F62: built; single commands, including those inside submenus; the submenus are under Built-in Menus; see research/customize.md]
  - [x] None of the exe-only commands of section 7 is in this list, except Duplicate. "Popup" (the Publish button, F7) is on the Standard toolbar list but not in All Commands. [openscrap T35: a fact about the original, nothing to build]

## 4. Context menus [seen]

- [x] Page (right-click empty area): Paste, Photo..., Embellishment..., Paper Scrap..., Caption..., Ribbon Text..., Journal Text, Save As Image..., Settings... [openscrap F34: built; see research/right-click-menus.md. Greyed: Journal Text; Paste with nothing copied. Save As Image: built in F55, see research/publishing-images.md] [openscrap F47: Journal Text is no longer greyed; see research/text-properties.md]
- [x] Object (right-click a selected object): Properties, Cut, Copy, Delete, Align >, Arrange >, Group, Ungroup, Lock, Pin, Unpin, Restore aspect, Bendable, Save As PNG... (trial exe says PNG saving is unavailable in the trial; unlock status of this install unknown). [openscrap F34: built; see research/right-click-menus.md. Greyed: Properties for a text or a locked object (built for pictures, F45; see research/picture-properties.md), Bendable on ribbon text (ticked, as it always bends) and on journal text (F48: built for bendable captions; see research/bending.md). Save As PNG: built in F55, see research/publishing-images.md] [openscrap F47: a text's Properties is no longer greyed; see research/text-properties.md] [openscrap F81: built Effects > (on a photo or embellishment) and Clear image; Effects' items are all built (F52, and Eraser in F53); see research/right-click-menus.md]
- [x] Right-click an object also reaches Image Effects (Effects > Advanced) per the help. [help] [openscrap F52: built; Effects is in the Object right-click menu; see research/right-click-menus.md]
- [x] Select dialogs: Photo, Embellishment, Paper Scrap, Shape, Image/Pattern, each with a Browse variant and shortcut folders (My Pictures, Gallery, My Documents, My Computer). [help; the Photo, Paper Scrap and Shape dialogs seen by R8 are in section 5] [openscrap F42: Photo, Embellishment and Paper Scrap built; Shape and Image/Pattern not; see research/adding-pictures.md] [openscrap T35: all five are built: Shape came with F45, Image/Pattern with F47; all were opened]

## 5. Dialogs

Ones opened and seen are marked [seen] (R4) or [seen R8] (R8). Fields come from the help text unless noted.
Two dialog styles: artwork dialogs (lilac frame with a tab-shaped caption: New, Open, Add Page, Import Page, Select Shape) and plain Windows-style dialogs (everything else, including Select Photo, Select Embellishment and Select Paper Scrap: measured by F42, see research/adding-pictures.md).
The Crafty Charm sample page is 2400 x 2400 px (12 in at 200 dpi); the preferences default to 8 x 8 in at 200 dpi.

### Object properties (all have OK, Cancel, Help; Settings tab then Advanced tab)
- [x] Caption Properties [seen] [openscrap F47: built; see research/text-properties.md; Spelling built in F61, see research/spelling.md]. Settings: Preview (checkerboard), Text box, Spelling button, Font drop-down with Bold/Italic/Underline/Strikethrough toggles, Options (Shadow + Settings..., Bendable), Fill (Style: Solid Color / Color Blend / Image/Pattern; two color pickers; Select Image...; Transparency slider + number). Advanced [seen]: Outline (Show outline, Color, Thickness 5.0, Transparency), Spacing (Character 1.0), Character Set (Script: Default), Curve Settings (Bendable, Smoothness 1.00).
- [x] Ribbon Text Properties [seen R8] [openscrap F47: built; see research/text-properties.md; Spelling built in F61, see research/spelling.md]. Settings: Preview (wide strip); group "Text": single-line box + Spelling; Font group with a font drop-down that previews each font in its own face, B/I/U/S toggles, Size 60; Options: Shadow (ticked in the Crafty Charm sample) + Settings...; Fill as Journal Text. Advanced: Outline as Journal Text; Spacing: Character 1.0 only; Character Set: Script; group "Curve Settings": "Smoothness:" slider + 1.00, "Connect endpoints", "Prevent overlapping characters" (enables "Mode:" drop-down: Between adjacent characters (Default) / Within each word / Between adjacent words / Throughout entire text).
- [x] Journal Text Properties [seen R8] [openscrap F47: built; see research/text-properties.md; Spelling built in F61, see research/spelling.md]. Settings: Preview (checkerboard); group "Text": multi-line box + three alignment toggle buttons (left, centre, right) + Spelling button; group "Font": font drop-down (empty in the sample), toggle buttons Bold / Italic / Underline / Strikethrough, "Size:" 25; group "Options": Shadow + Settings...; group "Fill": "Style:" drop-down (Solid Color), colour drop-down, second colour drop-down (greyed), "Select Image..." (greyed), "Transparency:" slider + number 0. Advanced: group Outline: "Show outline", Color, Thickness 5.0, Transparency 0 (greyed until ticked); group Spacing: Character 1.0, Line 1.2; group "Character Set": "Script:" Default. No curve settings.
- [x] Photo Properties [seen R8] [openscrap F45: built; see research/picture-properties.md]. Settings: Preview; "Crop" toggle button (tooltip "Crop the image"; when on, Transparency is greyed and a "Keep aspect" checkbox, ticked, appears; the box can be dragged in the preview); "Change Picture..."; group Transparency: slider + number 0; group Options: "Custom shape" + "Select...", "Invert shape" (needs Custom shape), "Shadow" + "Settings...". Advanced: Preview; group "Color/Tint": "Adjust color" checkbox, then Hue (slider, number 0, "Relative" ticked), Saturation (same), Lightness (slider, number 0).
- [x] Embellishment Properties [seen R8] [openscrap F45: built; see research/picture-properties.md]: as Photo Properties (with the Crop button), but Options has only Shadow + Settings... (no Custom shape or Invert shape).
- [x] Paper Scrap Properties [seen R8] [openscrap F45: built; see research/picture-properties.md]: as Photo Properties but with no Crop button (only "Change Picture..."); keeps Custom shape, Invert shape and Shadow.
- [x] Shadow Settings [seen R8] [openscrap F45: built; see research/picture-properties.md] (from "Settings..."): "Angle:" dial + number 315; "Color:" drop-down (black); "Distance:" slider + 10 px; "Transparency:" slider + 25 %; "Blur:" slider + 8; "Global" checkbox; OK, Cancel, Help.
- [x] Select dialogs [seen R8]: [openscrap T35: all four below are built]
  - [x] Paper Scrap: plain Windows style, not an artwork frame; left "Category" list with a thumbnail per category (Brick, Canvas, Cloth, ...); right "Files" grid (name under each thumbnail); button "Browse..." bottom left; OK, Cancel, Help. [openscrap F42: built; see research/adding-pictures.md]
  - [x] Shape (Custom shape > Select...) [openscrap F45: built, as the picture picker; see research/picture-properties.md]: same layout; categories Fancy and Objects; files "photoshape-NNNN".
  - [x] Photo: file picker with a left shortcut bar (My Pictures, Gallery, My Documents, My Computer), "Look in:" combo, back/up/view buttons, thumbnail list, OK, Cancel, Help. Gallery goes to the install's gallery Photos folder. [openscrap F42: built; goes straight to the file picker; the Views and Help buttons are left out; see research/adding-pictures.md]
  - [x] Embellishment: seen by F42, plain Windows style, as Paper Scrap. [openscrap F42: built; see research/adding-pictures.md]
- [x] Crop mode in the preview: Ctrl + wheel grows/shrinks the box; Ctrl + drag moves it. [help; the crop box behaviour itself not seen by R8] [openscrap F45: built; see research/picture-properties.md]
- [x] Preview pattern/image: Alt + drag rotates, Ctrl + drag moves, Ctrl + wheel zooms (paper scrap and image-pattern fills). [help] [openscrap F47: text fills built, see research/text-properties.md; paper scraps built in F84, see research/picture-properties.md]
- [x] The sample template's full-page background is a locked 2400 x 2400 px object: selecting it greys out Object > Properties and the Effects items. [seen R8] [openscrap T35: a locked photo greyed Properties and every Effects item; a full-page one was not tried]

### File and project dialogs [seen R8]
- [x] Open (Select A Scrapbook): artwork dialog "Select A Scrapbook:" with a thumbnail grid (name under each; scrolls); OK, Cancel. [openscrap F38: built; rules in research/opening.md]
- [x] New with unsaved changes: "Save changes to <name>.sbm?" Yes / No / Cancel. Save is greyed while nothing has changed. [openscrap F37: built; rules in research/saving.md]
- [x] Save As...: small dialog "New scrapbook name:" with "Copy of <name>" selected; OK, Cancel. [openscrap F37: built; rules in research/saving.md]
- [x] Confirm Overwrite and Notice boxes [seen F37]: "Confirm Overwrite" asks 'A scrapbook called "Other" already exists ... Do you want to overwrite the existing scrapbook?' Yes / No. "Notice" boxes (warning sign, OK) say the name is empty, has bad characters, or is the scrapbook's own name. [openscrap F37: built; the own-name notice is reworded; rules in research/saving.md]
- [ ] Email: dialog "Select how you want to email your scrapbooks:" with radios "Microsoft Outlook / Outlook Express (or my default MAPI client)" (default), "Gmail", "Other" (enables "Configure SMTP Settings"); checkbox "Always use this method (don't ask me again)"; OK, Cancel, Help. [openscrap T35: left out: openscrap sends no email; publish to PDF or images and attach those]
  - [ ] Configure SMTP Settings: group "SMTP Settings": "SMTP server address:" (empty), "Server port number:" 25 + "Use Default", "This server requires a secure connection (SSL)", "This server requires authentication" (enables Username, Password, "Ask me for my password each time" (ticked), and "Authentication method:" with AUTH LOGIN as the default; the original's help also lists CRAM-MD5, AUTH PLAIN and NTLM, not read in R8); OK, Cancel, Help. [openscrap T35: left out: openscrap sends no email; publish to PDF or images and attach those]
  - [ ] Gmail login: Username, Password, "Remember my password"; OK, Cancel, Help. [openscrap T35: left out: openscrap sends no email; publish to PDF or images and attach those]
  - [ ] The send form was not reached (see Not verified). From the help only [help]: Send Email has From, To, CC, Subject, Attach and Body; there is also an SMTP Login box (username, password, remember). [openscrap T35: left out: openscrap sends no email; publish to PDF or images and attach those]
- [x] Export Template...: "Template name:" (default the project name); checkboxes "Remove photos" (ticked), "Optimize embellishment sizes" (unticked), "Ungroup/unpin/unlock objects" (ticked); group "Optional Details": Designer, Tags (prefilled sample "Feminine, Anniversary, Home"), Website, Email, Copyright; OK, Cancel, Help. [openscrap T35: seen with all these fields (F60); Tags holds the scrapbook's own tags]
- [x] Import Template...: Wine-style file Open dialog (back/forward/up, folder tree, file list, "File name:", "Files of type:" drop-down: "Template Files (*.sm2t, *.smt)" / "Gallery Packs (*.smb)" / "All files (*.*)"; Open, Cancel). The importer window ("Details" button lists where files went) [help]. [openscrap T35: built with the system's own file window, and Details (F60)]

### Page and project
- [x] Page Settings [seen]: tabs Background and Size. Background: preview, background color, Background image (checkbox) + Select..., Tile image, Transparency. Size: Presets, Width, Height, Size units (Pixels, Inches, Centimeters), Resolution, Resolution units (pixels/inch, pixels/cm). [openscrap F43: built, see research/page-settings.md]
- [x] Add Page [seen R8]: artwork dialog "Select a Theme:" with a scrolling thumbnail grid, 4 per row: Blank Page, Crafty Charm Page 1..5, Hints of Autumn Page 1..5 (11 entries); "Give Your Page A Name:" box, default "Page N" (the lowest number no page has); OK, Cancel. [openscrap F40: built, see research/page-tabs.md]
- [x] Rename Page [seen R8]: small dialog "Please enter your new page name:" with an edit box (current name selected); OK, Cancel. [openscrap F40: built, see research/page-tabs.md]
- [x] Import Page [seen R8]: artwork dialog "Select Page(s)": left scrolling list of the user's scrapbooks (thumbnail + name); right pane with the selected scrapbook's pages (thumbnail + name); OK, Cancel. [openscrap F41: built; rules in research/import-pages.md]
- [x] Organize Pages [seen R8]: list of page names, Move Up (greyed on the first page), Move Down; OK, Cancel, Help. [openscrap F40: built, see research/page-tabs.md]
- [x] Save As Image [seen R8]: group "Image": "Output filename:" (default `<Pictures folder>\<project> - <page name>.jpg`) + Browse; "Preset:" drop-down Full Size / Standard / Web/Email / Custom. Group "Advanced": "Image type:" JPG / PNG / TIF; "JPEG quality:" drop-down (90; greyed for PNG); "Width:" x "Height:" (0 x 0; greyed unless Custom). For PNG a checkbox "Make background transparent (save as embellishment)" appears, and the file extension follows the type. OK, Cancel, Help. T32: reached from the page's right-click menu (not the File menu); Full Size PNG of a 12 in page is 2400 x 2400 RGB, one pixel per page pixel. [openscrap F55: built; see research/publishing-images.md]

### Print and publish
- [x] Print... [seen R8]: standard Windows Print dialog (Printer Name + Properties; Status, Type, Where, Comment, Print to file; Print range: All / Pages from..to (1 to page count) / Current Page; Copies: Number of copies, Collate; OK, Cancel). [openscrap F57: built; see research/printing.md]
- [x] Print Setup... [seen R8]: Printer group (Name, Properties; Status, Type, Where, Comment); group Paper (Size, Source "Automatically Select"); group Orientation (Portrait / Landscape); group "Page Scaling": radios "Shrink large pages" (default), "Fit to paper", "Scale to size:" (enables Height / Width and unit drop-downs, default Inches); OK, Cancel, Help. No Network button. [openscrap F57: built; see research/printing.md]
- [x] Print Preview [seen R8]: a full-window preview, not a dialog. Top button row: Print..., Next Page, Prev Page, Two Page, Zoom In, Zoom Out, Close. Status line "Page 1"; grey area with a white sheet. [openscrap F57: built; see research/printing.md]
- [x] Publish to Images [seen R8]: group "Image": "Output folder:" (default under `<Documents>\Scrapbook MAX! 2.0\Published Files\<project>\Images`) + Browse; "Preset:" (Full Size); group Advanced: Image type JPG, JPEG quality 90, Width x Height 0 x 0 (greyed for Full Size); OK, Cancel, Help. [openscrap F55: built; see research/publishing-images.md]
- [ ] Publish to Movie [seen R8]: group "Movie": Filename (default under `Published Files\<project>\<project>.mpg`) + Browse; "Page time:" 5 seconds; "Transitions:" None / Crossfade / Random (default Random); "Transition time:" 2 seconds; "Preset:" Computer Video (default) / North American TV (NTSC) / European TV (PAL) / Smallest File Size / Custom. Group Advanced: "Video type:" MPEG1 (default; AVI also); "AVI codec:" ("Full Frames, uncompressed", greyed for MPEG1); "Width:" x "Height:" 800 x 800; "Frames per second:" 30. Button Music... bottom left; OK, Cancel, Help. [openscrap T35: left out: openscrap has no movie, slideshow, screensaver or CD publishing]
- [ ] Music... (Movie, Slideshow, Screensaver, Slideshow CD) [seen R8]: window with one tab "Settings". Group "Track List" (columns File Name, Length) with buttons Add..., Remove, move up, move down, Play, Stop. Group "Play Mode": Sequential (default) / Random. OK, Cancel, Help. Resizable. [openscrap T35: left out: openscrap has no movie, slideshow, screensaver or CD publishing]
- [ ] Publish to Slideshow [seen R8]: group "Slideshow": Filename (default `<project>.exe`, a self-running exe) + Browse; Page time 5 seconds; Background colour drop-down (black); "Auto-start slideshow" (ticked); "Loop slideshow" (ticked); Preset (Standard); Advanced: JPEG quality 80, Width x Height 1024 x 1024; Music...; OK, Cancel, Help. [openscrap T35: left out: openscrap has no movie, slideshow, screensaver or CD publishing]
- [ ] Publish to Photo CD and Publish to Slideshow CD [seen R17]: without a burner both stop at "You cannot use this publishing option because Scrapbook MAX! could not find any CD or DVD burner drives on your system." (OK). The real dialogs were opened in R17 by patching a throwaway copy of the exe (see R17 below). The bare Xwayland desk drew no title bars, so window titles were not seen. [openscrap T35: left out: openscrap has no movie, slideshow, screensaver or CD publishing]
  - Photo CD: one group "Photo CD" with the label "CD writer drive:" and a drop-down (the list of burners; empty here, so its first row shows as a blank highlighted bar); buttons OK, Cancel, Help. No image settings at all (the help's "image settings" is wrong).
  - Slideshow CD: one group "Slideshow CD": "CD writer drive:" drop-down; "Page time:" number box with up/down arrows (default 5) followed by "seconds"; "Background:" colour drop-down (default black); tick boxes "Auto-start slideshow" (ticked) and "Loop slideshow" (ticked); a "Music..." button (with a note icon, bottom left; opens the Music window above); OK, Cancel, Help. The same fields as Publish to Slideshow minus Filename, Preset and Advanced.
  - OK with no drive chosen does nothing (the dialog stays). The burn itself (progress, disc check, the files written) was not seen.
- [x] Publish to PDF [seen R8]: group "PDF": Filename (default `<project>.pdf`) + Browse; radios "Print resolution" (default) / "Screen resolution"; OK, Cancel, Help. [openscrap F56: built; see research/publishing-pdf-html.md]
- [x] Publish to HTML [seen R8]: group "HTML": "Output folder:" (default under `Published Files\<project>\HTML`) + Browse; Preset Web/Email; Advanced: JPEG quality 70, Width x Height 650 x 650; OK, Cancel, Help. [openscrap F56: built; see research/publishing-pdf-html.md]
- [ ] Publish to Screensaver [seen R8]: group "Screensaver": Filename (default `<project>.scr`) + Browse; Page time 5 seconds; Background colour (black); Preset Standard; JPEG quality 80; 1024 x 1024; Music...; OK, Cancel, Help. No Auto-start or Loop boxes. [openscrap T35: left out: openscrap has no movie, slideshow, screensaver or CD publishing]
- [ ] Order Prints Online: opens a web page; not opened. [openscrap T35: left out: it is the vendor's paid service; C8 took the greyed menu item out of the menus]

### Effects dialogs
- [x] Effects menu items [seen R8] [openscrap F52: built; see research/effects.md]: they stay greyed for text and the locked background. For a photo with a real picture they work. With some embellishments selected, Advanced... and Red Eye Removal... showed no dialog under Wine (R16 could not reproduce it: see "R16 findings" below).
- [x] Image Effects [seen R8] [openscrap F52: built; see research/effects.md] (Effects > Advanced..., or right-click): group "Effect:" (scrolling list, 31 entries); group "Settings:" (per effect); buttons Apply and Default (Default greyed when an effect has no settings); group "Preview:" (checkerboard with the picture); bottom Undo, OK, Cancel, Help. Resizable; F1 opens help for the focused effect [help]. The list in order, with each effect's settings at their default values:
  - [x] Blur: Filter size 8, Intensity 57 %
  - [x] Brightness/Contrast: Brightness slider, Contrast slider
  - [x] Crackle: Depth 50, Mode 2
  - [x] Edge Detector: Detail 3, Low 50 %, High 80 %
  - [x] Elliptical: X Radius 100, Y Radius 100, X Offset 0, Y Offset 0, Mode Horizontal
  - [x] Emboss: Light angle 45 degrees, Light height 35 degrees, Depth 7
  - [x] Gaussian Noise: Intensity 2000, Monochromatic ticked
  - [x] Gauze: Blur 50 %, Sharpen 60 %, Clarity 50 %, Mode Full Color
  - [x] Grayscale: no settings ("There are no settings for this effect.")
  - [x] Halftone: Dot size 3, Smooth dots ticked
  - [x] Lens: Max radius 100, X Center offset 0, Y Center offset 0
  - [x] Mosaic: Square size 15
  - [x] Motion Blur: Style Linear, Angle 45, Distance 5, Blur steps 5
  - [x] Negative Noise: Intensity 1000, Monochromatic ticked
  - [x] Offset: X Offset 50, Y Offset 50, Mode Wrap Both
  - [x] Oil Painting: Brush size 5, Density 128, Blend edges ticked
  - [x] Perlin: Amount 10, X Scale 15, Y Scale 15
  - [x] Pinch: Max radius 100, Intensity 10, X Center offset 0, Y Center offset 0
  - [x] Random: Amount 5
  - [x] Remove Scratches: Filter size 7, Detail 50, Blend percent 100 %
  - [x] Scribble: Mode 0, Line darkness 90, Filter first unticked
  - [x] Sepia: Tint color swatch, brown
  - [x] Sharpen: Filter size 3, Intensity 20 %
  - [x] Solarize: no settings
  - [x] Spin: Max radius 150, Angle offset 45, X Center offset 0, Y Center offset 0
  - [x] Spin Wave: Max radius 350, Angle offset 45, Waves 3, X Center offset 0, Y Center offset 0
  - [x] Stipple: Spot size 50, Filter 0, Noise first ticked
  - [x] Tint: a Red to Green slider
  - [x] Uniform Noise: Intensity 500, Monochromatic ticked
  - [x] Watercolor: Blur 50 %, Increase contrast and Lighten image unticked
  - [x] Wow: Style Wow, Max radius 500
  - This corrects the earlier list (R4, from help). R4 had separate "Negative" and "Noise" entries; the real list has "Negative Noise" and no plain Negative or Noise. The other R4 names (Offset, Perlin, Random, Scribble, Stipple, Wow) are all present.
  - Stability: one run, stepping through the list quickly with the Down key, ended with the whole app gone (silent exit, no dialog). A second run with a 1.5 s pause between steps did not. R16 could not reproduce it, but found a Wine hang on Apply (see "R16 findings").
  - Settings stay from the last use, even after a restart, except Spin's X Center offset; Default brings back the defaults. Oil Painting and Watercolor refuse see-through pictures. See `research/effects.md`.
- [x] Red Eye Removal [seen R8] [openscrap F54: built; see research/effects.md section 9]: group "Selection" (zoomed view of the selection box); group "Settings": "Saturation threshold:" slider, "Color range:" slider, Apply, Default; group "Preview" with the picture and a dotted, draggable selection rectangle; Undo, OK, Cancel, Help.
- [x] Eraser (E, also the toolbar button) [seen R8] [openscrap F53: built; see research/effects.md section 10]: dialog with the picture on a checkerboard. Under it, tool buttons Erase | Un-Erase | Round brush | Square brush (each with a tooltip), a "Preview" checkbox, buttons Save, Load, Reset. Group "Brush": Size 50 px, Softness 40 %, Transparency 0 %, a brush preview box. OK, Cancel, Help. Resizable.
- [x] Adjust Color [seen R8] [openscrap F52: built; see research/effects.md]: opens Photo Properties on its Advanced tab (Color/Tint: Hue, Saturation, Lightness).

### Other dialogs
- [x] Drag and Drop Assistant: asks which object to create when a file is dropped on the page. [help] [openscrap F42: built; no Properties window after the drop; see research/adding-pictures.md]
- [ ] Update wizard (Check for Update) [seen R8, first page only] [openscrap F63: left out, see Help above]: a separate window with the artwork at left. Page "Check for Update": "Welcome to the Scrapbook MAX! 2.0 update. This program will connect to an Internet server to find out if a new version of Scrapbook MAX! 2.0 is available. Please make sure that you are connected to the Internet and then click Next to continue." Buttons Next >, Cancel. Cancel asks "The update is not finished! Do you really want to abort?" Yes / No. Next was not pressed (it needs the vendor's server). [openscrap T35: stays left out, for the reason before this]
- [x] About [seen R8] [openscrap F63: a box with openscrap's name and version; it dims the app behind and holds the keyboard until closed; no copyright line, as the repo has none to quote]: artwork image only (click to close): "Scrapbook MAX!" logo, "v2.0.7.0" small at top right, "Version 2.0" badge, "www.scrapbookmax.com", "Copyright (c) 2011 Indigo Rose Corporation. All Rights Reserved."
- [x] Error / crash dialog ("err_dlg" artwork shipped in Data/). [exe] [openscrap F91: built; see research/crash-message.md]

### Status bar and ruler [seen R8]
- [x] Ruler (View > Ruler): rulers in inches along the top and left; the page's top-left is 0; numbers go negative left of the page. [openscrap F30: built; the numbers and marks are in "Zoom, scrolling and rulers" below]
- [x] Status bar (View > Status Bar): bottom bar with "Press F1 for Help" (or the help text of the command under the mouse). Right-aligned cells: zoom % with a chevron (list: Fit All Ctrl+0 ticked, 10%, 20%, 25%, 50%, 75%, 100%, 150%, 200%, 300%, 400%); cursor position in page pixels; selected object position; selected object size (2400x2400 for the background). The cells have no tooltips. [openscrap F30: built; the cells are in "Zoom, scrolling and rulers" below]

### Zoom, scrolling and rulers [seen F30]

Measured on the original 2.0.7 under Wine: 1580 x 980 desktop, crafty template, 12 x 12 in page at 200 pixels per inch.

- 100% is one page pixel per screen pixel. Fit All leaves about 6 px of stage round the page.
- Zoom In and Zoom Out go to the next level in the list. 36% goes to 50%. Down to 25%.
- They stop at 400% and 10%.
- A menu zoom keeps the middle of the view in place.
- Ctrl + wheel: each notch is a step of x1.05, about the pointer. Example from 100%: up, up, down, down, down gives 100, 105, 110, 105, 100, 95.
- Ctrl + wheel has no limits. Five notches from 400% give 511%. It goes on to 2816%, and down to 0%.
- After a wheel zoom off the list, no level is ticked in the zoom list.
- Plain wheel: 72 px per notch (only tried downwards). Shift + wheel down did nothing.
- Each page keeps its own zoom. A page shown for the first time is at Fit All.
- Ruler strips are 17 px, white, with black edges.
- Long mark across the ruler, with the number just right of it. On the left ruler the number is just above the mark, turned to read upwards.
- A number every 1 inch at 25% and up. Every 2 at 20%. Every 4 at 10%.
- Eight steps between numbers. The original cuts each step to whole pixels, so its short marks drift from the inch marks. openscrap does not.
- Both rulers show a full-width line at the pointer.
- Both rulers show a band in (239, 213, 226), about 6 px deep, over the selected object's bounding box. With several selected, every selected object gets a band [seen F31].
- Status bar: 23 px high. Face grey 245. Cells 89 px wide. Lines grey 174.
- Hovering a menu row shows the command's help in the status bar. openscrap does this for a greyed row too. The original's greyed rows were not checked.
- openscrap does the same for toolbar buttons, greyed ones too (F65). The original's toolbar buttons were not checked.
- Pointer cell: page pixels, negative left of or above the page. It keeps its last value when the pointer leaves the stage.
- Selected object position: the top-left of the bounding box of the turned object, cut to whole pixels.
- Selected object size: the unturned size, cut to whole pixels. Example: T34's 30 degree frame at 1120.56,115.58, 1038.4 x 519.2 shows 1120,115 and 1038x519.
- Position and size change live during a drag.
- With nothing selected: 0,0 and the page's size.
- [openscrap's own decision (B45), not measured on the original] Objects off the page are drawn on the stage, and can be scrolled to.
  - Fit All still fits the page only.
  - A scroll bar shows only when the page or an object is out of view.
  - The scroll range does not change during a drag.
- The original draws turned frames past the page edge, onto the grey. See research/empty-frame-prompt.md (T30).

### Preferences (Edit > Preferences...) [seen R8: all eight pages]
The left tree lists all eight pages. OK, Cancel and Help sit at the left under the tree. Each page's title is drawn in a black-to-grey bar.
- [x] Document [seen R8]: group Auto-Save: "Enabled" (ticked); "Interval:" 30 Minutes; "Purge level:" 5 Documents. Group "File Associations": "Reset Scrapbook MAX! file associations:" button Reset. [openscrap F49: Auto-Save as above, and Undo levels in a group "Undo" (no page in the inventory holds it; 1 to 100, default 10). Left out: File Associations, no meaning here. Rules in research/preferences.md]
- [x] Environment [seen R8]: group "Selected Object Colors": Selected (light blue-grey), Grouped (green), Pinned (maroon) colour drop-downs. Group "Stage Colors": Background (light grey). Group "Drag and Drop": "Automatically create object (don't ask)" (unticked). The earlier help-based list also named "assistant" and "auto-create photo" options; only this one checkbox is on screen in 2.0.7.0. [openscrap F49: the three outline colours and Stage, each a colour box; handles get a lighter edge of the same colour; the checkbox means Photo when ticked first. Nothing left out. Rules in research/preferences.md]
- [x] Content [seen R8]: group "Content From Previous Versions": Show project files, Show templates, Show gallery content (all ticked); sub-option "Exclude duplicate categories" (ticked). Group Fonts: "Show only template-safe fonts" (unticked). [openscrap F49: group titled "Content From Scrapbook MAX! 2" with one box, "Show project files" (ticked); hidden content is only left out of the lists. Show templates, Show gallery content and Exclude duplicate categories are left out, as openscrap no longer reads an install (task C6a). Left out for later: Fonts group, "Show only template-safe fonts" (task F47 builds the font list). Rules in research/preferences.md] [openscrap F47: the Fonts group is built, see research/text-properties.md]
- [x] Spell Checker [seen R8] [openscrap F61: built; see research/spelling.md]: ticked: "Check spelling as you type", "Auto-correct text as you type", "Always suggest corrections", "Ignore words in UPPERCASE", "Ignore words with numbers", "Ignore Internet and file addresses", "Correct two initial capitals". Unticked: "Suggest from main dictionaries only", "Capitalize sentences". "Custom dictionary:" path box + Browse (default in the user's roaming app-data folder). "Main Dictionaries" list with toolbar icons (new, delete, move up, move down); the first entry is the install's SpellUS lexicon.
- [ ] Performance [seen R8]: group "Memory Usage": Automatic (recommended) [default], Use lots of memory, Conserve memory. Group "Page Cache": "Page cache size:" 5. Group "Thumbnail Provider": "Windows shell" [default], "Scrapbook MAX! program". [openscrap F49: left out, the whole page: memory usage, page cache size and thumbnail provider have no meaning here] [openscrap T35: stays left out, for the reason before this]
- [ ] Email [seen R8]: group "Email Program": "Let me choose each time I send a scrapbook" [default], "Microsoft Outlook / Outlook Express / MAPI client", "Gmail" (enables Username, Password, and "Ask me for my password each time", ticked), "Other" (enables "Configure SMTP Settings"). [openscrap T35: left out: openscrap sends no email; publish to PDF or images and attach those]
- [x] Blank Project Defaults [seen R8]: group "Page Size": "Presets:" drop-down (default "Regular Scrapbook - Square (8 x 8)"); Width 8; Height 8; "Size units:" Inches; "Resolution:" 200; "Resolution units:" Pixels/Inch. The preset list has 14 entries: Large Scrapbook - Square (12 x 12); Regular Scrapbook - Square (8 x 8); Brag Book - Square (6 x 6); Letter - Tall (8.5 x 11); Letter - Wide (11 x 8.5); Large Photo - Tall (8 x 10); Large Photo - Wide (10 x 8 inches); Medium Photo - Tall (5 x 7); Medium Photo - Wide (7 x 5); Small Photo - Tall (4 x 6); Small Photo - Wide (6 x 4); Photo Card - Tall (4 x 8); Photo Card - Wide (8 x 4); Custom. [openscrap F49: the Page Settings size tab, with its presets and limits; Blank Scrapbook in New uses it. Nothing left out. Rules in research/preferences.md]
- [x] Display Quality [seen R8]: group "Display Quality": "When zoomed out:" (default "bilinear (default)"); "When zoomed in:" (default "lanczos (highest quality - default)"); "For temporary images:" (default "area average (default)"). The "When zoomed out" list: nearest neighbour (fastest), bilinear (default), bicubic, mitchell, lanczos (highest quality). [openscrap F49: only nearest neighbor, bilinear and bicubic, the Page renderer's three; mitchell, lanczos and area average are left out. Zoomed in defaults to bicubic. Only the screen changes. Rules in research/preferences.md]

## 6. Mouse and keyboard behaviour (beyond menu shortcuts)

- [x] Click selects; Shift-click or Ctrl-click adds to the selection; drag a rectangle to select several. [help] [openscrap F31: built; the facts are in "Selecting several objects" below]
- [x] Double-click an object opens its Properties; double-click the page's file/image placeholder picks a file. [help, exe "Double-click to select a new file"] [openscrap F42: the empty-frame part is built: double-click an Empty photo frame picks a photo and fills it with a centred crop; see research/adding-pictures.md. The Properties part is built for pictures (F45; see research/picture-properties.md); a text's Properties is built too (F47; see research/text-properties.md).] [openscrap T35: both parts were used: a photo, a caption and a journal text opened their Properties, an Empty photo frame its picker]
- [x] Arrow keys move the selected object; Tab / Shift+Tab pick the next/previous object (also reaches objects hidden under others). [help] [openscrap F31 built Tab and Shift+Tab; F32 the arrow keys]
- [x] Del deletes the selection. [openscrap F32: built; see "Cut, Copy, Paste, Delete, Arrange and the arrow keys" below]
- [x] Corner handles resize photos keeping aspect; side handles do not. Shift flips this. Captions/journal text do not keep aspect by default; Shift keeps it. Ribbon text, bendable captions and multi-selections resize only with Shift held. [help] [openscrap F31: the multi-selection part is built, as one box; see "Selecting several objects" below] [openscrap F36: built; see snapping.md]
- [x] Rotate handle (curved arrow) on a corner circle. [help; seen T21: there is no knob, see "Selection handles" below]
- [x] Objects snap to the page edge; a modifier suppresses it (key not identified). [help] [openscrap F36: built; the key is Ctrl; see snapping.md]
- [x] Bendable text: drag control dots; right-click the box edge to add a dot. [help] [openscrap F48: built; see bending.md]
- [x] Drag a file from Explorer onto the page. [help] [openscrap F42: built; a picture file adds an item, see research/adding-pictures.md]
- [x] Ctrl + mouse wheel zooms; clicking the status-bar zoom opens the zoom list. [help] [openscrap F30: the wheel zooms about the pointer; clicking the zoom cell opens the zoom list]

### Selection handles [seen T21]

Measured on the full install under Wine (2.0.7.0, 52% zoom, 1580x980 Wine desktop). Pointer shapes were read with
XFixes, and the zones mapped pixel by pixel round a selected photo (T12's `s-photo` project). All sizes are screen pixels.
They did not change with the zoom tried (one zoom only, so this is not proven).

- Outline: one pixel, colour (152, 176, 192), the Preferences "Selected" default. It is crisp on an unturned item.
- Handles: 8 white circles (4 corners, 4 side middles), about 9 px across. Fill (247, 250, 246), edge about (193, 208, 215).
  The same on photos, embellishments and captions. **There is no rotate knob.**
- What the pointer grabs, first match wins:
  - a corner handle, within about 6 px of its centre;
  - the **rotate zone** on a side: a half disc of about 16 px radius outside each side's middle handle, on the outer
    side of that side's outline. Seen on Windows (B7) and under Wine (T34), at every side and angle tried; T21 missed it under Wine.
    See "Rotate zones round the side handles" below;
  - a side middle handle, on the inner half that the rotate zone leaves: not 6 px deep. It grabs the same about 4 px as the rest of the side band [seen T34];
  - a side, anywhere along it, within about 4 px either side of the outline (a resize, same as its middle handle);
  - the **rotate zone**: just outside a corner, beyond both of its sides, out to about 16 px from the corner (a
    quarter ring). Every corner has one. A drag there turns the item about its centre; the handles turn with it.
  - inside the selected item: move.
- Pointer shapes (Windows' own cursors under Wine):
  - top-left and bottom-right corners: the NW-SE two-way arrow; top-right and bottom-left: NE-SW;
  - top and bottom sides: up-down; left and right sides: left-right;
  - inside the selected item: the four-way move arrow;
  - the rotate zone: a curved arrow with a head at each end, drawn differently for each corner (hot spot towards
    the item). The side rotate zones show a curved arrow too (B7, Windows; T34 found the same zone under Wine);
  - an unselected item, the page and the stage: the plain arrow (no move pointer before selecting).
- Holding Ctrl, Alt or Shift over a corner handle does not change its pointer.
- Screenshots and cursor images: `context/screenshots/t21/` (git-ignored).

#### On a turned item, and at 25% and 50% [seen T33, Windows]

Measured on Windows (the `windows-vm` container, Server 2025, 1280x800), not Wine. T30's `turnedbare.sbm`: two
empty frames turned 30 degrees clockwise. Pointers read with `GetCursorInfo`, pixel by pixel, at 25% (2 px steps)
and 50% (1 px steps).

- Sizes are screen pixels and the same at 25% and 50%: handle reach 6 px (corner handles; side middles: see T34 below), side band about 4 px either side,
  rotate zone out to 16 px. So they do not scale with the zoom.
- Handles, outline and side bands turn with the item.
- Two-way pointers on a turned item: the handle's upright direction (corners at 45 degrees, not towards the real
  corner of a long frame), plus the turn, snapped to the nearest of the four two-way pointers. Example, 30 degrees:
  top-left corner up-down, top-right left-right, top and bottom sides NE-SW, left and right sides NW-SE.
- Inside: move. Outside: plain arrow. Each corner keeps its quarter-ring rotate zone, with its own curved pointer.
- **Corrected by B7: all four side-middle handles have a rotate zone, upright too.** This section first said three of
  four, with the right middle left out. That was a colour-map wrap in the scan, not a real difference. See
  "Rotate zones round the side handles" below.
- Apart from the plain arrow, the app uses its own cursor images, not the shared system ones: 13 different pointers
  round one turned item, 8 of them curved rotate arrows. Captures: `context/screenshots/t33/vm-out/s25-cur*.png` (git-ignored).

#### Rotate zones round the side handles [seen B7, Windows]

Measured on the `windows-vm` container (Windows Server 2025, 1280x800), Scrapbook MAX! 2.0.7, at 25% zoom. Copies of
T30's `turnedbare.sbm` with the 1038x519 frame (page px) moved to centre (1700, 600) and turned 0, 10, 30, 45, 60, 90
and 120 degrees clockwise. The pointer was read with `GetCursorInfo` every 2 px in a 48x48 px box round each of the
8 handles. Screen = page px x 0.25314 + (336.03, 117.03), fitted to the drawn handles within 0.1 px.

- Every side-middle handle has a rotate zone, on all four sides, upright and at every angle tried.
- The zone is a half disc of about 16 px radius (`ROTATE_REACH`) round the handle's centre, on the outer side of that
  side's outline. The flat side follows the turned outline.
- It covers the handle's outer half and its centre. The handle's inner half still resizes, but only about 4 px deep,
  the same as the side band inside the outline (T34 corrected B7's 6 px).
- The zone wins over the side handle and the side band. The corner handles are far away on these frames. The order
  with the corners on tiny items was not checked.
- Why T33 saw three: its colour map had 12 colours for 14 pointers. The 13th pointer, a curved rotate arrow (legend
  entry 12), was drawn white, the same as the plain arrow. So the right middle's zone was there but invisible.
  B7's scan names each pointer by its image instead.
- Why T21 missed it on the upright item (Wine, 52%): see T34 below. The Windows scan shows it upright too, and T34 found it under Wine as well.
- The scan reads the pointer about one 2 px step late along each row (seen on the upright frame), so points were moved
  2 px left before comparing. The rule matches 9581 of 9584 scan points whose 3x3 neighbours agree, with or without
  that 2 px shift. The misses sit 1 px off the handle's 6 px edge.
- Exactly on the outline the original is not consistent within 1 px. Top, left and right middles: the outline pixel
  turns. Bottom: it resizes. openscrap counts the outline, and so the handle centre, as outside.
- Data, driver and test files: `context/screenshots/b7/` (git-ignored): `out/log.jsonl`, `out/cur-*.png`, `tools/`
  (`drv.py`, `gen.py`, `mkjob.py`, `runjob.sh`, `check.py`, `pick.py`, `show.py`), `files/` (the turned `.sbm` copies).

#### Side handles under Wine [seen T34]

Measured under Wine, not Windows: Scrapbook MAX! 2.0.7 in a prefix copy (`context/wine-t34`), headless sway with rootful
Xwayland on :64 at 1600x1000, `wine explorer /desktop=sb,1580x980`. Input by python-xlib XTEST. Pointers read with XFixes,
named by a hash of the image. Scanned at 1 px steps in a 45x45 px box round each side middle.

- Upright photo (T21's `s-photo`, 53%): all four sides show the rotate zone.
- Empty frame (1038x519, B7's `.sbm`, 36%), at 0, 10, 30, 45, 90, 120 and 210 degrees: all four sides at every angle,
  56700 points. Wine and Windows do not differ. T21's "no zone upright" was a miss.
- The zone is a half disc of about 16 px radius outside the outline, covering the outer half of the handle. Same size at
  36% and 53%, so still screen px.
- Side middle reach: about 4 px inside the outline, not 6 px, the same as the rest of the side band, at all angles tried.
  B7's Windows log (`context/screenshots/b7/out/log.jsonl`, a000) shows the same. B7's comparison missed it: it ignored
  points near a zone edge and used 2 px steps.
- Rule check on the scan: 6 px inner reach gives 758 of 56700 points different (63 of them more than 1.5 px from a
  boundary). 4 px gives 390 different (11 more than 1.5 px). The 11 sit in short runs of 1 to 3 points on six scan
  rows, with the rows beside them fitting. That looks like the pointer being read late; those rows were not rescanned.
- Why T21 missed it on the upright photo: for the top side, its probe would land at about y=112-113, just above the page
  view's top edge (y=114), where the pointer is always plain. Inferred from the screenshot geometry, not from T21's
  recorded coordinates. T21's right-side probe coordinates were not recorded, so that miss is not explained.
- Drag: at 210 degrees, dragging from the right side zone turns the item about its centre in the original. Picture:
  `context/screenshots/t34/out/ba.png` (before and after).
- Data and tools (git-ignored): `context/screenshots/t34/out` (scan output), `context/screenshots/t34/tools` (`x.py`,
  `all.sh`, `check.py`, `drag.py`, `sway.conf`). Journal: `journal/2026-12-25-T34-side-zones-under-wine/README.md`.
- Not verified: captions, text and embellishments; corner handles' 6 px reach and corner zones; very small items; angles
  other than the seven above; a real mouse.

### Selecting several objects [seen F31]

Measured on the original 2.0.7 under Wine, at 35% zoom. The test page had eight empty frames: one turned 30 degrees, one pinned, one locked. Most facts come from one or two tries. Screenshots were read by eye; pointer shapes were read with XFixes.

- Dominant object (the last one selected): solid outline and the eight handles.
- Other selected objects: same colour, dashed (4 px on, 3 px off), no handles.
- Pinned ones: maroon. Solid with no handles when dominant, dashed otherwise.
- Shift+click adds. On an object already selected it changes nothing (only tried on the dominant one). Shift+click or Ctrl+click on the empty page changes nothing.
- Ctrl+click adds, or takes out a selected object. Taking out the dominant one makes the one selected before it dominant.
- Plain click on a selected object keeps the selection and makes it dominant.
- Plain click on the empty page deselects. Plain click on a locked object goes through it to what is under it (F33; it was first read as acting like the empty page).
- A click or drag inside a selected object acts on it, even where another object covers it. So an object reached with Tab can be dragged.
- Shift+drag or Ctrl+drag that starts on an unselected object only adds it; nothing moves. Ctrl+drag on a selected one only takes it out.
- Rectangle: thin grey (128,128,128) line. Nothing is outlined during the drag.
- The rectangle selects every object it touches, by the turned outline itself, not its bounding box. It acts when the button is let go.
- Dominant after a rectangle: the one whose outline is nearest where the drag ended. This fits about eight drags; it is not z-order or the order of touching.
- The rectangle takes pinned objects, not locked ones.
- With Shift or Ctrl held and something selected, a rectangle is not drawn and nothing changes. With nothing selected, Shift makes no difference.
- Select All: every object but locked ones, top one dominant. Inverse: also picks up locked ones, bottom one dominant.
- Deselect is greyed with nothing selected. All, Inverse, Next Object Below and Next Object Above are not.
- Tab selects only the object below the dominant one. It wraps from bottom to top. With nothing selected it starts at the top. It skips locked objects, not pinned ones. Shift+Tab is the reverse and starts at the bottom.
- Several selected, no key: a drag on any of them, or on the dominant one's handles or sides, moves all. The pointer there is the four-way arrow.
- The dominant one's rotate zones turn all of them as one, about the dominant one's centre.
- Several selected, Shift held: the outlines are replaced by one upright box round all, with eight handles.
- Its corners and sides scale everything by one factor, aspect kept. The opposite corner stays. For a side: the top side keeps the bottom left corner; the right and bottom sides keep the top left; the left side keeps the top right.
- Its rotate zones turn all of them about the box's centre. A drag inside the box, also between the objects, moves all.
- Letting go of Shift during a resize changes nothing until the drag ends.
- Shift pressed during a move (button already down) keeps the move to one direction. The first step after Shift goes down picks it: the larger of sideways and up-down. It stays until Shift is let go, even when the pointer then goes further the other way (right 40 px, then down 90 px: only sideways). That first step itself is let through whole. The move made before Shift stays. After Shift is let go, the move goes on freely from where the object is. [seen F66, one object, one or two tries each]
- Shift held before the button goes down on a single selected object: the object did not move at all (four tries).
- openscrap F66: built; same rules, but not even the first step goes the other way, and Shift held before the button goes down moves one object too, in one direction.
- Undo of a move of three puts all three back and selects them again with the same dominant one, even after the selection was dropped. Redo does the same. [Undo keeps the selection: built in openscrap F31]
- The Edit menu names the step ("Redo object move"). [built in openscrap F89; see research/undo-names.md]
- Status bar shows the dominant object's position and size. Rulers show a band for every selected object.
- Skipping locked objects and the maroon outline of pinned ones are built in openscrap now (F33).

### Cut, Copy, Paste, Delete, Arrange and the arrow keys [seen F32]

Measured on the original 2.0.7 under Wine, by saving after each step and reading the file. Most facts come from one or two tries.

- Paste puts the copies on top. They keep the layer order of the copied objects, whatever order they were selected in. Paste selects them. The copy of the dominant object is dominant.
- Where the copies land:
  - On the page they were copied or cut from: 10 page pixels right and down of the copied object.
  - Paste again there: the same spot, not further on.
  - On any other page: the same pixel position, no shift.
  - Positions and sizes are page pixels. On a page of half the resolution, the object is twice as big in inches.
- Name: kept when no object on that page has it. So Cut then Paste keeps it, and so does pasting on another page. Otherwise the kind's default name, with the lowest free number. Example: "PhotoA" gives "Photo1". With Photo1 and Photo3 on the page, it gives "Photo2".
- Pinned stays pinned on the copy.
- Shadow set to Global and on: the copy takes the shadow settings of the page it is pasted on. Set to Global but off: it keeps its own settings, still off. [seen with a photo, a caption and a paper scrap]
- Undo of a paste takes the copies off the page.
- Cut and Delete leave nothing selected. Undo brings the objects back at their layers and selects them.
- Pinned objects can be cut, copied and deleted.
- Greyed:
  - Cut, Copy and Delete with nothing selected.
  - Paste with nothing copied yet.
  - Bring to Front and Bring Forward with nothing selected, or when the selected objects are already on top.
  - Send Backward and Send to Back likewise, at the bottom.
- Several selected:
  - Bring to Front and Send to Back keep their order among themselves.
  - Bring Forward and Send Backward move each object by one layer. An object moves past one that is not selected.
  - An object already at the end stays. The others still move.
  - A locked object counts as a layer.
  - A command that changes nothing is no Undo step.
- Arrow keys move the selection 1 page pixel. With Shift, 10 page pixels.
- Ctrl or Alt with an arrow key: nothing happens.
- Every key press is one Undo step.
- Pinned objects do not move.
- The system clipboard gets text. It is an XML element IR_CB_SBMAX_OBJECTS, with SourcePageName, SourceProjectName and DominantObjectName. Then each <Object>, as in the project file. A picture adds a <MediaFiles ImageFile ShapeFile EraserFile/> element. Pasting into a text box gives that text.
- User's Guide: Paste from the right-click menu puts the object where you right-clicked. [help]
- The Edit menu names the steps "Undo paste object(s)" and "Undo delete object(s)". [built in openscrap F89]
- openscrap F32: built as above. Differences:
  - Cut and Copy put the objects on the system's clipboard as text, shaped as the notes above describe. Paste reads it (F67; see "The clipboard's text" below).
  - Pinned objects do not move now (F33; see "Groups, locks and pins" below).
  - What was copied stays when New or Open shows another scrapbook. Pictures, shapes and erasers are copied into that scrapbook's Resources\AutoPlay\Images (F67).

### The clipboard's text [decided F67]

These are openscrap's own decisions, where the notes on the original were silent. They are not facts seen in the original.

- SourcePageName, SourceProjectName and DominantObjectName are written as attributes. Reading takes attributes or child elements.
- MediaFiles is written inside each picture's Object, also for pictures in a group. Reading takes it from inside the object, or from right after it.
- MediaFiles holds whole paths. It is empty when there is no file. The notes do not say whether the original's are whole paths.
- Whole paths are written as Windows programs know them. On Linux and macOS that is Wine's drive Z:, the whole disk (`Z:\home\...`).
- Reading takes plain paths too. Off Windows, Z: is the whole disk, and C: is the `drive_c` folder of the Wine prefix that the open project is in, or else of the user's own (`WINEPREFIX`, or `.wine` in the home folder). Other drives are not looked up.
- SourceProjectName is the project file's whole path. It is empty when the scrapbook was never saved.
- When MediaFiles gives no usable file, and it is a whole path, the picture is looked for in that project's Resources.
- No XML declaration is written. One is accepted when reading.
- Line ends are CRLF. Characters past ISO-8859-1 are character references, as in the project file.
- For text from elsewhere, only files that are pictures are taken from the disk. That is told from the start of the file, not the whole file (B71).
- Paste shifts 10 pixels only when both the project file and the page name match. Otherwise the copy lands in the same place.
- A picture that is not found stays missing. It gets a name that no picture here has.
- Text on the clipboard that is not objects: Paste pastes what was last cut or copied in this window, as before F67.
- Broken text: nothing is pasted, and a box says why.
- Edit > Paste is lit when this window copied something. It is also lit when objects were on the system's clipboard as the window became the active one. That is read at that moment, not every frame.
- Pasting objects from elsewhere onto a page never saved shows the page tab, as adding a page does.
- Left out of the text: which extras an object uses, and paper scraps of plain colour, since no project file can hold them. Within one window they are kept.
- A picture that fills letters has no place in MediaFiles. It is only found through SourceProjectName.
- Large pictures (files over 1 MB) are compared and copied beside the window, so the objects appear a moment after the paste. Each has a grey stand-in until its picture is read (B65).

### Groups, locks and pins [seen F33]

Measured on the original 2.0.7 under Wine, at 34% zoom, on a page of eight empty frames. Each step was saved and the file read, with screenshots. Most facts come from one or two tries.

Groups
- Group is lit with two or more selected objects. Ungroup is lit when a group is selected.
- The Edit menu names the steps "Undo group objects", "pin object(s)", "lock object(s)" and "unlock object(s)". [built in openscrap F89]
- A new group goes to the layer of its lowest object, whichever object is dominant. Members keep their order. The group is selected.
- Its box is upright and goes round the members' boxes. A turned group inside counts by its own box, not only by its pictures. When the group is turned, its box keeps the turn.
- Name: GroupN, using the lowest N that no object outside a group has. With Group2 holding Group1, the next group is Group1 again.
- Paste follows the same rule. A pasted Group2 that held Group1 became Group1, and the next paste was Group3. Names inside a group are kept.
- Outline: green (76,137,22) with eight handles. When the group is not dominant, the outline is dashed green. The handle edges are a lighter green (about 148,184,115).
- A group can be resized and turned. The help says it cannot. The original does both: every corner and side scales the whole group, with or without Shift, and the shape stays the same. The opposite corner stays. A side keeps the same corner that the Shift box keeps. Turning is about the box's centre, and the members turn with it.
- A click on a member selects the group. A click between the members, inside the box, hits the bare page. Once the group is selected, the whole box is its own: a click and drag there moves it, even over another object.
- A rectangle select takes a group only when the rectangle touches a member, not just the box.
- Ungroup takes apart only the outer group. The members are selected, with the lowest one dominant. Other selected objects stay selected. A dominant object that was not a group stays dominant.
- Undo of Group selects the members, with the same dominant one. Undo of Ungroup selects the group.
- Arrange moves a group as one. Other objects step over a whole group.
- Group clears the pins and locks of its members (known from R18 and F14).
- Object > Properties is lit for a group. What it opens was not checked.
- In the file: see `research/project-format.md`, "Group (Type 30)".

Locks
- Lock drops the selection. Undo selects the object again.
- A click goes through a locked object to what is under it.
- Inverse selects locked objects too. Then they show the normal outline, and the arrow keys move them. A press on one deselects it.
- Unlock All is always lit. It keeps the selection. It is an Undo step even when nothing is locked. openscrap makes no step in that case.

Pins
- Pin is lit when a selected object is not pinned. Unpin is lit when one is. Both are lit when the selection mixes them.
- A pinned object is maroon (130,57,71), as any pinned object is. A pinned group is the same. Dominant, it is solid with no handles; otherwise it is dashed.
- With other objects selected, the others move, turn and resize. The pinned one stays.
- A drag that starts on a pinned object moves nothing. The pinned object still becomes dominant.
- The Shift box goes round the unpinned objects only, and needs two of them. Pinned ones beside keep their dashed outline. A dominant pinned one has no dashed outline.
- With one pinned and one unpinned object selected, the unpinned one's handles do not resize. A drag there moves it.

Align
- Distribute passes over pinned objects, as if they were not there. The second of four frames went to 1051, not 834.
- To Page leaves pinned objects where they are.
- Make Same Size on a group keeps its top-left corner (from the older F35 sample).

## 7. Commands in the exe that are not on the default menus [exe, not seen]

These have a status-bar help string, so the app defines them. Decide per item whether openscrap needs it.
[seen R8] The Customize dialog does not expose them: Customize > All Commands has none of the names below. Some are the same thing as a visible item under another name (Restore aspect and Bendable are in the object right-click menu, section 4; Toggle Rulers is View > Ruler; Duplicate Object may be the same command as Page > Duplicate, not checked). The rest have no UI path that R8 found.

- [ ] Add Speech Bubble; Duplicate Object; Restore Size; Clear image (F81 built it in the right-click menu only, see research/right-click-menus.md); Keep Aspect and Restore aspect; Bendable toggle [openscrap T35: built: Clear image, Restore aspect and Bendable (right-click menu). Left out: Duplicate Object (Copy and Paste do it), Restore Size and Keep Aspect (the original had no way to reach them; Shift changes whether resizing keeps the shape), Add Speech Bubble (the built-in embellishments have one)]
  - [x] Clear image, Restore aspect, Bendable: in the right-click menu [openscrap T35]
- [ ] Toggle Grid, Snap to Grid, Edit Grid; Toggle Rulers [openscrap T35: built: the ruler (View > Ruler). Left out: the grid, which the original had no way to turn on]
  - [x] Toggle Rulers: View > Ruler [openscrap T35]
- [ ] Insert Page (at a position), Move Page Up / Move Page Down, Export Page, Page Preview [openscrap T35: left out: Page > Organize moves pages, Save As Image exports one, Print Preview shows them]
- [ ] Center Horizontal / Center Vertical on the page (separate from Align > To Page) [openscrap T35: left out: Align > To Page with Center Horizontal or Center Vertical does it]
- [ ] Outline effect (in the effects list of the toolbar commands, not on the Effects menu) [openscrap T35: left out: the original had no way to reach it; texts have an outline of their own]
- [ ] Publish to VCD (video CD) [openscrap T35: left out: openscrap has no movie, slideshow, screensaver or CD publishing]
- [x] Import Gallery Content (`.smb` packs) [openscrap T35: File > Import Template takes gallery packs (F60); checked by tests/app_templates.rs, not by hand]
- [ ] File Properties (author information and project statistics); Tip of the Day; How Do I...?; Contact Support [openscrap T35: left out: the original had no way to reach them; the author's details are in Export Template, How Do I is the Help window, and Contact Support is the vendor's]
- [ ] Generate Error (crash-handler test item) [openscrap T35: left out: it only tested the original's own error window]

## R16 findings: the two R8 Wine oddities (2026-12-25)

Setup: a private copy of the Wine prefix (Wine 11, 2.0.7.0, private Xwayland, XTEST input), and the same installer on the `windows-vm` container (Windows Server 2025, installed with `/S`, driven by a scheduled task in the console session, screenshots by `CopyFromScreen`). Test project: Blank Scrapbook with one embellishment (Crafty Charm apple), later also a photo (`bunny.jpg`) and a small embellishment (Brass_Brad).

1. Silent exit while stepping through Image Effects
   - **Not reproduced under Wine.** Dialog open on an embellishment: 32 Down presses at 50 ms, then 6 rounds of 32 Up + 32 Down at 5 ms. The app stayed up and the list and the Settings panel kept up. The effect preview only changes on Apply, so list stepping alone does no image work.
   - **A different Wine fault found.** Pressing Apply (Brightness/Contrast, default values) shows "Processing image..." with a full bar and never finishes. Wait of 36 s, Cancel click, all no effect; the app does not repaint. It happens on the embellishment and on the photo, at a 0.1 s pace and at a 6 s pace, in three fresh runs. So it is not a pace problem. R8's "Lens to Mosaic" run may have been Apply presses, not plain stepping (R8 wrote Down only); that would fit a hung or killed process, but it is a guess.
   - **Native Windows: neither happens.** Apply on Brightness/Contrast ends at once (Undo becomes enabled). 34 Down presses at 50 ms, then 31 rounds of Down + Apply at 0.6 s: the process stayed alive. (The last screenshot was a black capture glitch from the VM's streaming display, so the process check is the evidence, not the picture.)
   - Verdict: the Apply hang is Wine (the same build works on Windows). The silent exit is unexplained; the app itself did not exit under the same stress on Windows. Treat both as Wine problems, not behaviour to copy.
2. Advanced... and Red Eye Removal... showing no dialog
   - **Not reproduced under Wine.** Both opened for the apple, Red Eye also for the small Brass_Brad (selection shown zoomed), Advanced also for the photo. Windows: Advanced opened for the apple.
   - Likeliest cause (a guess, not tested): in R8 the compositor kept re-tiling the private Xwayland window (it came out 1181 wide). Dialogs are placed for the wider window, so they open partly or wholly off-screen. R16 saw a Red Eye dialog clipped at the right edge once the window shrank to 1181 px. Other possible causes: the object was a locked background or still being added when the menu was used.
   - Verdict: not reproduced under Wine or on Windows, so no sign it is the app; the cause stays a guess. Nothing here is a feature openscrap must copy.
3. What this means for openscrap: Image Effects work needs no special handling of fast list stepping. Effects apply to embellishments as well as photos (the menu items enable for both).

Tooling note for later runs: the Wine prefix's `Pictures` folder is a link to the real home Pictures folder, so a file written there lands on the host. The Add Photo dialog opens on a "Photos" folder with ten sample photos (bunny, dachshund, hibiscus, hydrangea, lake-louise, river-bend, rudbeckia, sunflower, wave-watching, yellow-flower), so none needs to be made. On the Windows VM a "Register Scrapbook MAX!" box appeared after creating the first scrapbook (Register Now / Register Later / "Don't ask me again"); it was not seen under Wine.

## Not verified

Checked by R16:
- Not looked at at all: the real Photo CD and Slideshow CD dialogs. The VM has no CD or DVD burner (not tried to add one: Docker offers no burner device, and under Windows the app would stop at the same no-burner message). Still help-only.
- Not opened: Order Prints Online, and the send-mail form (File > Email...). Both need the network or a mail client and were not tried. Opening them would show a browser page or the mail client; the Windows VM has Edge but no mail setup, and the Wine prefix has no browser beyond Gecko. Left for a task that wants the exact wording.
- Wine vs app for the silent exit: the exit itself never happened again, so its cause is open.
- Windows run: only the apple embellishment was used there; photo, Red Eye and the small embellishment were Wine only. The Windows app was unactivated (full installer, no key entered).

Not seen by R8:
- Order Prints Online, Ordering Information, the send-mail form, the Register Online box, Customize > Keyboard descriptions beyond "New", Gmail/SMTP behaviour, later pages of the update wizard, the crop box behaviour itself. [openscrap F42: the Drag and Drop Assistant and the Select Embellishment dialog were seen by F42; see research/adding-pictures.md]
- Caption properties and Page Settings were seen by R4, not R8.
- Checked by R17: the Photo CD and Slideshow CD dialogs (above). Still not seen: the burn run itself, the drive list with a real burner, the Page time limits.

How R17 opened them (research only; the patched copy lives in git-ignored `context/wine-r17`): the app's burn check is a combo-box count test (`CB_GETCOUNT <= 0` on the hidden drive list, filled through StarBurn.dll and WnASPI32.dll) before the message (string id 40541) is shown; there are two copies of it, one per dialog. Changing the two `jle` jumps after the count test to `nop nop` in a copy of the exe lets both dialogs open with an empty drive list. No fake SCSI burner was tried: StarBurn enumerates through SPTI/ASPI, which Wine does not offer, and the Windows VM has no burner device either. Screenshots: `context/screenshots/r17/`.

Behaviour that did not come out as expected:
- Image Effects: one run stepped through the list quickly with the Down key and the whole app exited silently (no dialog). A second run with a 1.5 s pause did not. Not reproduced.
- Effects > Advanced... and Effects > Red Eye Removal... showed no dialog with some embellishments selected. Cause not found.
- Under XTEST, the Ins and Ctrl+0 key events did not reach the page. The menus show these shortcuts; the keys themselves are not confirmed.

Other gaps:
- Trial vs full: R1 found that the full install still carries trial strings. Whether any menu item is limited here (PNG save, page count) was not tested.
- F-key behaviour beyond what was seen: F1, F7 and F12 are listed as shortcuts in the menus and tooltips; what each key does in other windows was not tested.
