# Resize rules and snapping [seen F36 on Wine, T38 on Windows]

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

## Same drags on Windows [seen T38]

- Original 2.0.7 on Windows Server 2025, in the windows-vm container (1280x800 screen).
- F36's test page was made again with its script. Page zoom 25% (0.2531 screen px per page px).
- Each drag was saved, the Project file read, then undone.
- Every rule F36 found under Wine came out the same. Lines marked (new) were not tried under Wine.

Resize (600x400 photo at 300,300):
- Corner +60,0 screen px: 837x558. With Shift: 837x400.
- Right side +40: 758x400. With Shift: 758x505.
- Sides upright, and sides and a corner of a photo turned 30 degrees: all follow the rules, including which corner stays.
- Shift pressed after the button: same.
- Shift let go halfway through a corner: keeps the shape of that moment (837x479).

Captions and journal text:
- The corner and all four sides are free. With Shift they keep the aspect.
- Journal text's font height stays 33.33.
- With Shift, a caption's side keeps the opposite corner, as a photo's does: right and bottom keep top-left; top keeps bottom-left; left keeps top-right. Journal text's top, left, right and bottom do the same.
- Shift let go halfway (new):
  - A caption whose resize started with Shift held goes on keeping its aspect (corner and right side).
  - With Shift pressed only after the button, the caption is free again when Shift is let go.
  - Journal text's corner is free again. Its right side keeps the height it had at that moment (200 became 223).

Ribbon text and bendable caption:
- Same picture as Wine. Without Shift, only the line or lines with control dots show. With Shift, eight handles show round the letters.
- With Shift, the corner and all four sides keep the aspect.
- Ribbon font height goes 66.67 to 90.8. Bendable caption's font height stays 100.
- Letting go of Shift keeps the aspect for both. (Bendable caption: new.)
- A dot drag bends the text. Dragging a bendable caption's bottom line moves that line. Dragging ribbon letters moves the object.
- A bendable caption with a bent line (new): the Shift box is round the bent letters, and a move snaps by them (line start at -2.64).

All selected, with Shift:
- One factor (0.966): journal text 32.21, ribbon text 64.43, captions stay 100.

Snapping:
- All four edges snap, inside and outside. In a corner, both axes snap.
- Ctrl pressed after the button stops it. Ctrl held before the button deselects the object and nothing moves.
- Alt, held before the button or pressed after it (new), and Shift during the move, do not stop it.
- A turned photo snaps by its upright box.
- Caption, journal text, ribbon text and bendable caption snap by their letters, not their frame or curve. Caption frame ends at -7.38, journal text at -156.56, bendable caption at -2.65. Ribbon text's curve starts at 21.6 when its letters are on the edge.
- Several selected: one box round them all snaps. An inner photo does not snap.
- A move kept sideways by Shift does not snap up or down (new): a photo 3 px from the top edge stayed there.
- Resizing does not snap: a left side stayed at 11.6 and at -8.15.
- No snap at another object's edge or at the page's middle.

Reach, from the largest gap that snapped to the smallest that did not:
- 25%: 3.95 / 4.05 px
- 28%: 3.72 / 4.28 px
- 50%: 3.65 / 4.35 px
- 99%: 3.68 / 4.32 px
- The 3.95 was measured inside the page's edge and the 4.05 outside it. If the reach is the same on both sides, it is between the two. This narrows F36's 3.84 / 4.16. openscrap's 4 px (a gap under 4 snaps) fits all of them.

Traps for later runs:
- A side's exact middle is a Rotate zone on its outer half. Grab 1-2 px inside it.
- A grab within 6 px of a corner gets the corner handle. A caption is only 24 px high at 25%.
- A ribbon text is grabbed on solid ink only.
- Ctrl+A stays selected through later clicks, so start the app again after it.
- Click the page before Ctrl+wheel.

Driver: `journal/2026-12-26-T38-resize-snapping-on-windows/drv.py`. It runs in the VM's console session, started by a scheduled task. The container is on the user's desktop machine (`agent-runner hosts` names it), reached by ssh; it is often stopped.

## Snapping to objects and middles

These are openscrap's own rules (F106a, asked by the person on 2026-12-30). They go further than the original. The measurements above stay as history.

- The moved object has six lines: left, middle, right; top, middle, bottom.
- Any of its three across lines snaps to any of the three across lines of a target. The same goes for the three down lines. So left can meet right, and objects can sit side by side.
- Targets:
  - the page's edges and middle;
  - every other object on the page;
  - pinned and locked objects;
  - objects lying off the page on the stage.
