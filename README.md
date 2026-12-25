# openscrap

A Rust remake of Scrapbook MAX! 2 (the Windows digital scrapbooking app by Bluegrass Publishing), reverse
engineered from the original and then improved. Same features and file formats first, then better.

## You need your own copy of the original

openscrap ships none of the original's content (papers, embellishments, shapes, fonts, music, templates). It
reads them at runtime from your own install of Scrapbook MAX! 2. Without one, the content is missing.

Where it looks, in order:

1. The path in the `OPENSCRAP_INSTALL` environment variable. It may name the install folder, a Wine prefix, or a
   Windows drive root. If it is set but holds no install, that is an error (no quiet fallback).
2. Wine prefixes: `$WINEPREFIX`, `~/.wine`, winetricks' prefixes in `~/.local/share/wineprefixes/`, and
   Bottles' in `~/.local/share/bottles/bottles/`.
3. Windows' Program Files folders, for an install folder named like `Scrapbook MAX! 2.0` (letter case ignored).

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

## Status

Early. So far:

- Finding the original's install and listing its content folders.
- Scanning the content galleries.
- Reading project files (`.sbm`) and template pages.

The editor itself is not built yet. Findings about the original's file formats and behaviour are in `research/`.
Features beyond the original are called extras: all off by default, and turned on in the settings file
(`extras = a, b`) or with `OPENSCRAP_FEATURES=a,b`.
