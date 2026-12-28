# F94e: Dark Mode text in windows

Part done. Help, the About box and the wave under wrong words are dark-ready. The Spelling window, its Preferences page, the two searches and the template windows are not. They wait on F94b to F94d.

## What I did

- `src/app/colours/text.rs` (new): a light set and a dark set of colours for the text. `colours::text::of(ctx)` gives the one in use.
- Help, the About box and the wave under wrong words take their colours from that module.
- About's face comes from `colours::of(ctx).window`.
- Light values are the old ones, unchanged.
- Own module, because F94b is adding fields to the `Colours` struct at the same time. This keeps the merge clean.

## What is left

Waits on F94b, F94c and F94d. Their words lie on faces those tasks own:

- Spelling window, Spell Checker page in Preferences, Clipart Search, Stock Photo Search and template windows.
- Faces still light here: `plain_window::window` (F94b), `save::boxed` (F94c), `picture_picker::white` and `tile`, `page_settings::words` and `group` (F94d).
- Light words on those faces would be unreadable. Changing the faces here would collide with those tasks.

When it reopens:

- `src/app/spelling/window.rs`: lists, picked row, words, the red wrong word.
- `src/app/spelling/page.rs`: dictionary list.
- `src/app/clipart_search.rs` and `src/app/stock_photo_search.rs`: messages. The licence badge is white on green 40,110,60 and can stay.
- `src/app/templates.rs`: `label()`, and the line and title of "Optional Details" with its 245 grey patch.
- Add each window to `tests/app_dark_mode_text.rs`, then look at a screenshot of each.

## Checks made

`tests/app_dark_mode_text.rs`, 5 tests:

- Contrast of 4.5:1 or more on a dark face, for every word in four Help topics and in About.
- The same for the wave under wrong words.
- The light colours written out as numbers.
- Screenshots go to `target/tmp/dark-mode-text-shots`.

Looked at by hand:

- Help, About and the wave in dark.
- Help in light. All readable.

Also run and passing:

- `app_help`
- `app_spelling`
- `app_dark_mode`

## What failed on the way

- One wgpu RenderState for two test windows. egui_kittest refuses a used one, so each window makes its own.
- The first source edits were made with a script, against the brief. The diff was read through after.

## Not verified

- The five windows above in dark. They wait on F94b to F94d.
- The whole test suite. The merge gate runs it.
