# Picture Properties: the Photo, Embellishment and Paper Scrap windows, and Shadow Settings (F45)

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
- Change Picture centre-crops a photo or an embellishment to the frame. A paper scrap keeps its crop, and its picture repeats.
- A new item is sized again by the picture. The eraser is dropped, as it was of the old picture.
- Slider ends: Distance 0 to 100 px, Blur 0 to 50. A larger saved value is kept, and its slider grows to show it. Transparency is 0 to 100 %.
- Hue: -180 to 180 with Relative, 0 to 360 without. Saturation: -100 to 100 with Relative, 0 to 100 without. Lightness: -100 to 100.
- Switching Relative for hue keeps the hue's place on the colour circle, in the new range.
- Switching Relative for saturation, on or off, sets a saturation below zero to 0.
- Transparency percentages (the picture's, and the shadow colour's) are cut down to whole 255ths when saved.
- An embellishment's saved shape is kept in the file, but not shown or changed in its window.
- The preview is drawn by the Page renderer from a copy with a longest side of at most 900 px.
- Without a graphics card, the preview shows only the crop, the flips and the transparency. It shows no shadow, shape, eraser or colour.
- Ticking Shadow on a Global shadow gives it the page's shared settings, unless Shadow Settings was answered in this window.
- OK in Shadow Settings only keeps its settings for the Properties window. Its Cancel changes nothing.
- OK in Properties then calls `Page::set_shadow` (`src/model.rs`). For a Global shadow, the page's shared style and every other Global shadow on the page take the new style. A shadow that is not Global changes only its own object.
- No icons on the tabs or buttons, other than our own Crop icon.
- Alt+drag, Ctrl+drag and Ctrl+wheel on a paper scrap's pattern in the preview are not built. The help lists them for images and patterns (`research/ui-inventory.md` section 5).

## Not verified

- How the original changes a crop on Change Picture.
- The original's slider ends.
- The original's hue and saturation ranges.
- Whether the original resizes the frame on a free crop.
