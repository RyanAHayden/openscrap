# F91: a crash shows a message with the newest auto-saved copy

When openscrap crashes, the App window goes and a small window titled "openscrap" says so. It names the folder of the
newest auto-saved copy and the file the error was written to. The error goes to `crash.txt`, beside the settings file.

## What changed

- New `src/app/crash_message.rs`. It catches a panic on the App window's thread, writes `crash.txt`, and opens the message.
- `src/main.rs` runs the app under that watch. It also starts the message window with the internal option `--crash-message [FILE]`. The option is left out of the usage text.
- New `tests/app_crash_message.rs`, 6 tests.
- New `research/crash-message.md`, with the behaviour and the decisions.
- `research/ui-inventory.md`: the "Error / crash dialog" box is ticked.
- `docs/help.md` ("Auto-saves"): two bullets on the message.
- `GLOSSARY.md`: new term "Crash message".
- `src/app/window.rs` needed no change. The watch is in `src/main.rs`, so it also covers opening a Project file at start.

## Decisions

- The message is a second start of openscrap itself. The window system lets one program make its event loop only once. A crashed program's state is not to be trusted.
- No system message box. On Linux it needs zenity, which may be missing.
- The newest copy is looked for over all scrapbooks. The crashed app's state is gone by then, so the person is asked to check it is the right one.
- `crash.txt` is overwritten at each crash, so the folder does not fill up.
- No new auto-save is made at the crash. The state may be broken.
- No send button. Nothing leaves the computer.
- Errors on helper threads are not reported. They do not take the App window away.

## Checks

- `tests/app_crash_message.rs`: 6 tests, all pass.
  - A made-up crash is written to a file, and the text names the file and the copy.
  - With no copies and no file, the text says so.
  - A file that cannot be written is reported.
  - An app that ends well is not a crash.
  - Only the last error is told.
  - The window shows the text, and OK closes it.
- By hand on Linux, in a private headless sway:
  - A debug build with a temporary patch that panics 5 seconds after the App window opens. The patch was not kept.
  - The App window closed. The message window opened with the right folder and file.
  - `crash.txt` had the error, the place and the backtrace.
  - The terminal had the same text.
  - The screenshot was looked at.

- The spec review found that printing to a closed terminal could stop the message window from opening. The window is
  now started before anything is printed.

## Noticed

- The crash message is a second process. Whether it also opens a console window on Windows, as B49 found for other
  starts, was not checked here.

## Not verified

- macOS. No Mac may be used.
- A crash that is not a panic: a graphics driver, running out of memory, or a second panic during cleanup. These close
  the App window with no message.
- A real crash found in the wild.
- Windows. That check is done with task B49, on the same branch, and is written in its journal.
