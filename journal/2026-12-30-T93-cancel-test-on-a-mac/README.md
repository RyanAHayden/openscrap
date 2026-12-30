# T93: The cancel test passes on GitHub's Mac

## Why

- T88 ran `cancel_while_a_large_photo_is_copied_leaves_nothing` in `tests/app_same_picture_twice.rs` on Windows.
- T88 added the Mac check `one-test` for it.
- `one-test` could not start until it was on `main`.

## Result

- Green. The log ends "Failed 0 of 10 times".
- Each run took 0.76 to 0.90 s.
- Run: https://github.com/RyanAHayden/openscrap/actions/runs/52753156152

## How it ran

- From `main` at 80d11df.
- Debug build, on GitHub's `macos-26-arm64`.
- Build took about 9 min. The check step took about 2 min, nearly all of it compiling the test. 12 min in all.
- The run shows a warning that no files were found to upload. That is expected: `one-test` makes no pictures.

## First try

- Never started: https://github.com/RyanAHayden/openscrap/actions/runs/52750675310
- It stopped after 15 min with "The job was not acquired by Runner of type hosted even after multiple attempts". No Mac was free.
- It was started again with the same command, as `docs/SETUP.md` says. No test had run in it.

## Accounts and the MacBook

- The repo owner's `gh` login was used for those commands only. The active account was not switched.
- The MacBook was not contacted.

## Changes

- No product code or test changed.
- Only `docs/SETUP.md` changed: the `one-test` entry now says it has run on a Mac.

## State left behind

- None.

## Not verified

- An Intel Mac, or another macOS version.
- A release build of this test on a Mac.
- That the test fails on a Mac when the removal of the copy is taken out. T86 did that on Linux only.
