# T49: Stock Photo Search with real keys

The search with real keys was not run. On 2026-12-30 the person chose to skip it and keep the test against the stand-in (`tests/stock_photo_search.rs`). No app code changed.

## Why it was not run

- No real key exists here. `agent-runner login list` is empty, here and on the desktop (omarchy-desktop).
- Neither machine has a key in openscrap's settings file or in an environment variable. The desktop's ACCESS.md names none.
- Making an account with either service is the person's to do.
- The MacBook was not tried. It is off limits.

## Added

- `tests/stock_photo_live.rs`: three ignored tests that use the internet.
  - Pexels with a real key (`PEXELS_KEY`).
  - Unsplash with a real key (`UNSPLASH_KEY`).
  - A wrong key, at both services.
- The key tests search "beach", Load More, each of Landscape, Portrait and Square, a small picture, and a download.
- Without its key, a key test fails. It does not pass.

These are here if keys are ever saved. Nobody is expected to run them.

Once the Logins `pexels` and `unsplash` are saved, run:

```
agent-runner login use pexels --env PEXELS_KEY -- cargo test --test stock_photo_live -- --ignored --nocapture pexels
agent-runner login use unsplash --env UNSPLASH_KEY -- cargo test --test stock_photo_live -- --ignored --nocapture unsplash
```

## Checked on 2026-12-28, without a key

- A wrong key gets 401 from both services. The wrong-key live test passes.
- The app's message: "Pexels: It answered with error 401. Check its key in the settings file." Unsplash gives the same message.
- One public photo from each picture server, asked with the sizes the app uses:
  - Unsplash: a JPEG of 1920 x 1276.
  - Pexels: a page picture of 1300 x 1300, and a small one of 350 x 350.
- The addresses were written by hand, not taken from a search answer.
- Unsplash's documentation has the search parameters and answer fields the app uses. A new key (demo mode) allows 50 requests an hour.
- Pexels' documentation page could not be read with curl. Only a 5 KB page came back, with none of the text.

## Checked on 2026-12-30, against the stand-in

- `cargo test --test stock_photo_search`: all 19 tests pass. One of them asks the stand-in for Pexels and Unsplash with made-up keys, and has Pexels answer "busy" and "wrong key".
- The three live tests were built, not run.

## To look at if keys are ever added

- What Unsplash answers over its hourly limit. Its docs do not say. Recalled, not checked: 403. The app would then show "check its key", not "busy".
- Unsplash's API Guidelines ask for the photographer and Unsplash to be credited. The app shows the photographer on hover, but puts no credit on the page. Neither was changed.

## Not verified

- Pexels and Unsplash searches with a real key were not run, by the person's choice.
- Whether Unsplash accepts the "photo was used" call. The app ignores its answer, so the live test cannot see it.
- The over-limit answer.
- Windows and macOS were not run.
