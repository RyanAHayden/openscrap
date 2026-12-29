# B46: smooth zoom with shadows

Asked: zooming on a heavy page with shadows is not smooth. Slow frames came at each notch of the wheel.

## Shown first

- Reproduced before the fix, on main's code. `cargo test --release --test speed -- --ignored --nocapture`, Zoom row, 200 frames, machine load about 32.
  - Middle frame 303.3 ms (shadows 228.3, card 67.9).
  - Slowest frame 1426.0 ms (shadows 623.1, fitting 716.0).
- The new checks were built against main's code. Both fail there, before the fix.
  - `zooming_on_a_heavy_page_is_smooth` in tests/speed.rs: "the slowest frame took too long: 1052.0 ms".
  - tests/editor_zoom_shadows.rs: "zoomed in: the shadows were not stretched".

## Cause

- Each notch made all shadows again on the App window's thread.
- New sizes of pictures filled the graphics card's room. So the page renderer started anew and got all pictures again.

## Change

- While zooming, and until 0.15 s after the last step, shadows and photos are drawn from the sizes that are there, stretched. Code: src/page_render/follow.rs.
- Sharp shadows and copies are made beside the App window, not on its thread.
- When the card has no room left, a second page renderer is filled beside the window, in parts, and swapped in. Code: src/page_render/next_card.rs.
  - It is swapped in only once the page is still and everything it needs is made.
  - At most 8 fills for a page that stays as it is.
- Each drawing sends the card at most 16 MB.
- Publishing, printing and thumbnails do not go through this.

## After the change

Same checks, same machine, load 30 to 40.

- Zoom, full table: middle 5.9 ms, slowest 10.1 ms.
- Zoom, check alone: middle 5.6 ms, slowest 9.0 ms. No frame of 16 ms or more.
- Get sharp after a zoom: slowest 15.5 ms and 15.7 ms, in two runs.
- Scroll at 300%: slowest 7.7 ms and 9.3 ms (main 8.1 ms).
- Both tests pass.

## Tried and failed

- Sending all 240 MB in one go, beside the window, stalled the App window 680 to 890 ms. So it goes in parts.
- Filling during a scroll at 300% gave 12 to 22 late frames of 200. So it waits until the page is still.
- A shadow that the full card could not take was left out of the refill. The refill then ran for ever. Now it is asked for by its sharp size, and fills are capped.
- Earlier runs the same day saw single frames of 90 to 600 ms, once 1300 ms, while the card was being filled, on a loaded machine. Not seen in the last two runs. Not proven gone.
- A thumbnail-during-refill test was written and removed. It passed without the fix too. The unit test `one_that_comes_too_late_is_told_of` in src/page_render/next_card.rs covers it instead.

## Spec review found

- A refill that came too late or failed left the page stretched until the next change. Fixed: the page is drawn again.
- A shadow out of view that exists in no size is still made on the App window's thread. As before. Left as it is.

## Decisions

- Photos are stretched too, not only shadows. Sending their new sizes was the other half of the slow frames.
- The same is used after a scroll or an edit when the card is full. So a new photo can show less sharp for a moment.
- Two extra speed rows show what the fix costs elsewhere: "Get sharp after a zoom" and "Scroll at 300%".
- tests/editor_picture_loading.rs now waits for the page to get sharp after a zoom before it compares.

## Not verified

- The look on a real screen, by a person.
- Other graphics cards than this machine's (integrated AMD).
- Frame times on an idle machine. Other work was running all the time.
- Whether the late frames seen while the card was filled are gone. Not seen in the last two runs.
