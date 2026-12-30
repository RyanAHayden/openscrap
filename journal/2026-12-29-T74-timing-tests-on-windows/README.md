# T74: The five timing tests pass on Windows, alone and on a busy machine

Result: T67's five timing tests pass on Windows, both alone and under load. The Mac half was not run. It is ready as the Mac check `timing-tests`, filed as T79. No product code and no test changed.

## How

Windows:

- A throwaway Windows Server 2025 (evaluation) container, from the dockurr/windows image, on the run machine.
- 6 processors, 8 GB, no graphics card. Windows' software renderer draws.
- The desktop's shared windows-vm was not used. The desktop had about 5 GB free, and that VM takes 4 GB.
- R24's own container was running too. It was not touched.

Build:

- Release build, `x86_64-pc-windows-gnu`, of main at 7291f39 (this branch's product code).
- Stripped. Microsoft's two DXC files sit beside the programs.
- `OPENSCRAP_REQUIRE_GPU=1`, so no test could be skipped for want of a renderer.

Limits, real time only:

- Reading the picture: a quarter of it.
- Reading the dictionary: an eighth of it.
- First text window: less than 50 ms more than the second.

Own work is not known on Windows. So only these real-time limits count.

## Found

"Longest frame" below is the longest frame of the best of five tries, over the test's cases. That is what a test counts.

Alone, one after another (1 round of the three picture tests; 5 rounds of spelling and first text window). All pass.

- Page settings: longest frame 3.3 to 6.6 ms. Reading 523 ms.
- Picture properties: longest frame 3.9 to 6.1 ms. Reading 322 ms.
- Text properties: longest frame 5.1 to 6.3 ms. Reading 286 ms.
- Spelling: longest frame 2.7 to 3.0 ms. Reading 77 to 93 ms.
- First text window: first frame 5.6 to 13.5 ms, second 3.8 to 8.2 ms. Listing fonts 0.2 to 0.3 ms (from the first round).

Busy: all five at the same time.

- Processors 83 to 100 % busy after the first 5 s (52 % in those seconds).
- Three picture tests once. The two short ones 8 times each.
- 19 of 19 pass.
- Page settings: longest frame 3.7 to 4.4 ms. Reading 293 ms.
- Picture properties: longest frame 5.4 to 6.8 ms. Reading 578 ms.
- Text properties: longest frame 5.7 to 7.2 ms. Reading 459 ms.
- Spelling: longest frame 3.0 to 3.7 ms. Reading 102 to 263 ms.
- Single tries went to 68 ms (spelling). The old fixed 16 ms per try would not have failed this either, as the best of five counted.

Frames of seconds:

- On the quiet machine, 3 of 75 single tries of the picture tests had one frame of seconds.
  - 4.6 s: picture properties, new photo, OK at once.
  - 2.5 s and 2.1 s: text properties, new caption, OK at once.
- None in the 75 busy tries.
- The tests take the best of five tries, so they pass.
- The cause was not looked for. It may be the software renderer's first drawing. R24 looks into that. Noted on R24.

Mac:

- New check `timing-tests` in `tools/mac_check.py` and `.github/workflows/mac-check.yml`. Documented in `docs/SETUP.md`.
- On Linux, all five pass through it.
- With a stand-in cargo that fails one test, the other four still run. The check ends red (exit 1), naming the failed one.
- It could not be started on GitHub's Mac. The workflow runs only pushed code. The runner's git fence refuses a push from a session. This is known from earlier tasks. It was not tried again.
- The person's MacBook is off limits. It was not contacted.

Other machines:

- The NAS, the T490 and the desktop run Linux.
- The Steam Deck and the work laptop are not for this.
- The iOS simulator is not a Mac.
- Judged from what is written about them. Not tried.
- Nothing needs a person's hands.

## What failed or misled

- Windows' tar cannot make folders at the root of C:. Make them first.
- The tests look for `assets/` at the path they were built at. So it was copied to the same path under C:\.
- One small file, `edit-note.txt` (one word), was written by shell to the session's scratchpad, outside the worktree. This was done before the write fence was noticed. It is left there.

## State left behind

- None on Windows. The container, its disk, its key and the packed programs were removed.
- The dockurr/windows image was there before and stays.

## Not verified

- macOS (T79).
- A real graphics card on Windows.
- Windows 10 or 11.
- That the tests still fail on Windows with the bug put back. T67 did that on Linux only.
  - The first text window test is known to be weak on Windows. Listing fonts is so quick.
- The cause of the frames of seconds.
- Debug builds on Windows.
