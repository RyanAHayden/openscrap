# T85: The double-click tests now wait for the first drawing

Result: both files wait for the App window's first drawing in the three tests with a page renderer. No limits changed. No product code changed. On Windows two waits are left, both the app's fault: B79 and B80.
- `tests/app_double_click.rs` and `tests/app_adjust_to_fit.rs` call `h.render()` after the first `h.run()`.
- The text test already waits (B74 polls the device), so it was not changed.

## Set-up

- Throwaway Windows Server 2025 evaluation container (dockurr/windows) on the run machine.
  - 6 processors, 8 GB, no graphics card (Windows' software renderer).
  - Release, `x86_64-pc-windows-gnu`, stripped.
  - The two DXC DLLs, v1.10.2611, beside the programs.
  - `OPENSCRAP_REQUIRE_GPU=1`.
  - `assets/` and `tests/fixtures/project/blank.sbm` copied to the build's path under `C:\`.
  - OpenSSH switched on through the image's `/oem/install.bat`.
- `busy.ps1`: 12 busy loops and a test run. Processors at 100 %.
- `probe.diff`: temporary timing lines and the `T85_BESIDE` switch in src, all removed again.
  - It leaves out the small test edits: only one case run, frames over 20 ms printed, and the second opening printed before waiting for the preview.

## Found

- The first probe was replaced before it ran: with the preview drawn beside the App window, the test's own check that
  the preview is there at once would have stopped it before it printed any times.
- Text test: before 2.8 s alone and 6.9 s busy. Now 2.1 and 2.2 ms alone, 2.3 ms busy. Passes.
  - The gain comes from B74, which changed both app and test, not from this edit.
- Empty photo frame: 2.1 and 2.0 ms alone, 2.5 ms busy. Passes.
- Large photo, first opening: 2.0 and 2.0 ms alone, 2.3 ms busy.
- Large photo, second opening: fails.
  - Alone: 164 and 176 ms. Shrinking the photo took 24 and 31 ms, limit half.
  - Busy: 543 ms. Shrinking took 69 ms.
  - The app's fault. The preview is drawn on the App window's thread: 181 of 182 ms in the probe.
  - With the switch that draws it beside the App window: 0.6 ms. Its preview is there 0.23 to 0.29 s later.
  - Filed as B79.
- `app_adjust_to_fit`, both large photo tests alone (one run): pass.
  - Longest frames 0.9 to 2.4 ms. Reading took 243 and 261 ms.
- Busy: `a_large_photo_is_read` passes at 1.0 to 1.4 ms.
- Busy: `ok_with_a_large_photo_does_not_hold_the_window_up` fails in one of six cases.
  - Adjust to Fit, with OK at once: 739 ms (tries 0.74 to 1.45 s). Reading took 835 ms.
  - Before the change: 2.7 and 4.9 s.
  - The other five cases: 1.9 to 3.0 ms.
  - Cause measured: the page has changed, so it must be drawn anew. It waits for the page renderer, which a preview drawn beside the App window holds until it is read back (0.80 to 1.72 s). The page's own drawing then takes 1 to 2 ms.
  - Filed as B80.
  - In the probe run with timing lines the best was 117 ms, so it passed that once (tries 0.12 to 1.56 s).

## Checked on Linux

- Release, AMD card: both files pass, 8 of 8 each. Second opening 1.3 ms.
- `clippy` on the two test files and `fmt`: clean.

## State left behind

- None. The container, its disk and its key were removed.
- The dockurr/windows image was there before and stays.

## Not verified

- A real graphics card on Windows.
- Windows 10 and 11.
- The other tests of the two files on Windows in this run. Only the timing ones ran.
- A baseline with no test edits, today. The before numbers are T77's, so the new wait alone was not separated from B74 and B67.
- A Mac (T87).
- That drawing apart fixes B80. It is an idea, not tried.
