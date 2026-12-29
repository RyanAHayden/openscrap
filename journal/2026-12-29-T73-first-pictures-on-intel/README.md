# T73: first pictures on Intel, and Windows without a graphics card

Task: run the check B63 skipped. Start openscrap on a computer with an NVIDIA or Intel card, or on Windows or a Mac, and open a scrapbook with many photos. The App window must not freeze.

Result: passes on an Intel card. No product code changed. Build: release, of commit 4bc107a (has B63).

## Result on Intel

- Machine: the T490 test bench, Intel UHD Graphics 620, Mesa 26.3.1, Vulkan.
- Its name did not resolve. Its Tailscale address did work.
- Its own screen session was locked, so the real app ran in a headless weston copied there. Nothing was installed.
- Scrapbook: `Heavy.sbm` from tests/speed.rs. One page, 60 objects, 40 of them photos of 6000 x 4000.
- Window about 1000 x 720.
- Watched for 26 s from when the App window is first seen.
- Longest stretch after the window is seen:
  - First start ever, no saved shaders: 9.2 ms.
  - Later start: 27.5 ms. The only other one over 16 ms was 23 ms.
  - No saved shaders, and another program holding the driver's 67 files locked for 24 s: 21.8 ms. The only others over 16 ms were 19 and 20 ms.
- One run of each kind.
- The files were locked from when the window is first seen. Shaders made before that did not meet the lock: B63 moved them there on purpose, so a wait then makes the window come later.
- The window was first seen after 3.39, 1.29 and 0.95 s in those runs. The time before it is seen counts as one stretch.
- A picture at the end of the first-start run shows the whole page, all 40 photos. The pictures of the other two runs were not looked at. Pictures not kept.

## Result on Windows without a graphics card

- Machine: windows-vm on omarchy-desktop. Windows Server 2025, no graphics card, Windows' software renderer, Microsoft's DXC files beside the program.
- The App window does stand still here.
- Heavy scrapbook, two runs:
  - First wait: 4.8 and 4.9 s from when the window is visible.
  - Then nearly every redraw took 0.4 to 1.1 s while photos came in, for all 25 s watched.
- Empty scrapbook, two runs:
  - First wait: 2.6 and 2.5 s.
  - Then two redraws of 0.12 to 0.16 s.
- Every heavy redraw is slow. So that part is most likely the software drawing, not a one-time driver wait. This is inferred, not measured.
- The cause of the 2.6 s at the start with an empty scrapbook is not known, nor of the 2.2 s more with photos. Follow-up for both: B67.
- B63's test did not finish on Windows within 100 s and was stopped. It would prove little there, because only Mesa has the files it locks.

## B63's own test on Intel

- tests/page_render_gpu_first_upload.rs, release, on the Intel card: passed 6 of 6.
  - 3 runs with an empty shader folder, 3 with a folder kept between runs.
  - 59 or 60 driver files locked.
  - No frame waited for the files.
- But single frames took long in the test:
  - Intel: 205 to 480 ms in 5 of the 6 runs, 51 ms in the sixth. This happened while many texts were added and while zooming.
  - AMD machine (B63): 21 to 32 ms.
  - The same with the shaders already saved. So it is not a one-time shader.
- Likely, not proven: the slow card falls behind, because the test draws without waiting for a screen.
- Not seen in the real app when opening. Zooming in the real app was not tried on Intel.

## Scripts in this folder

- `window.py` (Linux): starts openscrap in a headless weston and measures how long the App window stands still.
  - The kernel traces the App window's own thread. It records when that thread waits for events (epoll) and when it locks a file (flock).
  - A stretch between two of its waits is time it answers nobody.
  - Needs sudo for the trace.
  - Run: `python3 window.py LABEL FOLDER OPENSCRAP SCRAPBOOK [--empty] [--held SECONDS] [--seconds S]`.
- `window_windows.py` (Windows): starts openscrap in the Windows VM's own session.
  - It asks the window for an answer (WM_NULL) with no pause, from the moment the window is visible.
  - Runs twice, for the given seconds each. Writes log.txt, a picture per run, and done.txt.
  - Run: `python window_windows.py SCRAPBOOK SECONDS`.

## What misled

- The first version of window.py took the title bar's surfaces for the App window. They get pictures earlier but are not shown before the window's own.
- That gave false stretches of 0.08 to 0.64 s. In the first runs they hid in the "before" number.
- Fixed. The numbers of the real app on Intel above are from after the fix.
- The full speed test (the_speed_of_a_heavy_page) draws at 4K. It needed 41 and 45 s per opening on the T490, so it was cut off at 105 s.

## Machines not used

- MacBook: off limits to agents, not contacted.
- Work laptop and Steam Deck: timed out.
- No machine with an NVIDIA card was found.
- GitHub's Mac check workflow: runs only pushed code, and a session may not push before `done`. Not tried.
- The NAS: not tried. It is a Linux server, and the Intel laptop already covered Linux.
- The iOS simulator: not tried. openscrap does not run on iOS, and it is not a Mac.
- NVIDIA, a Mac and Windows with a real graphics card need a real device that agents cannot reach here. They go on the list to try by hand.

## Left as found

- T490: the test folder and the trace were removed.
- Windows VM: the files, the scheduled task and openscrap's settings folder were removed. The container was stopped and the lock released.
- Windows VM: openscrap's content folder in AppData\Local was there before and stays. Whether the build refreshed it was not checked.
- Desktop: the upload folder was removed.

## Process note

- One edit of window.py was made with a python heredoc. The brief said to use the edit tools only.

## Not verified

- NVIDIA.
- Mac.
- Windows with a real graphics card.
- A person at a real screen.
- Opening from the File menu inside a running app. The scrapbook was given at the start with `--editor`.
- Zooming and dragging in the real app on Intel.
- Only one page was tested.
