# B67: the first drawing before the window

Task: on Windows without a graphics card, the App window stands still about 2.6 s after it is first visible, even with an empty scrapbook. Find the cause and fix it.

Result: fixed. The check that failed on main now passes. The window appears later, by about the time it used to stand still.

## Cause

- eframe shows the App window about 9 ms into the first frame, once that frame is handed over, not when it is drawn.
- The software renderer (WARP) then still has the page renderer's drawing to do. The window answers nobody until it is done.
- The very first page drawing on a device takes 2.2-2.9 s. The same drawing later takes 0.4 s.
  - Most likely it makes its programs then. A tiny 64 px warm-up drawing took 2.6-2.7 s; its repeat took 5-10 ms.
- Second cause: each redraw of the App window's own part took 0.21-0.24 s (off screen, empty scrapbook, 1000 x 720).
  - It painted the same area three times: window background about 110 ms, stage colour about 87 ms, and the page's picture about 85 ms. The picture hides the other two there.
  - The first wait held about two such redraws.
- Measured with timing lines in the app and in a copy of egui-wgpu.

## Fix

- (a) New `src/app/first_frame.rs`, called from `src/app/window.rs`. After the first frame's page is handed over, it waits until the page is drawn (20 s at most) before the App window is shown. This covers all graphics cards, so a Mac too.
- (b) `src/editor.rs` and `src/editor/render/screen.rs`: the stage colour is no longer painted under the page's picture when that picture covers the stage.

## Cost

- The window appears later, by about the time it used to stand still.
- Seen after about 1 s before, 3.4-4.3 s after (software renderer).
- On this machine's AMD card, the test's first page took 79 ms in a debug build. Most of that was not the wait.

## Before the fix

- Check fails on main (build of 7e3da22, `window_windows.py`).
- Windows VM, empty scrapbook: 2583 and 2488 ms (limit 500).
- Throwaway VM: 3259 and 3102 ms. Later, under heavy host load: 3769 and 3629 ms.

## After the fix

- Throwaway VM, same check, empty scrapbook: 375, 379, 360, 413 ms. Passes. No other wait over 175 ms.
- Wait only (a), without (b): 443-547 ms, on both sides of the limit.
- Pictures of both scrapbooks were looked at. Stage colour and page are right.

## Photos

- 40 photos of 6000 x 4000, watched 20 s, throwaway VM, two runs each.
- Before: first wait 7.8 and 5.8 s, then nearly every redraw 0.8-1.05 s.
- After: first wait 2.75 and 2.70 s, then nearly every redraw still about 1.0-1.05 s.
- Those redraws are the page drawn anew in software as photos come in. Not changed.

## Machines

- The Windows VM on the desktop was the first target. It was stopped from outside when the desktop ran out of memory, during the first timing run.
- Its memory stayed short (swap full), so it was not started again. The lock was released.
- The rest ran in a throwaway VM from the same image on the run machine: Windows Server 2025, 4 processors, 4 GB, no graphics card. Removed afterwards.
- The throwaway VM is about 1.25 times slower than the Windows VM on the same check.
- The host was busy (load 13 to 68).

## Tried, did not help

- Only a warm-up drawing before the window: still 1.2-1.6 s. Not needed once the first page is waited for.
- Drawing once with egui's own programs first: 6 ms, so not the cause.
- A frame latency of 2.
- `WGPU_DX12_USE_FRAME_LATENCY_WAITABLE_OBJECT=DontWait`: removes the later waits, not the first.

## Test

- `tests/window_first_frame.rs` checks that nothing is left to draw after the wait.
- It passes here on AMD and passed in the VM.
- It does not fail on main as such, because the function is new. It calls the wait itself, so it does not notice if `src/app/window.rs` stops calling it. The proof is `window_windows.py`.

## Files in this folder

- `go.py`: starts `window_windows.py` in the VM's own session and prints its log. Needs `reg.ps1` run once first.
- `reg.ps1`: run once before `go.py`.
- `probe.diff`: timing lines and the first warm-up.
- `probe-window.diff` and `probe-egui-wgpu.diff`: timing of each step of a frame.
- `pieces.rs`: times each piece egui paints.

## Left on the Windows VM

- A test folder named t73 (programs, test scrapbooks), and maybe a scheduled task named b67.
- To delete when the VM next runs.

## Not verified

- The Windows VM itself after the fix.
- What the 2.7 s first wait with 40 photos is made of. Likely the page drawn anew with the first photos and texts; not measured.
- A Mac. T76 measured 142 ms with an empty scrapbook and 283-436 ms with 40 photos at the same moment. The wait should cover the page's part, but this was not measured.
- Windows 10/11, and a real graphics card on Windows.
- Why WARP needs 2.6 s is inferred to be program making.
