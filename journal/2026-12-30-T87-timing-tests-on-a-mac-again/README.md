# T87: The timing tests on a Mac again: green, 11 of 11

Result: green, 11 of 11 passed. A text and an empty photo frame both open in 1.6 ms, limit 11.1 ms. In T79 the text took 46.5 ms.

- Run: https://github.com/RyanAHayden/openscrap/actions/runs/52718327723
- From main at 98bfad9, which contains B74. Image macos-26-arm64 (20261215.0569.1), release build.
- Job 09:14:58 to 09:25:59 UTC, queued since 09:09:55. The tests step took 6 min 39 s, including compiling.
- Started with `gh workflow run mac-check.yml -f check=timing-tests --ref main`, with the repo owner's token for that one command, as docs/SETUP.md says.
- An earlier start never ran: https://github.com/RyanAHayden/openscrap/actions/runs/52715888417 (main at 424dbb0). "The job was not acquired by Runner" after 15 minutes, no Mac free. Started again.
- The person's MacBook was not used.

## The T79 failure

- `tests/app_double_click.rs`, `a_text_and_an_empty_photo_frame_open_at_once`: shrinking a photo 22.2 ms, so limit 11.1 ms.
  - Text best 1.6 ms (tries 1.8, 2.0, 1.7, 1.6, 1.7). T79 had 46.5 ms.
  - Empty photo frame best 1.6 ms (tries 1.7, 1.6, 1.6, 1.6, 1.6). Timed on a Mac for the first time.
  - Its preview is still drawn on the App window's thread. This test does not need a fix for that.

## Passed on the Mac

- "Best" = longest frame of the best of 5 tries, as a range over the test's cases. Only real time counts on a Mac.
  - Page Settings 1.9 to 2.5 ms, reading 540 ms
  - Picture Properties 1.6 to 2.2 ms, reading 425 ms
  - Text Properties, OK with a large fill 1.1 to 5.5 ms, reading 498 ms
  - Spelling dictionary 2.1 ms, reading 46 ms
  - First text window (all 5 tries): first 3.8 to 5.2 ms, second 3.0 to 3.6 ms with one try of 22.9 ms. Listing fonts 25 to 44 ms.
  - Large photo dropped in 1.8 to 14.8 ms, reading 444 ms
  - Adjust to Fit 0.8 to 3.3 ms, reading 444 ms
  - Double-click on a large photo: first 2.0 ms, second 4.1 ms. Shrinking 16.5 ms.
  - Same large photo twice: 3.8 and 1.5 ms. Reading 456 ms, comparing 5.3 ms.
  - Paste a large photo 1.3 to 1.4 ms. Reading 447 ms, comparing 4.2 ms.

## Also seen

- A large photo dropped in as Background (tile) had tries of 14.8 to 38.1 ms. As Paper Scrap, 7.5 to 47.6 ms. The other answers' best is under 4 ms.
  - Both are inside the test's limit (a quarter of the reading, 111 ms).
  - Cause not looked into. Nothing filed.
- This Mac was quicker overall than T79's: readings 425 to 540 ms, against 604 to 1069 ms. So not all of the text's drop need be B74. But 46.5 to 1.6 ms is far more than that.

No product code changed.

## Not verified

- One green run only. GitHub's Macs vary.
- How much of the drop from 46 ms is B74, and how much is the test now waiting for the page's first drawing before it clicks. Both changed since T79, not measured apart.
- The time of the double-click in the real App window on a Mac. These are tests; the app was not started.
- Why Background (tile) and Paper Scrap take longer.
