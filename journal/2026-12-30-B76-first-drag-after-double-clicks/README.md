# B76: The first drag after double-clicks

Result: fixed. The first drag after many double-clicks no longer holds a frame up. Checked off screen and in a real window.

## Cause

- Each Photo Properties preview fills the card's room for pictures. When it is full, the App window took over a new page renderer (`src/editor/render/page_picture.rs`), which held only the preview's 3 pictures.
- Nothing redrew the page, so the first move of the next drag sent all 77 pictures again.
- It is the double-clicks, not the caption. Found by temporarily printing each drawing's pictures and renderer number.

## Fix

- The App window keeps its page renderer until a new one, filled with the page's pictures, is ready (`src/page_render/next_card.rs`).
- The preview's renderer is kept as a spare meanwhile.

## Checks

- Off screen, `the_first_drag_after_double_clicks_is_smooth`: fails on main (before the fix), slowest frame 33.6, 22.1 and 14.3 ms. Passes after it: 3.8, 3.3 and 4.6 ms.
- Real window, longest gap in the first drag: 35.9, 29.6, 37.1 and 29.4 ms before; 18.1, 17.4, 18.5 and 18.9 ms after. A frame is 16.7 ms.
- `a_heavy_page_is_smooth_with_shadows_and_zoomed_in` still passes: 0 of 20 double-clicks held a frame up, slowest 6.9 ms.
- Gate test: `a_preview_without_room_leaves_the_card_the_pictures_of_the_page` in `src/editor/render/preview_frames.rs`. It fails with the old handover and passes with the fix.

## What misled

- Closing with Escape sent by wtype never reached the app. Properties stayed open, nothing was dragged, and the gaps looked fine. The pictures showed it, so those timings were thrown away.

## Not verified

- Other graphics cards, Windows and Mac.
- The 52 ms frame T82 saw once in a drag of a photo (not looked for).
- Memory use while the spare renderer is kept (not measured).
