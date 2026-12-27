# B14: Moved Documents folder on Windows

- Problem: on Windows, openscrap joined the home folder and "Documents". When Documents was moved (OneDrive), Open and Save As used the wrong folder. This hit openscrap's Scrapbooks folder and Scrapbook MAX! 2's.
- Before the fix (main's code), the check fails:
  - A small Windows probe that prints the app's default Scrapbooks folder was built for `x86_64-pc-windows-gnu`.
  - It ran in a new, private Wine 11.23 prefix. Documents (registry value `Personal` under `User Shell Folders`) was moved to `C:\users\<user>\OneDrive\Documents`.
  - It printed `C:\users\<user>\Documents\openscrap\Projects`. That is wrong.
- After the fix, the same probe in the same prefix printed `C:\users\<user>\OneDrive\Documents\openscrap\Projects`.
- The probe was a check only. It is not kept in git.
- Fix: `src/app/save.rs` asks Windows for the Documents folder, through the Known Folder call in the `dirs` crate (a dependency on Windows only).
  - If Windows gives no answer, the home folder is used as before.
  - Linux and macOS are unchanged.
  - The original's folder in Open comes from the same lookup, so it is fixed too.
- Tests: `tests/app_documents.rs`, 2 tests with a faked answer. The Windows build compiles.

## Not verified

- Real Windows with a real OneDrive move. Only Wine was used.
- That Open lists Scrapbook MAX! 2's scrapbooks from a moved folder. It was not looked at in the window. It uses the same lookup.
- Scrapbooks saved by an earlier openscrap build in the old, unmoved Documents folder are not listed by themselves any more. Browse opens them.
