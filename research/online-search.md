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

- This section covers Clipart Search and Stock Photo Search. Stock Photo Search's extra rules (Pexels, Unsplash, shapes) are in "Free photos (F80)" below.
- Commons often answers `cirrussearch-too-busy-error` inside a 200 answer.
- Commons is asked at the same pace as before: pauses of 2, 2, 2, 2, 4, 6, 8, 10, 12 and 12 s, 60 s in all.
  - Not faster: every 0.5 s soon gave 429 (measured 2026-12-30).
- Each question runs on a thread of its own, so a slow service does not hold back the other's answer.
- When Commons is still busy at its second question (about 2 s), Openverse is asked at once.
  - Once per search. Commons goes on being asked meanwhile.
  - The first answer is shown. An answer of Commons counts also when it found nothing.
- Openverse's header `x-ratelimit-available-anon_search` says how many of the day's 10 searches are left.
  - With 3 or fewer left, Openverse is asked only after 4 pauses (8 s).
  - The number is kept in memory only, per address, for at most a day. Unknown counts as enough.
  - The header is not believed when the answer has an Age header above 0. Cloudflare keeps Openverse's answers, and such an answer carries the number from when it was first made. Measured 2026-12-30: "computer" gave `cf-cache-status` HIT, age 2019, available 7.
- If Openverse finds nothing, Commons is still asked until 8 s are over, then "nothing was found" is shown.
- If Openverse is refused or fails, it is not asked again in that search. Only when it was just busy and Commons itself stops working is it asked again. Commons is waited for up to the 60 s.
- A Commons that itself sends a 429 with a long retry-after is not waited for: Openverse is asked at once.
- If Commons is still busy, the message is Commons' busy message, with Try Again.
- The window says "Searching for ..." (Load More: "Loading more...") for the first 5 s (2.5 pauses). Only then does it say the search is busy: "The online search is busy. Trying again for up to a minute...".
- Measured 2026-12-30 in the app's window with real Openverse and a Commons made to be busy 5 times: pictures after 2.3 s, no busy text. Before, Openverse was asked only after 4 pauses (8 s).
- A new search, closing the window or going to the Gallery tab stops the asking. A stopped search shows the start text again. A stopped Load More keeps what was found.
- When Commons gives an answer the app cannot read, Openverse is asked at once. It is waited for if busy.
- Load More waits up to the same 60 s, on its own service only.
- Load More keeps the service it is on. Commons pages stay on Commons, and Openverse pages stay on Openverse.
- Measured 2026-12-28 with the app's request: Commons answered `cirrussearch-too-busy-error` on and off for about 16 s, then 28 good answers in a row. Openverse answered 429 with retry-after 49509, because its 10 searches a day were used up.
- Measured again 2026-12-29 through the Stock Photo Search window: Commons was busy by itself, and photos were shown after 7.0 s (Commons only) and 9.4 s (with Openverse, by timing). `tests/stock_photo_busy_live.rs` repeats it.
- Stock Photo Search uses the same switch. See "Free photos (F80)" below.
- Code: `src/online_search/waiting.rs`.

## Openverse

- `https://api.openverse.org/v1/images/`. No key.
- It is second because without an account it allows only:
  - 10 searches a day
  - 100 requests a minute
  - 1000 requests a day
- These limits come from its rate-limit headers. Over the limit it answers 429. The app treats 429 as busy.
- If retry-after is more than 60 s, that address is not asked again until then. This is kept in memory only, until the app is closed. It is per address, so Openverse's small pictures, which have their own limit, still work.
- A retry-after written as a date is not read. That is treated as plain busy.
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
- Clipart that is not a drawing (a PNG or JPEG) uses the same copy rule as photos, from Commons and from Openverse. Code: `largest_copy` and `copy_of_original` in `src/online_search/clipart.rs`.

## What is remembered (F103)

- Clipart Search and Stock Photo Search remember what they found. The same words again show the pictures at once, even when the services are busy or offline, and also after a restart.
- Code: `src/online_search/cache.rs`. Tests: `tests/online_search_cache.rs`.

### Kept and not kept

- Kept: the lists of results, each part and Load More too. Also the small pictures.
- Not kept: the page-size pictures. Adding a picture still needs the internet.
- Not kept: errors, and an empty answer (nothing found). So a picture added later can still turn up.
- Not kept: photos of a shape when a service failed before enough were found. The next search may find more.
- Not kept: anything from Pexels or Unsplash. See the terms below.

### Key and order

- Key: service, words (capitals and spaces evened out), kind (clipart or photos), shape, and where the part starts.
- First part: Commons is looked for first, then Openverse. So an Openverse answer given while Commons was busy is shown for up to 30 days.
- With the user's own Pexels or Unsplash key, that service is still asked first. If it is busy, offline or broken and Commons or Openverse has something remembered, that is shown at once instead of waiting. A refused key is still said.

