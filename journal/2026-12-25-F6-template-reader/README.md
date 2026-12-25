# F6: Template reader

- A Scrapbook MAX! 2 template (`.sm2t`) is a ZIP file. This task reads it.
- Adds `src/template.rs`: `Template`, over any `Read + Seek`. Opens a file or bytes.
  - `entries`: every entry name.
  - `page_map`: `_pagemap.xml`.
  - `file_map`: `_filemap.xml`.
  - `author_info`: `_sbm_author_info`.
  - `thumbnail`: `thumbnail.dat`.
  - `page_thumbnail_names` and `page_thumbnail`: `_pgImage_N.jpg`.
  - `resource_files` and `resource`: `Resources/AutoPlay/...`.
  - `pages_xml`: `_sbm_template.sbm`, returned as text.
  - `image_kind`: sniffs JPEG or PNG from the bytes.
- Entry names match exactly first, then ignoring case. The templates come from Windows.
- XML entries are ISO-8859-1. Each byte becomes one char. Parsed with roxmltree.
- Dependencies added, both from the local cargo cache, offline:
  - `zip` 2.2.1, deflate only.
  - `roxmltree` 0.21.
- Page thumbnails come from the page map. With no page map (Blank Scrapbook), every `_pgImage_N.jpg` is
  used, sorted by N.
- `tests/template_zip.rs` (new):
  - Builds a Crafty-Charm-shaped template in memory. Stored and deflated entries, CRLF line ends, and a
    0xA9 © byte. Reads every part back.
  - Builds a Blank-Scrapbook-shaped template: no page map, an empty `<FileMap/>`, no author info.
  - A file that is not a ZIP gives an error.
  - Reads the three shipped templates from the user's install under `context/`. Passes. Skips silently
    when the folder is not there.
- Fixed in `research/content-formats.md`, found by the tests:
  - Blank Scrapbook's `thumbnail.dat` is a PNG, 136x136, not a JPEG. The shipped-template test failed on
    it first.
  - `_pagemap.xml` has `<FileMap>` as its root element.
  - Blank's small XML files have no `<?xml?>` line.

## Not verified

- How the original app picks the page thumbnail when there is no `_pagemap.xml`. This is inferred from the
  files. The app was not watched.
- Case-insensitive name matching. It is assumed from Windows. No template with mixed case was seen.
- Other templates. Only three exist on this machine, no retail packs. Other templates may hold entries
  not seen here.
- `_sbm_template.sbm` pages are not parsed. The reader only returns the text. That is other work.
