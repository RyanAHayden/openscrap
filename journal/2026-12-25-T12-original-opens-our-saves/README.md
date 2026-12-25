# T12: open openscrap's saves in the original

Checked whether Scrapbook MAX! 2.0.7 opens project files that openscrap saves, and whether its own re-save matches ours.

## What I did

- Made four edited project files with a throwaway test (not committed), from copies of the original's own saves:
  - a moved photo (R2 `s-photo`)
  - edited caption text (R12 `r12-text`)
  - a new photo and new journal text (`s-photo`)
  - a refitted group (one member of `Group1` in R12 `r12-pic` moved)
- Ran the original in a private headless sway (`WLR_BACKENDS=headless WLR_RENDERER=pixman`, 1280x900), with rootful Xwayland on `:37` and `wine explorer /desktop=sb,1270x860`.
  - Used a copy of the Wine prefix at `context/wine-t12`.
  - A project opens straight from the command line: `... "Scrapbook MAX!.exe" "Z:\path\to\name.sbm"`.
- Input used python-xlib XTEST. Screenshots came from `import -window root` and are in `context/screenshots/t12/`.
- Each file opened without an error. The screen showed each object where the file put it.
- Re-saved each opened file with Save As, then compared with ours.
- Differences found and fixed (details in `research/project-writer.md`, section "Checked against the original (T12)"):
  - New journal text: line spacing, `CharSet` and the font height formula.
  - New picture: `SourceWidth`/`SourceHeight` written as the picture's pixel size. Added `ProjectPages::save_in(folder)` for this.
  - Numbers: the original prints 16 significant digits. Numbers worked out on save are now rounded to match.
- Fields the original always rewrites, so they were not fixed:
  - An empty `Typeface` becomes `Arial`. The control is the original's own untouched `r12-text`, which also gets `Arial`.
  - A plain Save writes `Thumbnail` as a full path.
  - A caption's `TextWidth` is not recomputed when only its text changed.
- After the fixes, the original's re-save is byte for byte ours for the moved photo, the new photo with journal text, and the refitted group. The caption edit differs only in `Typeface`.
- Journal text added in the original's own UI (toolbar Journal button, then OK in Journal Text Properties) gave the default object to copy.
- Added tests in `tests/project_model.rs`:
  - `new_journal_text_and_pictures_get_the_defaults_the_original_writes`
  - `numbers_worked_out_on_save_have_16_digits_as_the_original_writes`
  - `edits_save_as_the_original_saves_them_again_when_present`

## What failed or got in the way

- Ctrl+S did nothing on an unchanged project, because Save is greyed out. Save As was used instead.
- The Journal Text Properties dialog opened partly off screen. It had to be dragged by its title bar.
- I moved an open project's folder away. The original's Save As then failed with "Error copying files: Code = 1", because it copies `Resources` from the open project's folder. Putting a copy back fixed it.

## Left behind

- `context/wine-t12` (prefix copy), `context/dumps/t12/` and `context/screenshots/t12/`. All are git-ignored.
- The empty `tappjournal` folder made by the failed Save As was removed from the Documents Projects folder.
- All `Copy of ...` folders were moved into `context/dumps/t12/resaved/`.
- My sway, Xwayland and wineserver are stopped.

## Not verified

- Whether the original refits a group's box itself when a member is moved in its own UI (only checked that it keeps the box openscrap wrote).
- New captions and ribbon text: openscrap makes new text as journal text only, so their defaults were not compared.
- New photos' other defaults were compared only through the original's re-save of openscrap's object (it kept them), not against a photo added in the original's own UI (its photo dialog was not driven).
- Fonts other than the default and sizes other than 12 pt for the height formula; pages at other resolutions.
- The edited caption was shown stretched to its old box (StretchTextToFit), as the original does with its own caption. Whether the original would also resize the box when the text is edited in its UI was not checked.
