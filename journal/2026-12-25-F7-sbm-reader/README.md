# F7: project XML reader (.sbm and a template's page data)

## What I did

- `src/sbm.rs`: a reader in two layers.
  - `parse_xml`: a small XML parser of our own (no new crate, so `Cargo.toml` stays as it is). Decodes ISO-8859-1
    byte for byte, turns CRLF into LF, skips the declaration, comments and doctype, keeps CDATA, resolves the five
    named entities and `&#N;` / `&#xN;`. Errors carry the line.
  - `read` / `read_file` / `document_from`: a typed `Document` with `ProjectInfo` (shuffle mode, tracks as raw
    elements, template name, tags), `Page` (pixel size, `PageSizeData`, `Background`, the page shadow from
    `<GlobalShadow>` or `<Shadow>`), and `Object` (types 2, 3, 6 named, others kept as `Other(n)`) with `Image`,
    `Transforms` (`Preadjust`, `CropTransform`, each with a `Matrix`), `InteractiveRectangle` points,
    `Segments Closed` and `RectangleSettings`. Journal text reads `<Text>`, ribbon text the `Text` attribute.
    Every object keeps its whole tree in `element` for fields not modelled yet (font, fill, outline, ribbon path).
  - Accepts both `<Tags>` and `<tags/>`; tags split on commas, trimmed, empties dropped.
  - Lenient on missing attributes (defaults are what the samples write), strict on wrong values (bad number,
    colour not RRGGBBAA, boolean not 0/1, unclosed XML, root not `<DocumentData>`, page without `<PageSizeData>`).
- `tests/sbm_read.rs`: hand-written fixtures shaped like `research/content-formats.md` (a 2-page template with all
  three object types, Latin-1 bytes and CRLF; a Blank-style file with `<tags/>`), error cases, and generic XML.
- One more test reads the real Blank and Crafty Charm template pages from the git-ignored `context/dumps/r3/` when
  they are there (5 pages, 3 tags, 85 objects, every framed object has four corners), and skips otherwise.
  It passed here.

## Tried and dropped

- Nothing failed. I chose a hand-written parser over a crate like `quick-xml` to keep `Cargo.toml` out of this
  task's files and because the format uses only plain XML.

## Not verified

- No saved project (`.sbm` from the app) was read: none is on this machine yet, only template pages. The
  project-only parts (`<PublishLocations>`, `<MasterPipelineSettings>`) are not modelled; they stay out of the
  typed layer, and the reader ignores them.
- `<Tracks>` with real tracks was never seen; tracks are kept as raw elements.
- Meanings (object types, shadow angle in radians, z-order back to front) come from the research notes, not
  from the running app.
- Defaults for missing attributes are guesses from the samples; the original may use other defaults.
