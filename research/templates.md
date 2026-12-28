# Templates and gallery packs: export and import

Measured on Scrapbook MAX! 2.0.7 under Wine, on 2026-12-26.
The file format is in `research/file-formats.md`. The terms **Template** and **Gallery pack** are in `GLOSSARY.md`.

## Export Template

### The box

- Title: "Export Template".
- "Template name:" holds the scrapbook's name, selected.
- Three checkboxes:
  - Remove photos: ticked.
  - Optimize embellishment sizes: unticked.
  - Ungroup/unpin/unlock objects: ticked.
- A group, "Optional Details", with Designer, Tags, Website, Email and Copyright.
- Buttons: OK, Cancel, Help.
- The details are remembered for the next export in the same session.
- Export saves the scrapbook itself, and gives it the tags.

### Where it goes

- `Documents\Scrapbook MAX! 2.0\Templates\<name>.sm2t`.
- `<name>-screenshot.jpg`: 600x600, page 1 with its photos.
- Then the box "Export Complete":
  - A line about sharing on the vendor's site.
  - "Open templates folder", ticked.

### The ZIP

- Every entry is deflated.
- Entries:
  - `Resources/AutoPlay/Images/*`: the pictures the pages use.
  - `thumbnail.dat`: JPEG, 136x136.
  - `_filemap.xml`: the files the pages use.
  - `_pagemap.xml`: one line per page, for example `<PageTemplate TemplateName="Trip Page 1" Thumbnail="_pgImage_0.jpg" PageName="Page 1"/>`.
  - `_pgImage_N.jpg`: one picture per page, 136x136.
  - `_sbm_author_info`: `<AuthorInfo Copyright Designer Email Website/>`.
  - `_sbm_template.sbm`: the pages.
- The small XML files start with an iso-8859-1 declaration and have one line per item.
- Non-ASCII names in the ZIP are in the OEM code page.

### The pages

- ProductVersion is 2.0.7.0.
- No PublishLocations and no MasterPipelineSettings.
- A page's Thumbnail is empty.
- TemplateName and Tags are kept. The tags come from the box.

### Remove photos

- A photo frame (Image Type 0) loses its file: `File=""`.
- Its flips are reset.
- Kept: crop, shape, alpha, colour, SourceWidth and SourceHeight.
- Photo files are left out. Shape files stay.

### Ungroup

- Groups are flattened in place, and the order is kept.
- Locked and Pinned are set to 0.

### File map

- Only the files the pages use are listed.
- An identical file is stored once.
- Any other name is given as `<FileMapsTo>` inside `<FileMapItem FileToInclude=...>`.

### Optimize

- Only embellishments (Image Type 2) are made smaller.
- Each goes to 120% of its largest use on the pages:
  - A box of 200x160 gives 240x192.
  - Used at 200 and at 500, it gives 600x480.
  - It is never made larger.
- The format is kept. SourceWidth and SourceHeight in the XML do not change.
- A cropped embellishment had its crop baked into a new file.

## Import Template

- File window, titled "Import".
- File types: Template Files (`*.sm2t,*.smt`), Gallery Packs (`*.smb`), All files.
- The file is copied into the user's Templates folder, with its ending kept.
- The success box has OK and "Details..." (the box is titled "Import Details").
- A taken name asks whether to overwrite.
- A bad file gives: "This is not a valid Scrapbook MAX! template or gallery file".
- A file that is already in the folder: the user is told so.
- New lists the install's themes and the user's Templates together.
  - Blank Scrapbook comes first, then the rest by name.
  - `.smt` files are listed too.

### Gallery packs (.smb)

- A ZIP with an `install.ini` file:
  - `[Information]`: Format (required), Author, Contact, Description.
  - `[GalleryFiles]`: `<spec in ZIP> = <destination folder>`.
    - The spec has a folder and a wildcard on the file name.
    - Only one folder level is allowed.
    - Files land flat, without their folders.
  - Macros in the destination: `#GALLERY#`, `#HOMEDIR#`, `#MYDOCUMENTS#`, `#TEMPLATES#`, `#USERTEMPLATES#`.
  - `[Fonts]`: `<font name> = <file>`. `NONE` skips the line.
- Checked live with packs made by hand. No real vendor pack has been seen.

## Where openscrap differs

### Folders

- Templates go to `Documents/openscrap/Templates`.
- Gallery pack pictures go to `Documents/openscrap/Gallery`.
- New and Page > Add list this Templates folder and the install's themes. The original's own user Templates folder is not listed yet (F72).

### Export

- Tags go in the template only. The scrapbook is not saved.
- No `-screenshot.jpg` is written.
- No line about the vendor's site.
- TemplateName is left empty. The original's holds a path that names the user.
- The crop is not baked in. The picture is only sized so the part shown has enough pixels.
- Identical files are not merged.
- A non-ASCII file name gets a plain name in the ZIP. FileMapsTo carries the real one.
- A picture named by a place on the disk, found or not, gets a name inside the template: the place says who the user is.
- A photo's eraser is dropped with the photo.
- "Blank Scrapbook" is refused as a name.
- A name with a character a file cannot have is refused with a Notice.
- Export over a taken name asks first. What the original does there was not tested.

### Import

- The ending is kept for `.sm2t` and `.smt`. Any other ending is saved as `.sm2t`.
- "Blank Scrapbook" is refused as a name.
- An entry, file map name or pack destination that leads outside its folder refuses the whole file.
- Packs may only go to Gallery and Templates.
- Two files of a pack that would get one name are both kept: the second gets a number.
- A template in a pack is checked as one imported by itself.
- Pack fonts are not installed. The user is told.
- One question covers every pack file that would be overwritten. Identical files are not asked about.
- Import Template's file window belongs to openscrap's window. On Windows, openscrap waits for it (B20, fixed).

## Cross check

- A template openscrap exported (Crafty Charm, 5 pages, optimized) was imported by the original's importer.
  - It was listed with openscrap's thumbnail.
  - Page 1 of a scrapbook made from it looked right.
- Templates the original exported, with FileMapsTo, are read by openscrap. No picture was missing.

## Not checked

- A real vendor gallery pack.
- Export over a taken name in the original.
- Export time for very large scrapbooks.
- The full list is in `journal/2026-12-26-F60-import-export-templates/README.md`.
