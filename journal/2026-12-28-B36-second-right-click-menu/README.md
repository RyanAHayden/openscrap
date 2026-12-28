# B36: a second right-click on the same item leaves its menu in front

A second right-click on an item, beside its open menu, put the window in front of the menu. Picking Delete then did nothing.

## The bug

- Where: the scrapbook list (Open) and the theme list (Create New Scrapbook).
- Steps: right-click an item. Then right-click the same item again, beside its open menu.
- The menu was drawn at the new place, but behind the window.
- Cause: the click brought the window to the front, over a menu that was already open.
- Found in F87, for the text windows.

## The fix

- One shared function, `right_click_menu` in src/app/open.rs, used by both lists.
- src/app/new_scrapbook.rs uses it too.
- On a right-click, it moves the menu to the front.
- src/app/spelling/as_you_type.rs already does this.

## Proof

- One new test per list. Both are named `a_second_right_click_beside_the_open_menu_leaves_it_in_front`.
  - tests/app_open.rs
  - tests/app_new_themes.rs. The theme list's test helpers live here, so the test is here, not in tests/app_open.rs as the task said.
- Each test right-clicks an item in its middle. Then it right-clicks 30 points up and left of that, picks Delete, and expects the delete question.
- Reproduced: yes. Before the fix (the main branch's src, commit d27cb17), both failed:
  - tests/app_open.rs:754: `assertion failed: shows(&h, "Send project \"Beach\" to the")`
  - tests/app_new_themes.rs:308: `assertion failed: shows(&h, "Send template \"Garden\" to the")`
- After the fix, both pass. All 26 tests of app_open and all 9 of app_new_themes pass.

## Why B22's check missed it

- B22's check was about a slow frame between two left clicks (a double-click). It never right-clicked.
- The checks of B6 and F19 that the task quotes were about undo. They did not cover this.
- So this is a different bug, not one of those coming back.
- The existing Delete tests right-clicked an item only once. So the menu was always in front.

## Other right-click menus

- Same egui popup: the toolbars (src/app/toolbars.rs) and the text windows (already fixed).
- The toolbars' menu does not have the bug. Checked with a second right-click added to a test in tests/app_toolbars.rs for one run: the pick still worked. The test file was put back.

## Not verified

- Not tried by hand in a real window. Only the headless test harness on Linux.
