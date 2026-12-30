# Licence and provenance: built-in backgrounds, paper scraps, icons and dictionary

## Where the pictures come from

- Every picture under `Gallery/Images/Backgrounds/` and `Gallery/Images/Paper Scraps/` was made for openscrap.
- They were made by openscrap's own program, `examples/make_papers/` (Rust).
- The program computes each picture from numbers: noise, geometry and colours.
- It reads no picture, font or other file.
- Nothing is copied or traced from Scrapbook MAX! 2 or from any third party.
- The `_sbmax.jpg` set icons were made the same way.

## Licence of the pictures

- Dedicated to the public domain under CC0 1.0: https://creativecommons.org/publicdomain/zero/1.0/
- You may copy, change and use them for any purpose, without asking.

## Remake

- Run `cargo run --release --example make_papers` from the repository root.

## Sizes

- Backgrounds: 2400 x 2400 pixels, which is a 12 inch page at 200 dpi.
- Paper scraps: 800 x 800 pixels, which is 4 inches at 200 dpi. They tile without a seam.
- Set icons: 100 x 100 pixels.

## Backgrounds

| Set | Pictures |
|---|---|
| Botanical & Seasonal | Autumn Leaves, Eucalyptus Garland, Fern Corners, Spring Blossom, Summer Wildflowers, Winter Snowfall |
| Linen & Kraft | Brown Kraft, Dove Linen, Natural Linen, Stitched Kraft |
| Soft Pastels | Blush Glow, Buttercream Lattice, Lavender Stripes, Mint Dots, Sky Clouds |
| Watercolor Washes | Meadow Wash, Ocean Wash, Sunset Wash, Violet Wash |

## Paper scraps

| Set | Pictures |
|---|---|
| Canvas | Denim Canvas, Natural Canvas, Olive Canvas |
| Confetti | Midnight Confetti, Party Confetti, Pastel Confetti |
| Construction Paper | Brick Red, School Yellow, Teal |
| Cork | Dark Cork, Fine Cork, Natural Cork |
| Gingham | Blue Gingham, Green Gingham, Red Gingham |
| Kraft | Classic Kraft, Dark Kraft, White Kraft |
| Linen | Flax Linen, Rose Linen, Slate Linen |
| Plaid | Autumn Plaid, Highland Plaid, Lumberjack Plaid |
| Polka Dots | Mixed Dots, Navy Dots, Pink Dots |
| Stripes | Candy Stripe, Nautical Stripe, Sherbet Stripe |
| Watercolor | Blue Lagoon, Peach Blossom, Sage Mist |
| Woodgrain | Honey Oak, Walnut, Whitewashed Planks |

## Dictionary: English (US)

Files: `Dictionaries/en_US.dic`, `Dictionaries/en_US.aff` and `Dictionaries/README_en_US.txt`. The readme holds the copyright notices. It must stay beside the two files.

- Source: SCOWL (Spell Checker Oriented Word Lists), English Speller Database: https://wordlist.aspell.net/dicts/
- Package: Hunspell en_US, size 60 (the normal size, not "large"), version 2026.02.25.
- Download: https://downloads.sourceforge.net/project/wordlist/speller/2026.02.25/hunspell-en_US-2026.02.25.zip
- SHA-256 of the zip: `ac8e73310e951d88c52c2cf2ba54ceaca34f8486a81630ac8a75dc5f931179f9`
- Fetched: 2026-12-28. 47,551 entries.
- Word list: Copyright 2000-2026 Kevin Atkinson. Part copyright Benjamin Titze, on the same terms.
- Affix file: Copyright 1993 Geoff Kuenning, BSD-style.
- Terms: use, copy, modify, distribute and sell without fee, if the notices go with it.
- Unchanged from upstream.

How to update:

- Fetch the newer zip from the download link, and check its SHA-256.
- Replace the three files in `Dictionaries/`.
- Change this section: the version, the checksum and the date.

## Icons

Files: `Icons/<name>.png`, 72 pictures, one for each icon of the menus, toolbars, status bar and Select Photo
window. The names are the function names in `src/app/icons.rs`. Each is 96 x 96 pixels, 256 colours, with a clear
background. Together about 210 KB.

### Where the pictures come from

- Made for openscrap on 2026-12-28 and 2026-12-29, with agy (Google Antigravity's command line program) and its
  built-in image generator, from written prompts.
- The only picture given to the generator was openscrap's own first sheet of 16 icons (made the same way on
  2026-12-28), as a style reference.
- Nothing was copied or traced from Scrapbook MAX! 2 or from any third party.

### Licence of the icons

- Dedicated to the public domain under CC0 1.0: https://creativecommons.org/publicdomain/zero/1.0/
- You may copy, change and use them for any purpose, without asking.

### Remake

- The prompts are in `journal/2026-12-29-F100-bold-outline-icons/make.sh`. Each sheet is 16 icons in a 4 x 4 grid
  on flat magenta.
- The sheets are not in git. They are kept in the git-ignored `context/art/f100/`.
- `journal/2026-12-29-F100-bold-outline-icons/cut.py` clears the magenta, cuts each icon out and shrinks it to
  96 x 96. Its `picks.txt` says which cell is which icon.

### Where they are used

- The icons are inside every build. A release does not unpack them to the user's data folder.

## Other content

- Content that is not listed here has its own licence file.
