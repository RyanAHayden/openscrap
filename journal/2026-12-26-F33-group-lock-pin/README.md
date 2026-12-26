# F33: group, ungroup, lock, unlock all, pin and unpin

Groups, locks and pins work in the page editor. They follow the original's rules, as measured under Wine. Groups can be resized and turned, which the task text and the help say they cannot.

## What was built

- Files:
  - `src/model/groups.rs`: groups, pins and locks live in the page model, so Undo and "unsaved changes" cover them.
  - `src/editor/groups.rs`: the six commands (Group, Ungroup, Lock, Unlock All, Pin, Unpin).
  - `src/project_model/groups.rs`: loading, copying, pasting and saving groups. Objects openscrap does not know keep their place.
  - Changes in selection, input, arrange, align, clipboard, pages, rulers and the status bar.
- Tests:
  - `tests/editor_groups.rs`: 24 tests.
  - `tests/editor_align.rs`: 3 new cases.
  - `tests/app_menus.rs`, `tests/editor_open.rs`, `tests/project_model.rs`: changed expectations.
    - Unlock All is always lit.
    - Locked objects let clicks through.
    - A group with nothing openscrap shows in it is kept as read, not listed.

## Decisions

- Groups resize and turn, because the original does. The task text and the help say they cannot.
- Unlock All makes no Undo step when nothing is locked, so there is no empty step.
- The saved `AspectRatio` is 1 until the group is resized or turned, as in the original. The spec review asked for this; at first the real ratio was written.
- Free group names look only at objects outside groups.
- Nothing is greyed for "edited", as openscrap has no Properties yet.

## How the original was measured

- Original 2.0.7 under Wine, at 34% zoom, on a page of eight empty frames.
- Each step was saved, and the file and screenshots were read.
- Scripts and screenshots are in `context/screenshots/f33/` (git-ignored).
- Wine prefix copy: `context/wine-f33` (git-ignored).

## How openscrap was checked

- A file openscrap grouped (nested, turned), pinned and locked was opened in the original.
- It was changed by one arrow key and saved.
- Every group, pin, lock and point came back the same. Other differences are what the original fills in on any save.
- Our window was drawn on the GPU. The outline pixels were exactly (76,137,22) for groups, and maroon for pins.

## Not verified

- Object > Properties on a group.
- The rectangle's dominant object when a group is among the selected objects. openscrap uses the distance to the box.
- The original's selection after Redo of Lock, and after Undo of an Ungroup with other objects selected.
- Shift with exactly one unpinned object among pinned ones.
- Text inside a resized group, against the original. openscrap grows journal and ribbon letters, as it does for several objects.
- Single Unlock in the right-click menu. openscrap has no such menu yet.
- A locked object whose members were locked by hand-editing the file.
- The final `AspectRatio` of 1 in the original: the file opened there still had the real ratio. The original writes 1 itself.
- Windows. Only Wine was used.
