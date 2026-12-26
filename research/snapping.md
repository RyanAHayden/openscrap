# Resize rules and snapping [seen F36]

Measured on the original 2.0.7 under Wine, on a 2400x2400 px page (12 in, 200 dpi). Positions were read from the saved .sbm after each drag. Most facts come from one or two tries each.

## Resize rules

- Empty photo frame:
  - Corner: keeps the aspect. The larger of the two scales wins. Example: a 600x400 frame dragged +60,0 screen px at 35% gives 772x515; dragged -40,-60 gives 485x323.
  - Side: changes that one side only.
  - Shift flips both: the corner is free, the side keeps the aspect.
  - Shift pressed after the button went down works the same.
- A side that keeps the aspect does not grow about its middle. It keeps the corner opposite it:
  - top keeps the bottom-left corner;
  - right and bottom keep the top-left corner;
  - left keeps the top-right corner.
  - Same in the object's own frame when turned 30 degrees (all four sides measured).
- Caption and journal text: corner and side are free. With Shift, both keep the aspect.
  - Journal text's font height does not change (33.33 stayed).
- Ribbon text and bendable caption (saved RectangleMode="0"):
  - Without Shift there is no box. Only the line or lines with control dots show.
  - A dot drag bends the text.
  - Dragging a bendable caption's bottom line moves that line.
  - Dragging ribbon letters moves the object.
  - With Shift, a box with eight handles appears round the letters. Corners and sides both keep the aspect.
  - Ribbon font height grows by the same scale (66.67 to 95.67).
  - A bendable caption's saved font height stays 100.
- With Shift, the box round a caption is round its letters, not its frame. So a Shift resize of a caption moves its frame by a pixel or so.
- Letting go of Shift mid-resize:
  - Ribbon text goes on keeping its aspect.
  - A photo's corner goes back to keeping its aspect, but at the shape it had at that moment, not the shape at the start.
- Several objects with Shift (everything selected, scale 0.965): all scale by one factor.
  - Journal font height goes 33.33 to 32.17. Ribbon goes 66.67 to 64.34.
  - Captions' font height stays 100.

## Snapping

- Only moving snaps. Resizing does not: a left side dragged to 2.6 px and to -3.4 px from the edge stayed there.
- All four page edges snap, from inside and from outside. In a corner, both axes snap at once.
- Reach is less than 4 screen px, the same at every zoom. Largest gap that snapped and smallest gap that did not:

| Zoom | Largest that snapped | Smallest that did not |
|------|----------------------|-----------------------|
| 35%  | 3.8 px               | 4.19 px               |
| 44%  | 3.56 px              | 4.45 px               |
| 107% | 3.84 px              | 4.16 px               |

- In page px that reach is 10.9, 8.0 and 3.6. So it is not a fixed page distance.
- The object goes exactly onto the edge (0 or 2400). Past the reach, it goes back under the pointer.
- Ctrl pressed during the move stops the snap.
- Alt pressed before the button goes down does not stop it.
- Ctrl must be pressed after the button goes down. Held before, it takes a selected object out of the selection.
- Shift during the move does not stop the snap.
- A turned photo snaps by the upright box round its turned corners.
- Texts snap by their letters, not by their frame or curve. This covers caption, journal text, ribbon text and bendable caption.
- Several selected: the one box round them all snaps, whichever object is dominant. An inner object reaching the edge does not snap.
- No snapping seen to another object's edge (a photo 3 px off a caption's left edge stayed) or to the page's middle.

## openscrap

- Files: `src/editor/snap.rs` (new), `src/editor/geometry.rs`; tests in `tests/editor_resize_rules.rs`.
- Differences from the original:
  - Letting go of Shift mid-resize goes back to the starting shape.
  - With Shift on one ribbon text or caption, the box is round its frame, not its letters.
  - Ribbon text and bendable captions still show the eight handles without Shift. A drag on them moves the object. The control dots are F48.

## Data and tools

- Screenshots and scripts: `context/screenshots/f36/` (git-ignored).
- Wine prefix copy: `context/wine-f36`.
- The window must stay at 4,30 on the screen. Otherwise Wine reads the pointer 30 px off.
- The pointer reads 4 px left and up of what is drawn.
