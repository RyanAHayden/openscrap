# T90: Speed on your own full scrapbook: not checked, CONFIRM

Result: not checked. Your own full saved scrapbook was not tested, so T90 is not ticked. The two speed checks on the 40-photo test page pass again on today's code. Please run the check by hand.

- Why it was not run here: no agent can open your scrapbook.
- Why not tick it: B57's skipped check became T82, and T82's became T90. The same check would be filed again.
- Why run again: the code changed after T82 (B75 slow project file, B78 DirectX 12 on Windows, B73 build warning).

## Speed checks on code f88ded2

- Release build, machine load 10 to 15, 35 s, 2 passed. Run one after the other, so they do not disturb each other's timing.
- Command: `cargo test --release --test speed -- --ignored --nocapture --test-threads=1 --exact dragging_on_a_heavy_page_is_smooth a_heavy_page_is_smooth_with_shadows_and_zoomed_in`
- `a_heavy_page_is_smooth_with_shadows_and_zoomed_in`:
  - 0 of 20 double-clicks held a frame up. Slowest frame 3.0 ms.
  - Slowest drag frame, at Fit All to 400 %: 8.0 ms (ten photos, 200 %).
  - The check's mark for a slow frame is 16 ms.
- `dragging_on_a_heavy_page_is_smooth`: slowest 6.4 ms (one object), 7.0 ms (ten objects).

## Looking for your scrapbook

- Searched by name, size and date only. No .sbm file was opened.
- Run machine: personal folders (Documents, Pictures, Downloads, Desktop, sync, .local/share, .config) have no .sbm files.
- Desktop: the same folders plus Videos, files over 20 KB. Four found, largest 169 KB. All are small, and by their names they are test projects or a template. None looks like a full scrapbook (inferred from name and size).
- Not searched: work laptop, Steam Deck, test bench laptop, NAS. The MacBook is off limits to agents.

## Version to test with

- The newest published version, 0.1.0 (2026-12-28), is older than B57's fix (2026-12-29).
- 0.2.0 has the fix but is not published yet.
- So use 0.2.0 when it is out, or a build of main.

## Still open

- B76: one frame of about 39 ms on the first drag after many double-clicks.

## What you need to do

- Open your full saved scrapbook in 0.2.0 or a build of main.
- Double-click photos and drag objects in the page editor. Report any lag.

No product code changed.

## Not verified

- Your own full scrapbook.
- The real App window was not run again (T82 did). Only the off-screen checks ran.
- Windows and Mac.
