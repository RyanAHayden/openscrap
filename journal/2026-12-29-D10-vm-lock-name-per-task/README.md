# D10: one windows-vm lock name per task

Two openscrap tasks could both take the same lock. The first to finish could stop the desktop's windows-vm and release the lock under the other. AGENTS.md now gives each task its own lock name. Docs only.

## What I did

- AGENTS.md: section "The desktop's windows-vm" now says each task takes and releases `openscrap-<task id>`.
  - It runs `docker stop windows-vm`, and releases, only if its own take succeeded.
- Chose this name because it needs no change in lumen. The script allows letters, digits, `.`, `_` and `-` in names.

## Checked

- Read lumen's `scripts/apollo-host/vm-lock.sh` on omarchy-desktop over ssh.
- Ran a copy of the script here, against a scratch lock folder (WINDOWS_VM_DIR):
  - `take openscrap-D10` exit 0.
  - `take openscrap-D9` exit 75: "openscrap-D10 holds windows-vm since ...".
  - `release openscrap-D9` exit 75.
  - `release openscrap-D10` exit 0.

## Noticed

- Two tasks with the same name would both get exit 0 from `take`. Seen by reading the script, not by running it.

## Not verified

None. The real VM was never started or locked. The lock script was run as a copy, not on the desktop.
