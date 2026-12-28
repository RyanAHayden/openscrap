# Picture effects: how the original stores and runs them

Scrapbook MAX! 2.0.7.0 on Windows, seen live on 2026-12-26, unless a line says otherwise.
The code is in `src/effects.rs`, `src/effects/basic.rs` and `src/effects/more.rs`. The tests are in `tests/effects_basic.rs` and `tests/effects_more.rs`.

## 1. How a project stores an effect

- Image Effects window, and these menu items: Remove Scratches, Blur, Sharpen, Crackle, Emboss, Gauze, Mosaic, Oil Painting, Solarize, Watercolor.
  - Each one writes a NEW picture file, `<name>_N.png`, into the project's `Resources\AutoPlay\Images`. N is the first free number.
  - The file is written when OK is pressed, before any save of the project.
  - It is an 8-bit RGB PNG, or RGBA when the picture has see-through parts. Its size is the same as the original.
  - The original file stays.
  - On save, the `<Image File="AutoPlay\Images\opaque_11.png" ...>` attribute points at the new file.
  - Nothing about the effect or its settings is stored.
  - Ctrl+Z restores the old reference.
  - The numbers keep counting after an undo.
  - An effect on `opaque_14.png` gives `opaque_14_1.png`.
- Grayscale and Sepia in the window bake a file too, like the others.
- Grayscale and Sepia in the menu make no file. They set `<AdjustColor>` instead (see [project-format.md](project-format.md)):
  - Grayscale: `Enabled="1" Hue="0" RelativeHue="1" Saturation="0" RelativeSaturation="0" Lightness="0"`
  - Sepia: `Enabled="1" Hue="0.1027777777777778" RelativeHue="0" Saturation="0.25" RelativeSaturation="0" Lightness="-0.1"`
  - A later baked effect (Mosaic) kept the AdjustColor beside the new file.
  - So Grayscale and Sepia in the window (baked) and in the menu (a setting) are different things.
- Flips are `ImageTransforms`. The Eraser is a mask file. See [project-format.md](project-format.md).

## 2. Window behaviour

- The window remembers each effect's settings from the last use, even after a restart.
- The Default button brings the defaults back.
- Menu items use the defaults, not the remembered settings, with one exception: Blur uses its own fixed setting.
  - Filter size 21. Size 20 gives the same picture, so which one the menu uses is not known.
  - Intensity 75 %. Found by trying all sizes and intensities against the menu's result. Only this one matched.
- Oil Painting and Watercolor refuse see-through pictures, in the window and from the menu.
  - Message: "This effect cannot be applied to images containing transparency."
  - In the window, the message replaces the settings and Apply is greyed.
  - From the menu, it is a message box titled "Scrapbook MAX!".
- The other 29 effects accept see-through pictures. Apply is enabled for all of them, checked by stepping through the list.
- Not checked: what counts as see-through, such as an alpha channel or a pixel that is not opaque.

## 3. Settings

Defaults and limits of the 14 effects of this task. Default values were checked with the Default button.

| Effect | Setting | Default | Range |
| --- | --- | --- | --- |
| Blur | Filter size | 8 | 1-200 |
| Blur | Intensity | 57 % | 1-100 |
| Brightness/Contrast | Brightness | 0 | -100 to 100 |
| Brightness/Contrast | Contrast | 0 | -100 to 100 |
| Crackle | Depth | 50 | 0-100 |
| Crackle | Mode | 2 | 0-4 |
| Emboss | Light angle | 45 degrees | -180 to 180 |
| Emboss | Light height | 35 degrees | 0 to 180 |
| Emboss | Depth | 7 | 1-500 |
| Gauze | Blur | 50 % | 0-100 |
| Gauze | Sharpen | 60 % | 0-100 |
| Gauze | Clarity | 50 % | 0-100 |
| Gauze | Mode | Full Color | list: Desaturated, High Contrast, Full Color, Max, Min |
| Grayscale | none | | |
| Solarize | none | | |
| Mosaic | Square size | 15 | 1-50 |
| Oil Painting | Brush size | 5 | 1-500 (above 10 works as 10) |
| Oil Painting | Density | 128 | 0-255 |
| Oil Painting | Blend edges | ticked | |
| Remove Scratches | Filter size | 7 | 2-100 |
| Remove Scratches | Detail | 50 | 0-255 |
| Remove Scratches | Blend | 100 % | 0-100 |
| Sepia | Colour | RGB 192,128,0 | |
| Sharpen | Filter size | 3 | 1-10 |
| Sharpen | Intensity | 20 % | 1-100 |
| Tint | Slider | 0 | -180 (Red) to 180 (Green) |
| Watercolor | Blur | 50 % | 1-100 |
| Watercolor | Increase contrast | off | |
| Watercolor | Lighten image | off | |

