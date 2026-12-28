# openscrap

A standalone, clean-room Rust take on Scrapbook MAX! 2 (the Windows digital scrapbooking app by Bluegrass
Publishing). It keeps the original's features (except Movie and Slideshow publishing) and file formats, then makes
them better.

## No Scrapbook MAX! 2 needed

The goal: openscrap needs no Scrapbook MAX! 2 install. It will ship its own content, all copyright-free:

- Shapes, paper scraps and backgrounds.
- Embellishments.
- Starter templates.
- Fonts under the SIL Open Font License (OFL).
- Clipart search and stock photo search, built in and online.

It supports `.sbm` project files and `.sm2t` template files. From here on it is built clean-room, from the specs in
`research/`. It has no Movie or Slideshow publishing.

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

- Scanning the content galleries.
- Reading project files (`.sbm`) and template pages.
- The app window opens with all eight menus and the toolbars.
- Help, About and the User's Guide work. The help text is `docs/help.md`.
- Undo, Redo, Caption, Ribbon Text, Previous Page and Next Page work.
- Other menu items are greyed until they are built.
- The page editor can select, move, resize and turn items.
- Saving is not there yet.

Not built yet: the bundled content and the clipart and stock photo searches. Until they are, the app looks for a
Scrapbook MAX! 2 install to fill its galleries, and runs without one with that content missing.

The specs for the original's file formats and behaviour are in `research/`.
Features beyond the original are called extras: all off by default, and turned on in the settings file
(`extras = a, b`) or with `OPENSCRAP_FEATURES=a,b`.
