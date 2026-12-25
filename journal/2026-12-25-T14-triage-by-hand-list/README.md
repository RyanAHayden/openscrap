# T14: triage the Try these by hand list

The list had 14 checks from 13 tasks (more than `by_hand_max` = 10). It now holds 4.
The list lives in runner state (`.runner/outcome/by-hand.json` in the main checkout, not in git); there is no
runner command to drop single checks, so the file was edited directly (backup kept in the session scratchpad).

## Run here, then dropped

- **F2 and F4** (find the install on real Windows; `--find-install` on real Windows): duplicates of each other.
  Cross-built openscrap (`x86_64-pc-windows-gnu`, release), copied it to the `windows-vm` container, where
  Scrapbook MAX! 2.0 is installed in `C:\Program Files (x86)`, and ran `openscrap --find-install`. It found the
  install through the Program Files defaults and listed the content folders (Backgrounds 13, Embellishments 47,
  Paper Scraps 286, Shapes 120, Photos 10, Music 3, Templates 3), exit 0. The exe was deleted from the VM after.
- **T9** (fetch crates with an empty cargo cache): `cargo fetch` with `CARGO_HOME` set to an empty scratch folder
  downloaded every crate from crates.io, exit 0.
- **T5** (does T5's session leave a leftover branch): `git branch -a --list "*T5*"` shows none.

## Dropped as duplicate or stale

- **R7** "Open an .smb gallery pack": the same as R10's "list a real .smb pack" (kept).
- **T13** "Accent seen in openscrap's own editor": stale; `src/editor.rs` exists now and T15 was its next try.

## Moved to agent tasks (no person needed)

- **T4** slint skia-vulkan renderer: a machine check, filed as T17 (low).
- **T3** rotation/flips saved by the running app, **F5** apply a shape in the running app, **T15** (second check)
  accent beside the original's selection: all three said "activation not done", but `research/activation.md`
  found the full 2.0.7 app needs no activation and later tasks drove it under Wine. Filed together as T18 (low).

## Kept for a person (4)

- R10: list a real .smb pack (needs a pack file the person has).
- T8: a project with the eraser applied (mouse-drag tool).
- T10: Page > Import at 250 pages / a 251+ page project.
- T15: how dragging photos feels with a physical mouse on a HiDPI monitor.

## Not verified

- The `--find-install` run was in a Windows Server 2025 VM, not a desktop Windows PC; a non-default install
  folder (another drive) was not tried, as the VM has only the default install.
- `cargo fetch` was the empty-cache check; a full build from that empty cache was not run, to save time and
  memory (the build itself is the same as the gate's).
- Whether the runner's page shows the list as 4 checks once T14 lands: the list stays hidden until the runner
  sees T14 ticked, which happens after this session.