- Oil Painting's Blend edges default is ticked. An earlier note in `research/ui-inventory.md` said unticked. That was a remembered or first-run state.

Other 17 effects, in `src/effects/more.rs`. The values are the code's. Each one was run through the original and compared (section 5).

| Effect | Settings (default, range) |
| --- | --- |
| Edge Detector | Detail 3 (0-10), Low 50 (1-100), High 80 (1-100) |
| Elliptical | X and Y radius 100 (1-1000), offsets 0 (+-1000), mode Horizontal, Vertical or Both (default Horizontal) |
| Gaussian Noise | Intensity 2000 (1-32767), monochromatic on |
| Halftone | Dot size 3 (1-10), smooth dots on |
| Lens | Radius 100 (1-1000), offsets 0 (+-1000) |
| Motion Blur | Style Linear, Radial or Zoom (default Linear), angle 45 (0-360), distance 5 (0-1000), steps 5 (0-1000) |
| Negative Noise | Intensity 1000 (1-32767), monochromatic on |
| Offset | X and Y 50 (+-1000), mode No Wrap, Wrap Both, Wrap X or Wrap Y (default Wrap Both) |
| Perlin | Amount 10 (1-100), X and Y scale 15 (1-100) |
| Pinch | Radius 100 (1-1000), intensity 10 (1-100), offsets 0 (+-1000) |
| Random | Amount 5 (1-50) |
| Scribble | Mode 0 (0-3), line darkness 90 (0-100), filter first off |
| Spin | Radius 150 (1-1000), angle 45 (+-180), offsets 0 (+-1000) |
| Spin Wave | Radius 350 (1-1000), angle 45 (+-180), waves 3 (1-1000), offsets 0 (+-1000) |
| Stipple | Spot size 50 (0-100), filter 0 (0-4), noise first on |
| Uniform Noise | Intensity 500 (1-32767), monochromatic on |
| Wow | Style Wow or Stretch (default Wow), radius 500 (1-1000) |

## 4. How each effect works

Described from the code, in words.

- Chance: Gaussian, Negative and Uniform Noise, Perlin and Stipple take a noise row. It starts the same way each time the program starts, and goes on where the last effect stopped. Random takes one too, but starts from the clock (see Random).
- Blur: each colour is mixed with the average of the square of pixels round it.
  - An even filter size works as the next odd one. Past an edge, the edge pixel counts again.
  - Intensity is the share of the average in the mix. The rest is the pixel itself.
- Brightness/Contrast: the brightness slider moves each colour value by a share of 255.
  - The contrast slider bends a curve made of four straight lines through five points, bent about the middle.
  - Each colour value goes through the curve, then the brightness shift.
- Crackle: the picture is laid on white and made grey.
  - Its light and dark parts are spread over a 7 x 7 square in one of five ways (Mode) to make cracks.
  - The cracks are sharpened by Depth and lit from one side as a relief. Each colour is scaled by the light.
  - Brightness is then spread evenly over 0 to 255, counting only pixels from 20 to 230.
  - The outer 1-pixel ring is not lit.
- Edge Detector: finds the edges in the picture's brightness and draws them as black lines on white.
  - Detail smooths the picture first. A higher value gives fewer lines.
  - High sets how strong a jump in brightness must be to start a line. Low is how strong a line's weaker parts must be, as a share of that.
  - The original looks round the pixel to the right of the one it found, not round the one itself. The code does the same.
- Elliptical: squeezes the picture into an ellipse. Mode says which way: Horizontal, Vertical or Both.
  - Radius sets the size of the ellipse, and the offsets move its middle.
  - Parts outside the ellipse come out see-through.
- Emboss: the picture is laid on white and made grey. Brightness is treated as height.
  - Each pixel's slope comes from its 3 x 3 neighbours. Light angle and height set the light, and Depth scales the bumps.
  - The result is a grey relief. The outer 1-pixel ring keeps its colours and is not lit.
