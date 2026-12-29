# B45: objects off the page are drawn on the stage, and can be scrolled to

Asked: an object dragged over the page's edge was cut off there. Only its outline and handles showed on the grey stage.

Task says "still broken after F33".

## Why F33's check missed it

- F33 was groups, locks and pins.
- tests/editor_groups.rs checks their rules on the page's data. It draws no pixels and puts nothing off the page.
- So it could not see this.
- No earlier test looked at the stage with an object on it.

## Shown first

- New tests in tests/editor_off_page.rs were run against main's src, before the fix. All 4 fail.
  - Half-left object: "half-left: at 163, 243 left: [220, 220, 220] right: [200, 30, 30]". The stage grey shows where the paper should be.
  - Turned and shadow object: "220 from what the stage should show".
  - Scroll test: no scroll bar. Got [], expected ["Horizontal scroll bar"].
  - Zoom test: fails too.

## Cause

- src/editor/render/screen.rs made a picture of only the page's own rectangle.
- Scrolling knew only the page's size.
- So an object past the edge had nothing to draw on, and the view could not reach it.

## Change

- The picture now covers the whole stage in view.
  - Stage colour below.
  - The page on it.
  - Objects over all of it.
- The scroll range takes in the box round the objects.
- The page does not move when a bar appears.
- The scroll range stays put during a drag.
- A zoom keeps the point under the pointer, also with an object far off.
- page_on_screen still gives only the page's part.
- Exports, prints and thumbnails use another path. Unchanged.

## After the change

- The same 4 tests pass.

## Tried and failed

- The test first compared the whole window. The test harness leaves an 8 px rim, so the test now compares the stage only.
- One graphics state per window is needed. Two would not do.

## Decisions

- Fit All still fits the page only, not objects off it.
- A scroll bar shows if an object is out of view. This also holds in a scrapbook opened with one.
- In Fit All a bar never covers the page. At a zoom that was picked it can cover a strip of it, which can be scrolled to.
- Choosing Fit All centres the page again.

## Drag speed

`cargo test --release --test speed dragging -- --ignored --nocapture`, 60 objects in a 3840 x 2160 view, load about 17. Measured before the Fit All change below, which does not touch drawing.

- One object: slowest frame 8.0 ms, middle 3.1 (main 7.5 and 3.3).
- Ten objects: slowest 4.7 ms, middle 2.8 (main 6.5 and 3.1).

## Spec review found

- In Fit All a scroll bar for an object off the page could cover a strip of the page. Fixed: the page is then fitted a little smaller, and stays in the middle.
- No check drew a turned object with a shadow during a drag. Added.
- Left as it is: once a far object is dropped back on the page there is nothing left to scroll to, so the page goes back to the middle of the stage, and the object with it.
- Left as it is: the scroll range goes by the objects' frames, not their shadows.

## Not verified

- By hand in the App window on a real screen. The checks draw the same editor through egui_kittest on this machine's graphics card.
- Speed of a drag that starts with objects already off the page: the speed page has all of its objects on it.
