# Page geometry in the original's save files: units, origin, rotation

Checked on the template `Crafty Charm.sm2t` shipped in the install (a zip; its `_sbm_template.sbm` is the same
XML a saved `.sbm` project uses), and against the page thumbnails in the same zip (`_pgImage_N.jpg`, 136 x 136).
The whole `.sbm` format is R7's job (`research/file-formats.md`); this note is only what the page model needs.

## Units

- A `<Page>` carries `Width="2400" Height="2400"` in **pixels**, and a `<PageSizeData>` with `Width`/`Height`
  `12.000000`, `Resolution` `200.000000`, `HeightWidthUnit` 1, `ResolutionUnit` 0. So the page is 12 x 12 inches
  at 200 pixels per inch, and the unit codes most likely mean 1 = inches, 0 = pixels per inch (not checked for
  other values: every page in the shipped templates is the same).
- Item positions are in those page pixels (floats, e.g. `x="73.84039900249411"`).
- openscrap keeps inches (`f64`); converting is `pixels / Resolution`. `Placement::from_corners` takes the dpi.
- Since F43, unit code 2 (centimeters) and resolution unit 1 (Pixels/centimeter) are handled too, both read and
  written. See `research/project-format.md` (Units).

## Origin

- (0, 0) is the page's **top-left**, y grows **downwards**. Checked: page 1's empty photo well `Photo1` has
  corners from (1269, 92) to (2307, 1130), and the thumbnail shows that well ("Double-click to select a photo")
  in the top-right quarter.

## Rotation

- The file stores **no angle**. Each item has `<InteractiveRectangle><Points>` with four `<Point x= y=>`: the
  corners, starting at the item's unrotated top-left and going round clockwise (top-right, bottom-right,
  bottom-left), after rotation about the centre.
- The first edge (point 0 to point 1) is the item's width, the second its height: the safety pin
  `Crafty Charm 016.png` is 200 x 82 (`SourceWidth`/`SourceHeight`) and its first edge is 2.44 times its second
  (`RectangleSettings AspectRatio="2.439…"`).
- The angle of the first edge, `atan2(dy, dx)` with y down, is the rotation **clockwise on screen**. Checked on
  two copies of that pin on page 1:
  - `Embellishment9`: first edge points straight down (+90°). In the thumbnail the pin is upright on the right
    edge with its clasp (the image's right end) at the bottom: turned 90° clockwise.
  - `Photo7`: first edge at -59.5°. In the thumbnail the pin by the journal oval has its clasp up and to the
    right: turned 59.5° counter-clockwise, i.e. 300.5° clockwise.
- So the F1 model's choice (degrees clockwise about the centre, top-left corner of the unrotated box) maps
  straight across. The image's own matrices (`Preadjust`, `CropTransform`) stayed identity on every item seen;
  they look like crop and pan inside the box, not page placement (not checked).

## Background

- The background is its own element, `<Background Color="ffffffff" ShowImage="1" TileImage="0"
  ImageFile="AutoPlay\Images\…jpg" ImageAlpha="255"/>`, not the bottom `<Object>`. That matches the model's
  separate `Page::background`. The model has the tile flag now (F42), and the color, the transparency and a picture
  that can be turned off (F43).

## Not checked

- A project saved from the running app (only the shipped template was read): the template comes from the same
  program and uses the same root `<DocumentData>`, but a fresh save could differ.
- Flipped items (`FlipX`/`FlipY` = 1): none in the template, so whether a flip changes the corner order is open.
- Page sizes other than 12 x 12 at 200 dpi. Unit codes 2 and resolution unit 1 are handled since F43 (see Units and
  `research/project-format.md`); other codes are not.
