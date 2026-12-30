# B73: the Windows build has no warnings

The Windows build warned "variable does not need to be mutable". The fix silences that one warning on non-Unix builds. Nothing the app does changes.

## Reproduced (before the fix)

- Run on main's code (848fac2): `~/.cargo/bin/cargo check --target x86_64-pc-windows-gnu`.
- The check failed with 1 warning: `unused_mut` at src/app/page_dialogs/theme_page.rs:35:13.
- It is the only warning in the crate.

## Cause

- The folder builder is only changed (private mode 0700) on Unix.
- On other systems the `mut` is never used, so the compiler warns.

## Fix

- `#[cfg_attr(not(unix), allow(unused_mut))]` on that one variable, with a short comment.
- On Unix the lint stays active.

## Checked (after the fix)

- `~/.cargo/bin/cargo build --target x86_64-pc-windows-gnu` (debug): finished with 0 warnings.
- `cargo test --test app_pages` on Linux: passed.
- The format check passed. Clippy and the whole test suite are left to the merge gate.

## Not verified

- The program was not run on Windows. The change only affects a compiler warning.
