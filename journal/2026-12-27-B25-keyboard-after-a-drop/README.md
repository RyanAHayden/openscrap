# B25: after a drop from Explorer, the keyboard answers the question

On Windows, openscrap now comes to the front when files are dropped on it. So Enter, Escape and the arrows answer the Drag and Drop Assistant.

## The cause

- On Windows a drop does not move the keyboard.
- Explorer stays the front window until the target program asks for the front.
- openscrap did not ask.

## The fix

- src/app/drop/windows.rs, our drop target from B24, asks Windows for the front (SetForegroundWindow) when files are dropped.
- It asks only when what was dropped is files.
- The task named src/app/drop.rs. Its Windows part is in src/app/drop/windows.rs.
- Cargo.toml: one more feature of the `windows` dependency, Win32_UI_WindowsAndMessaging.

## Why a plain request

- winit has its own focus call. It sends a made-up Alt key press first.
- The plain request was granted in every drop tried.
- If Windows refuses, things are as before. The mouse still answers.

## Before and after on Windows

Checked in the Windows test VM: Windows Server 2025, build 26100. The screen is 1280x800 at 100%. The graphics came from Mesa lavapipe.

- The test was T42's ui.py, with one added step that logs the title of the front window.
- Debug builds for x86_64-pc-windows-gnu.

Before the fix (fails on main):

- Clicked Explorer's title bar, dragged a-red.png onto the page, pressed Enter.
- Front window after the drop: "pics - File Explorer". After Enter: still "pics - File Explorer".
- The assistant was still open. No picture was added.
- Explorer did not visibly open the file in this run. T42 saw it open notes.txt in Notepad.

After the fix, same steps:

- Front window after the drop: "openscrap".
- Enter added the picture at 960,1138, which is the drop point.

After the fix, with openscrap started by a double-click in Explorer instead of by the driver, so the driver could not have lent it the right to the front. (A small .bat started it, to set WGPU_BACKEND.)

- (a) png, mouse moved on right after letting go, Enter: added at 960,1138, exact.
- (b) jpg, Down twice: Paper Scrap picked. Escape: question closed, nothing added.
- (c) notes.txt alone: the Notice showed. Enter closed it.
- Explorer was in front before (a) and (b), by the log. Front was "openscrap" after each drop.

Windows' foreground lock was on in the VM (ForegroundLockTimeout 200000, the default). So the grant is not from a loosened setting.

## No automated test

- Which window has the keyboard only shows on a real Windows desktop.
- The test gate runs on Linux.
- The VM run is the before and after proof.

## What failed

- `cargo +stable build --target x86_64-pc-windows-gnu` fails on the run machine. That target is installed only for the default toolchain.
- `cargo +1.99.1` works.

## VM state

- Removed: the test folder, the scheduled task, our Vulkan registry value, the WGPU_BACKEND user variable and openscrap's settings folder.
- The container was stopped again, as it was found.

## Not verified

- A Windows 10 or 11 desktop, and a physical mouse.
- Dragging from a program other than Explorer.
- Whether the keyboard follows a drop on Linux and macOS. Not part of this task, not looked at.
- A drop onto openscrap when another window covers part of it.
