# openscrap

A standalone, clean-room Rust take on Scrapbook MAX! 2 (the Windows digital scrapbooking app by Bluegrass
Publishing). It keeps the original's features and file formats, except Movie and Slideshow publishing, and makes
some of them better.

## No Scrapbook MAX! 2 needed

openscrap needs no Scrapbook MAX! 2 install, and it does not look for one. It comes with its own content in
`assets/`:

- Embellishments, shapes, paper scraps and backgrounds. Made for openscrap, public domain (CC0).
- Fonts: 15 families. 11 are under the SIL Open Font License (OFL). 4 are under Apache 2.0: Chewy, Permanent
  Marker, Satisfy and Special Elite. The list is in `assets/Fonts/README.md`.
- Three starter themes: Botanical Journal, Everyday Bright and Warm Craft.
- An English (US) main dictionary for the spell checker. It is used when your system has no
  English dictionary. Its licence is in `assets/LICENSES.md`.
- No photos are bundled. Stock Photo Search looks online (Wikimedia Commons). Clipart Search also looks online.

The licence file for each kind of content is in `assets/`: `LICENSES.md`, `LICENSES-shapes.md`,
`LICENSES-embellishments.md` and `LICENSES-templates.md`.

You can add your own pictures, templates and fonts in the openscrap folder of your Documents folder.

It supports `.sbm` project files and `.sm2t` template files. It is built clean-room, from the specs in `research/`.

## Download

Get openscrap from the [releases page](https://github.com/RyanAHayden/openscrap/releases):

- **Windows:** the file that ends in `-windows-x64-setup.exe`. It needs no admin rights. Windows may warn about an
  unknown publisher, as the installer is not signed: choose More info, then Run anyway. The `.zip` has the same files,
  to unpack by hand.
- **Linux:** the file that ends in `-linux-x64.tar.gz`. Unpack it and start `openscrap`.
- **macOS:** no download yet. Build it as below.

`SHA256SUMS.txt` on the same page has each file's SHA-256. How a release is made:
[`docs/RELEASING.md`](docs/RELEASING.md).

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

It writes two files in `target/package/`: `openscrap-VERSION-windows-x64.zip` and
`openscrap-VERSION-windows-x64-setup.exe`. Needs and details: [`docs/SETUP.md`](docs/SETUP.md).

## Open the app

```
cargo run                          # the app window, on the Welcome screen
cargo run -- --editor FILE.sbm     # the same window, on a project file's first page
cargo run -- --editor              # the same window, on the sample page
cargo run -- --version             # print the version
```

The window has the original's eight menus: File, Edit, Align, Page, Object, Effects, View and Help. Under them are
the Standard, Common and Align toolbars.

## What it does

- Welcome screen: Create a New Scrapbook (a starter theme or a blank page), or Open a Saved Scrapbook.
- Pages: add, remove, rename, Page Settings and Organize Pages.
- Objects: photos, embellishments, shapes, paper scraps, backgrounds, and three kinds of text (Caption, Ribbon
  Text, Journal Text).
- Picture effects: Image Effects, Eraser, Red Eye Removal, Adjust Color, Custom shape, Shadow and Transparency.
- Save and open `.sbm` project files.
- File > Publish To: images, PDF and HTML.
- Printing: Print Setup, Print and Print Preview.
- Templates and gallery packs: export a template, import one, add your own gallery pictures.
- Spelling, with a spell checker that uses a system dictionary, or the English (US) one openscrap brings.
- Preferences and Customize: toolbars, menus and shortcuts.
- Help: F1 opens `docs/help.md`.
- Extras: features beyond the original, such as Remove Background and Dark Mode. All are off until you turn them on in the
  settings file (`extras = remove-background`) or with `OPENSCRAP_FEATURES=remove-background`.

## Left out on purpose

- Movie and Slideshow publishing.
- CD burning and Screensaver.
- Email. Publish to PDF or images and attach those.
- Order Prints Online. It is the vendor's service.
- Home Page and Online Community. These are vendor web pages.
- The original's User's Guide.

## Status

- The whole app was checked by hand from start to finish. One scrapbook was made with only what openscrap brings
  and its online photo search. It was saved, reopened, and published to PDF and images. See
  `journal/2026-12-28-T35-whole-app-check/README.md`.
- Tested on Linux. The Windows download is built by `tools/package_windows.py`. Windows checks are recorded in
  the journal folders.
- Not run on macOS by us.

## Known gaps

- B41: Wikimedia photos 1920 px wide or less cannot be added. The app asks for the original, which the server
  refuses.
- B42: Titles in Chinese, Japanese and other scripts show as empty boxes in Stock Photo results.
- F91: A crash closes the window with no message.

The specs for the original's file formats and behaviour are in `research/`.

## Licence

openscrap's own code is free software under the GNU General Public License, version 3 only: see [`LICENSE`](LICENSE).
It comes with no warranty.

These parts have their own licences:

- The fonts: a licence file for each, in [`assets/Fonts/`](assets/Fonts/README.md).
- The artwork: [`LICENSES.md`](assets/LICENSES.md), [`LICENSES-shapes.md`](assets/LICENSES-shapes.md),
  [`LICENSES-embellishments.md`](assets/LICENSES-embellishments.md) and
  [`LICENSES-templates.md`](assets/LICENSES-templates.md), in `assets/`.
- Remove Background's code in `src/cutout`, adapted from PhotoCraft, under the MIT License:
  [`LICENSE-photocraft`](src/cutout/LICENSE-photocraft).
- `dxcompiler.dll` and `dxil.dll` in the Windows download are Microsoft's, not part of openscrap. Their terms are in
  the download's `licenses` folder.
- The Rust libraries built into openscrap, and the code in `src/cutout`: their licences and notices are in
  `LIBRARY-LICENSES.txt`, in every download (the Windows installer puts it beside `openscrap.exe`). It is made from
  `Cargo.lock` by `tools/library_notices.py`. `spellbook` and `option-ext` are under the Mozilla Public License 2.0.
  openscrap uses them unchanged; their source is at [spellbook](https://github.com/helix-editor/spellbook) and
  [option-ext](https://github.com/soc/option-ext), and the file links to the exact versions.