- A group is one target, by the box round it. What is in it is not a target.
- The nearest line wins, each direction by itself. If two are equally near, the page's line wins first, then the lower object.
- Reach: a gap under 8 screen points, the same at every zoom (`SNAP_REACH`; it was 4, as the original).
- Several moved objects, or a group, count as one upright box round them all. The moved ones are not targets.
- Boxes are measured as Align does: a turned object by the upright box round its corners, a text by its letters.
- Past the reach, the object is back under the pointer.
- Ctrl held stops snapping, from the next pointer move on.
- The switch `Editor::snap` is on at first. Off stops snapping too. F106b puts it in the app.
- A direction that Shift keeps still does not snap, and a snap it already has stays. Ctrl and the switch end that one too.
- Turning does not snap. Resizing does since F106c, see "Snapping while resizing" below.
- Guide lines (`Editor::snap_guides`):
  - A line one screen point wide, in magenta (`SNAP_GUIDE`).
  - One for each line of the moved box that lies on a target's line, in a direction that snaps. So three when the object is exactly as wide as the target.
  - Each runs along the moved box and all targets on that line.
  - Shown only while the button is held.
  - The window draws them over the page. They are never part of the page, so never in an export.
- Speed: the lines are measured once, when the drag starts, so a page with many objects stays quick. With 61 objects (20 captions), the drag's first frame took 0.25 ms and later ones 0.03 ms. That is the same as without snapping (test build, no graphics card drawing).
- Decided here, not in the ask: any-to-any lines; pinned, locked and off-page targets; the guide's colour and length.

## Snapping while resizing

These are openscrap's own rules (F106c). The original does not snap a resize.

- The dragged edge, or the two edges of the dragged corner, snap.
- The object's middle and the edges that stay do not snap.
- Edges that only grow along do not snap: a side dragged with the shape kept.
- Same targets, reach (a gap under 8 screen points, `SNAP_REACH`), guide lines, Ctrl and switch (`Editor::snap`) as a move.
- The gap is measured from where the pointer alone would put the edge.
- A free side or corner: each direction by itself, nearest line.
- Kept shape (a photo's corner, a side with Shift, a group, several objects): the nearest line of both directions sets the size. The other edge follows from the shape.
  - Equally near: the across line wins.
  - In a long thin object the long side can so move more than 8 points. That is accepted.
- A line that would make the object smaller than the smallest a resize allows is not snapped to.
- A line that is past the edge that stays is not snapped to.
- When the shape is kept, a side shorter than `MIN_SIDE` at the start (flat ribbon text) does not snap: it would scale wildly.
- A turned object does not snap, not even at 90 degrees.
- Several objects snap by the upright box round them, or, when the handles are on the dominant object, by its frame. This holds even when one of them is turned.
- Texts snap by the frame the handles are on, not by their letters as in a move. That edge is the one dragged.
- As targets, texts still count by their letters.
- Ctrl and the switch take effect at once, also with the pointer still.
- Back exactly where the drag started, the object is as it was, with no guide line.
- Letting go of Shift mid-resize goes on from the snapped shape.
- Guide lines: one for each dragged edge that lies on a target's line. Each runs along the resized box and all targets on that line.
- Decided here, not in the ask: text by its frame; several objects snapping too; ties; the smallest-size rule.

## openscrap

- Files: `src/editor/snap.rs`, `src/editor/geometry.rs`; tests in `tests/editor_resize_rules.rs`, `tests/editor_snapping.rs` and `tests/editor_resize_snapping.rs`.
- Letting go of Shift mid-resize (B16a, B16b):
  - A caption whose resize started with Shift keeps its aspect, as in the original.
  - A photo's corner keeps the aspect it had at that moment, and journal text's right side the height it had then, as in the original.
  - Decided, not measured: the other sides of journal text, and a photo's sides, do the same. So do embellishments and papers. A caption's side, with Shift pressed only after the button, goes back to the height at the start.
- Differences from the original:
  - Snap reach and snap targets differ from the original. See "Snapping to objects and middles" above.
  - With Shift on one ribbon text or caption, the box is round its frame, not its letters.
  - Was a difference until F48: ribbon text and bendable captions showed the eight handles without Shift. They now show control dots, as in the original (see research/bending.md). A drag on a dot bends the text.

## Data and tools

- Screenshots and scripts: `context/screenshots/f36/` (git-ignored).
- Wine prefix copy: `context/wine-f36`.
- The window must stay at 4,30 on the screen. Otherwise Wine reads the pointer 30 px off.
- The pointer reads 4 px left and up of what is drawn.
