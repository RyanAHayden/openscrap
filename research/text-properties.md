# Text Properties: the Caption, Ribbon Text and Journal Text windows (F47)

Terms are in GLOSSARY.md: Text Properties, Text kind, Text look, Caption lines, Bendable caption, Template-safe font, Picture picker, Page renderer, Global shadow.

## What the original does

- Sources: `research/ui-inventory.md` section 5 (R4 and R8); `research/project-writer.md` (F15, F18); `research/project-format.md` (R12, R13); `research/text-metrics.md`; the pictures `cap1.png` and `cap_adv.png` in the git-ignored `context/screenshots/R4`; and `ribbon_settings.png`, `ribbon_advanced.png`, `journal_settings.png` and `journal_advanced.png` in `context/screenshots/R8`, which F47 compared with ours.
- Adding a text opens its window first. The words are selected.
- The fields are in the order of `research/ui-inventory.md` section 5. A caption has no Size.
- Slider places in the pictures fit ranges 0 to 10 for Character, Line and Thickness (1.0, 1.2, 5.0), and 0 to 1 for Smoothness.
- The second colour, Select Image... and shadow Settings... are greyed until their style or tick is on. In R8's Journal Text sample, the first colour is not greyed with Solid Color.
- New journal text: 579 px wide, not scaled to the page, as high as its text; 12 pt.
- A caption's width follows its words. A font change alone keeps the original's box.

## Decided for openscrap, on purpose different or not known

- New journal text's words are "This is journal text". The original's default words are not known. The size is 12 pt.
- New caption: the box is measured from its words, in its own font, bold and spacing, so the letters are not stretched. On a font change it differs from the original. With the default words and font, it gives the original's box to the last digit.
- New ribbon text: the original's arch rule for any words, font, size and spacing. It is longer if the words still do not fit.
- Changed caption: the height stays. The width changes by how much wider the new words are for their height. So a caption stretched by hand stays stretched. Its own top-left corner stays, turned or not.
- Changed journal text: the box keeps its width. It grows down only when words no longer fit. It never shrinks.
- Changed ribbon text: its curve gets larger in the same shape, in 3 % steps, only when words no longer fit. It never gets smaller.
- Why: the page drops letters that do not fit, so typed words would vanish.
- A pinned text keeps its frame, even if words do not fit.
- A change that only touches colours, outline or shadow keeps the frame.
- OK with no words says "Please enter some text." and stays open.
- Enter is OK in caption and ribbon text. In journal text, Enter starts a new line. Escape is Cancel.
- Font list: every family on this machine and in the content folders. Each name is written in its own letters. Hovering shows the plain name. A font that cannot draw its name is shown in the app's font. The first row, "Default", means no font name (Arial or its twin).
- Arrows, Page Up and Page Down, Home and End, and letters move the pick while the list is open.
- The font list is drawn on the processor, so it works without a graphics card.
- Template-safe fonts are the families in openscrap's own Fonts folder, because every openscrap has them. Settings-file line: `only template-safe fonts = yes`. The text's current font is still shown in the field if it is not one of them.
- Style Image/Pattern with no picture yet opens Select Image/Pattern: the paper scraps gallery, plus Browse. Cancel leaves the old style. Going back to a colour keeps the picture's name. A new picture starts at its own size.
- The first colour is greyed for Image/Pattern. Fill Transparency is the first colour's alpha, cut down to whole 255ths. It also fades a picture.
- In the preview (Settings tab, Image/Pattern): Ctrl+drag moves the picture, Alt+drag turns it about the middle, and Ctrl+wheel makes it 5 % larger or smaller a notch. The place is saved in the Preadjust Matrix. The original's help lists these three.
- Shadow's Settings... can always be clicked, as in `research/picture-properties.md`.
- Bendable is on both tabs, as one setting. Ticking it gives each line three points, as the original saves. Unticking and ticking again in the same window brings back the bends. Bending on the page is built in F48; see research/bending.md.
- Script (Character Set) is kept in the file as CharSet. It does not change what is drawn: letters are found by themselves. The list has Windows' 18 script numbers.
- Outline Thickness is in page pixels. Range limits are as above. A larger saved value is kept, and its slider grows to show it.
- Size is 1 to 1000 pt. The Spelling button opens the Spelling window, built in F61: see `research/spelling.md`.
- The preview shows the text unturned, as large as fits, with all its letters. Without a graphics card it shows the letters in the first colour only: no outline, shadow, blend or picture.
- Properties opens by Ctrl+Enter, right-click > Properties, or double-click. It does not open for a locked text.

## Not verified

- The original's default journal words.
- The original's slider ends (read off the pictures).
- What the original does to the frame when an existing text's words change.
- What Script changes in the original.
- What the original's template-safe list holds.
- The script names (ours, not read in the original).
- Whether Transparency fades both colours of a Color Blend in the original. Ours fades the first only.
- Whether the original ever greys the first colour. R8's Journal Text sample shows it live with Solid Color.
