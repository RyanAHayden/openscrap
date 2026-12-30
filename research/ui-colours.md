# UI colours of the original

Sampled from screenshots of Scrapbook MAX! 2.0.7 under Wine (git-ignored `context/screenshots/R4/`,
`R8/`), with ImageMagick `%[pixel:p{x,y}]`. Wine draws the Windows parts (highlight, dialog grey) with its
own theme, so those may differ on real Windows.

| What | Where seen | RGB |
|---|---|---|
| Selected object outline (default) | Preferences > Environment, "Selected" | 152,176,192 |
| Grouped object outline (default) | Preferences > Environment, "Grouped" | 76,137,22 |
| Pinned object outline (default) | Preferences > Environment, "Pinned" | 130,57,71 |
| Stage background (default) | Preferences > Environment, "Background"; the area around the page | 220,220,220 |
| Selection highlight (Windows/Wine) | Preferences tree, selected item | 48,150,250 |
| Welcome screen artwork | "What would you like to do?" lavender frame | 233,212,245 to 188,157,214 |
| Welcome screen buttons | orange and yellow notes | 244,168,49 and yellow |

## The extras accent against these (T6)

- The first accent, magenta `#d02fc8`, sat far in hue from every editor colour above, but white badge
  text on it reached only 4.27:1 contrast (under the 4.5:1 that small text needs).
- Now `#b824b0` (same hue, about 303 degrees, a little darker). Hue gap to the nearest editor colour, the
  pinned outline, is about 45 degrees; to the selected outline and the highlight blue about 100. Contrast:
  5.4:1 for white badge text, 5.4:1 against the white page, 3.9:1 against the grey stage.
- The lavender welcome artwork is the closest hue (about 30 degrees) but much paler, and extras are not
  drawn on the welcome screen.
- `tests/features.rs` checks the hue gaps and contrasts, so a later change to `ACCENT` cannot drift
  into the original's colours unnoticed.
- A mock-up (magenta outline beside the original's selected outline, drawn on a screenshot of the
  editor) is at `context/screenshots/T6/accent-on-stage.png`; the two are easy to tell apart.

## Selected-object outline on the page, original beside openscrap (T18)

The original (2.0.7 under Wine) with a photo selected, sampled from screenshots of the page view at 48 % zoom
(`context/screenshots/t18/02-selected.png` on the grey stage edge, `18-moved.png` on white paper, `19-rotated.png`
turned), against `openscrap --editor` on the same saved project in headless sway (`21-openscrap-selected.png`).

| What | Original | openscrap |
|---|---|---|
| Outline colour | 152,176,192 (`#98B0C0`), exact pixels on every side | 152,176,192, exact pixels along each side |
| Outline width | 1 px of the exact colour, with a faint 1 px blend each side (203,209,213 on grey, 229,235,239 on white) | `SELECTED_WIDTH` 2 points, anti-aliased |
| Handles | 8, at the corners and edge midpoints: **round**, about 9 px across, fill 247,250,246 with a blue-grey anti-aliased rim | 8 at corners and midpoints: **square**, 7 points, white with a 1-point outline in the outline colour |
| Rotate handle | none drawn; a drag just outside a corner handle turns the object | a circle on a stalk out from the top-right corner |

- The colour matches, which was T15's open point. The handle shape and the rotate handle differ; noted on T21 (the
  handle-look check) rather than changed here.
- The original's handle fill reads 247,250,246, not pure white, under Wine; real Windows was not checked.
- With a shape applied, the outline still follows the photo's frame, not the shape.

## Dark mode

Dark mode is an Extra, `dark-mode`, off by default. It is in `src/app/colours.rs` (colour sets) and
`src/app/view.rs` (the View menu row). Test: `tests/app_dark_mode.rs`. Task F94a.

- Turn it on with `extras = dark-mode` in the settings file, or with `OPENSCRAP_FEATURES=dark-mode`. Then restart.
- While the Extra is on, View has "Dark Mode" under Ruler. It has a tick, the Extra's outline and its badge.
  It has no shortcut.
