# T3: Page geometry check

- Checks what F1 skipped: units (inches), origin and rotation direction of the page model, against the
  original's save files.
- No saved project with items existed, so the check used the shipped template `Crafty Charm.sm2t` (a zip)
  from the install under Wine. Its `_sbm_template.sbm` is the same XML a `.sbm` project uses.
- Compared against the page thumbnails in the zip (`_pgImage_0.jpg`, 136x136, scaled up to look at).
- Findings, in `research/page-geometry.md`:
  - Pages are 2400x2400 px, which is 12x12 in at 200 dpi (`PageSizeData`). Item positions are in page pixels,
    so inches are pixels / Resolution.
  - Origin is top-left, y goes down. Photo well `Photo1` at (1269,92)-(2307,1130) shows top-right in the
    thumbnail.
  - No angle is stored. Each item saves 4 corner points, starting at the unrotated top-left and going clockwise.
    The first edge is the width (safety pin image 200x82, aspect 2.439).
  - The first edge's angle is clockwise rotation on screen. `Embellishment9` at +90 shows the pin with its clasp
    at the bottom. `Photo7` at -59.5 shows the clasp up-right (counter-clockwise, same as 300.5 clockwise).
  - The background is a separate `<Background>` element, not the bottom object. This matches `Page::background`.
- Result: F1's choices hold (inches, top-left origin, degrees clockwise about the centre). Inches are kept.
- Code:
  - `src/model.rs`: added `Placement::from_corners(corners, dpi)`, which turns the original's four corner points
    into a `Placement`. The module doc now points to `research/page-geometry.md`.
  - `tests/model.rs`: 3 new tests, with corner points copied from the template (unrotated photo well, 90 degree
    pin, -59.5 degree pin).
- `cargo test --test model`: 16 pass.
- The "My Scrapbook" project saved by R1 is empty, so it had no items to check.

## Not verified

- A project saved by the running app was not read, only the shipped template. Same program and root element,
  but a fresh save might differ.
- Running the app under Wine to place and rotate items was not done, to keep this check small.
- Flipped items (FlipX/FlipY): none in the template, so whether flips change the corner order is unknown.
- Page sizes other than 12x12 at 200 dpi, and the unit codes (HeightWidthUnit=1, ResolutionUnit=0) meaning inches
  and pixels per inch: only one value seen.
- The thumbnails are 136 px, so the rotation direction rests on where the pin's gold clasp sits in a few pixels.
  Both pins agree.
