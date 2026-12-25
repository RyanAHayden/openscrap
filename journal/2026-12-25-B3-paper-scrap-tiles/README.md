# B3: paper scrap tiled, not stretched

T18 saw the original tile a paper scrap's picture at its own pixel size (a 100x100 brick-001.jpg on an about
800x800 scrap shows about 16 rows of bricks, 2 per tile). openscrap stretched one copy over the whole scrap.

## What I did
- `src/page_render.rs`: a paper scrap with a picture is now filled with that picture repeated (vello's
  `Extend::Repeat` image brush), one picture pixel to one page pixel at 200 pixels per inch
  (`PAPER_TILE_DPI`), starting at the scrap's top-left corner and turned with the scrap.
- Photos and embellishments still stretch over their box, as before.
- `tests/page_render_tiles.rs` (new): a 20x20 red/blue picture on a 1 inch scrap shows about 10 tiles across,
  the same picture as an embellishment shows once; a scrap turned 90 degrees tiles down its own side.
- PatternScaleX/Y: every Preadjust in about 50 saved projects has 1 (`research/project-format.md`), and the
  original has no UI for it, so the tile is drawn at scale 1. The page model does not keep it.

## Not verified
- Pages at a resolution other than 200 pixels per inch: the page model keeps inches, not the page's
  resolution, so tiles are always sized for 200. All samples seen are 200 (78.74 px/cm is 200 dpi too).
- Where the original starts the tiles (scrap corner or page corner) and whether they turn with the scrap:
  not compared side by side with the original; T18 only saw a level scrap.
- PatternScaleX/Y other than 1: never seen in a saved file, so not drawn.