- Gaussian Noise: grain, mostly weak and now and then strong. Intensity sets how big the grain gets. Monochromatic gives all three colours the same grain.
- Gauze: the picture is laid on white. A soft copy is made with a Gaussian blur of Blur % x 30 pixels (sigma), colour by colour.
  - The blur's weights are added up in double precision, then rounded to single precision.
  - Blur 0 makes the soft copy black, so the result is dark.
  - Full Color mixes the clear picture over the soft copy by Clarity. Max keeps the lighter of each pair, and Min the darker.
  - Desaturated and High Contrast mix a grey copy of the clear picture instead. High Contrast first applies a curve.
  - Only these two modes use Sharpen. Sharpen is sharpened over a 3 x 3 square.
- Grayscale: each pixel's brightness, weighted about 59 % green, 30 % red and 11 % blue, is used for all three colours. Alpha stays.
- Halftone: black dots on white, as in a newspaper. The picture is shrunk to one pixel per dot, and each pixel is made black or white.
  - Each pixel's error, at most 20, is shared out over the pixels after it, as in Floyd and Steinberg's method.
  - Dot size is in pixels. A picture smaller than one dot comes back unchanged.
  - Smooth dots gives soft dots. Unticked gives squares.
- Lens: swells the middle, as seen through a magnifying glass. Radius sets how far it reaches, and the offsets move the middle. Outside the radius the picture is left as it is.
- Mosaic: the picture is cut into square tiles of Square size.
  - Tiles across and down are the picture size divided by the square size, cut to a whole number. A picture smaller than one square comes back unchanged.
  - When the tiles divide the picture exactly, each tile averages only a square of its shorter side. The rest is ignored.
  - Otherwise each tile is an area average, counting the part-pixels at its edges.
  - Each tile's end is its start plus the tile width, in double precision, rounded up with a tiny aid added first. The fraction of the average is dropped.
  - Alpha is averaged too.
- Motion Blur: smears the picture. Each pixel becomes the average of itself and the pixels its steps reach, stopping at the first step outside the picture.
  - Style is Linear, Radial or Zoom. Linear smears along the angle (0 down, 90 to the right). Radial turns round the middle. Zoom runs towards the middle.
  - Distance is how far one step goes: pixels for Linear, percent of the way to the middle for Zoom, about 1.8 degrees per unit for Radial.
  - With no steps, the original repeats the top row all the way down, and so does this.
  - Alpha is averaged too.
- Negative Noise: grain that only makes lighter. Intensity sets how big the grain gets. Monochromatic works as for Gaussian Noise.
- Offset: slides the picture by X and Y. What falls off one side comes back at the other, depending on Mode.
  - No Wrap leaves the gap empty. Wrap Both wraps both ways; Wrap X and Wrap Y only across or only down.
  - The picture comes back once: slid further than its own size, the rest stays empty.
- Oil Painting: the picture is laid on white. Each pixel gets a shade from its brightness, with Density shades.
  - Brush size is how far to look, in pixels. Above 10 works as 10.
  - In the square round each pixel, the shade seen most takes the average colour of its pixels.
  - With Blend edges ticked, the colour is also mixed with the average of the shade that led just before it in the count.
- Perlin: ripples the picture, as seen through uneven glass. Amount sets how far pixels move. X and Y scale set the size of the ripples in pixels.
- Pinch: pulls the picture in towards its middle. Radius sets how far it reaches. Intensity is how many pixels the middle is pulled. The offsets move the middle.
  - The pull fades to nothing at the picture's corners. Outside the radius nothing moves.
- Random: each pixel shows one from somewhere near it. Amount is how far, from one side to the other.
  - The original starts this one from the clock, so it never gives the same picture twice. The code takes its start from the caller, so pass the seconds since 1970 to match.
- Remove Scratches: each colour's middle value in the square round the pixel replaces the pixel, but only when the pixel differs from it by more than Detail.
  - Blend percent is how far the pixel moves towards that middle value.
  - Detail 0 replaces every pixel, and the blend is not used.
  - An even filter size works as the next odd one.
- Scribble: softens the picture, then draws its edges in as dark lines. Mode 0 blurs it. Mode 1 takes the value halfway between the lightest and the darkest near each pixel. Mode 2 leaves only eight clear colours. Mode 3 changes nothing.
  - Line darkness is a percent: how dark the lines are.
  - Filter first looks for edges in the softened picture instead of the picture itself.
  - The original means to take out specks in mode 3, but does not say in which colours, so the code does nothing there.
