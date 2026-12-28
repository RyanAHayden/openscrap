# B48: the first text window no longer waits for the dictionary

Reported: the first Text Properties window of a run waited for the Spell checker's main dictionary.

## Measured before the fix

- With a dictionary of 60,000 made-up words, the first text window took 17 to 59 ms. This was found in B44b.
- That wait is now gone. See "Measured after the fix" below.

## Fix

- The main dictionaries are read on a thread beside the text window. The function is `spelling::prepare_beside` in src/app/spelling.rs.
- The window asks every 30 ms whether they are there. The function is `spelling::arrived`, called by `text_properties::show`.
- When they are there, the window looks its words up again. The red waves follow with nothing more typed.
- The Spelling button, and OK in Preferences after a spelling change, still need the answer at once.
  - They wait for the same reading. They do not start a second one. The reading is kept in a `OnceLock`.
- With no main dictionary to read, no thread is started.
- A dictionary that makes the reader panic counts as one that cannot be read. So the window does not wait for ever.
- The custom dictionary and the search for dictionaries in the folders still run on the window's thread. Both are small.

## Until the dictionary is there

- No word is marked.
- No slip is auto-corrected.
- A slip finished in those few hundredths of a second stays as typed, with a wave.

## Tests

- `a_large_dictionary_is_read_beside_the_window` in tests/app_spelling.rs.
  - It uses 60,000 made-up words.
  - It times the quickest of five new apps.
  - It times the longer of the two frames that open the window.
  - Limit in release: 16 ms. Limit in debug: the time reading alone takes.
- `the_spelling_button_waits_for_the_dictionary` in tests/app_spelling.rs.
- The `new_text` helper in those tests waits for the dictionary, using `Spelling::is_reading`.

## Measured after the fix

Release build, no graphics card used, busy Linux machine.

- Opening the window: 3.6 to 3.9 ms.
- Reading the dictionary: 19 to 23 ms.
- With the old waiting code put back, the same test fails.
  - Release: 20.6 ms.
  - Debug: 302 ms, against a limit of 229 ms.

## Timing of the window

- A new window shows in the second frame, not the first. egui measures the window first.
- So the test measures the longer of the two frames.
- Measuring only one frame was tried first. It gave the wrong answer, so it was dropped.

## Finding: the first window of a test process

- The very first text window of a test process still takes 41 to 46 ms. With the old code it took 65 ms.
- The dictionary is not the cause of that part. It is the list of the system's fonts, read twice, once for each user of it:
  28 ms in src/page_render.rs when the window is made, and 36 ms in src/text_metrics.rs in a later frame (timed with
  temporary prints). A run that showed a text before has read them already.
- The five-tries test does not guard it.
- Left alone here, as it is the page renderer's part and not the Spell checker's. Filed as B52.

## Not verified

- The real window, by hand.
- macOS. On Windows the two tests passed later, during F90.
