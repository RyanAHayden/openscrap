# openscrap glossary

The words for each thing in openscrap: what the person says, what the app shows and what the code calls it, with
a plain definition and the words to avoid. Kept by `agent-runner glossary` (add, show, forget); no implementation
detail. (Format after mattpocock/skills domain-modeling, MIT.)

## Language

**Extra**:
A feature openscrap adds beyond the original (e.g. remove background); off until turned on, highlighted in the UI when on. The starter content and the built-in clipart and stock photo search are not extras.
_Said_: new features, optional features
_On screen_: Extras
_In code_: src/features.rs
_Avoid_: feature flag, toggle

# s2 glossary

The words for each thing in s2: what the person says, what the app shows and what the code calls it, with
a plain definition and the words to avoid. Kept by `agent-runner glossary` (add, show, forget); no implementation
detail. (Format after mattpocock/skills domain-modeling, MIT.)

## Language

**Gallery set**:
One folder of pictures in a gallery category (Backgrounds, Embellishments, Paper Scraps, Shapes); its name is the folder's name
_Said_: set, theme
_On screen_: the folder name, e.g. Crafty Charm
_In code_: gallery::GallerySet, GalleryCategory, scan_gallery
_Avoid_: pack, collection, album

**Project file**:
The file a saved scrapbook is kept in: its pages and the objects on them, next to a folder of copied pictures
_Said_: saved scrapbook, .sbm
_On screen_: Save / Open (the scrapbook's name)
_In code_: project::Document, src/project.rs
_Avoid_: document file, save file

**Page model**:
A page as the editor works on it: its size in inches, background and the items on it, each with a place, size and turn
_Said_: the page, the layout
_On screen_: the page in the editor
_In code_: model::Page, project_model::ProjectPages, LoadedPage
_Avoid_: canvas, scene

**Page editor**:
The part of the App window, under the menu bar, where the person lays out one page: it shows the page on the grey stage, selects an item by clicking it and moves it by dragging
_Said_: the editor
_On screen_: the part of the App window under the menus
_In code_: editor::Editor, src/editor.rs, openscrap --editor
_Avoid_: canvas, scene view

**Text kind**:
Which of the three kinds of text a text box is: a caption (one line stretched to its box), journal text (lines that wrap in the box) or ribbon text (one line along a curve)
_Said_: caption, journal text, ribbon text
_On screen_: Caption, Journal Text, Ribbon Text
_In code_: TextKind, TextItem::kind
_Avoid_: text type, text style

**Handle**:
A round spot on the selected item's outline (corners and side middles) you drag to resize it; a whole side can be dragged too.
_Said_: handle
_On screen_: the small white circles round the selected item
_In code_: editor::Handle, Editor::handles, Editor::handle_at, handle_under
_Avoid_: grip, knob

**Page tabs**:
One tab per page of the open project, named as the project names it; click one to show that page.
_Said_: page tabs
_On screen_: Page 1, Page 2 (the tabs above the page)
_In code_: Editor::page_tabs, Editor::show_page, Editor::next_page, Editor::previous_page
_Avoid_: page switcher

**Page renderer**:
What draws a page with its real papers, photos and embellishments, on the graphics card, for the editor to show.
_Said_: page renderer
_On screen_: the page with its pictures, as the editor shows it
_In code_: page_render, page_render::scene, page_render::Gpu, Editor::attach_gpu
_Avoid_: canvas, compositor

**Empty photo frame**:
A template's photo slot with no photo chosen yet, shown as a light grey box with a prompt to pick a photo
_Said_: empty frame
_On screen_: Double-click to select a photo
_In code_: EMPTY_FRAME, ItemKind::Photo with an empty source
_Avoid_: placeholder, empty slot

**Rotate zone**:
The area just outside each corner of the selected item, and in a half disc just outside the middle handle of each side, where a drag turns the item about its centre; the pointer becomes a curved arrow there. Nothing is drawn for it.
_Said_: rotate handle
_On screen_: curved-arrow pointer outside a corner or a side's middle handle
_In code_: Handle::Rotate, Pointer::Rotate, ROTATE_REACH
_Avoid_: rotate knob

**Toolbar**:
The rows of icon buttons under the menu bar that run commands: Standard, Common, Align and the person's own. Each button shows a tooltip and runs one command from the command table.
_Said_: toolbar
_On screen_: Standard, Common and Align rows, e.g. the Caption and Ribbon Text buttons
_In code_: app::toolbars, App::toolbars, Tool, bars::Bar
_Avoid_: button bar, ribbon

**Picture look**:
How a picture is shown in its frame: mirrored, cropped, see-through, with a shadow and changed colours, and cut by its shape and by the eraser
_Said_: a picture's flips, shape and eraser
_On screen_: Flip Horizontal, Flip Vertical, Crop, Transparency, Shadow, Adjust color, Custom shape, Invert shape, Eraser
_In code_: PictureLook, Crop, Shadow, ShadowStyle, AdjustColour, Mask, draw_with_look, draw_shadow
_Avoid_: style, effects

**Global shadow**:
The shadow settings a page keeps for all its items whose shadow is marked Global
_Said_: the global shadow, the page's shadow
_On screen_: Global in Shadow Settings
_In code_: Page::global_shadow, Page::set_shadow
_Avoid_: page shadow, shared shadow

**App window**:
The main window: the menu bar, the toolbars under it, then the page editor, which is the part under the toolbars.
_Said_: the window, the app
_On screen_: openscrap (window title)
_In code_: app::App, app::run
_Avoid_: editor window

**Command**:
One thing the person can do from a menu, toolbar button or shortcut, with one name, shortcut and help line. Greyed until it is built.
_Said_: command, menu item
_On screen_: the item's name in its menu, with its shortcut, e.g. Undo (Ctrl+Z)
_In code_: app::commands::Command, MENUS
_Avoid_: action, menu action

**Picture effect**:
A change to a picture's pixels, such as Blur or Mosaic, that gives a new picture file; its settings are not kept.
_Said_: effect
_On screen_: Image Effects
_In code_: effects, effects::basic
_Avoid_: filter

**Stage**:
The grey area round the page. The view scrolls over it; the page sits on it.
_Said_: stage
_On screen_: the grey area round the page
_In code_: Editor::stage, STAGE
_Avoid_: canvas, workspace

**Fit All**:
The zoom that keeps the whole page in view, whatever the window size.
_Said_: fit all
_On screen_: Fit All (Ctrl+0)
_In code_: Editor::fit_all
_Avoid_: fit to window

**Status bar**:
The bar along the bottom of the App window. It shows the zoom, the pointer's place, the selected item's place and size, and the help for the menu row or toolbar button under the pointer.
_Said_: status bar
_On screen_: the bar at the bottom (View > Status Bar)
_In code_: app::status_bar
_Avoid_: footer

**Ruler**:
The strips along the top and left of the page editor, in inches. The page's top-left corner is 0.
_Said_: ruler
_On screen_: Ruler (View menu), the strips along the top and left
_In code_: app::rulers
_Avoid_: scale

**Help window**:
openscrap's own help, opened with F1: topics about each part of the app, and every command with its shortcut and what it does
_Said_: help page, help
_On screen_: openscrap Help
_In code_: app::help::Help, help::page, docs/help.md
_Avoid_: manual, User's Guide (that is the original's own book)

