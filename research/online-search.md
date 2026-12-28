# Online search: free clipart (F79) and free photos (F80)

Our own decisions for the online search. The original Scrapbook MAX! 2 had no such search, so nothing here comes from it.

This file covers clipart (F79, first) and free photos (F80, last).

Terms are in GLOSSARY.md: Clipart Search, Stock Photo Search, Embellishment, Picker, Built-in content, Extra, Empty photo frame.

Measured on 2026-12-28 with real requests, unless a line says otherwise.

## Which service is asked first

- Wikimedia Commons is asked first: `https://commons.wikimedia.org/w/api.php`. No key.
- The words are sent with `filetype:drawing haslicense:unrestricted`.
- It gives 20 at a time, paged by `gsroffset`.
- Each result's license is checked again. Only CC0 and public domain are kept.

## When Commons is busy

- Commons often answers `cirrussearch-too-busy-error` inside a 200 answer.
- The app asks up to 5 times, 2 s apart.
- Then it turns to Openverse. This happens for the first part of a search only.
- It also turns to Openverse when Commons gives an answer the app cannot read.
- If Openverse fails too, the message is Commons' busy message.
- Load More keeps the service it is on. Commons pages stay on Commons, and Openverse pages stay on Openverse.

## Openverse

- `https://api.openverse.org/v1/images/`. No key.
- It is second because without an account it allows only:
  - 10 searches a day
  - 100 requests a minute
  - 1000 requests a day
- These limits come from its rate-limit headers. Over the limit it answers 429. The app treats 429 as busy.
- Filters: `license=cc0,pdm` and `category=illustration`.
- The code asks 20 at a time and stops at 240 results.
- The 20 and the 240 are not measured again. The daily searches were used up before that.

## Drawings (SVG)

- Commons makes PNG pictures of its SVG drawings only in some widths.
  - 250, 960 and 1920 answered 200.
  - 300 and 1000 answered 400.
- So a small picture uses 250, and the page gets the 960 one.
- Commons soon refuses to send more originals, but not these pictures. This is from F79 and not measured again.
- An SVG with no such picture is drawn by the app to a PNG.
  - For the page, its longest side is 1024 px.
  - A small picture is drawn at the size it is shown, 96 px.
- A drawing may not load files from this computer.

## Pictures that are kept

- PNG, JPEG and GIF are kept as they are.
- Up to 40 MB is read. Anything else is refused.

## Privacy

- The words typed are sent to these services.
- The User-Agent is generic. It names neither the app nor the user.

## Where the files go

- A picture is first downloaded to a temporary folder.
- Then it is copied into the project's `Resources\AutoPlay\Images`, like any added picture. See `research/adding-pictures.md`.
- So a saved scrapbook works offline.

## Adding and cancelling

- One click adds the picture to the page.
- Cancel during a download adds nothing.
- What was found stays for the next opening in the same run.

## Not an Extra

- Clipart Search is part of the standard app. It is not an Extra.
- The Extra `clipart-search` in `src/features.rs` is something else. It searches the Built-in content by word.

## Free photos (F80)

The Stock Photo Search is the Stock Photos tab of Select Photo. It finds photos, not drawings. Its code is in `src/online_search/photos.rs`.

### Which service is asked, and when

- Pexels, then Unsplash. Each is asked only with the user's own key for it. Without a key, it is skipped.
- Then Wikimedia Commons, then Openverse. Neither needs a key.
- The next one is asked when one is busy. For Commons, it is also asked when Commons' answer cannot be read.
- A refused key is said, not skipped. The message says to check the key in the settings file.
- Offline is said at once. No other service is asked.
- Load More stays on its service.

### Free to use

- Without a key, only CC0 and public domain are kept.
- CC BY is left out. It needs a credit line, and a page has no place for it.

### Wikimedia Commons

- The words are sent with `filemime:image/jpeg haslicense:unrestricted`.
- It gives 20 at a time when all shapes are wanted.
- Commons cannot filter by shape. So with an orientation, the app asks for 50 at a time, up to 4 times, until it has 12. Then it picks the photos of that shape by their sides.
- Square means one side is at most 1.1 times the other.

### Openverse

- `category=photograph`. Same licence filter as clipart.
- `aspect_ratio` is `wide`, `tall` or `square` for the shape wanted. None is sent for All.
- When Commons finds none of the shape in its first part, but has more, Openverse's first page is asked (F80a1).
- If Openverse gives none, or fails, the empty Commons part is kept. Load More goes on in Commons.
- Measured 2026-12-28: "beach", Square: 0 in the first 200 of Commons, 20 on the first page of Openverse.

### Sizes

- Small: 250 px wide from Commons. Openverse sends its thumbnail. Pexels and Unsplash send their own small picture.
- Page, from Commons: the 1920 px wide picture Commons makes, or the original when it is not wider than that.
- Page, from Openverse: its own file, as it is.
- Page, from Pexels: its large picture.
- Page, from Unsplash: at most 1920 x 1920, as a JPEG.

### Keys

- `pexels key = ...` and `unsplash key = ...` go in the settings file. There is no field for them in Preferences.
- A key goes only to its own service.
- Unsplash is told when its photo is used, as it asks.
- A new Unsplash key allows 50 requests an hour (its documentation).

### Adding

- Object > Photo always adds a new photo.
- An empty photo frame is filled by double-clicking it, then using the Stock Photos tab there.

### Testing

- Pexels and Unsplash were only tested against a stand-in server.
- A wrong key gets 401 from both (measured 2026-12-28).
- `tests/stock_photo_live.rs` checks the real services when run by hand with `PEXELS_KEY` or `UNSPLASH_KEY`.
