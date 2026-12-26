# Picture effects: how the original stores and runs them

Scrapbook MAX! 2.0.7.0 on Windows, seen live on 2026-12-26, unless a line says otherwise.
The code is in `src/effects.rs` and `src/effects/basic.rs`. The tests are in `tests/effects_basic.rs`.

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

Other effects, read from the live window. Their results were not looked at. The defaults were read before we knew settings are remembered. They agree with `research/ui-inventory.md`, but press Default to be sure.

| Effect | Settings (default, range) |
| --- | --- |
| Edge Detector | Detail 3 (0-10), Low 50, High 80 (1-100) |
| Elliptical | X and Y radius 100 (1-1000), offsets 0 (+-1000), mode Horizontal, Vertical or Both |
| Gaussian Noise | Intensity 2000 (1-32767), monochromatic |
| Halftone | Dot size 3 (1-10), smooth dots |
| Lens | Radius 100 (1-1000), offsets 0 (+-1000) |
| Motion Blur | Style Linear, Radial or Zoom, angle 45 (0-360), distance 5, steps 5 (0-1000) |
| Negative Noise | Intensity 1000 |
| Offset | X and Y 50 (+-1000), mode No Wrap, Wrap Both, Wrap X or Wrap Y (default Wrap Both) |
| Perlin | Amount 10, X and Y scale 15 (1-100) |
| Pinch | Radius 100, intensity 10 (1-100), offsets (values not noted) |
| Random | Amount 5 (1-50) |
| Scribble | Mode 0 (0-3), line darkness 90 (0-100), filter first off |
| Spin | Radius 150, angle 45 (+-180), offsets (values not noted) |
| Spin Wave | Radius 350, angle 45, waves 3 (1-1000), offsets (values not noted) |
| Stipple | Spot size 50 (0-100), filter 0 (0-4), noise first on |
| Uniform Noise | Intensity 500 (1-32767), monochromatic |
| Wow | Style Wow or Stretch, radius 500 (1-1000) |

## 4. How each effect works

Described from the code, in words.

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
- Emboss: the picture is laid on white and made grey. Brightness is treated as height.
  - Each pixel's slope comes from its 3 x 3 neighbours. Light angle and height set the light, and Depth scales the bumps.
  - The result is a grey relief. The outer 1-pixel ring keeps its colours and is not lit.
- Gauze: the picture is laid on white. A soft copy is made with a Gaussian blur of Blur % x 30 pixels (sigma), colour by colour.
  - The blur's weights are added up in double precision, then rounded to single precision.
  - Blur 0 makes the soft copy black, so the result is dark.
  - Full Color mixes the clear picture over the soft copy by Clarity. Max keeps the lighter of each pair, and Min the darker.
  - Desaturated and High Contrast mix a grey copy of the clear picture instead. High Contrast first applies a curve.
  - Only these two modes use Sharpen. Sharpen is sharpened over a 3 x 3 square.
- Grayscale: each pixel's brightness, weighted about 59 % green, 30 % red and 11 % blue, is used for all three colours. Alpha stays.
- Mosaic: the picture is cut into square tiles of Square size.
  - Tiles across and down are the picture size divided by the square size, cut to a whole number. A picture smaller than one square comes back unchanged.
  - When the tiles divide the picture exactly, each tile averages only a square of its shorter side. The rest is ignored.
  - Otherwise each tile is an area average, counting the part-pixels at its edges.
  - Each tile's end is its start plus the tile width, in double precision, rounded up with a tiny aid added first. The fraction of the average is dropped.
  - Alpha is averaged too.
- Oil Painting: the picture is laid on white. Each pixel gets a shade from its brightness, with Density shades.
  - Brush size is how far to look, in pixels. Above 10 works as 10.
  - In the square round each pixel, the shade seen most takes the average colour of its pixels.
  - With Blend edges ticked, the colour is also mixed with the average of the shade that led just before it in the count.
- Remove Scratches: each colour's middle value in the square round the pixel replaces the pixel, but only when the pixel differs from it by more than Detail.
  - Blend percent is how far the pixel moves towards that middle value.
  - Detail 0 replaces every pixel, and the blend is not used.
  - An even filter size works as the next odd one.
- Sepia: each pixel's brightness sets its value, and its saturation is one minus that. The hue is the chosen colour's hue, so only the hue of Sepia's colour counts. Alpha stays.
  - Black has no hue. The original gives it a hue one degree below 0 and uses that as a hue, which takes a little green out. Grey and white use hue 0.
  - Checked against the original with 10 colours on the opaque test picture, 3 on the see-through one, the default colour on both photos, and 00c878 on the large photo. All match.
- Sharpen: the differences between the pixel and every pixel in the square round it are added up. Intensity is the share of that sum added to the pixel. It is a sum, not an average, so a bigger square sharpens much more.
  - An even filter size works as the next odd one. Values are held to 0 to 255.
- Solarize: colour values below 127 stay. From 127 up they are turned over (255 minus the value).
- Tint: the picture is laid on white. Each colour is turned round a colour wheel by the slider's angle, keeping each pixel's light.
  - The slider runs from -180 (Red) to 180 (Green).
- Watercolor: the picture is laid on white. Its brightness is blurred with a Gaussian of Blur % x 30 pixels.
  - Increase contrast stretches the blurred shades to fill 0 to 255, letting the darkest and lightest 5 % run out.
  - The picture is then mixed with that blurred grey, keeping the darker value of each pair. Lighten image keeps the lighter one.
  - The result is opaque.

See-through handling:

- Work on the colours and keep alpha: Blur, Sharpen, Remove Scratches, Sepia, Brightness/Contrast, Solarize, Grayscale.
- Mosaic averages alpha as well.
- Lay the picture on white first, then put alpha back: Crackle, Gauze, Tint, Emboss.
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
- The pictures are in `context/dumps/f50/original`. That folder is git-ignored. Only checksums are in git: the original's, except for the one result in section 7, where the checksum is ours.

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
- Everything else is identical, including the 32 photo runs and the 13 Sepia runs.
