# Scrapbook MAX! 2: UI inventory (checklist for openscrap)

Source: the full installer's build (2.0.7.0, the same exe family as the trial; R1 saw the same trial strings in it) running under Wine, plus its own help (`Docs/sbmax20.chm`, `Docs/User Guide.pdf`)
and the exe's string table. Screenshots are in git-ignored `context/screenshots/R4/` (never in git).
Tick a box when openscrap has the same thing. Legend: **[seen]** confirmed on screen under Wine;
**[help]** from the original's help only; **[exe]** only a string/command name found in the exe (not seen on screen).
No product key or login appears here.

The UI is built on the Codejock Xtreme Toolkit (menus with icons and a customizable toolbar/shortcut system,
see "Customize" below). Page size default 8 x 8 in at 200 dpi; a project has up to 250 pages.

## 1. Window layout [seen]

- [ ] Menu bar: File, Edit, Align, Page, Object, Effects, View, Help (eight top-level menus, in that order).
- [ ] Standard toolbar, then Common toolbar (both on by default); Align toolbar (off by default).
- [ ] Page tabs under the toolbars: one tab per page, named "Page 1", "Page 2"... (renamable), with a page icon.
- [ ] Design area: grey stage around one white page; scrollbars when the page is bigger than the view.
- [ ] Status bar (on by default) with a clickable zoom level that opens the zoom list. [help]
- [ ] Rulers (View > Ruler, off by default). [help]
- [ ] Welcome screen at start: "Create a New Scrapbook" and "Open a Saved Scrapbook" (artwork screen, not a normal dialog).
- [ ] Create New Scrapbook screen: theme thumbnails (Blank Scrapbook, plus installed themes), name box (default "My Scrapbook"), OK, Cancel, "Get More Themes >" link. Right-click a theme: Delete, Rename. [seen/help]
- [ ] Overwrite prompt when a project of that name exists ("Do you want to overwrite the existing scrapbook?" Yes/No). [seen]
- [ ] "Register Scrapbook MAX! online" box after the first new project (Register Now / Register Later / Don't ask me again). [per R1]

## 2. Menus (all [seen] unless marked; shortcut in brackets)

### File
- [ ] New (Ctrl+N): opens Create New Scrapbook; prompts to save unsaved changes.
- [ ] Open... (Ctrl+O): Open Scrapbook dialog (thumbnails of `.sbm` projects; right-click a thumbnail: Delete). [help]
- [ ] Save (Ctrl+S)
- [ ] Save As...: new folder, copies project files, new `.sbm`. [help]
- [ ] Email...: sends all pages as images (max 800 px) via MAPI client, Gmail or SMTP. [help]
- [ ] Publish To >
  - [ ] Print... (no shortcut shown)
  - [ ] Order Prints Online... (opens a web page)
  - [ ] Images...
  - [ ] Movie...
  - [ ] Slideshow...
  - [ ] Photo CD...
  - [ ] Slideshow CD...
  - [ ] PDF...
  - [ ] HTML...
  - [ ] Screensaver...
- [ ] Print Setup...
- [ ] Print Preview
- [ ] Print...
- [ ] Order Prints Online...
- [ ] Export Template...
- [ ] Import Template... (`.sm2t`/`.smt` templates; gallery packs via the "Files of type" list)
- [ ] Recent projects list (one item seen: `1 C:\users\...\My Scrapbook.sbm`; the list length was not tested)
- [ ] Exit (Ctrl+Q)

### Edit
- [ ] Undo (Ctrl+Z), Redo (Ctrl+Y). Undo levels set in Preferences (10 by default per R1).
- [ ] Cut (Ctrl+X), Copy (Ctrl+C), Paste (Ctrl+V), Delete (Del)
- [ ] Select >
  - [ ] All (Ctrl+A)
  - [ ] Deselect (Ctrl+Shift+A)
  - [ ] Inverse
  - [ ] Next Object Below (Tab)
  - [ ] Next Object Above (Shift+Tab)
- [ ] Arrange >
  - [ ] Bring to Front (Ctrl+Shift+Up)
  - [ ] Bring Forward (Ctrl+Up)
  - [ ] Send Backward (Ctrl+Down)
  - [ ] Send to Back (Ctrl+Shift+Down)
- [ ] Group (Ctrl+G), Ungroup (Ctrl+Shift+G). A group cannot be resized or have properties edited.
- [ ] Lock (Ctrl+L): locked objects cannot be selected; the help says a single object is unlocked from its right-click menu (an Unlock item that I did not see, since I only right-clicked an unlocked object; **not verified**).
- [ ] Unlock All (Ctrl+Shift+L)
- [ ] Pin (Ctrl+P): cannot move/resize/rotate, still selectable for properties.
- [ ] Unpin (Ctrl+Shift+P)
- [ ] Preferences... (see section 5)

### Align (every item acts on the "dominant" object: the last one selected, drawn with a solid box)
- [ ] Left (Ctrl+Alt+1)
- [ ] Center Horizontal (Ctrl+Alt+2)
- [ ] Right (Ctrl+Alt+3)
- [ ] Top (Ctrl+Alt+4)
- [ ] Center Vertical (Ctrl+Alt+5)
- [ ] Bottom (Ctrl+Alt+6)
- [ ] Distribute Vertical (Ctrl+Alt+7)
- [ ] Distribute Horizontal (Ctrl+Alt+8)
- [ ] Make Same Width, Make Same Height, Make Same Size (no shortcut)
- [ ] To Page (Ctrl+Alt+9): makes the alignment items use the page instead of the dominant object.

### Page
- [ ] Add (Ins): Add Page dialog (blank page or a template page).
- [ ] Remove (Ctrl+Del)
- [ ] Rename...
- [ ] Import...: pages from another scrapbook (Ctrl-click for several). [help]
- [ ] Duplicate (Ctrl+Shift+D)
- [ ] Organize...: list of pages with Move Up / Move Down. [help]
- [ ] Save As Image...: current page to JPG/PNG/TIF. [help]
- [ ] Settings...

### Object
- [ ] Photo (Ctrl+1)
- [ ] Embellishment (Ctrl+2)
- [ ] Paper Scrap (Ctrl+3)
- [ ] Caption (Ctrl+4)
- [ ] Ribbon Text (Ctrl+5)
- [ ] Journal Text (Ctrl+6)
- [ ] Properties (Ctrl+Enter): greyed out with no selection.

### Effects (greyed out unless a photo or embellishment is selected; effects work only on those two)
- [ ] Red Eye Removal...
- [ ] Remove Scratches
- [ ] Eraser (E): toggles an eraser tool; also on the toolbar.
- [ ] Flip Horizontal, Flip Vertical
- [ ] Adjust Color, Grayscale, Sepia
- [ ] Blur, Sharpen
- [ ] Crackle, Emboss, Gauze, Mosaic, Oil Painting, Solarize, Watercolor
- [ ] Advanced...: Image Effects dialog (section 4).

### View
- [ ] Zoom In, Zoom Out (also Ctrl + mouse wheel)
- [ ] Zoom Level >: Fit All (Ctrl+0, default, ticked), 10%, 20%, 25%, 50%, 75%, 100%, 150%, 200%, 300%, 400%
- [ ] Toolbars >: Standard (ticked), Common (ticked), Align (unticked)
- [ ] Status Bar (ticked by default)
- [ ] Ruler (unticked by default)
- [ ] Reset Menu (Ctrl+Alt+R): restores the menu bar if it is not visible.
- [ ] Previous Page (Page Up), Next Page (Page Down): greyed on a one-page project.

### Help
- [ ] Scrapbook MAX! Help (CHM help file)
- [ ] Scrapbook MAX! User's Guide (PDF)
- [ ] Ordering Information (help topic)
- [ ] Buy Online, Home Page, Online Community (open a web browser)
- [ ] Check for Update... (separate updater program, needs the vendor's server)
- [ ] About Scrapbook MAX! (version and copyright)
- Help had a shortcut column cut off in the screenshot; F1 is the usual one (**not verified**).

## 3. Toolbars [seen: icons; names from the exe's tooltip text]

Tooltips did not draw under Xwayland, so each name below comes from the matching exe string, matched by the icon.
Order, left to right:

Standard toolbar
- [ ] New (magic wand icon), Open, Save, Print (printer icon)
- [ ] Undo, Redo
- [ ] Arrange group: Bring to Front, Bring Forward, Send Backward, Send to Back (a small drop-down arrow follows the group; I take it for the toolbar's overflow list, **not verified**)

Common toolbar
- [ ] Add Photo, Add Embellishment, Add Paper Scrap
- [ ] Add Caption (T), Add Ribbon Text (ABC wave), Add Journal Text (notepad)
- [ ] Properties (magnifier/hand icon; greyed with no selection, blue when an object is selected)
- [ ] Eraser
- [ ] Add Page, Remove Page, Page Settings (page icon with pencil; exact name of this third icon **not verified**)
- [ ] Help (blue ?) with a drop-down arrow

Align toolbar (off by default; not shown): the Align menu's commands as icons. [exe: strings for Align Left, Center Horizontal, Align Right, Top, Center Vertical, Bottom, Distribute, Make Same, To Page]

Other toolbar behaviour
- [ ] Right-click the toolbar area: Standard / Common / Align toggles, then Customize...
- [ ] Customize dialog (Codejock): lets the user add commands to toolbars, change menus, change keyboard shortcuts, "Show screen tips on toolbars", reset menus. [exe strings; dialog not opened]

## 4. Context menus [seen]

- [ ] Page (right-click empty area): Paste, Photo..., Embellishment..., Paper Scrap..., Caption..., Ribbon Text..., Journal Text, Save As Image..., Settings...
- [ ] Object (right-click a selected object): Properties, Cut, Copy, Delete, Align >, Arrange >, Group, Ungroup, Lock, Pin, Unpin, Restore aspect, Bendable, Save As PNG... (trial exe says PNG saving is unavailable in the trial; unlock status of this install unknown).
- [ ] Right-click an object also reaches Image Effects (Effects > Advanced) per the help. [help]
- [ ] Select dialogs: Photo, Embellishment, Paper Scrap, Shape, Image/Pattern, each with a Browse variant and shortcut folders (My Pictures, Gallery, My Documents, My Computer). [help]

## 5. Dialogs

Ones opened and seen are marked [seen]. Fields come from the help text unless noted.

### Object properties (all have OK, Cancel, Help; Settings tab then Advanced tab)
- [ ] Caption Properties [seen]. Settings: Preview (checkerboard), Text box, Spelling button, Font drop-down with Bold/Italic/Underline/Strikethrough toggles, Options (Shadow + Settings..., Bendable), Fill (Style: Solid Color / Color Blend / Image/Pattern; two color pickers; Select Image...; Transparency slider + number). Advanced [seen]: Outline (Show outline, Color, Thickness 5.0, Transparency), Spacing (Character 1.0), Character Set (Script: Default), Curve Settings (Bendable, Smoothness 1.00).
- [ ] Ribbon Text Properties: as Caption, with Size, and curve settings: Smoothness, Connect endpoints, Prevent overlapping characters (Mode: between adjacent characters, within each word, between adjacent words, throughout entire text).
- [ ] Journal Text Properties: as Caption, with multi-line Text, Left/Center/Right align, Font Size, Spacing (Character and Line).
- [ ] Photo Properties: Settings (Preview, Crop + Keep aspect, Change Picture..., Transparency, Custom shape + Select... + Invert shape, Shadow + Settings...), Advanced (Color/Tint: Adjust color, Hue, Saturation, Lightness, each with Relative; eyedropper).
- [ ] Embellishment Properties: as Photo (no custom shape in the help).
- [ ] Paper Scrap Properties: Preview, Change Picture..., Transparency, Custom shape (+ Select..., Invert), Shadow, Advanced (Color/Tint).
- [ ] Shadow Settings (from each Shadow "Settings...").
- [ ] Crop mode in the preview: Ctrl + wheel grows/shrinks the box; Ctrl + drag moves it.
- [ ] Preview pattern/image: Alt + drag rotates, Ctrl + drag moves, Ctrl + wheel zooms (paper scrap and image-pattern fills).

### Page and project
- [ ] Page Settings [seen]: tabs Background and Size. Background: preview, background color, Background image (checkbox) + Select..., Tile image, Transparency. Size: Presets, Width, Height, Size units (Pixels, Inches, Centimeters), Resolution, Resolution units (pixels/inch, pixels/cm).
- [ ] Add Page (blank page or template page, theme choice). [help]
- [ ] Rename Page, Import Page, Organize Pages (Move Up, Move Down). [help]
- [ ] Save As Image: Output filename + Browse, Preset (Full Size, Standard 1024, Web/Email 650, Custom), Image type (JPG, PNG, TIF), "Make background transparent (save as embellishment)" for PNG, JPEG quality (70-100), Width, Height (0 = full size). [help]
- [ ] Export Template: Template name, Remove photos, Optimize embellishment sizes, Ungroup/unpin/unlock objects, Optional details (Designer, Tags, Website, Email, Copyright). [help]
- [ ] Import Template and the importer window ("Details" button lists where files went). [help]

### Print and publish
- [ ] Print (page range with "Selection" = current page, copies), Print Setup (printer Name, Properties, Paper Size/Source, Orientation, Page Scaling: Shrink large pages / Fit to paper / Scale to size, Network...), Print Preview window. [help; print preview seen by R1]
- [ ] Publish to Images: Output folder, Preset, Image type, JPEG quality, Width, Height. [help]
- [ ] Publish to Movie: Filename, Page time, Transitions (None, Crossfade, Random and more), Transition time, Preset (Computer Video, NTSC, PAL, Smallest File Size, Custom), Video type (MPEG1 or AVI), AVI codec, Width, Height, Frames per second, Music... [help]
- [ ] Publish to Slideshow: Filename, Page time, Background, Auto-start, Loop, Preset, JPEG quality, Width, Height, Music... [help]
- [ ] Publish to Photo CD: CD writer drive, image settings. [help]
- [ ] Publish to Slideshow CD: CD writer drive, Page time, Background, Auto-start, Loop, Music... [help]
- [ ] Publish to PDF: Filename, Print resolution or Screen resolution. [help]
- [ ] Publish to HTML: Output folder, Preset, JPEG quality, Width, Height. [help]
- [ ] Publish to Screensaver: Filename (`.scr`), Page time, Background, Preset, JPEG quality, Width, Height, Music..., mute and full-screen options. [help]
- [ ] Background Music dialog (Music... button; edit the project's background music). [help]
- [ ] Email: Email Method (MAPI client, Gmail, Other/SMTP; "Always use this method"), Send Email (From, To, CC, Subject, Attach, Body), Gmail Login and SMTP Login (username, password, remember), Email Settings (SMTP server, port + Use Default, SSL, authentication and its method: CRAM-MD5, AUTH LOGIN, AUTH PLAIN, NTLM). [help]

### Effects dialogs
- [ ] Red Eye Removal. [help]
- [ ] Eraser dialog (and the E tool). [help]
- [ ] Image Effects (Effects > Advanced, or right-click): Effect list (Blur, Brightness/Contrast, Crackle, Edge Detector, Elliptical, Emboss, Gaussian Noise, Gauze, Grayscale, Halftone, Lens, Mosaic, Motion Blur, Negative, Noise, Offset, Oil Painting, Perlin, Pinch, Random, Remove Scratches, Scribble, Sepia, Sharpen, Solarize, Spin, Spin Wave, Stipple, Tint, Uniform Noise, Watercolor, Wow), per-effect Settings, Apply, Default, Preview, Undo, OK, Cancel, Help; resizable; F1 opens help for the focused effect. [help]
- [ ] Adjust Color (Color/Tint: Hue, Saturation, Lightness). [help]

### Preferences (Edit > Preferences...) [seen: Document page; the left tree lists all eight]
- [ ] Document [seen]: Auto-Save Enabled, Interval (30 min), Purge level (5 documents); File Associations "Reset".
- [ ] Environment: Selected / Grouped / Pinned object colors, Stage background color, Drag and Drop (assistant, auto-create object, auto-create photo).
- [ ] Content: show project files, templates, gallery content from previous versions; exclude duplicate categories; "Show only template-safe fonts".
- [ ] Spell Checker: check as you type, auto-correct, always suggest, main-dictionaries-only, ignore UPPERCASE / words with numbers / Internet and file addresses, capitalize sentences, fix two initial capitals, custom dictionary (`.dic`), main dictionary list (New, Delete, Move Up/Down).
- [ ] Performance: Memory usage (Automatic, Use lots of memory, Conserve memory), Page cache size, Thumbnail provider (Windows shell or Scrapbook MAX!).
- [ ] Email: choose each time / MAPI / Gmail (user, password, ask each time) / Other + Configure SMTP Settings.
- [ ] Blank Project Defaults: page size presets, width, height, units, resolution.
- [ ] Display Quality: resampling when zoomed out / zoomed in / for temporary images (nearest, bilinear, bicubic, Mitchell, Lanczos).

### Other dialogs
- [ ] Drag and Drop Assistant: asks which object to create when a file is dropped on the page. [help]
- [ ] Update wizard (Check for Update). [R1]
- [ ] About. [not opened]
- [ ] Error / crash dialog ("err_dlg" artwork shipped in Data/). [exe]

## 6. Mouse and keyboard behaviour (beyond menu shortcuts)

- [ ] Click selects; Shift-click or Ctrl-click adds to the selection; drag a rectangle to select several. [help]
- [ ] Double-click an object opens its Properties; double-click the page's file/image placeholder picks a file. [help, exe "Double-click to select a new file"]
- [ ] Arrow keys move the selected object; Tab / Shift+Tab pick the next/previous object (also reaches objects hidden under others). [help]
- [ ] Del deletes the selection.
- [ ] Corner handles resize photos keeping aspect; side handles do not. Shift flips this. Captions/journal text do not keep aspect by default; Shift keeps it. Ribbon text, bendable captions and multi-selections resize only with Shift held. [help]
- [ ] Rotate handle (curved arrow) on a corner circle. [help]
- [ ] Objects snap to the page edge; a modifier suppresses it (key not identified). [help]
- [ ] Bendable text: drag control dots; right-click the box edge to add a dot. [help]
- [ ] Drag a file from Explorer onto the page. [help]
- [ ] Ctrl + mouse wheel zooms; clicking the status-bar zoom opens the zoom list. [help]

## 7. Commands in the exe that are not on the default menus [exe, not seen]

These have a status-bar help string, so the app defines them; the Customize dialog may expose them. Decide per item whether openscrap needs it.

- [ ] Add Speech Bubble; Duplicate Object; Restore Size; Clear image; Keep Aspect and Restore aspect; Bendable toggle
- [ ] Toggle Grid, Snap to Grid, Edit Grid; Toggle Rulers
- [ ] Insert Page (at a position), Move Page Up / Move Page Down, Export Page, Page Preview
- [ ] Center Horizontal / Center Vertical on the page (separate from Align > To Page)
- [ ] Outline effect (in the effects list of the toolbar commands, not on the Effects menu)
- [ ] Publish to VCD (video CD)
- [ ] Import Gallery Content (`.smb` packs)
- [ ] File Properties (author information and project statistics); Tip of the Day; How Do I...?; Contact Support
- [ ] Generate Error (crash-handler test item)

## Not verified

- Tooltips: they never drew under Xwayland, so toolbar names come from the exe's command strings, matched by icon and position, not from a tooltip on screen. The third page icon and the Align toolbar contents are the least certain.
- Not opened under Wine: Add Page, Rename, Organize, Import Page, Print/Print Setup, every Publish dialog, Export/Import Template, Email dialogs, Image Effects, Red Eye, Eraser, Photo/Embellishment/Paper Scrap/Ribbon/Journal properties, Shadow Settings, Customize, About, and seven of eight Preferences pages. Their fields come from the original's help (accurate for 2.0, could differ from 2.0.7.0 in small ways).
- Insert key did not open Add Page in one try (the event may not have reached the app under Xtest); the Ins shortcut is as shown in the menu.
- Help menu shortcut column was cut off by the small window; F1 not confirmed.
- Menu items enabled only with a selection (Effects, Object > Properties, Group, etc.) were seen greyed; their behaviour with a selection is from help.
- Items in section 7 exist only as strings; whether the app reaches them in any way was not tested.
- Trial vs full: R1 found the full install still carries trial strings. Whether any menu item is limited here (PNG save, page count) was not tested.
- Zoom list: there is no 125%/500% entry; the list was read once.
