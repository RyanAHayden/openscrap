# F92: Blank Scrapbook starts as Letter - Wide

A new Blank Scrapbook now starts as Letter - Wide, 11 by 8.5 inches at 400 pixels per inch (4400 x 3400 pixels). It was 8 by 8 inches at 200, and that is still the original's default.

## What I did

- Changed the default of Blank Project Defaults to Letter - Wide, 11 by 8.5 inches, 400 per inch. Only this default changed. Old scrapbooks, the presets and the page openscrap starts on are as before.
- Presets: 11 by 8.5 inches at 400 per inch shows as Letter - Wide, in Page Settings too, since the size tab is shared. Picking the preset sets 200 per inch.
- `src/app/preferences.rs` and `src/app/page_settings.rs`: the default and the Presets name.
- `src/app/settings.rs`: not on the task's file list. It is needed. Without it, a saved 12 by 12 would have become 400 per inch. A file that has some blank page line reads a missing one as 8 by 8 inches at 200 per inch.
- Tests in `tests/app_new.rs` and `tests/app_preferences.rs`. The first try at the window test read the Presets list's value, which is empty: its name is in the label.
- Wrote the decisions in `research/preferences.md` and `research/page-settings.md`. Updated the help in `docs/help.md`.

## Limit

- A person who pressed OK with 8 by 8 inches at 200 in an older version has no blank page line in the file. That cannot be told from never having chosen, so they get the new default.

## Not verified

- How fast a 4400 x 3400 page feels to edit and print on a slow computer: not measured.
