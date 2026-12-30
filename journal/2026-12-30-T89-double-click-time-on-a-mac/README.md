# T89: Double-click time on a Mac: checked, green

Result: green. A text double-clicked: longest frame 1.6 ms, limit 11.1 ms. An empty photo frame: 1.6 ms. In T79 the text took 46.5 ms.

- No new Mac run. T87's run already measured this, and nothing product-side changed since.
- Read the raw log of T87's run myself, not just T87's journal: https://github.com/RyanAHayden/openscrap/actions/runs/52718327723
  - Conclusion success, commit 98bfad9, which contains B74.
- Test: `a_text_and_an_empty_photo_frame_open_at_once` in `tests/app_double_click.rs`.
  - Text best of 5 tries: 1.8, 2.0, 1.7, 1.6, 1.7 ms.
- `git diff 98bfad9 HEAD` over src, tests, Cargo.toml, Cargo.lock and .github is empty. So that run tested today's code.

No product code or test changed. Nothing failed along the way.

## Not verified

- One green run only. GitHub's Macs vary.
- The time in the real App window on a Mac. This is a test; the app was not started.
- How much of the drop from 46.5 ms is B74, and how much is the test now waiting for the page's first drawing. Both changed since T79, not measured apart.
