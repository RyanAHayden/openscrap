# B87b: Properties of a photo still being read open at once

Result: a double-click on a photo still being read opens Photo Properties at once. It says "Loading the picture...", Crop is greyed, Cancel works, and it gets the photo when it is there. The preview is never an empty box.

## Found

- Reproduced first, on main's code with only the new tests added:
  - `cargo test --test app_double_click` FAILED, 4 of 11:
    - `a_photo_that_is_not_read_yet_opens_at_once` and `properties_of_a_photo_that_is_not_read_yet_can_be_cancelled`, with "no window yet"
    - `a_picture_that_cannot_be_read_says_so`, which does not say "The picture cannot be read."
    - `the_preview_of_a_picture_the_page_shows_is_never_empty`, with "a photo, frame 0: [255, 255, 255, 255] is not red"
- Cause: `take_double_clicked` in src/editor/pictures.rs held the double-click back until the picture was read. Object > Properties then waited on the App window's thread for it.
- The preview showed only checkers until its first drawing.

## Fix

- The window opens at once and asks for the picture in each frame until the page has it.
- Object > Properties and Adjust Color work the same way.
- Until the preview's first drawing is done, it shows one of two things:
  - The object cut out of the page's own texture (src/editor/render/on_page.rs), when the page shows all of it. It is uncovered and unchanged.
  - Else a coarse copy of the picture of at most 384 px (src/app/picture_properties/preview/first.rs). It has the picture's colours, crop, flips, transparency, shape and eraser, but no shadow.
- While a file is read, the preview shows the page's grey (228).
- OK, Transparency, Custom shape, Shadow and Change Picture stay usable while loading. None of them needs the picture. Only Crop, and a paper scrap's pattern dragging, need it.
- A missing file says "The object's picture is not found." These are the words Effects already uses.
- A broken file says "The picture cannot be read."
- The coarse copy is also what Adjust to Fit and a newly picked picture show first, as they share the preview.
- A text filled with a picture that is still being read opens its Properties at once too. The same wait held it before.

## Tried

- First, the coarse copy was shown before the file's reading was all done.
- tests/app_adjust_to_fit.rs `a_large_photo_is_read_beside_the_window` failed 5 of 5, as OK still waited then.
- Now the coarse copy is shown when reading is done.

## Decided

- The window opens on the press, with the picture still loading.
- Crop and pattern dragging are greyed until the picture is there. Nothing else waits for it.
- Missing and broken files get their own words, the same as Effects.

## Checks

- Debug build, Linux, AMD card. All pass:
  - lib tests (121)
  - app_double_click (11)
  - app_double_click_press (9)
  - app_picture_properties (13)
  - app_adjust_to_fit (8)
  - app_paper_scrap_pattern (6)
  - app_text_properties (15)
  - app_add_pictures (20)
  - app_dark_mode_last (3)
  - app_dark_mode_windows (3)
  - stock_photo_search (19)
- The loading, first, own, broken and missing states were looked at in pictures, from a throwaway test. The test was removed.

## Spec review

- Fixed: a photo with a shape or erased parts, partly out of view or under another object, showed uncut in the coarse copy. The copy is now cut by both. New test `the_first_preview_is_cut_as_on_the_page`: failed before ("a photo, frame 0", red where it is cut away), passes after.
- Accepted: the coarse copy has no shadow. It lies outside the picture, and comes with the preview's own drawing.
- Kept: a newly picked large picture says "Loading the picture..." too. Its preview was an empty box as well.
- Checked again after this fix: lib tests, app_double_click (12), app_double_click_press, app_picture_properties, app_adjust_to_fit, app_paper_scrap_pattern.

## Process note

- Some source and test edits were made with small scripts, against the brief.

## Not verified

- A real mouse in the real app window.
- Windows and Mac.
- A machine without a graphics card.
- The look in dark mode, by picture. The words are a fixed dark grey, and the checkers and frames are light there too.
