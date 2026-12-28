# C7: split src/app.rs

No behaviour change. Code moved, plus two empty placeholders, so open tasks stop waiting on one big file.

## What changed

- src/app.rs keeps the module list and the app's state.
- src/app/contents.rs holds App::ui, which draws the window.
- src/app/window.rs holds app::run and the clipboard reader. app::run is re-exported, so callers do not change.
- src/app/context_menus.rs is new and empty. It is for F34, the right-click menus.
- src/app/customize.rs is new and empty. It is for F62, the Customize window.
- context_menus.rs and customize.rs each have a show() that does nothing. contents.rs calls it.
- Each of those two has an empty state field on App.
- F34 and F62 can move the call if their design needs another place in the drawing order (that means editing contents.rs).

## Why the two empty files

- A Rust module must be declared in its parent.
- Without them, F34 and F62 would still change src/app.rs, so they would wait on it.
- (The drawing file is not called frame.rs, because in this app "frame" means a picture frame.)

## Files narrowed on open tasks

- F34: context_menus.rs, object.rs, and its test.
- B19: page_render/gpu.rs, app/window.rs, and its test.
- F62: customize.rs, toolbars.rs, and its test.
- R22: app/window.rs.
- Each of these now waits for C7 to merge.
- B19 and R22 both still touch window.rs, for startup.

## Tests

- src/app.rs had no tests of its own, so no test moved.

## Checks run

- The test gate passed.
- `openscrap --editor` in a headless sway opened its window and drew the menus, toolbars, sample page and status bar.

## Not verified

- Windows and macOS: not built or run here. The moved code has no platform-specific lines.
