# B6: Undo and Redo on the page shown select the item they put back

## What was wrong

`note_restored` in `src/editor/pages.rs` returned early when the Undo or Redo changed the page
shown, and on a lone page (no project open). So the selection stayed as it was. The original
selects the item it put back on the page shown too (checked on Windows in T33, research/page-tabs.md,
Selection across pages).

## Why F19's check missed it

F19's check ("a test that moves on page 1, switches to page 2, undoes, and finds page 1 restored and
page 2 shown") looked only at the pages' contents after an Undo from another page. It never looked at
the selection, and never undid on the page shown. F27 and T25 then added the selection for Undo and
Redo from another page only, and their tests also undo from Page 2.

## Reproduced (before the fix, on main's code)

Two new tests in `tests/editor_open.rs`, run before changing any code:

```
cargo test --test editor_open select_the_item_they_put_back
test undo_and_redo_on_a_lone_page_select_the_item_they_put_back ... FAILED
test undo_and_redo_on_the_page_shown_select_the_item_they_put_back ... FAILED
assertion `left == right` failed: the item the Undo put back is selected
  left: None
 right: Some(ItemId(1))
```

A third test, `ctrl_z_and_ctrl_y_on_screen_select_the_item_they_put_back`, does T33's steps on screen
through the egui test harness: drag the photo, click the empty page, press Ctrl+Z; click again, Ctrl+Y.
Run with main's `src/editor/pages.rs` put back (fixed file saved aside, then restored):

```
assertion `left == right` failed: Ctrl+Z selects the photo it put back
  left: None
 right: Some(ItemId(1))
test result: FAILED. 0 passed; 1 failed
```

## Fix

`note_restored` now sets the editor's selection to the item put back when the changed page is the
page shown (or a lone page), keeping the old selection when no item differs. Other pages keep their
F27/T25 behaviour.

## After

`cargo test --test editor_open`: all pass, the three new tests included (the on-screen one passes
with the fix, after failing without it).

## Not verified

- Not run against the original again in this task: the behaviour comes from T33's Windows check
  (screenshots in context/screenshots/t33/u1 to u4), not re-checked here.
- The on-screen test deselects with a click on the empty page, not on the grey stage outside it as
  T33 did in the original: the stage click is not tested here.