- Sepia: each pixel's brightness sets its value, and its saturation is one minus that. The hue is the chosen colour's hue, so only the hue of Sepia's colour counts. Alpha stays.
  - Black has no hue. The original gives it a hue one degree below 0 and uses that as a hue, which takes a little green out. Grey and white use hue 0.
  - Checked against the original with 10 colours on the opaque test picture, 3 on the see-through one, the default colour on both photos, and 00c878 on the large photo. All match.
- Sharpen: the differences between the pixel and every pixel in the square round it are added up. Intensity is the share of that sum added to the pixel. It is a sum, not an average, so a bigger square sharpens much more.
  - An even filter size works as the next odd one. Values are held to 0 to 255.
- Solarize: colour values below 127 stay. From 127 up they are turned over (255 minus the value).
- Spin: twists the picture round its middle. The turn is biggest at the middle (the angle) and falls to nothing at the radius. Outside the radius nothing moves.
  - The original forgets the X offset between uses. It saves it as XCenterOffset but reads back m_nXCenterOffset. Its Y offset is remembered. The typed X value itself works.
- Spin Wave: twists the picture to and fro in rings. Like Spin, but the turn follows a wave, and Waves sets how many.
- Stipple: soft spots of light and dark, as if dabbed on. Spot size sets how big the spots are, and the size of the filter's square: 3 x 3 up to 50, 5 x 5 from 51 to 80, 7 x 7 above 80.
  - Filter 0 and 4 take the average of the square. 1 takes the darkest, 2 the lightest and 3 the geometric mean.
  - The Noise first box works the wrong way round. Ticked (the default), the spots come after the filter. Unticked, they come before it.
- Tint: the picture is laid on white. Each colour is turned round a colour wheel by the slider's angle, keeping each pixel's light.
  - The slider runs from -180 (Red) to 180 (Green).
- Uniform Noise: grain of all strengths alike. Each grain is any value evenly from minus to plus the square root of three times Intensity. Monochromatic works as for Gaussian Noise.
- Watercolor: the picture is laid on white. Its brightness is blurred with a Gaussian of Blur % x 30 pixels.
  - Increase contrast stretches the blurred shades to fill 0 to 255, letting the darkest and lightest 5 % run out.
  - The picture is then mixed with that blurred grey, keeping the darker value of each pair. Lighten image keeps the lighter one.
  - The result is opaque.
- Wow: throws the middle outwards. Style is Wow or Stretch, which bends the throw along another curve. Radius sets how far it reaches. Outside it nothing moves.

See-through handling:

- Work on the colours and keep alpha: Blur, Sharpen, Remove Scratches, Sepia, Brightness/Contrast, Solarize, Grayscale, and Edge Detector (on its brightness).
- Grain adds to the colours only, so alpha stays: Gaussian, Negative and Uniform Noise.
- Mosaic and Motion Blur average alpha as well.
- Lay the picture on white first, then put alpha back: Crackle, Gauze, Tint, Emboss, Halftone, Scribble, Stipple.
- Colours and alpha move together: Elliptical, Lens, Offset, Perlin, Pinch, Random, Spin, Spin Wave, Wow. A place outside the picture comes out see-through, and so does a place outside Elliptical's ellipse.
- Refused for see-through pictures: Oil Painting and Watercolor. Given one anyway, they return an opaque picture on white.

## 5. How it was measured

- Two 120 x 80 test pictures, made by `picture` in `tests/effects_basic.rs`:
  - an opaque one, with a noisy colour ramp, a checkerboard and a disc;
  - a see-through one, fading to see-through at the edges.
- Each was run through the original's Image Effects window by a script. Default was pressed first, then the result files were copied.
- Runs: 74 on the opaque picture (`o-` names, 10 of them Sepia) and 17 on the see-through one (`a-` names, 3 of them Sepia).
- Two real photos, also run through the original with the default settings (Brightness/Contrast at 30 / 70 and Tint at 60): a 640 x 480 lake photo, and a 2880 x 1800 desert photo with a jet.
  - All 14 effects on both photos.
  - On the large one, also Sepia with 00c878, Mosaic 7, Gauze in Desaturated mode, and Watercolor with both boxes ticked.
  - 32 photo runs in all. Every one matches the original, value for value.
  - The photo results are not in git. They are in `context/dumps/f51/out4`. The Sepia results are in `context/dumps/f50/original`.
