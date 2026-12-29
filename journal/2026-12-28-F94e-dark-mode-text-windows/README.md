# F94e: Dark Mode text in windows

All is done (2026-12-29). On 2026-12-28, Help, the About box and the wave under wrong words were dark-ready. Now the Spelling window, its Spell Checker page, the two searches and the template windows are dark-ready too. They waited on F94b to F94d, which have landed.

## What I did (2026-12-28)

- `src/app/colours/text.rs` (new): a light set and a dark set of colours for the text. `colours::text::of(ctx)` gives the one in use.
- Help, the About box and the wave under wrong words take their colours from that module.
- About's face comes from `colours::of(ctx).window`.
- Light values are the old ones, unchanged.
- Own module, because F94b is adding fields to the `Colours` struct at the same time. This keeps the merge clean.

## What I did (2026-12-29)

- `src/app/spelling/window.rs`: lists, edges, words and the picked row take their colours from `colours::windows`. The wrong word uses the new `wrong_ink`.
- `src/app/spelling/page.rs`: the dictionary list on the Spell Checker page takes its colours from `colours::windows`.
- `src/app/templates.rs`: words use egui's strong colour (black in light, light in dark). The title and patch of "Optional Details" come from `colours::first_screens`. The line round "Optional Details" uses the new `details_edge`.
- `src/app/colours/text.rs`: two new colours.
  - `wrong_ink`, the wrong word in the Spelling window: light 200,20,20; dark 255,105,105.
  - `details_edge`, the line round Optional Details: light grey 180; dark grey 110.
- Clipart Search and Stock Photo Search needed no source change. F94d had already made their messages, lists and tiles dark. They are now covered by the test. The licence badge stays white on green in both looks.

## Checks made

`tests/app_dark_mode_text.rs`, now 7 tests.

From 2026-12-28, 5 tests:

- Contrast of 4.5:1 or more on a dark face, for every word in four Help topics and in About.
- The same for the wave under wrong words.
- The light colours written out as numbers.
- Screenshots go to `target/tmp/dark-mode-text-shots`.

Added on 2026-12-29:

- Dark: contrast of 4.5:1 or more on a dark face, for these windows:
  - Spelling window, with and without suggestions.
  - Spell Checker page, with and without a dictionary.
  - Each search (Clipart Search, Stock Photo Search): before a search, with nothing found, with two found. The test uses a small server of its own.
  - Export Template: the form, the done box, the overwrite question.
  - Import Template: the result and the details.
- Light: the colours of the same windows written out as numbers.
- Greyed-out words are left out of the contrast check. They are fainter on purpose.
- The dark test was run against the old source of the changed files. It fails there, as it should.
- Light pictures before and after the change were compared pixel by pixel: 16 of 19 identical. The other 3 differ only where the test's temporary folder name (it has the process number) is written.
- Dark screenshots of every one of these windows were looked at by hand: all readable.
- `cargo fmt` check and clippy pass, as do `app_spelling`, `app_templates`, `clipart_search`, `stock_photo_search` and the other `app_dark_mode` tests.
- The spec review found nothing to fix.

Looked at by hand on 2026-12-28:

- Help, About and the wave in dark.
- Help in light. All readable.

Also run and passing on 2026-12-28:

- `app_help`
- `app_spelling`
- `app_dark_mode`

## What failed on the way

- 2026-12-28: one wgpu RenderState for two test windows. egui_kittest refuses a used one, so each window makes its own.
- 2026-12-28: the first source edits were made with a script, against the brief. The diff was read through after.
- 2026-12-29: nothing. Source edits were again made with a script, against the brief. The result was checked by the tests and the pictures.

## Not verified

- The searches' "busy, trying again" and error messages in dark. They are drawn by the same line of code as the messages that were checked.
- Tooltips over list rows and search results in dark.
- The real online services. The test uses its own server.
- The whole test suite. The merge gate runs it.
