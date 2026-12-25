# T23: Triage the "Try these by hand" list

- The list is the runner's by-hand file in the main checkout's `.runner/outcome/` (not in git).
- It had 10 checks when T23 started. One more had already gone stale since the task was filed at 11.
- Now 3 are left, all needing a person or hardware:
  - R10: list a real .smb gallery pack. None is on this disk; a person must supply one.
  - T15: how dragging photos feels with a physical mouse on a HiDPI monitor.
  - R17: Photo CD and Slideshow CD with a real burner drive. Merged with R16's same burner check (duplicate).
- Dropped as duplicate:
  - R16: same as R17.
  - T16: same as T19.
  - F12 "compare handle look with the original": already queued as T21. Its reason (no activation) is stale: research/activation.md says the 2.0.7 app needs none.
- Dropped as stale:
  - C1 "run the editor window and look at it": the editor has since run under headless sway and in egui_kittest screenshot tests (T15 and T22), after the split.
  - T17 "which Mesa GL driver slint used": not a person's check, and slint was not picked. egui is the stack (T15).
- Moved to tasks an agent can run:
  - T19's caption and ribbon defaults compare went on F18 as a note. F15 has landed, so openscrap can make both now.
  - T8's eraser project check went as a note on the open task T18, which the planner refused as the same work. Its text is the same as a new task would have had.
  - T10's 251-page project check went to the new task T24.
- Tried and failed: nothing.

## Not verified

- That the runner's next settle pass keeps the edited file as written. It only rewrites on changes, and it drops the triage mark once T23 lands.
- None of the dropped checks was run by T23 itself. They are covered by the named tasks (T21, T15, T22, T19, F18, T18, T24) or are moot.