- Speed, release build, large photo: most effects under 0.2 s. Remove Scratches 0.7 s, Oil Painting 1.1 s, Watercolor 1.2 s, Gauze about 3.5 s.
- The second half was measured the same way, on the same two 120 x 80 pictures: 97 runs on the opaque one and 23 on the see-through one. Their results are in `context/dumps/f51/original`.
- Second half, two real photos (640 x 480 lake, 2880 x 1800 desert), 21 runs each:
  - all 17 effects with the default settings;
  - Motion Blur Radial and Zoom, Wow Stretch, and Spin with offset -20 / 10 (results in `context/dumps/f51/out5`).
  - Spin with the X offset really set: lake photo only, in `context/dumps/f51/out6`.
- Random was checked by trying the seconds just before its picture file was written. One seed matched exactly on each photo.
- Second half speed, release build, large photo: all under 1.1 s. Perlin 1.0 s, Motion Blur Radial 0.8 s, Scribble 0.7 s, the rest under 0.4 s.
- The pictures are in `context/dumps/f50/original` (first half) and `context/dumps/f51/original` (second half). Both folders are git-ignored. Only checksums are in git: the original's, except for the two results in section 7 where the checksum is ours (Mosaic 7 on the see-through picture, and Spin at 0 on the opaque one).

## 6. Where in the program

Research note. Addresses are in the full 2.0.7.0 exe.

- Effects are the statically linked ImgSource 4 library.
- Area shrink: 0061997b. Its weights table: 00618060.
- Mixing tables: 005d958f.
- High Contrast curve: 006479c0.
- Gaussian blur weights (Gauze and Watercolor): 005fb2e9. The blur: 005fb3c5.
- The app's floating point unit runs at 53-bit precision, which is ordinary double precision.

## 7. Differences left

- Mosaic 7 on the see-through picture: 679 alpha values, each off by 1.
  - The original gets 254 for fully opaque tiles, by a rounding slip. Ours keeps 255. This is on purpose.
- Spin with angle 0 on the small opaque picture: 6 values differ, by 24 at most. The checksum in the test is ours.
- Motion Blur Radial: identical on the small pictures.
  - On the lake photo, 132 of 1,228,800 values differ, by 10 at most.
  - On the large photo, 1,984 of 20,736,000 values differ, by 9 at most.
  - Cause: last-digit rounding in sine, cosine and arctangent, where a place lands on a whole pixel. The exact rule was not pinned down. Several rounding models were tried, and the best still missed 34 of the 71 wrong pixels.
  - Not visible.
- Everything else is identical, including the 32 first-half photo runs and the 13 Sepia runs. Of the second half's photo runs, only Motion Blur Radial differs.

## 8. Decided for openscrap (F52)

- The Effects menu works on the dominant object only: the last one selected.
- It is greyed for an empty photo frame, a locked object, a text and a paper scrap.
- See-through means any pixel with an alpha below 255. The original's rule was not checked (section 2).
- A flip mirrors the crop too, so the same part stays shown. How the original handles a crop with a flip is not known.
- The preview shows the whole picture with the object's flips and Adjust color. It does not show the object's crop, shape, eraser, shadow or transparency.
- The preview changes only on Apply.
- Settings are remembered on Apply, not on OK. They are kept in a file `effects` beside the settings file, one line for each setting that is not at its default, as `Blur: Filter size = 31`. Spin's X Center offset is not remembered.
- The window opens on Blur.
- The pictures for Undo are kept until they take 512 MB. Then the oldest go, but never the starting picture: the last Undo always leads back to it.
- The noise source only moves on when a noisy effect finishes, not when it is cancelled.
- Random starts from the clock.
- The new picture file is written only on OK, on a background thread. If the window is cancelled meanwhile, the file is deleted.
- A scrapbook that is not saved yet keeps the file in the system's temp folder until it is saved.
- File numbers count from `_1` per name over all the files in the pictures folder. An undone effect's number is not used again.
- Menu effects show a small "Processing image..." box with Cancel.
- F1 opens one topic for the whole window, not one per effect. The original opens help for the focused effect.
- The window layout (list and settings on the left, preview on the right) is ours.

## 9. Decided for openscrap: Red Eye Removal (F54)

