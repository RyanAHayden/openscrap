# T71: the same large photo added twice, on a Mac

- The check is red. The first OK of the 418 MB photo holds the window up for about 1 s. That is a real freeze.
  Filed as B68.
- The second OK is fine. With the 418 MB photo it waits about as long as Cancel (45 and 37 ms, Cancel 45 and 24 ms).
- No product code changed.

## Runs

- 52629655388: never started. "The job was not acquired by Runner of type hosted even after multiple attempts", failed
  after 15 min. GitHub had no Mac free. Nothing was checked.
- 52632042399: on main before T73 and B55 landed. Red.
- 52635521092: on main 1f19ae6, with T73 and B55 (fixes for slow first drawings). Red.
- Links: https://github.com/RyanAHayden/openscrap/actions/runs/<id>

## How

- GitHub's `macos-latest`, the `same-photo-twice` check, release build.
- The person's MacBook was not used.
- The active `gh` account was refused (HTTP 403: Must have admin rights to Repository). The repo owner's token was
  used only for the commands that start a run, as `docs/SETUP.md` says.

## Waits: longest in ms, real window

| Wait                                         | Run 52632042399 | Run 52635521092 |
|----------------------------------------------|----------------:|----------------:|
| Nothing pressed                              |             5.1 |            47.0 |
| Stopped on purpose for 500 ms                |           500.9 |           466.8 |
| Plain photo (18 MB): Cancel                  |            16.7 |            35.7 |
| Plain photo: first OK                        |           190.1 |           115.9 |
| Plain photo: second OK                       |           140.1 |            98.9 |
| 418 MB photo: Cancel                         |            45.2 |            24.0 |
| 418 MB photo: first OK                       |           962.0 |          1018.1 |
| 418 MB photo: second OK                      |            44.6 |            36.8 |

- The limit is Cancel + 100 ms.
- Over it: run 1 plain first, plain second, and long first. Run 2 long first only.
- Run 1: the plain second OK's 140 ms wait came 4.48 s after the watch started, not at OK (at OK: 79 ms). It did not
  come back in run 2. Cause not known.

## The test's frames

Test `ok_with_the_same_large_photo_twice_does_not_hold_the_window_up`: release, 11.9 MB photo, limit 16 ms, best of
5 tries.

- Run 52632042399: passed. First 10.3 ms (tries 10.3-35.5). Second 1.1 ms (tries 1.1-3.4).
- Run 52635521092: FAILED. First 17.7 ms (tries 17.7-33.8). Second 1.3 ms (tries 1.3-3.6).

## Pictures

- Each photo was in the scrapbook once, in both runs.
- All eight pictures (four a run) were looked at. In each the photo is on the page, selected, and nothing is wrong.

## Cause, and how sure

- Likely: OK copies the file into the scrapbook on the window's own thread. That is `copy` in
  `src/editor/pictures.rs` (io::copy), called through `Editor::copy_in_by` from `take_in`.
- Only comparing was moved to another thread (`src/app/picture_properties/preview/compare.rs`,
  `src/editor/compared.rs`).
- It is not R24 (the first drawn picture). It came on the second photo of the app run, in both runs, also with T73
  and B55 in.
- That the copy runs there is sure from reading the code. That it takes the whole second is likely, not timed.
- The check has no fault that changes its result, so `tools/` is unchanged. When the app part and the test both fail,
  the log ends in a Python traceback. The result is still right.

## What failed or misled

- The active `gh` account was refused with 403 (see How).
- Run 52629655388 never started, because GitHub had no Mac free. That says nothing about the app.

## State left behind

- None.

## Not verified

- The copy, timed by itself.
- The cause of the 140 ms wait.
- A Mac that is not GitHub's virtual one.
- That a fix turns the check green.
