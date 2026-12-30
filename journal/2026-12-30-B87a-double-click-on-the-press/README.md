# B87a: A double-click on an object opens its window on the second press

Result: a double-click on an object on the page opens its window on the second press. The window is Photo Properties, Text Properties, or Select Photo for an Empty photo frame. Before, it waited until the button was let go.

## Found

- Reproduced first, on main's code with only the new test file added:
  - `cargo test --test app_double_click_press` FAILED, 5 of 7 tests:
    - `the_window_is_there_before_the_button_is_let_go`, with "no window for the photo yet"
    - `letting_go_over_a_button_does_not_press_it`
    - `the_button_still_held_drags_nothing`
    - `letting_go_leaves_the_words_ready_to_type`
    - `a_photo_that_is_still_read_is_not_dragged`
  - The two that passed on main check that no double-click is made where there is none:
    - `two_presses_far_apart_are_no_double_click`
    - `a_third_quick_click_is_a_first_one_again`
  - `an_object_with_no_window_is_still_dragged` was added after the fix.
- After the fix, all pass, 9 with the one from the spec review.
- Cause: `double_clicked` in src/app/open.rs is told of a click, and egui's click is the release.
- Earlier timings missed this:
  - B44b, B57, B74 and B79 timed or tested frames that begin at or after the release of the second click. Or they put press and release in one frame, as the helper `click` in tests/app_double_click.rs does.
  - B57's speed check in tests/speed.rs has the press and the release in two frames right after each other, and waits for the window only after both.
  - So the time the person holds the button down was in no number.
  - B44b's journal says `double_clicked` "adds no wait", counting from the second click's release.
  - research/performance.md also counts "from letting go of the second click".
  - The work after the release was made quick: the preview's shrinking, waiting for the page renderer, and the previews of texts and pictures. So the wait for the release was what was left.

## Fix

- New `double_pressed` in src/app/open.rs.
  - Same time and place rule as `double_clicked`: 0.3 s plus one slow frame, 6 points.
  - Used only by the page.
  - The lists still use `double_clicked`: themes, pages to import, the Picture picker and scrapbooks.
- New `SecondPress` in src/editor/pictures.rs.
  - Until the button is let go, the page does nothing with the press.
  - The hold covers a photo still being read, when there is no window yet.
- When the button is let go, the new window's text field keeps the keyboard.
  - Without this, egui took the focus away and typing went nowhere.
  - Seen by tracing the focus with that part turned off.

## Tried

- With the whole hold turned off, `the_button_still_held_drags_nothing` and `a_photo_that_is_still_read_is_not_dragged` fail. So the hold is needed.

## Decided

- The 0.3 s is counted from letting go of the first click to the second press.
- Side effect: click an object, then press again within 0.3 s at the same place to drag it. Its window opens instead of a drag. This follows from opening on the press.
- An object with no window, such as a plain colour, can still be dragged that way.
- If the press and release of the second click arrive in one slow frame, it opens in that frame, as before.
- src/app/open.rs was not in the task's file list. It was changed so the page and the lists share one rule.

## Checks

- Pass:
  - app_double_click (8)
  - app_double_click_press (9)
  - app_add_pictures
  - app_text_properties
  - app_picture_properties
  - app_adjust_to_fit
  - stock_photo_search
  - app_open
  - app_import_pages
- clippy and fmt clean.
- Debug build, Linux, AMD card.

## Spec review

- Fixed: when a slow frame brought the first click's release and the second press together, the window still waited for the second release. `clicked_and_pressed` in src/app/open.rs sees that now. New test: `a_slow_frame_with_the_first_release_and_the_second_press_counts`.
- Fixed: letting go over a button is now tested for the Empty photo frame's window too.
- Left: a click on an object and then a quick press at the same place on one of its handles or bend dots opens its window, and does not resize or bend. Two clicks there opened the window before too. It is the same choice as for a quick drag, under Decided.
- Left: the text field keeping the keyboard was not asked for in so many words. Without it, letting go would do something to the new window.

## Process note

- Some edits to src/app/open.rs went in with a patch file, against the brief.

## Not verified

- A real mouse in the real app window. Only the headless test window was used.
- Windows and Mac.
- Touch screens.
- The ignored speed tests in tests/speed.rs were not run again.
