# F40a1: The Page menu's rules, written down

Nothing changes on screen. Page > Add, Remove, Rename, Duplicate and Organize were already built and tested by F40. What was missing was the written rules: the code points to "The Page menu" in `research/page-tabs.md`, and that section did not exist. It does now.

## Why this task came back twice

- F40 and F40a each gave the notes to a helper session running in the background, then ended. The helper was stopped before it saved a file.
- So F40 had no notes and no journal, and F40a's summary named a section that was never written.
- This time the notes were written in the task's own session, and are in its commit.

## What was done

- `research/page-tabs.md`: new section "The Page menu". What F40 measured on the original comes first, what openscrap does differently after it.
- `research/ui-inventory.md`: the five commands and the three windows are ticked. Add's default name is corrected: the lowest free number, not the next one.
- No code or test was changed.

## Where the facts come from

- F40's session record holds the summary it wrote for its helper, made on 2026-12-26 when the original could still be run. The notes are that summary.
- The original was not run and no old dump was read. The task text's "check under Wine" is older than the clean-room rule.

## Checked

- The task's text against the code and `tests/app_pages.rs`: each command, its Undo and Redo, save and reload, and the limit of 250 have a test.
- `tests/app_pages.rs`: 14 tests pass.
- The pictures it draws of Add Page, Confirm Delete, Rename Page and Organize Pages were looked at. They have the fields the inventory lists.
- The one edit on `leftover/F40` is in main already.

## Not verified

- F40's measurements of the original: taken from its summary, not repeated (clean-room).
- Which size the original gives a blank page when two pages are equally large. openscrap takes the first.
- Whether the original's default name skips a name that differs only in capitals. openscrap does.
- Windows and macOS, and a real mouse on a desktop: the windows were driven in tests on Linux only.
