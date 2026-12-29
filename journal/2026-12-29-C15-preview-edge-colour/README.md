# C15: Preview edge line takes its colour from the windows set

Done. The preview's edge line in Photo Properties and Adjust to Fit now comes from `colours::windows`, not a fixed grey. Nothing changes on screen: it is grey 120 in both light and dark.

## What I did

- `src/app/picture_properties.rs`: the edge line takes `preview_edge` from `colours::windows`.
- `src/app/adjust_to_fit.rs`: the same change.
- Removed the Color32 imports that were no longer used.

## Checks made

- `cargo test --test app_dark_mode_last --test app_adjust_to_fit`: all 8 + 3 passed.
- `cargo +stable fmt --check` on the whole repo.

## What failed on the way

- Nothing.

## Not verified

- none
