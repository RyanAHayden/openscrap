# T62: Stock Photo Search waits while the real services are busy

The check that B43b skipped is now run. With the real services busy, Stock Photo Search says it tries again, then shows photos. It passed on 2026-12-29 on this Linux machine. No app code changed.

## Reproduced

- Earlier journals said the real services cannot be made busy. That was not needed.
- Wikimedia Commons was busy by itself.
- Three curl requests about 3 s apart all got `cirrussearch-too-busy-error` in a 200 answer.
- We did not make it busy.

## Added

- `tests/stock_photo_busy_live.rs`: two ignored tests. They drive the real window with the app's own 2 s pauses.
- They fail if Commons is not busy. A run that checked nothing never passes.
- Command: `cargo test --test stock_photo_busy_live -- --ignored --nocapture --test-threads 1`

## Results

- Both real services: the busy text showed after 0.3 s. Photos showed after 9.4 s.
  - That is past the 8 s after which Openverse is asked. So the photos probably came from Openverse.
  - This is inferred from the time. The test does not record the service.
- Real Commons, with Openverse played by a local server: the busy text showed after 0.2 s. Photos from Commons showed after 7.0 s.
  - The local server answered 429 with retry-after 49509. Its 10 searches a day are not used up.

## Checked

- Pictures of the busy window (first test) and of the photos (both tests) were looked at.
  - The text fits. There is no Try Again button. Small photos load.
- The pictures are in `target/tmp/stock-photo-busy-shots`. They are not in git.
- Clippy on the new test and the format check pass.
- No other machine was tried. The check passed here, and the services are the same from anywhere.

## Not verified

- A wait longer than 8 s on the real Commons. It recovered after 7 s. Longer pauses are tested only with the stand-in server.
- Load More while the real Commons is busy.
- Windows and macOS.
