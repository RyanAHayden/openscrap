# B13a: Save As moves the replaced folder to the trash

Save As over a taken name used to delete the old scrapbook's whole folder for good. Other scrapbooks and photos kept in that folder went with it. Now the old folder goes whole to the system's trash, where it can be found and restored beside the new scrapbook.

## The problem

- Save As over a taken name, answered Yes, deleted the old scrapbook's whole folder for good.
- Other scrapbooks and photos kept in that folder were lost too.

## Why F37's test missed it

- F37's overwrite test put a stray `old.txt` in the taken folder. It checked that only the new scrapbook's files were left.
- It took the loss as right, because the original does it. It never asked where the old files went.
- B13 itself landed only in part. Its code was never merged. It was saved only as a work-in-progress commit (5c88985).
- This task redid it on today's main, using the same idea.

## Reproduced first

Before the fix, with only the new tests added, on main's code (330e702):

- `cargo test --test app_save`: 16 passed, 3 failed.
- The three failures:
  - `what_else_a_replaced_folder_held_is_in_the_trash`: the trash was `[]`, and the test wanted `["Zoo (replaced)"]`.
  - `a_folder_the_trash_refuses_is_not_replaced`.
  - `a_folder_left_aside_by_a_cut_off_save_goes_to_the_trash_too`.

After the fix:

- `tests/app_save.rs`: 19 passed.
- `tests/app_new.rs`: 14 passed.
- `tests/app_templates.rs`: 13 passed.

## What changed

- Once the new scrapbook is in place, the old folder goes whole to the system's trash as "<name> (replaced)".
- If that name is taken beside it, it becomes "<name> (replaced 2)".
- It is not hidden, so it can be found and restored beside the new scrapbook.
- Files:
  - `src/app/save/files.rs` and `src/app/save.rs`: the move to the trash.
  - `src/app/templates.rs`: one line. The shared copy now needs to be told the trash. Its target is always a new folder, so nothing changes there.

## If the trash refuses

- The old folder gets its name back.
- Nothing is saved.
- A Notice says why.
- The name box comes back.

## A hidden folder from a cut-off save

- A hidden folder left by a save that was cut off used to be deleted by the next Save As.
- It now goes to the trash too.

## Decisions

- Whole folder to the trash, not keeping foreign files in place. It is simpler, nothing is mixed, and it matches Open's Delete, which can be recovered.
- The question's words stay the original's: "will delete the existing scrapbook".
- Auto-save copies are still deleted for good. That is documented behaviour.
- File > New over a taken name has the same loss, because it shares the code. It is outside this task's files, so it is filed as a follow-up: B28.

## Real trash check

- The same Save As was run with the real trash code on Linux.
- Its data folder was pointed at a scratch folder.
- The folder "Zoo (replaced)" arrived whole in `Trash/files`, with an info file.

## Not verified

- Save As over a taken name on Windows and macOS. Only the Linux trash was run. T39 saw Open's Delete, which uses the same trash call, put whole folders in the Windows Recycle Bin and restore them. macOS was never tried.
- A computer stopping between the two steps. This was not tried for real. Only the leftover folder it would make was checked.
