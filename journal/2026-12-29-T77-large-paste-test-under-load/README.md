# T77: The large paste test no longer has a fixed 16 ms limit

Result: the large paste test passes in a release build under load. It still fails when comparing or copying runs on the App window's thread. No product code changed. Bug B71 found and filed.
- `tests/app_paste_large_picture.rs` now uses `Took` and `holds_up`, as the other timing tests do.
- The old 16 ms limit is gone.

## Found

- Old test, release, under load: fails 2 of 2.
  - Best frames were 34.4 and 30.6 ms in two of three cases (first run's numbers).
- First try: the rule from `app_same_picture_twice` as it is (half of comparing, by own work). Not good.
  - A good paste frame is 3.9 to 5.4 ms of own work.
  - Half of comparing is 4 to 6 ms. Good code failed 1 of 2.
- Copying cannot be told by time. It takes about 0.1 ms on this disk, because btrfs shares the bytes.
- So the new test does three things:
  - Compares each frame with reading the photo (`Took` and `holds_up`), as the other tests do.
  - Compares by own work. The limit is half of comparing, plus the frame of the case with nothing to compare, which now runs first.
  - Counts the bytes the App window's thread reads per frame (`/proc/thread-self/io`, Linux only). This shows copying and comparing whatever the load, and in debug builds too.
- The byte count found a read the unchanged app makes. In the frame that takes Ctrl+V, the app reads the whole photo file once, to check that it is a picture. Found with gdb, in `Clipboard::from_text` and `gallery::picture_size`. Filed as B71.
  - The test allows that one reading in that frame only. B71 takes it out.

## Load

- Release build. Each run is tied to two cores with `taskset`.
- Each run shares its cores with 8 busy loops. 6 or 7 such runs go at once.
- The host has 32 CPUs. Load was 33 to 55.

## Checked on Linux

Release, under load. Slow work put back with a temporary switch, since undone.

- As it is: 10 of 10 pass.
- Comparing put back: 5 of 5 fail.
- Copying put back: 5 of 5 fail.
- Both put back: 5 of 5 fail.
- All of those failures came from the byte count.
- A twin test without the byte check, to test the times alone:
  - Good code: 9 of 9 pass.
  - Comparing put back: 9 of 9 fail. Own work was 9.8 to 10.8 ms in the 4 cases looked at, against 3.3 to 4.8 ms usual.
- Debug build: the file's 3 tests pass.
- `clippy` (this file) and `fmt`: clean.

## Checked on Windows

What T72 skipped.

- Throwaway Windows Server 2025 container (dockurr/windows) on the run machine.
  - 6 processors, 8 GB, no graphics card.
  - `OPENSCRAP_REQUIRE_GPU=1`.
  - Release, `x86_64-pc-windows-gnu`.
  - "Busy" means 12 busy loops.
- `app_paste_large_picture`:
  - Alone: 2 of 2 pass. Best frames 4.5 to 5.4 ms. Comparing 7.8 and 8.5 ms.
  - Busy: 1 of 1 passes, at 5.2 to 5.5 ms.
  - A second busy run was cut off by the time limit after its first case.
- `app_add_pictures`: 2 of 2 alone, 1 of 1 busy. All pass.
- `app_same_picture_twice`: 2 of 2 alone, 1 of 1 busy. All pass. R24 saw it fail there, and T78 is open for it.
- `app_adjust_to_fit`:
  - Alone: 3 of 3 pass.
  - Busy: fails 2 of 2 (2.7 and 4.9 s, Adjust to Fit with OK at once).
  - The second busy run was cut off when the container was removed, after 3 of its 6 cases. This case was already over the limit, so it counts as failed.
- `app_double_click`: both tests fail, alone and busy (one run each). The numbers are in T85, filed today.
- Setup problem: the double-click tests first stopped because `tests/fixtures/project/blank.sbm` was not packed.
  - The system's own cargo and rustup's `stable` have no Windows target here. `cargo +1.99.1` has one.

## Mac

- T72's five tests and this one were added to the Mac check (`tools/mac_check.py`, `docs/SETUP.md`), which T79 runs.
- Not run here. T79 runs from main only, and the person's MacBook is off limits.

## State left behind

- None. The container, its disk and its key were removed.
- The dockurr/windows image was there before and stays.

## Not verified

- macOS (T79). On Linux, `python3 tools/mac_check.py timing-tests` passes, all eleven tests.
- That the test fails on Windows with comparing or copying put back. Only real time counts there, since bytes are not told. A copy would likely be missed.
- A window that waits for the other thread's comparing or copying is not caught. It was missed 4 of 4 with the times alone. The limit is known from T72.
- Software graphics in release on Linux.
- A real graphics card on Windows.
- Why the Windows double-click tests fail (T85).
