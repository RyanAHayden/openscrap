# R24: the slow frame after the first large photo on Windows

Task: find out why the first large photo on a page holds the window up once on Windows with the software renderer (WARP). Found in T66.

Result: the wait is the window's very first drawing on a new graphics device. It is not the photo. The test should wait for that first drawing before it times anything. No product code changed. Follow-up: T78.

## Setup

- Machine: a throwaway Windows Server 2025 evaluation VM (dockur/windows) on the run machine.
  - 6 processors, 8 GB, no graphics card.
  - Adapter: Microsoft Basic Render Driver.
  - DXC v1.10.2611 dlls beside the exe.
- Build: release, x86_64-pc-windows-gnu.
- The VM and its disk were removed afterwards.
- The dockur image was left, because another task was using it.

## The slow step

- The frame after the first OK waits for the page renderer's lock (`view.lock()` in src/editor/render/screen.rs).
- Wait: 1.1 to 1.3 s.
- The lock is held by the Adjust to Fit preview (`PageDrawer::picture_of`). That preview waits to read its picture back.
- First preview: submitted to read back after 1.9 to 2.8 s.
- Later previews: 0.23 to 0.4 s.
- OK is pressed 0.7 s after the first preview starts.

## Why the first preview is slow

- It queues behind the window's very first drawing on the new device.
- That first drawing is of an empty page, with no pictures. It takes 2.5 to 3.1 s.
- `render_to_texture` returns in 40 to 65 ms. The wait comes after it.
- The test never waits for that first drawing. It calls `h.render()` only once the photo is on the page.
- So it is not the photo, not the copy, not the compare, and not room for pictures.
- The 2.5 to 3.1 s is most likely the renderer making its programs. This is inferred, not measured.
- It happens once per graphics device. The test makes a new device for each try.

## Table

Longest frame of the first OK. Best of 5 tries in the test. The limit is relative to reading the photo, about 0.45 s.

| Case | Longest frame | Tries | Result |
|---|---|---|---|
| As the test is, two runs | 1.09 s and 1.42 s | 1.1 to 2.2 s | Fails |
| First drawing waited for before anything is timed | 20 ms | 20 to 23 ms | Passes |
| Small photo (600 x 400) added and drawn first | 16 ms | 16 to 23 ms | Passes |
| Second OK, all cases | 4 to 9 ms | | |

- In the small-photo case, the small photo's preview took 2.6 to 2.8 s. The large one's took 0.32 to 0.43 s.

## Other things seen

- Every redraw of an 8 x 8 in page takes about 0.7 to 1.0 s in the software renderer. This holds with or without a photo.
  - Empty page: 0.73 to 0.80 s.
  - With a photo: 0.79 to 0.96 s.
- The first photo's page drawing costs the same as later ones.

## Tried

- Letting go of the lock before the read back (temporary change). It did not help.
  - Longest frame: 1.5 s (tries 1.48 to 1.69 s).
  - The wait is still in the app's frame.
  - So the wait is then in wgpu or the software renderer, on the one shared queue. Inferred; same as B55 and B66.
  - No product fix was filed for it.

## What misled

- The test times only `h.step`, not `h.render`. So the graphics work shows up wherever a frame happens to wait.

## Files in this folder

- `zz_r24_timing.rs`: the timing tool, not part of the product. It was tests/zz_r24_timing.rs while it ran. It adds photos as the test does and prints each slow frame. `R24_SMALL=1` adds a small photo first.
- `probe.diff`: the temporary timing lines and env switches. All were removed from the code again.
  - `R24_UNLOCK`: lets go of the lock before the read back.
  - `R24_WARM`: waits for the first drawing before the photo is added. This is the fix in the table.
  - `R24_SMALL`: adds the small photo first.
  - `R24_POLL`: in an earlier version of gpu.rs in this diff. It waits for the card after each render to texture.

## Follow-up

- Filed as T78. (`plan add` first refused it as the same work as R24, so it was added with `--force`.)
- The fix: the test waits for the window's first drawing (h.render right after the first h.run with the graphics card) before anything is timed.
- Not changed here. The research brief allows no code change.
- B67 has a note with the first-drawing timing.

## Not verified

- A graphics card on Windows.
- Windows 10 and 11. No machine was available.
- The real App window. twice.py was not rerun. Its first OK took 1 s against 0.33 s for the second OK, and that is not explained.
  - The real window has drawn long before the OK, so the startup drawing is not its cause.
  - R23 found its waits to be the preview and the window's drawing, on one software renderer.
- That the first drawing's time is shader or program making.
- The T66 note of an OK frame at 15 to 27 ms. Seen here: 16 to 23 ms.
- The single 1429 ms wait in T66. Not looked at.
- The whole test suite. No code was changed here, and the merge gate runs it.
