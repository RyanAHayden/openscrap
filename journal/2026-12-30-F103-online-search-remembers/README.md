# F103: Clipart Search and Stock Photo Search remember what they found

The same words again show the pictures at once, even when the services are busy or offline, and also after a restart. Pexels and Unsplash results are not kept on disk.

## What was done

- New `src/online_search/cache.rs`, with tests in `tests/online_search_cache.rs`.
- `src/app/clipart_search.rs` and `src/app/stock_photo_search.rs` got one line each.
- `src/online_search/waiting.rs` got a small function.
- These three files are not on the task's file list. The app has to turn the cache on, so they had to change.
- `research/online-search.md` has a new section on what is remembered, and the privacy notes say so.
- `docs/help.md` says in "Adding pictures" what is kept and for how long.

## Decisions

- Kept: the lists of results, each part and Load More too. Also the small pictures.
- Not kept: the page-size pictures. Adding a picture still needs the internet.
- Not kept: errors, and an empty answer (nothing found). So a picture added later can still turn up.
- Not kept: photos of a shape when a service failed before enough were found (found by the spec review).
- Pexels and Unsplash results are never kept on disk. Their terms do not allow a copy. See `research/online-search.md`.
- Key: service, words (capitals and spaces evened out), kind, shape, and where the part starts.
- First part: Commons is looked for first, then Openverse. An Openverse answer given while Commons was busy is shown for up to 30 days.
- 30 days from when a result was found. Using it does not make it newer. About 200 MB, oldest out first.
- Old files are removed the first time a search is used in a run, and as more is written. Not at app start.
- Each file has a checksum. A damaged file is ignored, removed and made again.
- If the folder cannot be written, the search works as before, without remembering.
- With the user's own Pexels or Unsplash key, that service is still asked first. If it is busy, offline or broken, a remembered Commons or Openverse result is shown at once. A refused key is still said.
- The folder is per system: `$XDG_CACHE_HOME` or `~/.cache` on Linux, `~/Library/Caches` on Mac, `%LOCALAPPDATA%` on Windows. New folders are readable by the user only on Linux and Mac.
- Tests use a stand-in server and their own cache folder, never the user's.

## Checked

- The tests of the cache, Clipart Search and Stock Photo Search pass, and so does clippy.
- With real answers from Wikimedia Commons, and an empty cache folder of the check's own: "computer" (clipart) took 7.7 s the first time, as Commons was busy, and "beach" (photos) 2.8 s. The same searches in a new start took under 1 ms and asked nothing.
- The app could not reach Commons directly from this machine. The network here puts its own certificates in place of the services', and the app does not use the system's list of trusted ones, so it says Offline. The check went through a small relay on this computer, which used that list. This was so before F103; a follow-up is filed.

## Not verified

- Openverse with the cache on: only the stand-in server, to spare its 10 searches a day.
- The Mac and Windows folders. Only Linux was checked here.
- Pexels' API documentation page. It answered 403 here, and the archived copy had no readable terms.
