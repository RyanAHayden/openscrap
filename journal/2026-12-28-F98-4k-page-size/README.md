# F98: Blank Scrapbook starts as 4K - Wide

A new Blank Scrapbook now starts as 4K - Wide, 3840 by 2160 pixels at 400 pixels per inch (9.6 by 5.4 inches in print). Text and objects stay about as large on the page as with the former default. The former default was Letter - Wide, 11 by 8.5 inches at 400, from F92. The original's default is 8 by 8 inches at 200.

## What I did

- Presets: each preset is now a whole page size, with its unit and resolution. "4K - Wide (3840 x 2160)" is the first entry. It sets pixels at 400 per inch. The other 13 are the original's and still set inches at 200 per inch. There are 14 presets and Custom.
- Default: Blank Project Defaults starts at 4K. Only this default changed. Old scrapbooks, a page size already saved in the settings file and the other presets are as before.
- A size shows as a preset only when width, height, unit and resolution all equal that preset's. The one exception is 11 by 8.5 inches at 400 per inch, which still shows as Letter - Wide, because blank scrapbooks started with it for a while. So 4K changed to Inches (9.6 x 5.4) shows as Custom.
- `src/app/page_settings.rs`: the presets, each with its unit and resolution. The Presets list is a little taller, so all 15 entries, Custom last, show without scrolling.
- `src/app/preferences.rs`: the default.
- Tests in `tests/app_new.rs`, `tests/app_preferences.rs` and `tests/app_page_settings.rs`: 4K on an existing page, saved and reopened; another preset after it; Letter - Wide at 400 keeps its name; a saved 8 by 8 at 200 is kept.
- A second test in `tests/app_new.rs` also held the old default, 11 by 8.5. It is updated to 4K.
- Looked at screenshots of Preferences and of the open Presets list.
- Wrote the decisions in `research/preferences.md` and `research/page-settings.md`. Updated the help in `docs/help.md`.

## Limit

- A person who was on, or pressed OK with, Letter - Wide at 400 has no blank page line in the file. That cannot be told from never having chosen, so they get 4K for new blank scrapbooks. The same limit already applies to 8 by 8 at 200.
- A settings file that has only some blank page lines reads the missing ones as 8 by 8 inches at 200.

## Not verified

- How a 3840 x 2160 page looks printed on paper: not printed. That needs a printer.
