# R23: the wait as Adjust to Fit opens, on Windows

Research only. No product code changed.

The wait is the software renderer (WARP) drawing the Adjust to Fit preview on Windows without a graphics card. It is not openscrap's code, and not the reading of the file or the upload. With a graphics card on Linux, the longest frame in Adjust to Fit is 11.5 ms. So no fix task was filed.

The full numbers are in `research/gui-stack.md`, section "The wait as Adjust to Fit opens (R23)".

The timing tool is `zz_r23_timing.rs`, in this folder.

## What I did

- Wrote `zz_r23_timing.rs`. It drives the App in egui_kittest with its own renderer, which times each part of a frame.
  - Page 8x8 in, with one empty 3x3 in photo frame.
  - Window 1000x720.
  - Noise JPEG at 1200x800 and at 6000x4000.
  - No swapchain, present or vsync. Release builds.
- Linux:
  - Copied it to `tests/`.
  - Ran `cargo test --release --test zz_r23_timing -- --nocapture`.
  - `R23_PHOTO=6000x4000` for the large photo.
  - Also ran the same binary on the desktop, on its RX 9070 XT.
- Windows:
  - Built with `~/.cargo/bin/cargo test --release --target x86_64-pc-windows-gnu --test zz_r23_timing --no-run`.
  - Put Microsoft's `dxcompiler.dll` and `dxil.dll` beside the exe.
  - Ran it in the windows-vm over ssh.
- Real App window on Windows: the instrumented build, driven by `ui.py` from T59. Window 1280x800, 1200x800 photo, a scrapbook with an empty photo frame.
- The preview's own times came from temporary timing lines in the product code. Removed again, not committed.

## What it showed

- Ours (running the app and egui) is under 1 ms a frame in the real window.
- Upload is 0.0 ms on Windows, and 0.1 ms at most on Linux.
- Drawing is the whole slow frame. On WARP, the first pick took frame 438: 437 ms in drawing. Tessellate 0.2, buffers 0.1, submit 0.3, waiting for the device 437.
- The preview on its own thread, on WARP: 363-410 ms of it is waiting for the drawn pixels to be read back.
- On Linux with a graphics card (RX 9070 XT and 8060S), the preview takes 7 to 34 ms, and the longest frame in Adjust to Fit is 11.5 ms.
- The spec review found the first "no frame over 10 ms" unproven: the tool printed late frames only over 30 ms. It now prints each stage's longest frame. I reran both cards, both photo sizes.
- The real window's longest wait on Windows: 950, 1017 and 1042 ms in three picks. The window's own frame queues behind the preview drawing on the same software renderer.

## B47's test on Windows

- `a_large_photo_is_read_beside_the_window` measured 17.0 ms against 16 ms in the T59 run.
- Two reruns passed. One failed (Adjust to Fit 54.6 ms, New photo 96.7 ms) while the host was at load about 19 on 16 cores. Windows Defender was active in the VM.
- The slow step is the first one after OK, the one that opens the window. Opening the picked file took 0.3-44 ms.
- The test is wall-clock time and leaves out drawing. So the 17.0 ms was most likely a busy machine, not a freeze of its own.
- Filed T63 (low): make the test hold under load.

## What failed or misled

- Plain `cargo` could not build for Windows, because the target was not installed. `~/.cargo/bin/cargo` works.
- The windows-vm was held by lumen at first. I waited for the lock, then took it as openscrap. The VM was stopped, started and stopped again. The lock was released.

## VM state

- Removed from the VM:
  - `C:\t59`.
  - The scheduled task `r23`.
  - `small.jpg` in Pictures.
  - The openscrap settings folder in AppData\Roaming. This run created it.
- Not touched: the openscrap content folder in AppData\Local.
- Removed on the desktop: `~/.cache/openscrap-r23`.

## Noticed, not changed

- A Windows build warns `variable does not need to be mutable` at `src/app/page_dialogs/theme_page.rs:35`.

## Not verified

- A graphics card on Windows, and Windows 10 or 11.
- NVIDIA and Intel graphics.
- macOS.
- The real App window with present on Linux. The timing tool has no swapchain, present or vsync.
- The real Windows window's wait split into upload and drawing.
- Change Picture and New photo frames with this tool. Only picking for an empty photo frame was timed.
- Which part of B47's slow step stretches under load.
