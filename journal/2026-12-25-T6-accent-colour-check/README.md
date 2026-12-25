# T6: Check the extras accent colour against the original's UI colours

- No editor UI exists yet, so I checked against the original's own screens: the R4/R8 screenshots of
  Scrapbook MAX! 2.0.7 under Wine. Sampled pixels with ImageMagick: the Environment preferences' default
  Selected / Grouped / Pinned object colours and stage background, the Windows highlight blue, the welcome
  artwork. Table in `research/ui-colours.md`.
- Finding: magenta `#d02fc8` is far in hue from every editor colour (nearest: pinned maroon, about 46
  degrees), but white badge text on it had only 4.27:1 contrast. Darkened to `#b824b0` (same hue): 5.4:1.
- `tests/features.rs`: 3 tests lock this in: hue gap of 40 degrees or more from the selected, grouped,
  pinned and highlight colours; outline contrast 3:1 or more on the white page and grey stage; badge text
  4.5:1 or more.
- Looked at a mock-up: accent outline and badge drawn on a screenshot of the original's editor beside its
  selected-object colour (`context/screenshots/T6/accent-on-stage.png`, git-ignored). Clearly different.

## Not verified

- Colours on real Windows: the screenshots are from Wine, whose theme draws the highlight and dialog
  greys; the object colours are the app's own and should match.
- The accent inside openscrap's own editor: there is no editor UI yet to render it in.
- Users who changed the Selected / Grouped / Pinned colours in Preferences: only the defaults were checked.
