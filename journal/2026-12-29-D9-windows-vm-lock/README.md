# D9: the desktop's windows-vm lock in AGENTS.md

AGENTS.md now says how a task uses the desktop's windows-vm: take lumen's shared lock first, and release it after the VM stops, also when the task fails. Docs only. Found: two openscrap tasks can share the lock. Filed as D10.

## What I did

- AGENTS.md: new section "The desktop's windows-vm".
  - Before `docker start windows-vm`, take the lock as `openscrap` with lumen's `vm-lock.sh`.
  - Exit 75 means busy. Do not start, stop or use the VM. Any other failure: leave it alone too.
  - After `docker stop windows-vm`, release the lock. Do this also when the task fails.

## Checked

- The script `~/repos/lumen/scripts/apollo-host/vm-lock.sh` exists on omarchy-desktop. It came with lumen's T185.
- Its exit codes match the text: 0 done, 75 another holds it, 1 or 2 an error.
- Its take and release match the text.
- `vm-lock.sh status openscrap` over ssh exited 0.

## Noticed

- `take` succeeds again for a name that already holds the lock. So two openscrap tasks at once would share one lock.
- The first one to release would free the lock while the other still uses the VM.
- Filed as D10 (low). `plan add` first refused it as a duplicate of D9 itself; it is different work, so it was added with `--force`.

## Not verified

- `take` and `release` were not run, and the VM was not started. This is a docs-only change, and lumen may want the VM.