**Dominant object**:
Of several selected objects, the last one selected; aligning and sizing follow it
_Said_: the last one selected
_On screen_: the object with the solid outline and the handles
_In code_: Editor::selected, Editor::selection
_Avoid_: primary, active object

**Clipboard**:
What was last cut or copied: the objects with all their properties, ready to be pasted on any page, in another scrapbook or another openscrap window. It also goes on the system's clipboard as text.
_Said_: clipboard
_On screen_: Cut, Copy and Paste in the Edit menu
_In code_: Editor::copy, Editor::paste, CopiedItem, CopiedObjects
_Avoid_: buffer, pasteboard

**To Page**:
A switch: while it is on, the Align commands go by the page instead of the dominant object, and one selected object is enough
_Said_: to page, align to the page
_On screen_: To Page (Align menu, Ctrl+Alt+9)
_In code_: Editor::align_to_page
_Avoid_: page mode, snap to page

**Scrapbooks folder**:
The folder Save As puts each new scrapbook in, as a folder of its own named after it
_Said_: where my scrapbooks are saved
_On screen_: Documents/openscrap/Projects
_In code_: app::save::Save::folder
_Avoid_: library, workspace

**Snapping**:
While objects are moved, their edges and middle jump onto those of other objects and of the page when they come close; in a resize, the edge or corner being dragged does the same. Ctrl held stops it
_Said_: snapping, magnet, snap to the page edge, snap to objects
_On screen_: a guide line shows each line snapped to
_In code_: Editor::snap, editor::SNAP_REACH, snap_offset, Snapping, ResizeSnapping
_Avoid_: sticky edges

