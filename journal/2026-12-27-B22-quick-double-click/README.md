# B22: a quick double-click opens a scrapbook, also when the computer draws slowly

In the Select A Scrapbook window a quick double-click now opens the scrapbook. Before, on a computer that draws slowly, it sometimes only selected it. Checked in the Windows VM.

## The cause

- egui gives each click the time of the frame it arrives in.
- It counts two clicks as a double-click only when they are under 0.3 s apart.
- In the VM, Windows' own software renderer (WARP) takes 0.3 to 0.4 s for one frame.
- When the second click's release lands in the next frame, the two clicks are 0.33 to 0.40 s apart on egui's clock. So they count as two single clicks.
- When both releases land in the same frame, it opens. That is why it was only sometimes.
- Example on the old code: 120 ms apart for real, 377 ms on egui's clock.

## The fix

- src/app/open.rs: `double_clicked` now decides the double-click.
- The second click came in after the frame before this one began. So that slow frame's time is not counted.
- After a first click the window keeps drawing for 0.3 s. So a long gap between frames means a slow frame, not a rest.
- Trade-off: with slow drawing, two clicks up to about 0.3 s plus one frame apart can count as a double-click.

## New tests

- `a_double_click_with_a_slow_frame_between_its_clicks_opens` in tests/app_open.rs. It failed on main: left None, right Some(".../Beach.sbm"). It passes now.
- `two_slow_clicks_on_a_scrapbook_only_pick_it` in tests/app_open.rs. Two clicks 0.5 s apart, with quick frames. It guards the other way. It passes on the old and the new code.
- `space_twice_on_a_scrapbook_only_picks_it` in tests/app_open.rs. The review found that Space, which also clicks a focused scrapbook, could open it when pressed twice. Only the mouse counts now.
- All 25 tests in tests/app_open.rs pass.

## Before and after in the Windows VM

Run in the Windows test VM: Windows Server 2025, debug build, page renderer off (`B22_NO_PAGES`), WARP drawing (`WGPU_BACKEND=dx12`). The gap is from release to release. "Opened" is read from the app's own print of the open file. The driver is `ui.py` in this folder. The builds had probe.patch applied, which prints each frame's time and mouse buttons. probe.patch is not in the product.

| Gap | Before the fix, on main | After the fix |
| --- | --- | --- |
| 120 ms | 1 of 3 opened | 3 of 3 opened |
| 200 ms | 0 of 1 opened | 1 of 1 opened |
| 60 ms | 1 of 1 opened | 1 of 1 opened |
| 1200 ms | 0 of 1 opened | 0 of 1 opened (right: two single clicks) |

- With Mesa's lavapipe and the unchanged renderer, a frame took about 12 ms. The old code opened at 120 ms on the first try. So slow frames are the only cause seen.

## Why the old checks missed it

- B6 and F19 were undo tasks in the page editor. Their checks are undo tests in tests/editor_open.rs. They never double-click in this window, so they could not catch it. The link to them in the task line is the runner's guess, not a real repeat.
- `the_window_works_with_the_keyboard_and_a_double_click` did cover a double-click. It used quick, even frames of 1/60 s. So it missed it too.

## What failed or misled

- The first VM session was cut short. Another project's test had the VM at the same time.
- A Notepad window that session opened came up over openscrap. It may have taken one of my clicks, at the place where the Open note was. openscrap was closed at once.
- The rest waited until that project's runner said the VM was free. Check the runner's status for "Apollo test host" before using the VM.
- With lavapipe the bug does not show. WARP is needed.

## VM state

- Removed from the VM: the test folder, the scheduled task, the Vulkan registry value, the test scrapbooks and openscrap's settings folder.
- The container was stopped again, as it was found.

## Filed

- B31 (low, after B22): the same flaw in the other places that open on a double-click. These are themes in Create a New Scrapbook, pages in Import Pages, pictures in the picture picker and an Empty photo frame on the page. It is not checked in a run.

## Not verified

- The VM run was before the last small change (only mouse clicks count, not Space). The tests ran after it.
- The unchanged build on WARP. It crashes there (B19).
- A physical mouse and a real slow graphics card.
- Windows 10 or 11.
- macOS.
