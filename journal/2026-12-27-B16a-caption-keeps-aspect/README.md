# B16a: a caption keeps its aspect after Shift is let go

A caption resize that started with Shift held keeps the aspect to the end, by a corner or a side. With Shift pressed only after the button, letting go frees it again.

## What

- Code: `src/editor/input.rs`, and a small rule `keeps_shift` in `src/editor/geometry.rs`.
- Test: `a_caption_goes_on_keeping_its_aspect_only_when_its_resize_started_with_shift` in `tests/editor_resize_rules.rs`. It drives the real app in a headless window with pointer and key events.
- The test also covers:
  - A caption's right side.
  - Shift pressed only after the button: the corner and the side are free.
  - Journal text's corner: free again either way. That already held.
- All 19 tests in `tests/editor_resize_rules.rs` pass.

## Before the fix

- On main's code, reproduced: yes.
- The new test failed on main.
- A 4 x 2 in caption, corner dragged 1.0 across and 0.2 down, Shift held at the start and let go halfway. It came out 5 x 2.2, not 5 x 2.5.
- The run stopped at that first case, so the side case was not seen failing separately.

## Decisions

- The rule goes by the keys held when the button went down, not when the drag is first noticed. Ribbon text already does this.
- Journal text and photos are unchanged. They are B16b.

## Not verified

- The original was not run (clean-room rule). The numbers come from `research/snapping.md`.
- Not tried by hand in a real window.