**Guide line**:
A thin line shown while the button is held in a move or resize, for each line the moved objects have snapped to
_Said_: guide, guideline, smart guide
_On screen_: a magenta line, no words
_In code_: editor::SnapGuide, Editor::snap_guides, SNAP_GUIDE
_Avoid_: ruler line, grid line

**Bendable caption**:
A caption whose top and bottom lines can be bent; it resizes only with Shift held
_Said_: bendable caption
_On screen_: Bendable
_In code_: TextItem::bendable
_Avoid_: curved caption, warped text

**Recent projects**:
The last ten scrapbooks opened or saved, newest first, kept between starts
_Said_: recent list
_On screen_: the numbered rows above Exit in the File menu
_In code_: app::recent::Recent, Entry::Recent
_Avoid_: history, MRU

**Thumbnail**:
A small picture of a scrapbook's first page, kept beside its project file
_Said_: thumbnail, small picture
_On screen_: the pictures in the Select A Scrapbook window
_In code_: app::thumbnails, thumbnail.dat
_Avoid_: preview, icon

**Cut-out**:
A mask of a photo's subject: it shows the subject and hides the background round it
_Said_: remove background, cut the subject out
_On screen_: Remove Background
_In code_: cutout::cut_out_subject, src/cutout.rs, app::remove_background, src/app/remove_background.rs
_Avoid_: segmentation, matte, select subject

**Text look**:
How a text's letters are drawn and set: fill, outline, bold, italic, underline, strikethrough, alignment, spacing and, for ribbon text, its curve and overlap settings
_Said_: text fill, outline, bold, spacing
_On screen_: Fill, Outline, Spacing, Options in a text's Properties
_In code_: model::TextStyle, TextItem.style
_Avoid_: text format, font style

**Overlap mode**:
Which letters of a ribbon text are kept from running into each other: neighbours, those of a word, of two words, or all
_Said_: ribbon's overlap modes
_On screen_: Prevent overlapping
_In code_: model::OverlapMode, TextStyle.prevent_overlapping
_Avoid_: collision mode

**Theme**:
A ready-made set of pages with pictures and fonts that a new scrapbook starts from; the person can add their own, and Blank Scrapbook is one empty page
_Said_: theme, template
_On screen_: Select a Theme
_In code_: template::Theme, themes, new_scrapbook::Themes
_Avoid_: style, skin

**Welcome screen**:
The first screen of the app: make a new scrapbook or open a saved one
_Said_: welcome screen, start screen
_On screen_: What would you like to do?
_In code_: app::welcome
_Avoid_: splash, launcher

**Group**:
Several objects joined into one: they are selected, moved, sized, turned and layered together until ungrouped
_Said_: group, grouped objects
_On screen_: Group, Ungroup (Edit menu); a green outline
_In code_: model::Group, Page::group_objects, Page::objects, Editor::group
_Avoid_: cluster, set

**Locked object**:
An object that clicks go through, so it cannot be selected by mistake; Unlock All frees it
_Said_: locked
_On screen_: Lock, Unlock All (Edit menu)
_In code_: Page::is_locked, Editor::lock
_Avoid_: frozen, disabled

**Pinned object**:
An object that can be selected but not moved, sized or turned
_Said_: pinned
_On screen_: Pin, Unpin (Edit menu); a maroon outline
_In code_: Page::is_pinned, Editor::pin
_Avoid_: fixed, anchored

**Caption lines**:
The top and the bottom line of a bendable caption; its letters are stretched between them
_Said_: top and bottom lines
_On screen_: no words: the lines a bendable caption's letters stand between
_In code_: TextItem::lines, CaptionLines, page_render::bend
_Avoid_: envelope, warp path

**Picture picker**:
The plain Windows-style window that asks for the picture a new Photo, Embellishment or Paper Scrap is made from: a category list and a file grid, with Browse... to the file picker.
_Said_: select window
_On screen_: Select Photo / Select Embellishment / Select Paper Scrap
_In code_: picture_picker::Picker
_Avoid_: select dialog, file dialog, picture window

**Drag and Drop Assistant**:
The window that asks what to make from a picture file dropped on the page: Photo, Embellishment, Paper Scrap, Background or Background (tile).
_Said_: which object question
_On screen_: Drag and Drop Assistant
_In code_: drop::Dropped, drop::AddAs
_Avoid_: drop dialog, drop prompt, which object window

