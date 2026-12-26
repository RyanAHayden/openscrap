# F60: export and import templates

File > Export Template writes the open scrapbook as a `.sm2t`. File > Import Template takes a template, or a gallery pack (`.smb`), into the user's own folders. The original's rules are in `research/templates.md`.

## What was built

- Files:
  - `src/app/templates.rs`: the Export Template and Import Template boxes, and what they do (new).
  - `src/template/export.rs`: the template writer (new).
  - `src/template/pack.rs`: the gallery pack reader (new).
  - `src/template.rs`: reads FileMapsTo, `check()` refuses a template with a name outside its folder, `.smt` files are listed, and themes come from several folders.
  - Small hooks: `src/app.rs`, `src/app/file.rs` (the two commands), `src/app/save.rs` (the new kinds of box), `src/app/new_scrapbook.rs`, `src/app/page_dialogs.rs`, `src/app/thumbnails.rs`, `src/editor/render.rs`.
  - `tests/app_templates.rs`: 13 tests (new).
  - `research/templates.md` (new), `research/file-formats.md` and `research/content-formats.md` (the `.smb` and file map notes), `docs/help.md` (a Templates topic), `GLOSSARY.md` (Template and Gallery pack).

## Decisions

The same as the original, except these. Each has its reason.

- Own folders: `Documents/openscrap/Templates` and `Documents/openscrap/Gallery`. Your files stay apart from the install, as the scrapbooks do.
- Tags go in the template only, and the export does not save the scrapbook. The scrapbook file is left as it is.
- No `-screenshot.jpg`. The template's own thumbnail already holds the picture, and import does not need the extra file.
- TemplateName is empty. The original's holds a path that names the user, and a template is given to others.
- No crop baked in. The file keeps the crop settings, so the picture can still be cropped later. The picture is only sized so the shown part has enough pixels.
- Identical files are not merged. Each name stays as the pages use it.
- A non-ASCII file name gets a plain name in the ZIP, which every reader reads alike. FileMapsTo carries the real name.
- A photo's eraser goes with the photo. With no photo, it has nothing to cut.
- "Blank Scrapbook" is refused for export and import. It is the empty theme that new scrapbooks start from, and it is always listed first.
- A name with a character a file cannot have is refused with a Notice.
- Export over a taken name asks first. Overwriting needs a yes.
- Import keeps `.sm2t` and `.smt`. Only those endings are listed, so any other ending is saved as `.sm2t`.
- An entry, file map name or pack destination that leads outside its folder refuses the whole file. A bad name should not leave part of a file in place.
- The original's own user Templates folder is not listed: it was not asked for (F72 filed).
- The picture windows do not list the user's own Gallery folder yet (F71 filed).
- Packs may only go to Gallery and Templates, the user's own folders.
- All of a pack is read before anything is written. A broken pack leaves nothing behind.
- Pack fonts are not installed, and the user is told. Installing fonts was not checked against the original.
- One question covers all the pack files that would be overwritten. Files that are already the same are not asked about, to keep the box short.

## Checked

- 13 tests in `tests/app_templates.rs`:
  - A scrapbook is exported, imported, and a new scrapbook made from it.
  - What is not ticked stays.
  - Optimize makes only embellishments smaller.
  - A bad name is told, and a taken name asks.
  - A file that leads out of its folder is refused.
  - Import tells what is wrong, and asks before it replaces.
  - Cancel gives the file window up.
  - A gallery pack goes into the user's own gallery.
  - A pack that would write anywhere else is refused.
  - Enter on a checkbox ticks it and exports nothing.
  - A pack keeps two files of one name, and its templates are checked.
  - Files that are the same are read under each name.
  - A picture named by a place on the disk gets a name in the template.
- Headless screenshots of the Export Template box and of the Export Complete box.
- Cross check with the original:
  - A template openscrap exported (Crafty Charm, 5 pages, optimized) was imported by the original's importer. It was listed with openscrap's thumbnail. Page 1 of a scrapbook made from it looked right.
  - Templates the original exported, with FileMapsTo, are read by openscrap. No picture was missing.

## What failed

- The first box draws nothing on its first frame. A test needed more frames before it could see the box.
- The detail fields in the Export Template box did not line up. The screenshot showed it, and it is fixed.
- A picture that was not found kept its full path in the template, which would say who the user is. Seen on reading the code again; fixed and tested.
- The review found four things, all fixed:
  - Enter on a focused checkbox ticked it and exported at once, so "Remove photos" could go off unseen.
  - Two files of a pack with one name wrote over each other.
  - A template in a pack was not checked.
  - A folder entry that leads outside was let through (it was never written).
- A pack's folder entries counted as files. Fixed.
- Many source edits were made with small scripts instead of the edit tool. The task brief said to use the edit tool.

## Not verified

- Windows and macOS.
- The real system file window. The tests use a stand-in.
- "Open templates folder" really opening a folder.
- A real vendor `.smb` pack. Only packs made by hand were read.
- Export over a taken name in the original. Not tested.
- Export time for very large scrapbooks. Export runs on the UI thread, so a big one may freeze the window.
- Pages 2 to 5 of openscrap's template in the original. They were only seen as tabs.
- Optimize output was not compared pixel by pixel.
