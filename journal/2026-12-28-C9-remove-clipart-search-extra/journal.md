# C9: remove the `clipart-search` extra

## Did

- Removed `Extra::ClipartSearch` from `src/features.rs`. Nothing else used it, so turning it on did nothing.
- Updated `tests/features.rs`, one assertion in `tests/editor.rs`, and the note in `research/online-search.md`.

## Decided

- A settings file that still names `clipart-search` is **reported as unknown**, not quietly accepted.
  It follows the rule the file already states (a name that is not a known extra is never silently dropped),
  and needs no list of retired names. The app still starts; the line goes to the terminal.
- The user's settings file is not rewritten.

## Not verified

none
