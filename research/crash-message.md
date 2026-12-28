# Crash message: what openscrap does when it crashes

Task F91. The code is in `src/app/crash_message.rs`, with the start in `src/main.rs`. The tests are in `tests/app_crash_message.rs`.

## What the person sees

- A crash is a Rust panic on the thread that has the App window.
- The App window goes. A small window titled "openscrap" opens.
- The window says openscrap has crashed and had to close.
- It names the folder of the newest auto-saved copy, over all scrapbooks. It asks the person to check that it is the right scrapbook. It also says how to open the copy (File > Open..., then Browse).
- If there is no auto-saved copy, it says "There is no auto-saved copy."
- It names the file the error was written to.
- OK or Esc closes it.
- The same text is printed in the terminal, if there is one.

## The error file

- The file is `crash.txt`, beside the settings file.
  - Linux and Mac: `~/.config/openscrap/crash.txt`.
  - Windows: `%APPDATA%\openscrap\crash.txt`.
- It holds the version, the system, the error, the place in the code and the backtrace.
- The next crash overwrites it. The folder does not fill up.
- It is never sent anywhere.

## Decisions

- The message is a second start of openscrap itself, with the internal option `--crash-message [FILE]`. The option is left out of the usage text.
  - The window system library lets one program make its event loop only once.
  - A crashed program's state is not to be trusted.
- No system message box.
  - On Linux it needs a helper program (zenity) that may be missing.
- The newest copy is looked for over all scrapbooks.
  - The crashed app's state is gone by then.
- No new auto-save is made at the crash. The state may be broken.
- No send button.
- Errors on helper threads are not reported.
  - They do not take the App window away.
- `src/app/window.rs` needed no change.
  - The watch is in `src/main.rs`, so it also covers opening a Project file at start.

## Not covered

- A crash that is not a panic closes the App window with no message. Examples:
  - a crash inside a graphics driver,
  - running out of memory,
  - a second panic while the first is cleaned up.
