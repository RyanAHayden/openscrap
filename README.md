# openscrap

A Rust remake of Scrapbook MAX! 2 (the Windows digital scrapbooking app by Bluegrass Publishing), reverse
engineered from the original and then improved. Same features and file formats first, then better.

## You need your own copy of the original

openscrap ships none of the original's content (papers, embellishments, shapes, fonts, music, templates). It
reads them at runtime from your own install of Scrapbook MAX! 2. Without one, the content is missing.

Where it looks, in order:

1. The path in the `OPENSCRAP_INSTALL` environment variable. It may name the install folder, a Wine prefix, or a
   Windows drive root. If it is set but holds no install, only step 2 is tried, else that is an error.
2. The `install = <folder>` line in the settings file, `~/.config/openscrap/settings`. Find It... on the welcome
   screen or the New window writes it, and keeps the other lines. When that folder is gone, the
   search goes on.
3. Wine prefixes: `$WINEPREFIX`, `~/.wine`, winetricks' prefixes in `~/.local/share/wineprefixes/`, and
   Bottles' in `~/.local/share/bottles/bottles/`.
4. Windows' Program Files folders, for an install folder named like `Scrapbook MAX! 2.0` (letter case ignored).

Check what it finds:

```
cargo run -- --find-install
```

## Build and test

You need a recent stable Rust toolchain (the crate uses edition 2024).

```
cargo build
cargo test --workspace
```

## Open the app

```
cargo run                          # the app window, on one empty 8 x 8 inch page
cargo run -- --editor FILE.sbm     # the same window, on a project file's first page
cargo run -- --editor              # the same window, on the sample page
cargo run -- --version             # print the version
```

The window has the original's eight menus: File, Edit, Align, Page, Object, Effects, View and Help, and the Standard, Common and Align toolbars under them.

## Status

Early. So far:

- Finding the original's install and listing its content folders.
- Scanning the content galleries.
- Reading project files (`.sbm`) and template pages.
- The app window opens with all eight menus and the toolbars.
- Help, About and the User's Guide work. The help text is `docs/help.md`.
- Undo, Redo, Caption, Ribbon Text, Previous Page and Next Page work.
- Other menu items are greyed until they are built.
- The page editor can select, move, resize and turn items.
- Saving is not there yet.

Findings about the original's file formats and behaviour are in `research/`.
Features beyond the original are called extras: all off by default, and turned on in the settings file
(`extras = a, b`) or with `OPENSCRAP_FEATURES=a,b`.
