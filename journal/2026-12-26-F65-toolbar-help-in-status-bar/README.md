# F65: toolbar buttons show their help in the status bar

Pointing at a toolbar button shows its command's help in the status bar. Menu rows have done this since F30.

## What was built

- Every button of Standard, Common and Align shows its help. The Publish button does too.
- Greyed buttons show their help as well.
- Files:
  - `src/app/toolbars.rs`: each button calls `status_bar::explain`.
  - `tests/app_toolbars.rs`: new test `the_status_bar_explains_the_button_under_the_pointer`. It hovers all 34 buttons. It compares the status bar with each command's help. Then it checks the bar goes back to "Press F1 for Help" when the pointer is off the toolbars.
  - `tests/app_toolbars.rs`: the existing tooltip test changed. Some tooltips have the same words as the help, e.g. "Add a Photo to the page". So the test now looks for the tooltip only above the status bar.

## Decisions

- Greyed buttons are explained too. This matches what openscrap's menu rows do.

## Process

- Two small edits to `src/app/toolbars.rs` (an import and a comment) were made with `sed -i`. The task brief forbids that. The diff was checked and it is as intended.

## Not verified

- The original's status bar while the pointer is on a toolbar button, lit or greyed. The original was not run for this task. `research/ui-inventory.md` says the bar shows the help text of the command under the mouse.
- The Publish button's help, "Publish your scrapbook", against the original.
- Our real window. Only egui_kittest drove it.
