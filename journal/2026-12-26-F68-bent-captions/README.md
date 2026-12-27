# F68: bendable captions are drawn between their bent lines

A bendable caption is now drawn between its two bent lines, as the original draws it. Before, it was drawn straight. The page model keeps both lines, and the project file reads and writes them. The rules are in `research/text-look.md`, section "Bendable caption (F68)".

## What I did
- `src/page_render/bend.rs` (new): stretches the letters between the two lines, and makes the blend image.
- `src/page_render/text.rs`: small changes for caption drawing.
- `src/page_render/ribbon.rs`: shared helpers made visible, so the caption code can use them.
- `src/model.rs`: `TextItem::lines` and `CaptionLines` hold the top and bottom lines.
- `src/project_model.rs`:
  - Loads and saves the lines.
  - Makes a new caption with them.
  - Reads and writes a caption's Smoothness.
  - Writes bendable when it changes.
- `tests/page_render_bent_caption.rs` (new): 4 tests.
- `tests/page_render_text_look.rs`: rows 1130 to 1450 of t2 page 2 are no longer left out of the comparison.

## How the original was run
- Same setup as F46: headless sway, a Wine desktop with Scrapbook MAX! 2.0.7 under Wine 11, and the t2 project.
- Publish as PNG, then compared pixel by pixel with the original's export.
- The dumps are in `context/dumps/f46` (git-ignored).

## Difference from the original
Share of pixels more than 16 of 255 off:

| Project and page | Pixels more than 16 off |
|---|---|
| t1 page 1 | 0.85% |
| t1 page 2 | 0.97% |
| t1 page 3 | 1.11% |
| t2 page 1 | 1.15% |
| t2 page 2 | 0.86% (was 0.60% with the bent captions left out) |
| t2 page 3 | 0.64% |
| t3 page 1 | 1.95% |
| t3 page 2 | 1.11% |
| t4 | 2.40% |

- Only t2 page 2 changed. The other pages are as in F46.
- The bent captions alone:
  - Blend with outline: 1.13% of their area.
  - Picture fill with underline and strikethrough: 1.50% of their area.
- What is left: edge smoothing, and one letter, the "t" after the space in the blend caption, about a pixel off.

## What failed
- Blend was first taken as the share of the plain distances to the lines. That was off by 0.11 on average. It is the share of squared distances to a very rough copy of the lines, with three points per piece.
- The picture fill first started at the box's corner, 8 px off. It starts at the top line's first point.

## Decisions
- The text's smoothness is the top line's, and the bottom line's too unless the file gives that one its own. The dialog has one box for both.
- `StretchTextToFit="0"` and `PreserveXScale="0"` stay in the file but are not drawn.
- The clippy large-enum lint is allowed on `ItemKind`, because a page has few items.

## Not verified
- Lines with four or more points, smoothness other than 1, and lines more than 50 px from straight. These rules come from the original's code. No export was compared.
- The original opening a file whose bent lines openscrap changed.
- Shadows under bent captions.
- Real Windows. All exports are from Wine 11.
- Bending with the mouse does not exist yet. It is F48.
