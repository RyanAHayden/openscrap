# B72: the Mac stalls, not the app

- The waits of run 52652453281 are most likely stalls of GitHub's Mac, not the app copying the file.
- No product code changed.
- The check was at fault: one stall made it red. Now it tries again.

## Runs

- 52652453281: on main df0d3cc (has B68, not B69). Red: 427 ms at the first OK of the 418 MB photo, 193 ms at the
  second.
- 52670128309: on main 6bf8645 (has B68 and B69), check unchanged. Green, but its 18 MB photo only just: the first OK took 250.4 ms,
  and passed because Cancel had stalled too, which made the limit 314.3 ms. The 418 MB photo, which this task is about,
  was far under its limit (18.5 and 28.2, limit 144.8 ms).
- 52670141276: never started, "The job was not acquired by Runner". Started again as 52672921848.
- Links: https://github.com/RyanAHayden/openscrap/actions/runs/<id>

- 52672921848: on main 380d7db, check unchanged. Green. So the check the task asks for (green twice on main with B69
  in it) is met, by the check as it was.
  - 18 MB photo: Cancel 13.6, first OK 39.7, second OK 95.5 ms.
  - 418 MB photo: Cancel 12.6, first OK 54.2, second OK 30.0 ms.
  - Rust test, longest frames: 3.2 ms first, 1.9 ms second.

## Waits in run 52670128309: longest in ms

| Wait                        | Run 52670128309 |
|-----------------------------|----------------:|
| Nothing pressed             |            13.8 |
| Stopped on purpose          |           529.3 |
| 18 MB photo: Cancel         |           214.3 |
| 18 MB photo: first OK       |           250.4 |
| 18 MB photo: second OK      |            26.1 |
| 418 MB photo: Cancel        |            44.8 |
| 418 MB photo: first OK      |            18.5 |
| 418 MB photo: second OK     |            28.2 |

- The 214.3 ms Cancel came at 0.28 s.
- The 250.4 ms first OK came at 8.80 s. A 94 ms wait came at 9.05 s.
- Rust test, longest frames: 2.7 ms first, 0.9 ms second.

## What the waits say

- The stalls of the red run were as long as these, and they came:
  - at Cancel, which copies nothing;
  - nearly 9 s after OK with a small photo.
- The 418 MB photo had none in this run.
- The red run's 427 ms also came at 9.83 s.
- Auto-save is ruled out. It runs every 30 minutes by default, and the app ran about 2 minutes.

## Before and after, without a Mac

- `replay.py` in this folder plays the measured waits to the check. No Mac and no app are needed.
- Before the fix (main's check):
  - FAILED: "the window stood still at OK: ['padded, the first time: 427.0 ms, Cancel 35.0 ms', 'padded, the second time: 193.0 ms, Cancel 35.0 ms']". The stalls do not come back, though.
  - It was green for 250 ms at each OK, when one Cancel had stalled for 214 ms. The limit was too loose.
- After the fix:
  - Green for the stalls.
  - Red for T71's freeze (1018, 962, 962 ms).
  - Red for the 250 ms case.
- The replayed later tries in the stall case (19 and 28 ms) are at run 52670128309's level.

## Why B68's check missed it

- Its test counts what the window's thread does, in the test's own frames. One frame does not copy.
- That was right, and the test still passes.
- It cannot see stalls of the machine.
- Its Mac half was judged on a single measurement.

## Tried and failed

- A diagnostic branch version: it would have logged the window thread's CPU time per wait, run `sample` on the app, and copy 418 MB with another program while the app is idle.
- It could not be run. The git fence refuses pushing a task branch, and the workflow runs only pushed code.
- It was dropped, not worked around.
- A follow-up to run the changed check from main was refused by `plan add` as a lookalike, and not forced, as the task
  says: "not added: already open, and may be the same work: B72". It is handed to `done` as a skipped check instead.

## How

- GitHub's `macos-latest`, the `same-photo-twice` check, release build.
- The repo owner's token was used only for the commands that start a run, as `docs/SETUP.md` says.
- The person's MacBook was not used.

## State left behind

- None.

## Not verified

- Whether the window's thread works or waits during a stall. It was not measured directly, so that it is the Mac is a
  conclusion from when the waits came, not a proof.
- That a freeze of the app's own always comes back. The one before B68 did. One that comes only now and then would pass
  the changed check; its waits are in the log.
- The later tries in the replay's stall case (19 and 28 ms) are made up, not measured in the red run.
- The changed check has not run on a Mac. It must be on `main` first.
- A real App window, by hand.
- The comparing reads both files whole into memory: about 836 MB for this photo (`same_bytes` in `src/editor/compared.rs`). Whether that makes a Mac with little memory stall is unknown.