- The original's look is in [ui-inventory.md](ui-inventory.md), section 5. Its ranges, defaults and rule are not known, so these are ours.
- A pixel is red when red is its strongest color. Its saturation, (max - min) / max, must be at or above the Saturation threshold. Its hue must be within Color range of pure red, on either side.
- Soft edges: the change fades to nothing at 10 points below the threshold, and at 5 degrees beyond the range.
- A red pixel becomes the grey (green + blue) / 2, as the flash is in the red alone.
- See-through parts and all pixels outside the box stay as they were.
- The defaults, 50 % and 15 degrees, were picked so that light, dark and flash-lit skin, and brown eyes, stay. A unit test checks this.
- The box starts in the middle, a fifth of the picture's shorter side, at least 4 px. Moving it, clicking beside it to bring it there, and stretching it by its corners are ours.
- Settings go back to the defaults each time the window opens.
- The Preview shows the whole picture, with the object's flips and Adjust color, as Image Effects does.
- An Apply that changes nothing says so. It is not an Undo step.
- The new picture file is written on OK only, with the same naming as Image Effects.
- PhotoCraft's redeye.rs (github.com/storytold/photocraft at 3f0f2be1e4a9a596791a318ee94b9f6b81182415) was read and not copied. It finds a pupil near a click and has Pupil size and Darken amount. The original has a box, Saturation threshold and Color range, so little of it would be left.

## 10. Decided for openscrap: Eraser (F53)

- The look and defaults are from [ui-inventory.md](ui-inventory.md), section 5. The file format is from [project-format.md](project-format.md) (T18, R13) and [picture-look.md](picture-look.md).
- The rest is ours, as the original's rules are not known.
- Size counts pixels of the picture, up to 500. Default 50.
- Softness is the share of the brush's half width that fades. Default 40 %.
- Transparency is what one stroke leaves. Going over a place twice in one stroke does no more than once. A second stroke takes more. Default 0 %.
- Preview ticked: the erased part is gone, and the checkers show through. Not ticked: the erased part is shown under red.
- Save and Load use the system's file window and a grey PNG. A loaded one of another size is stretched, with see-through parts counting as black.
- Reset clears the mask, not the brush.
- The window has no Undo (the original's has none). To take back a stroke, use Un-Erase, Reset or Cancel.
- Brush settings go back to the defaults each time the window opens.
- OK with nothing done changes nothing. OK with nothing erased takes the eraser off: `ApplyEraser` 0, and the file is still named.
- Each OK writes a new file `eraser_` + 8 hex digits: an 8-bit grey PNG, the picture's own size, so Undo has the old one.
- `InvertEraser` is written 0. An inverted one is turned over when opened.
- An eraser of another size is stretched when opened.
- `EraserTransforms` get the picture's size and mirror, never its crop.
- Masks of an unsaved scrapbook wait in the temp folder.

## 11. Decided for openscrap: Remove Background (F64b)

- It is an extra, named `remove-background`, off by default. Turn it on with `extras = remove-background` in the settings file, then restart. For tests: OPENSCRAP_FEATURES=remove-background.
- While off, it is not in the Effects menu, the right-click menu, the toolbars, the Customize window or the Help window's Effects menu topic. A place the person gave it on a toolbar or menu is kept for when it is on again.
- While on, its command, its box and the object whose background was removed are marked with the accent outline and the "Extra" badge.
- Works on the selected photo or embellishment. Greyed otherwise, as the rest of Effects (text, paper scrap, empty frame, locked object).
- The subject is found by `src/cutout.rs`, off the UI thread. A box says "Processing image..." with Cancel (Escape too). Cancel stops the work and changes nothing.
- The result is an Eraser mask, written as the Eraser window does: a new file `eraser_` + 8 hex digits .png, 8-bit grey, the picture's size, `InvertEraser` 0. The picture file is never changed.
- Combined with an eraser already there (inverted or not) by taking the darker of the two at each pixel. What was erased stays erased, and soft edges are not faded twice.
- An old mask of another size is stretched. A missing or unreadable one counts as erasing nothing, as in the Eraser window.
- One Undo step. Undo and Redo also take away and give back the Extra mark (undo steps now hold the page's extras marks). Eraser > Reset + OK takes the mark off too. The mark is not saved in the project file; the mask is.
- Messages, each ending "Nothing was changed.": "No clear subject was found in this picture."; "The background of this picture is removed already." (the result equals the mask there); "Everything but the background is erased from this picture already." (nothing would be left to see: under 10 % at every pixel).
- Decided: the cut-out looks at the whole picture file, not at the crop, Adjust Color or what was erased before. In a crop that leaves out the main subject, the part shown may be erased whole. Undo brings it back.
- It works best with a distinct subject on a plain or blurred background.
