# Picture Properties: the Photo, Embellishment and Paper Scrap windows, and Shadow Settings (F45, F84)

Terms are in GLOSSARY.md: Picture look, Global shadow, Empty photo frame, Picture picker, Page renderer.

## What the original does

- Sources: `research/ui-inventory.md` section 5 (R8); `research/picture-look.md` (F44); `research/project-format.md` (R12, R19); and the pictures `photo_settings.png`, `photo_advanced.png` and `shadow_settings.png` in the git-ignored `context/screenshots/R8`, which F45 compared with ours.
- Object > Photo and Paper Scrap open the Picture picker first, then that object's Properties window (R8). Embellishment does the same, per the original's help.
- The window has a Settings tab and an Advanced tab, and OK, Cancel and Help.
- Settings: a Preview; a Crop button; Change Picture...; Transparency; and Options with Custom shape and Select..., Invert shape (needs Custom shape), and Shadow and Settings....
- Crop is on photos and embellishments. Paper scraps have no Crop.
- Embellishments have no Custom shape and no Invert shape.
- Crop on: Transparency is greyed, a Keep aspect tick (ticked) appears, and the box can be dragged in the preview.
- Advanced: Color/Tint, with Adjust color, then Hue, Saturation (each with Relative) and Lightness.
- Effects > Adjust Color opens the Advanced tab.
- Shadow Settings: an Angle dial and number (315 in R8's sample), Color, Distance (10 px), Transparency (25 %), Blur (8), Global, and OK, Cancel and Help.
- The Crop button, Change Picture... and Select... have small icons. Settings... has none (`photo_settings.png`).
- New from `shadow_settings.png`: at Angle 315 the dial's mark is at the top left, while the shadow falls to the bottom right. So the mark is on the light's side. This is one sample; the other angles follow from it.

## Decided for openscrap, on purpose different or not known

- Select... and the shadow's Settings... can always be clicked. The original greys them until the box is ticked (`photo_settings.png`).
- Ticking Custom shape with no shape yet opens Select Shape. It stays unticked if that is cancelled.
- A crop to another shape resizes the frame inside its old one, with the middle kept. Not when the object is pinned. With Keep aspect ticked, the box keeps its shape, so the frame does not change.
- Change Picture centre-crops a photo or an embellishment to the frame. A paper scrap keeps its crop, and its picture repeats. Its pattern's place goes back.
- A new item is sized again by the picture. The eraser is dropped, as it was of the old picture.
- Slider ends: Distance 0 to 100 px, Blur 0 to 50. A larger saved value is kept, and its slider grows to show it. Transparency is 0 to 100 %.
- Hue: -180 to 180 with Relative, 0 to 360 without. Saturation: -100 to 100 with Relative, 0 to 100 without. Lightness: -100 to 100.
- Switching Relative for hue keeps the hue's place on the colour circle, in the new range.
- Switching Relative for saturation, on or off, sets a saturation below zero to 0.
- Transparency percentages (the picture's, and the shadow colour's) are cut down to whole 255ths when saved.
- An embellishment's saved shape is kept in the file, but not shown or changed in its window.
- The preview is drawn by the Page renderer from a copy with a longest side of at most 900 px.
- The preview is always drawn beside the App window, and the copy is made there too (B79). This is the same for an empty photo frame's preview, Adjust to Fit and the Drag and Drop Assistant.
  - One drawing at a time. Until it is done, the last preview stays. The first time, the preview shows (B87b):
    - the object cut out of the page's own texture, when the page shows all of it, uncovered and unchanged;
    - else a coarse copy of the picture, at most 384 px, with its colours, crop, flips, transparency, shape and eraser, but no shadow (`src/app/picture_properties/preview/first.rs`);
    - while the file is read, the page's grey (228).
  - When it is done, the newest state is drawn next. What changed in between is skipped.
  - A preview that has not changed is not drawn again.
  - The small copies of the last 16 pictures are kept while the program runs.
  - A newly picked large photo is also read beside the window. A broken one brings Select Photo back, with the old properties kept.
  - OK gives the page that same picture, and waits beside the window if it is still being read. See Adjust to Fit in `research/adding-pictures.md` (B50).
  - A newly picked Custom shape is read once, beside the window, both plain and inverted. OK gives the page that mask, or waits if it is still being read (B53).
  - A broken or gone shape file is told at OK, and the window stays.
  - A photo still being read opens its Properties at once (B87b). The window says "Loading the picture..." and asks for the picture in each frame until the page has it.
  - While loading, Crop and a paper scrap's pattern dragging are greyed. OK, Transparency, Custom shape, Shadow and Change Picture stay usable.
  - A missing file says "The object's picture is not found.", a broken one "The picture cannot be read.".
- Without a graphics card, the preview shows only the crop, the flips and the transparency. It shows no shadow, shape, eraser or colour.
- Ticking Shadow on a Global shadow gives it the page's shared settings, unless Shadow Settings was answered in this window.
- OK in Shadow Settings only keeps its settings for the Properties window. Its Cancel changes nothing.
- OK in Properties then calls `Page::set_shadow` (`src/model.rs`). For a Global shadow, the page's shared style and every other Global shadow on the page take the new style. A shadow that is not Global changes only its own object.
- No icons on the tabs or buttons, other than our own Crop icon.

## A paper scrap's pattern (F84)

- In the preview, Ctrl + drag moves the pattern, Alt + drag turns it, and Ctrl + wheel zooms it. One wheel notch is 5 %.
- Turned and zoomed about the scrap's middle.
- Zoom ends at 1/50 and at 50 times the pattern's own size. A saved value outside that range is kept. It can only move back towards the range.
- Works on both tabs, Settings and Advanced, as the preview is on both. Photos and embellishments have no pattern.
- Only the Matrix of the Preadjust holds the pattern's place, as for text fills (F47).
- Zoom, OffsetX, OffsetY, PatternScaleX and PatternScaleY are kept as read. They are never written or drawn. No sample has other than the defaults, so what they would do is unknown.
- The matrix counts in picture pixels. For a paper scrap these are page pixels.
- Order of drawing: the picture is mirrored about its own size (flips). Then it is moved, turned and zoomed by the pattern's place. Then it is moved along by the crop. It repeats over the frame. The frame does not change.
- Saved matrix = the place after the mirror.
- On reading, a matrix that only mirrors (or is plain) is the flips alone. The matrix decides, not the flags, as before.
- Any other matrix: its sign says whether it is mirrored. FlipX and FlipY say which way, when they agree with the sign. Otherwise it is left to right.
- A flat matrix (no area) counts as no place.
- The eraser's matrix is kept in step with the picture's.
- Change Picture... puts the pattern back as it is, as text fills do. The crop is still kept.
- The page's resolution, copy and paste do not change the place. A pattern is as large in page pixels as its picture. The shadow of a see-through pattern follows it.
- Without a graphics card the preview shows no pattern, as it did before. A drag still counts, and shows on the page.
- Paper scraps and text fills share the mouse code: `with_mouse` in `src/app/fill_picker.rs`.

## Not verified

- How the original changes a crop on Change Picture.
- The original's slider ends.
- The original's hue and saturation ranges.
- Whether the original resizes the frame on a free crop.
- How the original saves a moved, turned or zoomed pattern.
- The original's zoom step and zoom ends for a pattern.
- What the original turns a pattern about.