### Where it goes

- Linux: `$XDG_CACHE_HOME/openscrap/online-search`, or `~/.cache/openscrap/online-search`.
- Mac: `~/Library/Caches/openscrap/online-search`.
- Windows: `%LOCALAPPDATA%\openscrap\cache\online-search`.
- New folders are readable by the user only, on Linux and Mac.
- Deleting the folder forgets everything.
- `tests/online_search_user_folder.rs` checks the folder of the system it runs on. It passed on Linux and Windows. It has not run on a Mac yet (T98).
- On Windows also with the real app, on 2026-12-30 (T95).

### Limits and damage

- 30 days from when a result was found. Using it does not make it newer.
- About 200 MB. The oldest files go out first.
- Old files are removed the first time a search is used in a run, and as more is written. Not at app start: without another search, an old file stays on the disk, but is not used.
- Each file has a checksum. A damaged file is ignored, removed and made again.
- If the folder cannot be written, the search works as before, without remembering.

### Terms (looked up 2026-12-30)

- Pexels and Unsplash are never kept on disk.
  - Unsplash API Guidelines (https://help.unsplash.com/en/articles/2511245-unsplash-api-guidelines): "All API uses must use the hotlinked image URLs returned by the API", for all uses of the image, not just search results. So a copy on disk is not allowed.
  - Pexels Terms of Service (https://www.pexels.com/terms-of-service/, updated 20 October 2026, read through the Internet Archive as the site refused our request): "Bulk, large-scale or systematic copying of Content is strictly prohibited unless explicit permission has been granted by us." Nothing in it says that a cache is allowed. The Pexels API documentation page could not be read.
- Openverse terms (https://docs.openverse.org/terms_of_service.html): no word against a cache. They forbid scraping and going round rate limits. Remembering asks it less.
- Wikimedia terms of use: no word against a cache.

## Small pictures in the tiles (B86)

This section covers Clipart Search and Stock Photo Search (since B89).

- A tile says "Loading..." on grey while its small picture comes.
- A picture that failed is tried 3 more times, after 2, 4 and 8 s. Only while the tile is in view. A new search tries again.
  - A busy service (429 or 503) was asked 5 times already, 2 s apart, so that is not repeated: "No preview" after about 8 s.
  - Then the tile shows the faded photo icon and "No preview". A screen reader hears ", no preview".
- No moving spinner: the window would redraw all the time.
- A see-through drawing that would not show on the tile gets a grey ground. This is when less than a quarter of the drawing stands out from the tile.
  - White drawings get it in the light look. Black ones get it in Dark Mode.
  - Plain grey, not the checkers used elsewhere. Their white squares would hide a white drawing.
  - A picture without clear parts never gets it.
  - The thin dark line that shrinking puts round white drawings is filed as B90.
- Code: `src/app/found_picture.rs`. Tests: `tests/clipart_search_tiles.rs`, `tests/stock_photo_search_tiles.rs` (B89). Gallery and folder tiles are unchanged.
- B43a only checked that pictures come while busy. It never looked at the tiles.

## Privacy

- The words typed are sent to these services.
- The words typed, and what Commons or Openverse found, are kept on this computer for about 30 days (until the first search after that), in the folder named in "What is remembered (F103)". Words sent only to Pexels or Unsplash are not kept. Deleting the folder forgets them.
- The User-Agent is generic. It names neither the app nor the user.

## Where the files go

- A picture is first downloaded to a temporary folder.
- Then it is copied into the project's `Resources\AutoPlay\Images`, like any added picture. See `research/adding-pictures.md`.
- So a saved scrapbook works offline.

## Adding and cancelling

- One click adds the picture to the page.
- Cancel during a download adds nothing.
- What was found stays for the next opening, in the same run or later. Commons and Openverse results are kept on disk for up to 30 days. Pexels and Unsplash results are not (see "What is remembered (F103)").

## Not an Extra

- Clipart Search is part of the standard app. It is not an Extra.
- The old Extra `clipart-search` is gone (C9). It did nothing. A settings file that still names it gets the unknown-extra report.

## Titles in other scripts (B42)

- Titles in Japanese, Chinese and other scripts are drawn with a font that has the letters.
- The app turns on eframe's `system_fonts`, so the whole window can use fonts on the computer. Nothing is bundled.
- If no font has a letter, it is left out. If that leaves no word, the picture is called "Photo" or "Clipart" (`src/app/readable.rs`).
- A screen reader still gets the real title, and the saved file keeps its real name.

## Free photos (F80)

The Stock Photo Search is the Stock Photos tab of Select Photo. It finds photos, not drawings. Its code is in `src/online_search/photos.rs`.

### Which service is asked, and when

- Pexels, then Unsplash. Each is asked only with the user's own key for it. Without a key, it is skipped.
- Then Wikimedia Commons, then Openverse. Neither needs a key.
- With a key, Pexels and Unsplash are asked in turn, before Commons. A busy one is asked again until the first 8 s are used, then the next one is asked.
- The 8 s are shared. Once they are used up, the rest of Pexels and Unsplash are asked once each, and Commons goes on at its own pace.
- Their pauses count too: after such a wait the next pause of Commons may be longer than 2 s. Openverse is still asked only when Commons is busy at its second question. The 8 s for which its last few searches are kept back may then be over already.
- Commons is asked in pauses of 2, 2, 2, 2, 4, 6, 8, 10, 12 and 12 s, 60 s in all. The pauses are the same as Clipart Search's.
- When Commons is still busy at its second question (about 2 s), Openverse is asked at once, once. Commons goes on being asked. The first answer is shown.
- With 3 or fewer of Openverse's 10 daily searches left, Openverse is asked only after 4 pauses (8 s). The rule is the same as Clipart Search's.
- If Openverse finds nothing, Commons is still asked until 8 s are over, then "nothing was found" is shown.
- If Openverse failed (not busy), it is not asked again in that search.
- When all failed, Commons is asked until the 60 s are over, if it was only busy.
- If Commons is refused for long (429 with a long retry-after) or its answer cannot be read, Openverse is waited for instead. This happens if it was only busy and is not refused for long.
- Pexels and Unsplash are not waited for beyond their turn.
- If nothing helps, the message is that of the first service that failed.
- A refused key is said at once, not skipped. The message says to check the key in the settings file.
- Offline is said at once. No other service is asked.
- Load More waits up to the full 60 s, on its own service only. It stays on its service.
- With a shape wanted, Commons is asked for further parts. If a further part is busy and there are no photos yet, the same switch to Openverse applies. Once there are photos to show, Openverse is not asked, and a further part is waited for only within the first 8 s. Then what is there is shown, and Load More goes on from there.
- A search no longer wanted asks nothing more.
- The window says "Searching for ..." (Load More: "Loading more...") for the first 5 s, as Clipart Search does. Only then, while a busy service is waited for, does it say: "The online search is busy. Trying again for up to a minute...".
- A new search, closing the window or going to another tab of Select Photo stops the asking.
- A stopped search shows the start text again.
- A stopped Load More keeps what was found.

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
- When Commons has none of the shape yet, but has more, Openverse's first page is asked (F80a1). This is done even with 3 or fewer searches left, as only Openverse can help. An answer already on its way is used, not asked twice.
- If Openverse gives none, or fails, the empty Commons part is kept. Load More goes on in Commons.
- Measured 2026-12-28: "beach", Square: 0 in the first 200 of Commons, 20 on the first page of Openverse.

### Sizes

- Small: 250 px wide from Commons. Openverse sends its thumbnail. Pexels and Unsplash send their own small picture.
- Page, from Commons: the largest copy Commons makes that is not wider than the photo, out of 1920, 1280, 960, 500, 330 and 250 px. The original only when the photo is narrower than 250 px.
  - A 1500 px photo comes as 1280 px. A 655 px one comes as 500 px. A little detail is lost, but it can be added.
  - Why: Commons soon answers 429 with retry-after 600 for originals (upload.wikimedia.org). Copies answer 200 (seen 2026-12-28, "Family Beach (7705349068)", 960 px wide).
  - Measured 2026-12-28: for a 960 px wide JPEG, copies of 250, 330, 500, 960 and 1280 px all answered 200. For a 1784 px one, 500, 960, 1280 and 1920 px did.
  - So Commons also makes copies wider than the original. The app does not use those, as they are only enlarged.
  - PNG copies (500 and 960 px) answered 200. One with see-through parts kept its alpha channel.
  - GIF copies were not measured.
- Page, from Openverse: its own file, as it is. When that file is a JPEG, PNG or GIF original of Commons and Openverse gives its width, the copy is used, by the same rule.
- Page, from Pexels: its large picture.
- Page, from Unsplash: at most 1920 x 1920, as a JPEG.

### Keys

- `pexels key = ...` and `unsplash key = ...` go in the settings file. There is no field for them in Preferences.
- A key goes only to its own service.
- Unsplash is told when its photo is used, as it asks.
- A new Unsplash key allows 50 requests an hour (its documentation).
- The settings file is read only when the app starts. A changed key needs a restart. The restart also forgets the refusals, which are kept in memory only.

### Adding

- Object > Photo always adds a new photo.
- An empty photo frame is filled by double-clicking it, then using the Stock Photos tab there.

### Testing

- Pexels and Unsplash were only tested against a stand-in server.
- A wrong key gets 401 from both (measured 2026-12-28).
- `tests/stock_photo_live.rs` checks the real services when run by hand with `PEXELS_KEY` or `UNSPLASH_KEY`.
