# Text look: letters, fill, outline, shadow, spacing and curve

Findings from F46. The original is Scrapbook MAX! 2.0.7 under Wine 11. Facts are measured from Publish as PNG exports of
test projects, unless a line says otherwise, and from reading the original's code. Terms are in GLOSSARY.md: Text look,
Caption, Journal text, Ribbon text, Bendable caption, Overlap mode, Picture look, Project file.

## Method

- Test projects t1, t2 and t3: 8 pages in all, 1600 x 1600 px, 200 ppi. A generator made them, the original exported them,
  and the exports were compared pixel by pixel.
- t4 was written by openscrap and opened by the original, then exported the same way.
- t5 measured the outline widths of captions.
- Everything is in `context/dumps/f46` (git-ignored).

## Letters

- Each letter's outline is made at 100 px em, unhinted.
- Advances are rounded up to whole pixels. These are pixels of the 100 px em, not of the page. B15 checked it with "words" at 12 pt: 0.056 of 255 off with rounding up, 0.395 with rounding to nearest, 0.763 with exact advances.
- Kerning comes from the font's kern table, in whole pixels. Then the whole line is scaled to the text's size.
- A font with no bold face: Wine thickens the outline by em / 24.
- A font with no italic face: Wine leans the outline 0.25 to the right.
- Character spacing: (spacing - 1) x a space's advance is added after every letter but the last of a line.
  If the font has no space width, the letter "m" is used instead.
- A gap that is more negative than the letter's advance gives an advance of 0.
- When lines are broken, a negative gap counts as 0.
- If the first letter's ink starts left of 0, the whole line shifts right so the ink starts at 0.

## Journal text

- Line pitch = `LineSpacing` x the height of the text's ink, with "|y" counted in.
- First baseline = the larger of the height of "H" and the font's typographic ascender.
- A line that does not fit whole in the box is dropped.
- With an outline shown, the text moves right and down by 2.5 px per 100 px em. This does not depend on the outline's width.
  - Text of 60 px: 1.5 px.
  - Text of 70 px: 1.75 px.
- Align: 0 left, 0.5 centre, 1 right.

## Underline and strikethrough

- Each is a rectangle. Its position and thickness come from the font's post table (underline) and OS/2 table (strikeout).
- It runs from the line's start to its end.
- On ribbon text it follows the curve.

## Caption

- One line is stretched so its width fills the box. Its height, with "|y" counted in, fills the box's height.
- Outline width = `<Outline Thickness>` x the font's Height in px.
  - This does not depend on the box or on Baseheight.
  - Measured on t5: Thickness 0.1 at heights 50, 100 and 200 gave outlines of 5, 10 and 20 px.
- `<OutlinePipeline ContourWidth>` does not change a caption's drawing.
- Journal text and ribbon text use `ContourWidth` in px. It is 5 when absent.

## Bendable caption (F68)

- The letters are stretched between the top and the bottom line (`Poly1` and `Poly2`). Each line is the smooth curve through its
  points, as ribbon text's is, with its own `Smoothness`.
  - Across: a point keeps its share of the length of both lines. Down: its share of the way from the top line to the bottom one.
  - A letter's straight edges stay straight. The underline and the strikethrough bend with the lines.
- The outline has the same width everywhere: it is drawn round the bent letters, not bent itself.
- Blend: the second colour's part is a² / (a² + b²). a is the distance to the top line, b to the bottom one.
  - The distances go to a very rough copy of each line: per piece of the curve its two ends and one point between them. A piece
    that is more than 50 px from straight is halved first. This part was read in the original's code and fits the export within
    2 of 255 (measured on one caption with three points a line).
  - It holds for every bendable caption, bent or not. A caption that is not bendable blends evenly.
- Image: starts at the top line's first point, turned as the line from its first to its last point. It is not bent.

## Outline

- Centred on the letter's edge, with round joins. Half of it shows outside the letter.
- It is cut out under the letters. A see-through fill shows no outline beneath it.

## Fill

- `FillStyle`: 0 solid, 1 blend, 2 image.
- Blend runs from `ColorOne` at the top to `ColorTwo` at the bottom.
  - Journal text: per line. Blank lines are not counted, so a line after a blank one is wholly in the second colour.
  - Caption: over the whole box.
  - Ribbon text: per letter, from the ascender down to the baseline.
- Image: repeated at its own px size. Only the `Preadjust Matrix` matters. Zoom, PatternScaleX, PatternScaleY and FlipX do nothing.
- The image starts at the box's top-left corner and turns with the box.
  - On ribbon text it starts at the curve's first point, moved up by the text's height, and is level with the page.
- `ColorOne`'s alpha makes an image see-through too.

## Shadow

- The shadow is the silhouette of the letters and their outline. The outline counts by its own alpha.
- Under see-through letters the shadow is solid.
- Every part of it takes `ColorOne`'s alpha. Alpha 0 means no shadow.

## Ribbon text

- `Smoothness`: the curve is AGG's smooth polygon.
- `Closed="1"` joins the last point to the first.
- Letters start at the path's start. Each is centred on its middle and leans along the line between where its two ends would be.
- Letters that do not fit are dropped.
- `DistBelowPath` is the baseline's distance below the curve, in px. -3 means 3 px above.
  - It does not grow when the text is resized. Seen in F35's saved files.
- `PreventOverlapping` with `OverlapMode` 0 to 3 (0 neighbours, 1 word, 2 word and the one before, 3 all):
  - A letter slides on in steps of 1/8 of the font height until it is clear of the others.
  - Then it slides back in halved steps, down to 0.5 px.
  - The overlap test runs in three stages: inner circles, then outer circles, then convex hulls of the outline's raw points,
    control points included.
  - A space counts as a square of its advance.

## Results

Share of pixels more than 16 of 255 off, per page. Lower is closer.

| Project and page | Pixels more than 16 off |
|---|---|
| t1 page 1 | 0.85% |
| t1 page 2 | 0.97% |
| t1 page 3 | 1.11% |
| t2 page 1 | 1.15% |
| t2 page 2 | 0.86% (the area of the bent captions alone: 1.13% with a blend, 1.50% with a picture) |
| t2 page 3 | 0.64% |
| t3 page 1 | 1.95% |
| t3 page 2 | 1.11% |
| t4 | 2.40% |

## Known differences

- Kerning of "ps", "pa" and "pf": the original asks Windows for kerning through an ANSI call. Greek pairs such as
  pi and sigma then turn into "ps" and shift letters by 1 px of 100. That depends on the font and the code page. Not copied.
- Shadows of very wide outlines are cut off at the edges in the original. Ours are whole.
- A letter at a sharp corner of the curve can land on the other side.
- `StretchTextToFit="0"` and `PreserveXScale="0"` on a caption are kept but not drawn. The original writes 1 for both.
- A bendable caption's two lines share one smoothness in openscrap, the top line's, as the dialog has one box for it.

## Not verified

- Real Windows. All runs were under Wine 11.
- Bendable captions with four or more points a line, a smoothness other than 1, or lines more than 50 px from straight:
  the rules come from the code, no export was compared.
- Which kerning other fonts get through the ANSI call.