**Gallery pack**:
A file of pictures for the gallery, made for others to import: a ZIP with a list of the folder each file goes in, and any fonts it brings.
_Said_: gallery pack, pack, .smb
_On screen_: Gallery Packs (*.smb)
_In code_: src/template/pack.rs, template::pack::Pack
_Avoid_: booster pack, bundle

**Template**:
A file that keeps a scrapbook's pages with their pictures, to make a new scrapbook from or add pages from, and to give to others. Exported from a scrapbook, or imported from another copy.
_Said_: template, .sm2t file
_On screen_: Export Template..., Import Template..., Template Files (*.sm2t, *.smt)
_In code_: src/template.rs, src/template/export.rs, src/app/templates.rs
_Avoid_: theme file, layout, preset

**Built-in content**:
The copyright-free pictures, themes and fonts openscrap comes with, used beside the user's own in Documents/openscrap
_Said_: openscrap's own assets, bundled content
_On screen_: the sets and themes openscrap comes with
_In code_: builtin_content::Content, ContentRoot, assets/
_Avoid_: stock content, default assets

**Page Settings**:
The window that sets a page's background, size, units and resolution
_Said_: page size, page background
_On screen_: Page > Settings, tabs Background and Size
_In code_: app::page_settings, editor::PageSettings
_Avoid_: page properties, page setup

**Auto-save**:
A copy of a changed scrapbook, with its pictures, made every few minutes while it is worked on; the scrapbook's own project file is not touched, and the oldest copies are deleted
_Said_: auto-save, autosave, backup copy
_On screen_: Auto-Save; Trip - auto-save 3
_In code_: app::autosave::AutoSave, Documents/openscrap/Auto-Save
_Avoid_: snapshot, recovery file

**Preferences**:
What the person sets for the whole app in the window under Edit, kept in the settings file
_Said_: preferences, settings, options
_On screen_: Preferences...
_In code_: app::preferences, app::settings
_Avoid_: options window, config

**Clipart Search**:
The tab of Select Embellishment that finds free clipart (CC0 or public domain) on the internet by a word; a click on one puts it on the page.
_Said_: online clipart search, search online
_On screen_: Clipart Search
_In code_: app::clipart_search::Clipart, online_search::clipart
_Avoid_: web search, online gallery

**Right-click menu**:
The menu that opens where the person right-clicks: the page's on the bare page, an object's on an object
_Said_: context menu
_On screen_: the menu at the pointer after a right-click
_In code_: context_menus, ContextMenus, Editor::right_click
_Avoid_: popup menu

**Stock Photo Search**:
The tab of Select Photo that finds photos that are free to use on the internet by a word and an orientation; a click on one puts it on the page or in the empty photo frame.
_Said_: online stock photo search, free photos
_On screen_: Stock Photos
_In code_: app::stock_photo_search::StockPhotos, online_search::photos
_Avoid_: image search, web search

**Customize window**:
The window, opened from Add or Remove Buttons or a toolbar's right-click menu, where the person changes toolbars, drags commands onto them, sets shortcuts and the toolbar options. Changes are in force at once.
_Said_: customize, customise window
_On screen_: Customize
_In code_: app::customize
_Avoid_: options window, customise dialog

**Add or Remove Buttons**:
The small arrow at the end of each toolbar. Its menu lists the buttons with no room, each toolbar's buttons with ticks, Reset Toolbar, and Customize...
_Said_: overflow, chevron, add or remove buttons
_On screen_: Add or Remove Buttons
_In code_: toolbars::add_or_remove
_Avoid_: chevron menu, overflow arrow, more buttons

**Shortcut**:
A key press that runs a command. A command can have several; the first is shown in menus and help.
_Said_: shortcut, shortcut key
_On screen_: Key assignments, Press new shortcut key:
_In code_: customize::shortcuts::Shortcuts
_Avoid_: hotkey, accelerator

**Adjust to Fit**:
The window that asks which part of a photo an empty photo frame shows, after the photo is picked
_Said_: crop to fit, pick the crop
_On screen_: Adjust to Fit
_In code_: app::adjust_to_fit::AdjustToFit
_Avoid_: crop dialog

**Publish**:
Make files of the scrapbook's pages or objects for others to look at, such as pictures; the pages stay as they are, and Publish To also notes the place in the scrapbook
_Said_: save pages as pictures, export
_On screen_: Publish To, Save As Image, Save As PNG
_In code_: publish, publish::images, app::publish_images
_Avoid_: render, export pages

