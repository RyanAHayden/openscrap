# B1: Git-ignore the context symlink

- Problem: `.gitignore` had `context/`. A pattern with a trailing slash matches only directories. Git sees the
  `context` symlink as a file, so each task worktree showed `?? context` as untracked. Sessions then ended with
  leftover branches.
- Before, on main's `.gitignore` in this worktree (with `ln -s <main checkout>/context context`):
  `git status --porcelain` printed `?? context`. This is the check failing on main.
- Fix: line 1 of `.gitignore` is now `/context`. No trailing slash, and anchored at the repo root.
- After:
  - `git status --porcelain` shows only ` M .gitignore`.
  - `git check-ignore -v context` prints `.gitignore:1:/context	context`.
- Also checked: in a scratch repo with the new `.gitignore`, a real `context/` directory (as in the main
  checkout) with files inside is still ignored.
- Side effect: the rule is now anchored, so a nested folder named `context` (e.g. `src/context/`) is no longer
  ignored. The old rule would have ignored it. Only the root one holds the original's files, so this is intended.

## Not verified

- The runner's own leftover `<slot>` branches no longer appearing at session end. That happens after this session
  ends, in the runner, so it can only be seen in later runs' `run.log`.
