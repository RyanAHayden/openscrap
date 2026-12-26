# B7: rotate zones round the side handles

## What the task asked
- T33 reported that three of the four side-middle handles of a turned item have a rotate half disc. The other one does not.
- Find the rule that picks the three, and match it.

## What I found
- The rule is "all four, upright too". Every side-middle handle has a rotate zone, on every side, at every angle tried.
- T33's palette wrap explains the "three". Its colour map had 12 colours for 14 pointers. The 13th pointer, a curved rotate arrow, was drawn white, the same as the plain arrow. So the right middle's zone was there but invisible.
- The brief's premise was wrong. I followed the measurement.
- This was reported by T33. It is not a repeat of a ticked task.
- Details are in `research/ui-inventory.md`, "Rotate zones round the side handles [seen B7, Windows]".

## How it was measured
- The VM driver ran as a scheduled task with `/IT`, running `pythonw drv.py` on a job in the console session. This is the same setup as T29 and T33.
- QEMU monitor `mouse_move` woke the pointer.
- A new `scanj` command logged the pointer key for each point as JSON. Each pointer is named by a hash of its image.
- One harmless oddity: the busy spinner showed during the first corner scan at 90 degrees, while the app was still loading. It only touched a corner box.

## Reproduced on main (before the fix)
- New test `every_side_handle_has_a_rotate_half_disc_outside_as_in_the_original` in `tests/editor_handles.rs`.
- Run with `cargo test --test editor_handles` on main's `src/editor/geometry.rs`. It failed:

```
thread 'every_side_handle_has_a_rotate_half_disc_outside_as_in_the_original' panicked at tests/editor_handles.rs:354:9:
assertion `left == right` failed: 0 degrees, (766, 193)
  left: None
 right: Some(Rotate)
test result: FAILED. 16 passed; 1 failed
```

## The fix
- `handle_under` in `src/editor/geometry.rs` now checks, after the corner handles and before the side handles, whether the point is on or beyond a side's outline and within `ROTATE_REACH` of that side's middle. If so, it returns `Handle::Rotate`.
- After the fix, the same command gives `test result: ok. 17 passed; 0 failed`.
- The test holds 60 points read in the original. They are out, aside and past each side, at 0, 10, 30, 45, 60, 90 and 120 degrees. It also checks that the inner half of each handle still resizes.
- Older tests changed. They encoded T21's "no zone upright":
  - Points just outside a side middle now expect Rotate.
  - Drags of a side handle now grab its inner half, 2 px inside.
  - `the_editor_shows_the_original_pointers` checks 6.95 in (resize) and 7.1 in (rotate) beside the right middle.

## What failed along the way
- A first point-picking script compared 6 characters of the scan name instead of 5. It printed nothing. Fixed.

## VM left as found
- Deleted `C:\b7` and the scheduled task `b7job`.
- The container was running before, and is left running.

## Not verified
- Wine was not rescanned. T21's "no zone upright" there was not re-checked. Windows is the reference.
- Only one frame shape (1038x519), and only empty photo frames. Captions, embellishments and text were not checked.
- Only 25% zoom. The sizes were the same at 25% and 50% in T33.
- Turn angles past 120 degrees were not scanned. 150 to 330 degree files were made but not read. By symmetry of the rule they should match.
- The order between the side half disc and the corner zones or handles on very small items, where they overlap.
- The exact outline pixel. It is 1 px and inconsistent in the original.
- The Windows Server 2025 VM is not a desktop Windows of the app's era. No real mouse was used.
- The drag itself from a side zone. Only the pointer shape was read, not whether a drag there turns the item in the original. T21 showed the curved pointer means a turn at the corners.
