# F93: faded shapes

openscrap now ships a fifth photo-shape set, Faded: 24 grey masks that fade a photo's edges, with their icon, in `assets/Gallery/Images/Shapes/Faded`. About 1.1 MB. No photo or other art went in.

## What

- 5th set, Faded: 24 shapes, with its icon `_sbmax.jpg`. With the other four sets, 98 shapes in all.
- Names:
  - Fade All Light, Fade All Light Tall, Fade All Medium, Fade All Medium Tall, Fade All Wide, Fade All Wide Tall.
  - Fade Bottom, Fade Brushed, Fade Corner Bottom Left, Fade Corner Bottom Right, Fade Corner Top Left, Fade Corner Top Right.
  - Fade Left, Fade Misty, Fade Right, Fade Sides, Fade Speckled, Fade Top, Fade Top And Bottom.
  - Soft Circle, Soft Heart, Soft Oval Tall, Soft Rounded Rectangle, Soft Square.
- Generator: `src/builtin_content/faded.rs`, a child module of `shapes.rs`.
- Each shape is worked out pixel by pixel by a formula, except Soft Heart, which is a blurred path.
- `tests/builtin_shapes.rs` now covers the set:
  - The set is listed, and each shape is in the gallery.
  - The set has an icon.
  - The files match what the generator draws.
  - Each shape cuts a red photo on a page, rendered by the page renderer.
- New test `every_smooth_fade_goes_from_white_to_black_in_many_small_steps`:
  - For the 21 smooth shapes, no two neighbouring pixels inside the border differ by more than 5 of 255.
  - From the middle out to each fading side, the greys only get darker, from 254 or more to 2 or less, through at least 90 different greys.
  - Sides that should not fade stay white.
  - For the corner shapes, only the named corner is black.

## Decisions

- Names as listed above.
- All four corners get a shape, not one. As far as this task looked, a shape cannot be turned separately from the photo.
- `assets/LICENSES.md`, which the task names, covers papers only and points to separate files. So the set is listed in `LICENSES-shapes.md`.
- The generator has its own file, `faded.rs`.
- Soft Rectangle and Soft Oval stay in Frames, because scrapbooks use them.

## Tried and changed

- The first Misty and Brushed had a narrow, hard edge and looked like a blob. Their noise was spread out, and their fades were made longer.
- The review found that Misty cut away too much of the photo, so its fade was made shorter.
- The first contact sheet showed only the masks, as white. The ImageMagick command had replaced the photo with the mask. It was made again.

## Looked at

- Each shape over a real photo: a jet over a desert, a wallpaper of this machine. It is not kept in git. The composites were put together with ImageMagick on white, about 440 px wide.
- Fade All Light, Fade All Light Tall: a thin soft rim. Nearly all of the photo shows.
- Fade All Medium, Fade All Medium Tall: a clear vignette with softly rounded corners.
- Fade All Wide, Fade All Wide Tall: only the middle is in full. The rest melts away.
- Fade Left, Fade Right, Fade Top, Fade Bottom: that side melts to white by the middle. The other three sides are crisp.
- Fade Sides, Fade Top And Bottom: both opposite sides melt, with a full band between them.
- Fade Corner shapes: a quarter-oval fade from the named corner, reaching 80% of the way across and down, faint at its end. The other three corners are untouched.
- Soft Circle, Soft Oval Tall: an even, round fade.
- Soft Square: a soft rim with slightly rounded corners.
- Soft Rounded Rectangle: the fade follows the round corners evenly.
- Soft Heart: clearly a heart. The notch and the tip are soft.
- Fade Misty: uneven, cloudy wisps all round.
- Fade Brushed: ragged horizontal bristle streaks at left and right, and some loose strokes above and below.
- Fade Speckled: a spatter of small flecks, thinning outward.
- No bands were seen in any of the smooth shapes.
- The icon (Soft Circle, Fade Right, Fade Misty, Soft Heart, in colour) reads well at 4x.

## Not verified

- The look was judged on ImageMagick composites, not in the app's Custom shape window.
- The page renderer was run with a plain red photo only.
- Not printed.
- Not run on Windows or macOS.
