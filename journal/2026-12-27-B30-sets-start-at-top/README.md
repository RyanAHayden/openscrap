# B30: Sets start at the top

The Picture picker's list of sets (Add Embellishment, Paper Scrap, page Background) now starts at the top each time the window opens, not where it was last scrolled.

- The cause: egui remembered the scroll position under one fixed name for every opening. The fix is in `src/app/picture_picker.rs`: each opened window gets a number of its own for that list, as the file list already had.
- Picking a set, or switching tabs, in an open window keeps the position.
- F71's check ("a test imports a pack and sees its set in the picker") only asked whether the sets are listed. Its test met the kept position and pointed the mouse at the middle of the list to get around it. F71's journal filed this as a small flaw rather than fixing it.

## Checked

- New test in `tests/app_add_pictures.rs`: scrolls the sets for Embellishment and Paper Scrap, picks the last one, cancels, opens again, and sees the first set picked, at its first place.
- All tests of `tests/app_add_pictures.rs` and `tests/app_gallery_packs.rs` pass.

## Not verified

- The Background window's list has no test of its own. It is the same list and code.
- Switching to Clipart Search and back keeping the position: checked by reading the code only.
- Windows and macOS: only this Linux machine was used.