- The Dark Mode row is unticked at first. Turning the Extra on alone changes nothing but that row.
- The choice is kept as `dark mode = yes` in the settings file. Unticked is the default, so then there is no line.
  See `research/preferences.md`, "The settings file".
- With the Extra off, that line stays in the file but does not count. All is light.
- Dark Mode is not in the Preferences window. It is only in View.
- The window follows this choice, not the system's light or dark setting.

### Colour sets

- `src/app/colours.rs` has a light set and a dark set. `colours::of(ctx)` gives the one in use.
- Code that has only an egui style uses `colours::of_look(&visuals)`.
- Later parts of dark mode add their colours to both sets.
- So far:
  - Window background: light 255,255,255; dark 32,32,32.
  - Words on the background: light 0,0,0; dark 230,230,230.
  - Group `bars` (F94b), in both sets. The values are in `src/app/colours/bars.rs`. It covers the
    menus, toolbars, status bar, rulers, the frame of the plain windows, and `greys`, the greys that
    greyed icons use.
- F94b decisions:
  - Light has exactly the values that were fixed in the code before.
  - Words stay `words` (230) on dark faces. Greyed words are 155 grey, still 4.5:1 or more on a menu.
  - The picked menu row is a darker blue in dark, so light words and icons show on it.
  - The box round a toolbar button keeps the light look's blue.
  - The rulers and toolbars are on the window's background colour. Menus, the status bar and plain
    windows are a little lighter.
  - Icons are pictures from `assets/Icons/` (F100, Bold outline style), not drawn by code. Each shape has a
    bright fill inside a dark outline: the outline shows on light, the fill on dark. There are no separate
    inks.
  - Greyed icons are the same picture in greys, from `bars.greys` (grey = black + lightness * percent:
    light 110 and 53 %, dark 60 and 40 %).
  - At 16, 24 and 32 pixels, at least 7 % of each icon's square has 3:1 contrast or more on every bar face,
    and on the picked row. The light look's picked row (mid blue 48,150,250) asks 1.5:1 instead, as even
    white is only about 3:1 there. Greyed icons ask 8 % at 1.8:1; they are meant to be fainter than lit.
  - `plain_window::EDGE` is gone (F94f). Red Eye and the eraser take the edges of their
    previews and buttons from `windows.edge`, the same greys as `bars.field_edge`.
  - Tests: `tests/app_dark_mode_bars.rs` (bars); `tests/app_icons.rs` (icons, which look at pixels).
- `src/app/colours/text.rs` has the colours of Help, About, the wave under wrong words, and the Spelling window, its Spell Checker page and the template windows. `colours::text::of(ctx)` gives the one in use. The Spelling window, Spell Checker page and template windows otherwise use the `windows` and `first_screens` sets. Values are light / dark:
  - About name: grey 20 / 245.
  - Ink (headings, text): grey 30 / 230.
  - Soft (version line): grey 60 / 205.
  - Quiet (shortcuts, help lines): grey 95 / 170.
  - About edge: grey 120 / 120.
  - Wave under wrong words: 214,30,30 / 255,105,105.
  - Wrong word in the Spelling window (`wrong_ink`): 200,20,20 / 255,105,105.
  - Line round Optional Details (`details_edge`): grey 180 / 110.
- Test: `tests/app_dark_mode_text.rs`.
- `src/app/colours/page_editor.rs` has the stage, the scroll bars and the page tabs. `colours::page_editor::of(ctx)` gives the one in use. Values are light / dark:
  - Stage: 220 / 24. The dark stage is darker than the window (32), so object outlines stand out.
  - The person's own stage colour from Preferences is used in both looks.
  - The default grey (220,220,220) counts as "not picked", as the settings file has no line for it. So that exact grey cannot be picked in dark.
  - The page icon in a tab is the same in both.
- `src/app/colours/first_screens.rs` has the Welcome screen, the lilac windows, the thumbnails and the small boxes. `colours::first_screens::of(ctx)` gives the one in use.
  - Lilac becomes dark purple. Panel and sheet are grey 32.
  - The two Welcome notes stay coloured paper with black words, a little dimmer.
  - The picked thumbnail's name is on a darker blue (20,66,122), and the warning sign a darker orange. Both because white words need 4.5:1.
  - Thumbnail pictures and the sheet that stands for a missing one keep their colours.
