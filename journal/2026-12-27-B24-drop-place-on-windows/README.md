# B24: a dropped picture lands where it was let go, on Windows

On Windows a picture dropped on the page now lands exactly where it was let go. This holds when the mouse moves on at once. The Windows fix was checked on Windows in a virtual machine. The macOS part was only type-checked.

## The cause

- Windows gives the drop point to winit's drop target. winit throws it away.
- src/app/drop.rs then took the pointer's next move. So a mouse that moved on put the item in the wrong place.

## The fix

- src/app/drop/windows.rs is a drop target of our own. It is registered on the window in place of winit's.
- It keeps the files and the drop point from Windows. It puts them in the same queue the Wayland listener uses.
- New direct dependencies for Windows only: `windows` and `windows-core` 0.62. Both were already in Cargo.lock through trash.
- `#[implement]` needs windows-core as a direct dependency.
- src/app/drop/macos.rs asks macOS where the pointer is when the files arrive, one frame after the drop. Before, it used an old place or the page corner.
- New direct dependencies for macOS only: objc2 0.6 and objc2-app-kit 0.3. Both were already in Cargo.lock through rfd.
- The macOS code only type-checks (`cargo check --target aarch64-apple-darwin` passes). It was never run.

## Why F42's check missed it

- The test helper `drop_on` in tests/app_add_pictures.rs moves the pointer to the drop point itself, after giving the files. So the next pointer move was always the right place.
- No real mouse moved on. No Windows was run.

## Before and after on Windows

Run in the Windows test VM (Windows Server 2025, build 26100). The screen is 1280x800 at 100%. The graphics came from Mesa lavapipe.

- T42's ui.py sent the drags, with the step `drag X Y X2 Y2 0 X3 Y3`.
- Page corner on screen 550,123. Zoom 37.5% (0.375).
- Page place = (screen - corner) / 0.375.
- Places were read from the saved project file.

| Let go at (screen) | Moved on to (screen) | Expected (page px) | Before the fix, on main | After the fix |
| --- | --- | --- | --- | --- |
| 800,300 | 1000,500 | 666.7,472 | 773.3,578.7 | 666.7,472.0 |
| 700,600 | 900,200 | 400,1272 | 506.7,1058.7 | 400,1272.0 |
| 1000,450 | 600,650 | 1200,872 | 986.7,978.7 | 1200,872.0 |
| 620,160 | mouse still | 186.7,98.7 | not run | 186.7,98.7 |

- Before the fix: 40 to 80 screen px off on an axis.
- After the fix: exact, well within 1 screen px.

## Also checked on the fixed build

- A txt alone gave the Notice.
- Two pngs and a txt together, let go at 650,420, mouse moved on. Both pictures were asked about, one after the other. Both landed at 266.7,792, exact.
- Save worked.
- The window closed with exit code 0.

## New test

- `a_picture_stays_where_it_was_let_go_when_the_mouse_moves_on` in tests/app_add_pictures.rs.
- It checks that a place told with the files wins over a later pointer move.
- It uses a new function, `Drops::tell`. So it cannot run on the old code. The VM run is the before and after proof.

## What failed or misled

- ui.py's `place openscrap` can pick the app's console window. Its title has "openscrap" too, so that window covered everything.
- Clicking the two title bars fixed it.

## VM state

- Removed from the VM: the test folder, the scheduled task, the Vulkan registry value and openscrap's settings folder.
- The container was stopped again, as it was found.

## Not verified

- macOS drop. This needs a person at a Mac. The MacBook is off limits to agents, so no agent ran it.
- A screen scale other than 100%, and two screens. The code turns Windows' screen pixels into window points by the window's own scale.
- A real graphics card, a physical mouse, and a Windows 10 or 11 desktop.
