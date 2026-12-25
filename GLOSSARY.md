# openscrap glossary

The words for each thing in openscrap: what the person says, what the app shows and what the code calls it, with
a plain definition and the words to avoid. Kept by `agent-runner glossary` (add, show, forget); no implementation
detail. (Format after mattpocock/skills domain-modeling, MIT.)

## Language

**Extra**:
A feature openscrap adds beyond the original (e.g. remove background, clipart search); off until turned on, highlighted in the UI when on.
_Said_: new features, optional features
_On screen_: Extras
_In code_: src/features.rs
_Avoid_: feature flag, toggle

# s2 glossary

The words for each thing in s2: what the person says, what the app shows and what the code calls it, with
a plain definition and the words to avoid. Kept by `agent-runner glossary` (add, show, forget); no implementation
detail. (Format after mattpocock/skills domain-modeling, MIT.)

## Language

**Original install**:
The folder where the user's own copy of Scrapbook MAX! 2 is installed, from which openscrap reads papers, embellishments, shapes, music and templates
_Said_: the user's install of the original
_On screen_: Scrapbook MAX! 2 found at …
_In code_: install::Install, find_install, OPENSCRAP_INSTALL
_Avoid_: game folder, data dir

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
The window where the person lays out one page: it shows the page on the grey stage, selects an item by clicking it and moves it by dragging
_Said_: the editor
_On screen_: openscrap editor (window title)
_In code_: editor::Editor, src/editor.rs, openscrap --editor
_Avoid_: canvas, scene view

**Text kind**:
Which of the three kinds of text a text box is: a caption (one line stretched to its box), journal text (lines that wrap in the box) or ribbon text (one line along a curve)
_Said_: caption, journal text, ribbon text
_On screen_: Caption, Journal Text, Ribbon Text
_In code_: TextKind, TextItem::kind
_Avoid_: text type, text style
