# T57: Mac check workflow

Result: the by-hand Mac workflow is written and rehearsed on Linux. It has not run on a Mac. T56 does that.

## What I did

- Wrote the workflow:
  - `.github/workflows/mac-check.yml`: runs by hand only (`workflow_dispatch`), with one input, `check`.
  - `tools/mac_check.py`: the steps, the pictures, and the fallback.
  - `tools/mac_screen.swift`: finds words in a screenshot with Apple's Vision text reader, then clicks, types and scrolls.
- Wrote "Checks on a Mac" in `docs/SETUP.md`.
- Checked here:
  - actionlint 1.7.12 passes on the workflow. shellcheck is not installed, so it was not run.
  - `swiftc -frontend -parse` passes in the swift:6.1 docker image. This checks syntax only. Linux has no AppKit or Vision.
  - `cargo check --target aarch64-apple-darwin` passes, with the C compiler replaced by `/bin/true`. There is no Apple C compiler here, so this checks types only, no linking.
  - `tools/mac_check.py` ran against the real app in a private headless sway. Stand-ins for swiftc, mac_screen and screencapture were made from xdotool, tesseract and grim. They are not kept.
    - Whole flow: exit 0. Real internet search, 20 found. The Japanese title `ひまわりの里-01` is drawn in letters. The second picture was scrolled to the end.
    - Clicks dropped, "not allowed": warning, the test ran, exit 0.
    - Clicks dropped, "allowed": error, the test ran, exit 1.
  - Pictures were looked at, not kept.

## Decisions

- Finds things by reading the screen. The app is built without eframe's accesskit feature, so macOS accessibility cannot name its buttons.
- Two helper files in `tools/`, not one long workflow, so the flow could be tried here.
- Fallback: the existing test `the_tab_is_drawn` with `OPENSCRAP_REQUIRE_GPU=1`. So no pictures means failure.
  - If macOS says clicks are not allowed and the tab never opens: test pictures, green with a warning.
  - Any other failure in the app: test pictures too, but red, so a real bug is not hidden.
- Debug build, so the fallback test reuses the build.
- GitHub's runner image script (`images/macos/scripts/build/configure-tccdb-macos.sh` in actions/runner-images) grants post-event and screen capture permission to the runner's own programs and `/bin/bash`. So clicks will probably be allowed. Not tried.

## What failed or misled

- tesseract missed long lines and text near photos at first. Page mode 11 did that; mode 6 reads them.
  - The script now waits for shorter words, and for either half of the "20 found. Click one to ..." line.
- The first plan had two scrolls. One reaches the end of 20 photos.

## For T56

- Once this is on main, start it as `docs/SETUP.md` says.
- The active gh account on the run machine may not be the repo owner's. If gh refuses:
  - Use the owner's saved login for that one command: `GH_TOKEN` from `gh auth token --user OWNER`.
  - Do not switch accounts.
- A fix can be tried from a pushed branch with `--ref`.
- If the screen shows a macOS permission question over the app, `last-seen.png` will show it.

## Not verified

A by-hand workflow must be on main before it can start, and agents may not use the person's MacBook. So these were not checked:

- Swift type check and build on a Mac.
- Linking openscrap on a Mac.
- Vision reading the app's text on a Mac.
- Whether clicks, keys and scroll arrive, and scroll the right way.
- Whether macOS shows a permission question.
- Graphics on the runner.
- The fallback test on a Mac.
- The artifact upload.
- The run and download commands in `docs/SETUP.md`.
- shellcheck on the workflow's one-line script.
