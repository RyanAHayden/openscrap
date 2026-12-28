# openscrap

A standalone, clean-room Rust take on Scrapbook MAX! 2 (the Windows digital scrapbooking app by Bluegrass
Publishing). It keeps the original's features (except Movie and Slideshow publishing) and file formats, then makes
them better.

## No Scrapbook MAX! 2 needed

openscrap needs no Scrapbook MAX! 2 install, and it does not look for one. It comes with its own content, all
copyright-free. Its own content is in `assets/`: embellishments and fonts under the SIL Open Font License (OFL). Still
to come:

- Shapes, paper scraps and backgrounds.
- Starter templates.
- Built-in stock photos.

You can add your own pictures, templates and fonts in the `openscrap` folder of your documents.

It supports `.sbm` project files and `.sm2t` template files. From here on it is built clean-room, from the specs in
`research/`. It has no Movie or Slideshow publishing.

## Build and test

You need a recent stable Rust toolchain (the crate uses edition 2024).

```
cargo build
cargo test --workspace
```

## Make the Windows download

```
python3 tools/package_windows.py
```

It writes `target/package/openscrap-VERSION-windows-x64.zip`. Needs and details: [`docs/SETUP.md`](docs/SETUP.md).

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
- Help and About work. The help text is `docs/help.md`.
- Undo, Redo, Caption, Ribbon Text, Journal Text, Previous Page and Next Page work.
- The Caption, Ribbon Text and Journal Text Properties windows work.
- Other menu items are greyed until they are built.
- The page editor can select, move, resize and turn items.
- Saving is not there yet.

Not built yet: most of the starter content. So far `assets/` has the
embellishments and fonts.

The specs for the original's file formats and behaviour are in `research/`.
Features beyond the original are called extras: all off by default, and turned on in the settings file
(`extras = a, b`) or with `OPENSCRAP_FEATURES=a,b`.