**Template-safe font**:
A font openscrap comes with, so a template that uses it looks the same on every computer
_Said_: safe font
_On screen_: Show only template-safe fonts
_In code_: font_picker::Fonts, Preferences::template_safe_fonts
_Avoid_: built-in font, web-safe font

**Text Properties**:
The window that sets a text's words and its text look; a new text goes through it before it is on the page
_Said_: caption window, text window
_On screen_: Caption Properties / Ribbon Text Properties / Journal Text Properties
_In code_: app::text_properties, editor::TextProperties
_Avoid_: text dialog, text editor

**Eraser mask**:
The grey picture kept beside a photo or embellishment that says which parts of it are erased: white keeps, black erases
_Said_: the eraser
_On screen_: Eraser
_In code_: PictureLook::eraser, Mask, app::eraser
_Avoid_: alpha, cut-out

**Pattern place**:
Where a paper scrap's repeated picture starts, how far it is turned and how large it is
_Said_: move, turn or zoom the pattern
_On screen_: none: the mouse in the preview of Paper Scrap Properties
_In code_: PictureLook::pattern, PATTERN_AS_IS, project_model::pattern
_Avoid_: tile offset

**Control dot**:
A dot on ribbon text's curve or on a bendable caption's top or bottom line; dragging it bends the text
_Said_: control dot
_On screen_: round dots on a selected text's bending line
_In code_: editor::ControlDot, Editor::control_dots
_Avoid_: bend handle, node, anchor

**Spell checker**:
Checking the words of a text against a dictionary: wrong words are marked as you type, and the Spelling window goes through them one by one, with suggestions.
_Said_: spell check
_On screen_: Spelling, Spell Checker
_In code_: spelling::Spelling, SpellingOptions, src/app/spelling.rs
_Avoid_: spellcheck, spell-checker, proofing

**Main dictionary**:
The words of one language, as a Hunspell .dic file with its .aff rules beside it. Several can be used together, in order; the system's language picks the usual one.
_On screen_: Main Dictionaries
_In code_: SpellingOptions.main, Spelling.main
_Avoid_: lexicon, word list, language pack

**Custom dictionary**:
The user's own words, one a line in Custom.dic beside the settings file. A word added with Add in the Spelling window is kept there, and is not marked again.
_On screen_: Custom dictionary:
_In code_: Custom.dic, add_word
_Avoid_: user dictionary, personal dictionary, word list

**Sheet**:
One side of paper as it is printed, with one page of the scrapbook on it
_Said_: the paper, the printed page
_On screen_: Print Preview's white sheet; Page 1
_In code_: publish::print::Layout, publish::pdf::Sheet, print::preview
_Avoid_: page (that is the scrapbook's), canvas

**Printing system**:
The part of the computer that knows the printers and prints what openscrap gives it
_Said_: CUPS, Windows' printing, the printer
_On screen_: Printer (Name, Status, Type, Where, Comment)
_In code_: publish::print::system, PrintSystem, Cups, NoPrinting, windows_system, WindowsPrinting
_Avoid_: print driver, spooler

**Own menu**:
A menu the person made by dragging New Menu out of the Customize window to the menu bar or into another menu. It holds commands and menus, and can be renamed and deleted.
_Said_: menus I made, new menu
_On screen_: New Menu
_In code_: menus::layout::Menus, Item, changing
_Avoid_: custom menu, user menu

**Crash message**:
The small window that opens after openscrap crashes: where the newest auto-saved copy is, and which file the error is in
_Said_: crash window, error window
_On screen_: openscrap has crashed and had to close.
_In code_: app::crash_message
_Avoid_: crash reporter, error report

**Stand-in**:
What the page shows for a photo or other picture that is still being read, just after the page is opened.
_Said_: the light grey box while a photo loads
_On screen_: a light grey box where a photo will appear
_In code_: loading, draw_stand_in, page_loads
_Avoid_: placeholder (that is a picture that was not found), spinner

**Update download**:
The file of a newer release that fits the way this copy of openscrap was put on the computer, kept only once it is known to be undamaged.
_Said_: the update file
_On screen_: not shown yet
_In code_: update::download, Package, Downloads
_Avoid_: patch, upgrade package

**Look**:
The colors of openscrap's own windows, menus and toolbars, such as Light or Dark; it never changes the page, saved files, exports or prints
_Said_: environment theme, app theme, dark mode
_On screen_: Look
_In code_: app::colours
_Avoid_: theme (that is a set of pages), skin
