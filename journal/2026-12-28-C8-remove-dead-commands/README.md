# C8: remove the four greyed commands

## Did

- Took out Email..., Order Prints Online..., Home Page and Online Community. They are gone from the menus, the Customize window and the Help window, with their unused icons.
- Removed the Help window's "(not built yet)" note, as no command is unbuilt now.
- Changed `src/app/file.rs`, `src/app/help.rs`, `src/app/help/page.rs` and `src/app/icons.rs`.
- Changed the tests `tests/app_menus.rs`, `tests/app_help.rs` and `tests/app_toolbars.rs`. The Publish list in `tests/app_toolbars.rs` named Order Prints.

## Decided

- `Action::NotBuilt` stays in `src/app/commands.rs` as the default of `Command::new`.
- A new test asserts that no menu command has `Action::NotBuilt`.

## Checked

- The menu, Help, toolbar and Customize tests pass. The first run failed to compile: the new Help test named `CUSTOMIZE` in the wrong module.
- Looked at the drawn File menu with Publish To open (`target/tmp/menu-shots/File.png`).

## Not verified

none
