# Bending text on the page (F48)

Ribbon text and bendable captions bend on the page, with control dots. Each rule is marked as from the notes or as openscrap's own decision.

## From the notes

- Ribbon text is drawn along the smooth curve through its control points (`research/ribbon-text.md`).
- A bendable caption has a top and a bottom line, each with three points: start, middle and end (`research/project-format.md`).
- Bendable is in the object's right-click menu only for text (`research/project-format.md`, `research/right-click-menus.md`).
- Ticking Bendable gives each line three points. Unticking and ticking again in the same window brings back the bends (`research/text-properties.md`).
- One selected ribbon text or bendable caption, without Shift: only its line or lines with control dots show. With Shift: the box and eight handles show round the letters (`research/snapping.md`).
- A drag on a dot bends the text. Dragging a bendable caption's bottom line moves that line. Dragging ribbon letters moves the object (`research/snapping.md`).

## Openscrap's own decisions

Showing dots:
- With several objects selected there are no dots. The notes do not say this; it is openscrap's choice.
- A pinned or locked text shows no dots.
- Dots have a radius of 5 screen points and are filled with the selected outline's colour, with a white ring of 1.5. Chosen, not measured.
- Grab reach is 9 points, an 18 point target. Resize handles are 4.5 / 6 points. A dot leaves a 7 point ring of the 16 point rotate zone outside the end dots. Chosen, not measured.
- The nearest dot in reach wins.
- The dots keep the same size on screen at every zoom.
- Pointer: an open hand over a dot or a caption line, and a closed hand while dragging.

Dragging a dot:
- Dragging a dot bends the text. The change is one Undo step. Dragging back to the start leaves no change.
- Ribbon text's frame is the box round its control points, turned as the line from first to last.
- For a caption, an end dot of a line also moves the frame, which goes by the ends of the two lines. A middle dot leaves the frame.
- A connected ribbon curve whose first point is there again at its end has both under one dot: they move together.
- Letter size does not change when bending.
- No snapping to the page edge while bending.

Dragging a caption's line:
- Within 4 points of a caption's top or bottom line, between its dots, dragging moves that whole line. On a very low caption the reach is a quarter of its height.
- The bottom line doing this is in the notes. The top line doing the same is openscrap's decision.

Adding a dot:
- Right-clicking within 4 points of the line adds a dot at the nearest place on it. No menu opens. It is one Undo step.
- The text must be selected first. Right-clicking a dot or the words opens the menu as before.
- The curve changes shape a little near a new dot, because the line runs smoothly through its points.
- A dot cannot be removed except by Undo.

Clicks:
- Bent text is selected where its letters stand outside its frame: between a caption's bent lines, and above a ribbon's curve by one letter height. A bent flat ribbon has a frame with no height, so this is needed.
- A click on a shown dot or line keeps the selection.

Bendable in the right-click menu:
- Ticked while the text is bendable.
- Ticking or unticking switches the dominant caption, and gives the other selected captions the same. Locked ones are left alone.
- Straightening forgets the bends. Undo brings them back.
- Ribbon text always bends, so Bendable is ticked and greyed.
- Journal text: Bendable is greyed.

Resizing bent text:
- Text bent almost flat (a side under 0.05 inch) scales by its other side, so it does not jump in size.

## Code

- `src/editor/bend.rs`: the lines and dots (`bends`, `bent`, `caption_frame`), dot drawing and grabbing (`control_dots`, `control_dot_at`, `bend_grab`), adding a dot (`add_control_dot`), and Bendable (`switch_bendable`, `is_bendable`, `can_switch_bendable`).
- `src/editor/input.rs`, `src/editor/selection.rs`, `src/editor/right_click.rs`: the drag, the selection and the right-click.
- `src/editor/geometry.rs`: `resized`, for text bent almost flat.
- `src/editor.rs`: the editor's state.
- `src/app/object.rs`, `src/app/context_menus.rs`: the Bendable command and its menu row.
- `src/page_render.rs`, `src/page_render/ribbon.rs`: `nearest_on_ribbon`, for the place of a new dot.

## Tests

- `tests/editor_bend.rs`: 14 tests. They drag and add dots, undo both, and save and reopen.
- `tests/editor_resize_rules.rs` and `tests/app_context_menus.rs`: changed, because corners now have dots.

## Not measured

- Dot size, reach and look were chosen. They were not compared with the original.
- The top line moving when dragged was not measured in the original.
