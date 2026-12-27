# C4: one extent helper

Snapping had its own copy of the upright box round an object. Now it uses the one in align. No behaviour change.

- The box is the upright one round what an object shows: a picture's turned frame, a text's letters.
- `Editor::extent` in `src/editor/align.rs` is now `pub(super)`.
- `src/editor/snap.rs` calls it instead of its own closure.
- Both copies came from F35 and F36, which ran at once.

## Checks

- `cargo test --test editor_align --test editor_resize_rules`: 14 and 18 tests passed.

## Not verified

none
