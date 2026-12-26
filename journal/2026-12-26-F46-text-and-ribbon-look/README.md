# F46: text draws its fill, outline, shadow, style, spacing and curve as the original does

The task gave text the rest of its look. The page now draws a text's fill, outline, shadow, bold and italic, underline and strikethrough, alignment, character spacing, and the ribbon's curve and overlap settings. The project file reads and writes them. Checked against the original's exports, the pages match closely. The rules are in `research/text-look.md`.

## What I did
- `src/model.rs`: a new `TextStyle` holds the look, and `TextItem.style` keeps it. `OverlapMode` is new.
- `src/project_model.rs`: reads the look from the Project file, and writes it back, for old and new text items.
- `src/page_render/glyphs.rs` (new): each letter's outline at 100 px em, unhinted, with rounded advances, kerning from the font's kern table, and bold and italic made as Wine makes them.
- `src/page_render/text.rs`: lays out journal text, captions and ribbon text as units, draws fills and outlines, and draws underline and strikethrough.
- `src/page_render/ribbon.rs`: the curve (AGG's smooth polygon, with `Closed`), letters along it, and overlap modes 0 to 3.
- `src/page_render/shadow.rs`: text shadows, taken from the letters and their outline, in ColorOne's alpha.
- `src/page_render/ink.rs`: 67 lines removed.
- `src/page_render.rs`: calls the new drawing code.
- `tests/page_render_text_look.rs` (new): 14 tests.
- `tests/editor_align.rs`: a same-width allowance for ribbon's fixed distance.

## How the original was run
- Headless sway with Xwayland, and a Wine desktop with Scrapbook MAX! 2.0.7 under Wine 11. Driven with xdotool.
- A generator made the test projects t1 to t3. They are 8 pages in all, 1600 x 1600 px, 200 ppi.
- Publish as PNG exported each page. The exports were compared pixel by pixel.
- t4 was written by openscrap and opened by the original.
- t5 measured caption outline sizes.
- The dumps are in `context/dumps/f46` (git-ignored).

## Difference from the original
Share of pixels more than 16 of 255 off:

| Project and page | Pixels more than 16 off |
|---|---|
| t1 page 1 | 0.85% |
| t1 page 2 | 0.97% |
| t1 page 3 | 1.11% |
| t2 page 1 | 1.15% |
| t2 page 2 | 0.60% (rows 1130 to 1450 left out: the two bent captions) |
| t2 page 3 | 0.64% |
| t3 page 1 | 1.95% |
| t3 page 2 | 1.11% |
| t4 | 2.40% |

- The bent captions on t2 page 2 are drawn straight, so they are left out of that count. They are F68.

## What failed
- The outline's inset was first taken as half the outline's width. The original moves journal text by 2.5 px per 100 px em, whatever the outline's width.
- Ribbon smoothness was first taken at half its value.
- The overlap hulls were first made from flattened curves. They are now made from the outline's raw points, control points included.
- A caption's outline was first taken as Thickness x 100. It is Thickness x the font's Height in px.
- An export did not overwrite the old file, so one comparison ran on the old picture. It was exported again.
- The review found three faults, now fixed and tested: a word too long for its line vanished when a space came before it; a line through a PostScript font's letters cut holes in them; Save As did not copy a text's fill picture.

## Not verified
- How the original draws those first two cases: ours are the sensible reading, not measured.
- Real Windows. All runs were under Wine 11.
- Which kerning other fonts get through the ANSI call.
- The image fill's tilt on a turned ribbon was read from the code, not exported.
- The dialogs that set these looks do not exist yet.
- The original re-saving our file was not checked. Only opening and exporting it was.
- A letter's position at sharp corners of the curve.
- Speed with many long shadowed ribbons: not measured.
- Bent captions are not drawn.
