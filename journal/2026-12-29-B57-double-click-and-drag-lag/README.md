# B57: double-click and drag lag on a heavy page

The window waited for the Properties preview to finish with the page renderer. Now it shows the page it already has, when the page has not changed.

## What this task was

- B57 is a second copy of B44, the parent of B44a to B44d. C14 filed it again when it split the drawing file.
- It repeats two of B44's parts: B44b (double-click) and B44c (drag).
- Why their checks missed what was left:
  - The B44b test uses a page with one photo. It takes the best of five tries.
  - The B44c drag check only drags at Fit All. It never double-clicks.
  - The heavy-page speed table timed double-clicks only until the window was there. It did not time them while the Properties preview was drawn.

## Reproduced first

- Run on main's code, on 2026-12-29. Release build, AMD Radeon 8060S, load 25 to 35.
- The lags as reported are gone on main:
  - Drag check passes. Slowest frame 7.5 ms (one object) and 9.0 ms (ten objects). 205 frames each.
  - `app_double_click` passes. Large photo: 1.3 ms best and 1.8 ms worst of five.
- What was left on main: after a double-click, the window's frame stood still while the preview's thread had the page renderer.
  - A temporary timer round measured that wait on main's code: 7.2, 12.0 and 14.8 ms in 3 of 4 runs.
  - The new test `the_window_does_not_wait_for_a_busy_page_renderer` failed on main's behaviour: "the frame took 400.622372ms". Another thread had the renderer for 400 ms.
  - To get main's behaviour, a temporary switch turned off the new branch. The test passes after the fix.

## Cause

- The preview in Properties is drawn on a thread that uses the same page renderer as the page.
- The window's page drawing waited for that thread. It waited even when the page had not changed.
- B55 saw the same wait on software graphics: 109 ms, up to 4.6 s.

## Fix

Fix in src/editor/render/screen.rs, with a new field in src/editor.rs and src/editor/render.rs.

- When the renderer is busy, and the page, the zoom and the part in view are all as last shown, the window shows the picture of the page it already has. It looks again 10 ms later.
- When any of those three changed, the window waits as before. So an old page is never shown.
- A second test, `a_changed_page_is_drawn_anew_after_the_wait`, checks that.

## Checks

- New speed check `a_heavy_page_is_smooth_with_shadows_and_zoomed_in` in tests/speed.rs. It is ignored by default. It needs a graphics card and a release build.
  - It drags a photo, a photo with a shadow, a text with a shadow and ten photos. Each is dragged at Fit All, 100 %, 200 % and 400 %.
  - Each may be tried 3 times, because other programs hold up single frames.
  - Then 20 double-clicks, timed for 0.3 s after the window is there.
  - At most two of the 20 double-clicks may have a frame of 16 ms or more.
  - 3 runs of 3 passed with that limit: 2, 1 and 0 slow double-clicks, the longest frame 53.8 ms.
  - Before the spec review it judged only the middle one of the 20. The numbers below are from 3 runs then, which passed too.
  - Slowest frame of a passing drag: 5.7 to 15.5 ms.
  - Slowest frame of a double-click: middle 3.3 to 5.5 ms. Worst 25.1 ms and 40.9 ms, and once 5911 ms.
  - Some first tries had one frame of 16 to 37 ms.
- The machine was swapping: 34 GB in swap, load up to 50. Slow first openings had 8 page reads from disk each.

## Tried / found on the way

- The first version of the new check pressed where the text was before the zoom. So it bent or turned the text instead of moving it. It now looks the spot up again, and checks that each drag was a move.
- The 5911 ms frame was not seen again in 5 more runs: 200 double-clicks, with a watcher thread. Its cause is not proven.
- One hitch repeated in those 5 runs. At the 20th double-click, a frame took 37 to 60 ms in 3 of 5 runs.
  - It comes when the card's picture room is full and a new renderer is made.
  - The window then waits inside the graphics library.
  - Two of the three were in the test's own wait for the card, which the app does not do.
  - For B55 and B59.
- One jump of the zoom to 400 % on this page, and back to Fit All, holds the window 2.5 to 5.6 s. Nearly all of it is the window's own work. For B46 and B58, and F96 and F101 for the picture copies.
- Bending a ribbon text with a shadow at 100 %: middle frame 12.6 ms, and one frame of 210 ms (card). Like resizing and turning, for B51.

## Spec review

- Fixed: the new check could pass with up to nine slow double-clicks. Now at most two may be slow.
- Left: a drag passes when one of three tries is smooth. Its comment now says so.
- Left: single hitches after a double-click remain. They are in B55 and B59.
- No drag code was changed: the drag lag was already gone on main.

## Decisions

- Wait rather than show an old page when the page changed.
- A new test, rather than a change to the B44c check.

## Follow-ups

- B55: the window no longer waits on the renderer while the page is unchanged. Measure again first. What may be left: a wait inside the graphics library, and a page that changed meanwhile.
- B58: one zoom jump to 400 % and back holds the window 2.5 to 5.6 s.
- B59: at the 20th double-click, a new renderer when the card's picture room is full. A frame of 37 to 60 ms.
- B51: bending a ribbon text with a shadow at 100 %, one frame of 210 ms. Resizing and turning a photo with a shadow.
- B46: the zoom itself. F96 and F101: the picture copies made again when zoomed in.
- B44a1 and B44d1: the parts of B44 still open, as B44's note says.

## Not verified

- A real screen and the person's own scrapbook. The frames are drawn into a texture.
- Windows and Mac. No such machine here.
- A quiet machine. The runs were on a busy one: swapping, load up to 50.
- The cause of the 5911 ms frame.
- No debug build was timed.
