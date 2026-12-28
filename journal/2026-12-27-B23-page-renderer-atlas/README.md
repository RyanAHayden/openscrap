# B23: The page renderer loses pictures

The page renderer could leave out pictures. Changing page or scrapbook could lose a background or shapes. The builder for the built-in themes had a workaround for this.

## What was wrong

- vello keeps pictures of the last drawings in one atlas of at most 8192 x 8192 pixels.
- A new drawing's picture that does not fit beside them is left out, with no error.
- Only pictures unused for more than 2 drawings are thrown out.
- The app keeps one page renderer, so the problem can show when the person changes page or scrapbook.

## What was built

- Files:
  - `src/page_render/atlas.rs`: new. Runs vello's own placing code on just the pictures of each drawing, in step with the page renderer. It says in advance if a picture would be left out.
  - `src/page_render/gpu.rs`: starts a new vello renderer on the same device first, when the atlas check says a picture would be left out. It also starts one when vello throws old pictures out: it does so in no fixed order, so its places can differ from the ones the check finds.
  - `src/builtin_content/templates.rs`: the workaround is removed. Each page is no longer drawn with a fresh renderer.
- Tests: `tests/page_render_gpu_atlas.rs` (new), 4 tests.

## How it works

- Before a drawing, the atlas check places its pictures the same way vello does.
- If every picture fits, the page renderer draws as before.
- If a picture would be left out, or the check is unsure, a new renderer is started on the same device first.
- If the pictures of one drawing do not fit even a new renderer, it is not restarted again for the same pictures. Scrolling stays quick.

## Decisions

- Restart only when needed. A new renderer for every page was slower and not needed.
- No limit on total picture area. It cannot be exact, because packing leaves gaps.
- A page whose pictures do not fit even a new renderer still lacks them, as before. Filed as B29.
- Files in `assets/Templates` are not rewritten.

## Cost

- A new renderer took 0.13 to 0.21 s here in a debug build.
- Drawing the 12 theme pages in a row needed one restart.

## Checked

- Reproduced first, on the main branch's code, before the fix:
  - The theme pages check failed: "3 of 12 pages lost pictures".
    - Everyday Bright page 2: 66 apart.
    - Warm Craft page 1 and page 2: 190 apart.
    - Numbers are the largest colour channel difference, 0 to 255.
  - Two tests with 5000 x 5000 pictures failed too. The second picture was missing.
- Tried first, and did not reproduce: opening the themes' pages without a scrapbook. Their pictures were not found (names are `AutoPlay\Images\...`), so placeholders were compared.
- The test now makes a scrapbook of each theme, as File > New does, and asserts that no picture is missing.
- After the fix, with `OPENSCRAP_REQUIRE_GPU=1` so nothing was skipped:
  - All 4 tests in `page_render_gpu_atlas` pass:
    - Each theme page is within 1 of 255 of a fresh renderer's page. Not exactly equal: 6 of the 12 differ by 1, from rounding.
    - Big pictures, one after another.
    - An overfull drawing, then a normal one.
    - 40 random drawings in a row, each of 1 to 3 pictures out of 14, 500 to 4000 pixels wide. This one was written after the fix and not run on the old code.
  - `builtin_templates`, `page_render` and `editor_open` pass.
  - Clippy is clean.

## Review

- The first version trusted the check after vello threw pictures out. The review found that the check and the renderer could then drift apart. Now a new renderer is started. This was found by reading; no test shows the drift.
- A new renderer that failed to start left the check out of step. Now the next drawing tries again. No test covers this.

## Not verified

- By hand in the running app's window. The tests use the same page renderer code, not the window.
- Windows and macOS.
- The time of a restart in a release build.
- Whether dragging an effect on a page near the limit stutters from repeated restarts.
