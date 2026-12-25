# F4: Command-line option to find the install

- Adds `openscrap --find-install` in `src/main.rs`.
  - Prints the report from `install::find_user_install`: install folder, how it was found, and each content
    folder with its file count or `missing`. Exit 0.
  - On error, prints the error to stderr and exits 1. For a configured folder with no install, that folder.
    For none found, the Program Files folders it looked in.
- Unknown options print usage to stderr and exit 2. No arguments still prints the version line as before.
- Decision: argument parsing is hand-rolled, no clap dependency, since there is one option.
- Spec review: a first version also took an optional PATH after `--find-install` and had `--help`. Both
  were not asked for and were taken out again.
- `tests/cli_install.rs` (new): 5 tests run the built binary with a clean environment. `OPENSCRAP_INSTALL`,
  `WINEPREFIX` and the ProgramFiles variables are removed, and `HOME` points at an empty temp folder.
  They use fake installs in temp dirs. Covers content folders via `OPENSCRAP_INSTALL`, a configured folder
  with no install, the none-found error with the places looked, no-args version, and an unknown option.
  All pass.
- Checked by hand on the real install in the Wine prefix `context/wine-full`. Found at
  `drive_c/Program Files (x86)/Scrapbook MAX! 2.0 (configured)`: Backgrounds 13, Embellishments 47,
  Paper Scraps 286, Shapes 120, Photos 10, Music 3, Templates 3 files.
- Hiccup: the worktree's `context/` symlink was missing. The real-install check used the main checkout's
  `context/` folder by absolute path, read only.

## Not verified

- Real Windows: the search for Program Files defaults and `USERPROFILE` was not run on Windows. Only a
  Wine prefix on Linux.
- File counts were not compared to what the original's gallery shows. The original was not run for this
  task. Counts come from F2's install module.
