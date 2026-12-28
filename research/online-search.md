# Online search: free clipart (F79)

Our own decisions for the online search. The original Scrapbook MAX! 2 had no such search, so nothing here comes from it.

This file covers clipart only. A later task adds photos.

Terms are in GLOSSARY.md: Clipart Search, Embellishment, Picker, Built-in content, Extra.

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