- Test: `tests/app_dark_mode_start.rs`.
- Dark also puts egui's own dark look under that background and those words.
- Light is egui's own light look, untouched.
- `src/app/colours/windows.rs` (F94d): a light set and a dark set for the windows. `colours::windows::of(ctx)` gives the one in use.
  - Main values: face (window) light 245, dark 45; field light white, dark 28; words light black, dark 230; picked row light blue 48,150,250, dark 20,66,122; edge light 160, dark 120.
- Decisions:
  - Checkers behind previews stay white and grey in dark. A preview keeps its true colours.
  - Swatches are unchanged. The blue tint over a picked picture is unchanged.
  - Disabled words are fainter on purpose: at least 3:1 contrast. Other words are at least 4.5:1.
- Test: `tests/app_dark_mode_windows.rs` checks contrast in each window, known light colours, and that previews and a swatch are pixel-equal in both looks. It needs F94b's dark window frames on main.
- `src/app/colours/parts.rs` (F94f, new): colours used in one window only. `colours::parts::of(ctx)` gives the one in use. Values are light / dark:
  - Ring round a picked or pointed colour (colour button): black / grey 230. A thin line inside it is transparent / black, so the ring shows on a white swatch in dark.
  - Divider in Import Page: grey 150 / 90.
  - Move Up and Move Down (Organize Pages): arrow 40,120,215 / 110,175,255. Arrow that cannot be pressed: grey 165 / 120. Its words: grey 150 / 230. Egui fades the words, so they are set brighter in dark.
  - Print Preview, round the sheets: grey 150 / 24. Sheet edge: grey 90 / 90.
  - Shadow Settings, dial edge under the pointer: grey 60 / 200. Dial dot: 44,104,190 / 100,165,245.
- Decisions:
  - Print Preview's sheet stays white in both looks, and what is said on a sheet that cannot be drawn stays black.
  - The crop box, Red Eye's selection box and the eraser's brush outline and brush preview are the same in both looks. They lie on a picture, so they are black and white, and show on any.
- Test: `tests/app_dark_mode_last.rs` (F94f, 3 tests). Words are 4.5:1 or more in each window in dark, and 3:1 or more for greyed ones. It failed on the old source in dark and passes now. Pictures of the crop, Red Eye, eraser and preview sheet are pixel-equal in both looks.
- Test: `tests/app_dark_mode_publish.rs` (T64, 5 tests). Print, Print Setup and the Publish windows (images, PDF, HTML) in dark: words 4.5:1 or more, greyed words 3:1 or more. Nothing had to change.

### What does not change

- The page, saved files, exports and prints do not take colours from `colours.rs`.
- The crash message window stays light. It is a separate process.

### Known gap

- Done (F94b): the menus, toolbars, status bar, rulers and the frames of the plain windows.
- Done (F94e): Help, About, the wave under wrong words, the Spelling window, its page in Preferences, Clipart Search, Stock Photo Search and the template windows.
- Done (F94d): Preferences, Page Settings, the picture picker, Customize, the font list, Image Effects, the Drag and Drop Assistant and Text Properties.
- Done (F94c): the stage, scroll bars, page tabs, first screens and small boxes.
- Done (F94f): what is inside the other windows, the last of them. Parts with one window's colours are in `parts.rs`.
- Left, two preview edges only: the edge line in Photo Properties (`src/app/picture_properties.rs`) and Adjust to Fit (`src/app/adjust_to_fit.rs`) is a fixed grey 120. It is the same in both looks. Plan C15 takes it from `windows.preview_edge`.
- Done (T64): Print, Print Setup and the Publish windows (images, PDF, HTML). Nothing had to change.
- Fixed colours kept on purpose: checkers, pictures' white tint, the page icon in Open, Welcome's paper notes and shadows, the licence badge, the extras' badge, and the crash message window.
