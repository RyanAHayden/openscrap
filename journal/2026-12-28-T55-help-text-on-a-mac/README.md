# T55: the Help window's Command text on a Mac

Not run on macOS: no Mac is open to agents. On Linux, with egui told it runs on a Mac, F1 opened the Help window on Getting started. It says "Caption (Command+4), Ribbon Text (Command+5) or Journal Text (Command+6)". No product code changed. No bug found.

## What I did

- Made a debug build with one temporary line in `src/app/window.rs`: `ui.ctx().set_os(egui::os::OperatingSystem::Mac)`. Taken out again. Not committed.
- Ran the app in a private headless sway with a rootful Xwayland, on an empty home folder.
- Sent F1 with xdotool over the Welcome screen. Getting started showed the Command text above. The screenshot was looked at, not kept.
- Ran `cargo test --test app_help_mac`: 2 tests pass. They cover every Help topic with the OS set to Mac, Linux and Windows.
- Read, not run:
  - egui 0.38.1 `src/os.rs` picks Mac at compile time from `target_os = "macos"`. Nothing in eframe's native code or openscrap's source was seen to override it.
  - winit 0.30.13 maps the Mac's F1 key code to F1, and egui-winit passes it on.

## Machines considered

- The only known Mac: off limits to agents. Not contacted.
- The NAS is Linux. The Windows VM is Windows. The iOS Simulator runs iPhone apps, not Mac windows.
- A handheld and a work laptop timed out over ssh, from here and via the desktop. A Linux test laptop did not resolve from here and timed out via the desktop. What the work laptop runs is not known.
- GitHub's Mac runners: not used. They could cost the owner paid minutes (T50's decision).
- This session's `gh` could not see the repo, so its visibility was not confirmed.

## What failed or misled

- The Page renderer did not start on the private display. The Status bar said pictures cannot be drawn. It does not touch the Help window.

## Not verified

- The check on macOS itself. It needs a person at a Mac: start openscrap and press F1. On Mac keyboards where the top row controls brightness and so on, hold Fn: Fn+F1. Then read Getting started.
- That openscrap builds and starts on a Mac today.
- Only Getting started was looked at in the real window. The other topics were checked by the test only.
