# T34: side-handle rotate zones under Wine

## What the task asked
- Rescan the side-handle rotate zones under Wine. B7 skipped this, because T21 saw no zone on an upright item.

## What I found
- Done, and fixed.
- The original under Wine has the rotate half disc outside all four side-middle handles, same as Windows, upright and turned. Wine and Windows do not differ. T21's note was a miss.
- Likely cause of T21's miss: for the top side, its probe on the photo would land at about y=112-113, just above the page view's top edge at y=114, where the pointer is always the plain arrow. This is inferred from the screenshot geometry, not from T21's recorded coordinates. T21's right-side probe coordinates were not recorded, so that miss is not explained.
- A second finding: a side's middle handle does not grab 6 px inward. Inside the outline it grabs about 4 px, like the rest of the side band. B7's comparison hid this, because it ignored points near a zone edge and used 2 px steps.
- The fix: `handle_under` in `src/editor/geometry.rs` no longer gives side middles a 6 px reach. The side band (4 px) covers them. `HANDLE_REACH` now applies to corners only.

## How it was measured
- Scrapbook MAX! 2.0.7 under Wine, in a prefix copy at `context/wine-t34`. Headless sway with rootful Xwayland on :64 at 1600x1000. `wine explorer /desktop=sb,1580x980`, with the project passed on the command line.
- Input by python-xlib XTEST. Pointer images read with XFixes, and each one named by a hash of the image.
- Scanned at 1 px steps in a 45x45 px box round each of the four side middles.
  - T21's upright photo (`s-photo`) at 53% zoom: all four sides show the zone.
  - B7's empty frame (1038x519, the `.sbm` files) at 36% zoom, at 0, 10, 30, 45, 90, 120 and 210 degrees. That is 7 angles x 4 sides, 56700 points. B7 did not read 210 degrees.
- Zone size: a half disc about 16 px radius, on the outer side of the outline, covering the outer half of the handle. The sizes were the same at 36% and 53%, so they are still screen px.
- Drag check: at 210 degrees, dragging from the right side zone turns the item about its centre in the original. Before and after picture: `context/screenshots/t34/out/ba.png`.

## Rule against the scan
- With the 6 px inner reach, 758 of 56700 points differ. 63 of them are more than 1.5 px from a boundary.
- With 4 px, 390 points differ. 11 of them are more than 1.5 px from a boundary. They sit in short runs of 1 to 3 points on six scan rows, 7 of them on the upright right side (y=318, 345, 346). That looks like the pointer being read late.

## The fix
- `handle_under` in `src/editor/geometry.rs`: side middles get no 6 px reach. `HANDLE_REACH` is for corners only.
- New test `a_side_handle_grabs_no_deeper_than_its_side_as_in_the_original` in `tests/editor_handles.rs`. It failed on the old code ("0 degrees, side 0, 0 px aside: left Some(Side(0)), right None") and passes now.
- The end of `the_pointer_finds_handles_sides_and_the_rotate_zone_as_in_the_original` asserted the old inner reach on a side. It now checks a corner instead.
- Tests: `editor` (13) and `editor_handles` (18) pass.

## Left as found
- Wine, Xwayland and sway are stopped. The prefix copy `context/wine-t34` is left behind (git-ignored).
- Data and tools (git-ignored): `context/screenshots/t34/out` and `context/screenshots/t34/tools` (`x.py`, `all.sh`, `check.py`, `drag.py`, `sway.conf`).

## Not verified
- Captions, embellishments and text. Only a photo and empty frames were scanned.
- Corner handles' 6 px reach and the corner zones. Not rescanned.
- Very small items, where zones overlap.
- Angles other than the seven above.
- A real mouse. None was used.
- The exact outline pixel.
- Why T21's right-side probes read plain.
- That the 11 far mismatches are late reads. Those rows were not rescanned.
