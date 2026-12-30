# Built-in content

What openscrap comes with. Everything here is free to share: made for openscrap, public domain (CC0), or
under an open licence kept beside it. Nothing from Scrapbook MAX! 2 goes here.

- `Gallery/Images/{Backgrounds,Embellishments,Paper Scraps,Shapes}/<set>/`: PNG and JPEG pictures. A set's
  `_sbmax.jpg` is its icon.
- `Templates/`: themes (`.sm2t`): Warm Craft, Everyday Bright and Botanical Journal. Licences: `LICENSES-templates.md`.
- `Fonts/`: fonts (`.ttf`, `.otf`, `.ttc`) and their licences.
- `Dictionaries/`: the English (US) main dictionary for the spell checker: `en_US.dic` and
  `en_US.aff`, with the upstream `README_en_US.txt` that holds its copyright notices. Licence: `LICENSES.md`.
- `Icons/`: 72 PNG pictures for the menus, toolbars, status bar and Select Photo window. Licence: `LICENSES.md`.
  They are inside every build, so they are not read from this folder or unpacked to the data folder.

A debug build reads this folder in place. A release build carries it inside the program and unpacks it to
the user's data folder (`~/.local/share/openscrap/content` on Linux). A package can put it in `assets` beside
the program or in `share/openscrap` beside its `bin`. `src/builtin_content.rs` finds it.
