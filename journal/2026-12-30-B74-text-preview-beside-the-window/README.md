# B74: A text's preview is drawn beside the App window

Result: a text's preview in Text Properties is drawn beside the App window, as a photo's is. The App window no longer waits for the page renderer while it is drawn. Checks pass on Linux. The time on a Mac is for T87.

## Found

- A double-click on a text held the App window up 46 ms on GitHub's Mac (T79).
- Cause: the text's preview was drawn and read back from the graphics card on the App window's thread.
- Reproduced first, on main's code with only the tests and a test helper added:
  - `cargo test --lib preview::beside` FAILED on main, before the fix, 2 of 2, both with "the App window waited for the page renderer".
  - `text_properties_opens_while_the_page_renderer_is_busy`
  - `a_texts_preview_follows_what_is_typed_beside_the_window`
  - Another thread holds the page renderer while the App window draws its frames. No frame is timed: the holder lets go when the frames are done. It gives up after 20 s only so that a failing test ends.
- After the fix both pass, in 0.2 s.

## Fix

- `draw_object` in `src/app/picture_properties/preview.rs` draws a text always on a thread of its own, as a photo's first drawing is.
- One drawing at a time. Meanwhile the last preview or the checkers stay.
- When a drawing is done, the newest words are drawn next. Those typed in between are skipped.
- An unchanged text is not drawn again.
- A drawing that panics is not tried again for the same text, since it would loop for ever. The plain letters show instead.

## Tests changed

- `app_text_properties` (the_windows_are_drawn) and `app_dark_mode_windows` wait until the preview shows the words.
- `app_double_click` waits for the graphics card to finish the page's first drawing before it clicks. That first drawing is not what is timed. So a lower number on the Mac may not all come from the fix.
- The limit was not raised.

## Checks

Debug build, AMD card, Linux. All pass:

- app_double_click, app_text_properties, app_dark_mode_windows, app_dark_mode_text, app_help, app_context_menus, app_first_text_window, app_picture_properties, app_adjust_to_fit.
- In app_double_click, the text's best frame was 2.3 ms, the empty photo frame's 2.7 ms, and shrinking a photo 49.6 ms. These are debug numbers, so not comparable with T79's release numbers.

## Decided

- Photos and empty photo frames are left as they are. The task is about texts.
- T87 times the empty photo frame on the Mac.

## Process note

- The first test lines were put in with a small Python script, against the brief. The rest were put in with the edit tool.

## Not verified

- The time on a Mac. T87 reruns it there.
- A release build.
- Typing fast by hand in the real app.
- That a panicking drawing is not repeated. No test; checked from reading the code.
