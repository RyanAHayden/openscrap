# F2: Find the user's install

- Finds the user's install of the original (Scrapbook MAX! 2) and lists its content folders.
- Search order, first hit wins:
  - Configured path passed in, else the env var `OPENSCRAP_INSTALL`.
  - Wine prefixes: `$WINEPREFIX`, `~/.wine`, `~/.local/share/wineprefixes/*`, `~/.local/share/bottles/bottles/*`.
    In each, `drive_c/Program Files (x86)` then `drive_c/Program Files`.
  - `%ProgramFiles(x86)%`, `%ProgramFiles%`, and on Windows `C:\Program Files (x86)`, `C:\Program Files`.
- Install folder is `Scrapbook MAX! 2.0`, matched ignoring case. The original's own template spells it `Scrapbook Max! 2.0`.
- A folder counts as an install if it has `Scrapbook MAX!.exe`, or both `Gallery` and `Templates`.
- Content folders reported, with file counts (recursive):
  - Backgrounds, Embellishments, Paper Scraps, Shapes.
  - Photos (`Gallery/Images/...`), Music (`Gallery/Audio/Music`), Templates.
  - `Install::report()` gives lines like `Paper Scraps: 286 files` or `missing`.
- Code:
  - `src/install.rs` (new): `find_install(configured, &SearchEnv)` and `find_user_install(configured)`.
    `SearchEnv` holds home, the env vars and a `windows_defaults` flag, so tests fake the environment
    instead of changing the process's.
  - `src/lib.rs`: added module `install`.
  - `GLOSSARY.md`: added the term "Original install".
- Decisions the brief left open:
  - A configured path that holds no install is an error (`NotAnInstall`), not a silent fallback to another
    copy. The user should know which copy is used.
  - The configured path may be the install folder, a Wine prefix, or a drive root.
  - Env var name `OPENSCRAP_INSTALL`, since there is no settings file yet.
  - No CLI command added. `src/main.rs` was not in this task's files. Filed as F4.
- Spec review found two bugs, fixed: file counting followed symlinked folders (a link loop would recurse for
  ever), and the report said "1 files". It also flagged as extras the winetricks/Bottles prefixes, the real-install
  test and GLOSSARY.md: kept, as usual Wine prefix places, a check, and a rule of the run.
- `tests/install.rs`: 14 tests with fake install trees in a temp dir (std only, no tempfile crate), including a
  symlink loop in a content folder.
  - Covers: home `~/.wine` prefix with file counts, report text, configured path wins, env var,
    configured prefix, bad configured path is an error, `WINEPREFIX` first, winetricks and Bottles prefixes,
    case-insensitive folder name, Windows ProgramFiles variables, a folder without exe or Templates is not an
    install, Gallery+Templates without exe counts.
  - One test runs on a real install only when `OPENSCRAP_REAL_INSTALL` is set.
- Real run on `context/wine-full`: found at `drive_c/Program Files (x86)/Scrapbook MAX! 2.0`.
  - Backgrounds 13, Embellishments 47, Paper Scraps 286, Shapes 120, Photos 10, Music 3, Templates 3.
  - Matches `research/install-layout.md`, except Photos. The 10 jpgs there (bunny.jpg, sunflower.jpg ...)
    were counted as 0 in the R1 notes. They are likely added to the prefix after R1 and are not shipped content.

## Not verified

- Real Windows: the Program Files search was only tested with fake folders on Linux. No Windows machine run.
- Winetricks and Bottles prefix layouts are from their usual locations, not checked against a real install of
  either (none on this machine).
- Installs in non-default folders (user picked another folder in the installer) are found only through the
  configured path. The uninstall registry entry that records the real folder is not read.
- Fonts (installed into `C:\windows\Fonts`) are not reported as a content folder.
