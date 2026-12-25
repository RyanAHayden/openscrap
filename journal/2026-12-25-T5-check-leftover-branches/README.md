# T5: check that sessions no longer leave leftover branches

## What I did
- Read .runner/run.log in the main checkout (the runner's log) and listed the leftover/* branches.
- B1 (git-ignore the context symlink as '/context') landed on main at 13:10:34.
- Two leftover branches were saved after that: leftover/s3-2 at 13:11:18 (the session of R4, which ran 9 min and so started about 13:01) and leftover/s1-4 at 13:19:49 (the session of T4, which ran 19 min and so started about 12:59). Both sessions started from a main without B1, so their worktrees still had the old 'context/' rule; both saved only the `context` symlink.
- Every session that started after B1 landed ended with no leftover branch: F3, R3, R2, R6, R7, F4, F5, F6, F7, R9, D1 (13:11 to 13:32).
- In this T5 worktree, `git status --porcelain --ignored` shows `context` as ignored (`!!`), not untracked.
- Result: the check passes. No change to .gitignore was needed.

## Left behind
- The old leftover branches (leftover/s1, s1-2, s1-3, s1-4, s2, s2-2, s3, s3-2, local and on origin) still exist. Each holds only the context symlink. I did not delete them: they are the runner's, and this task only checks.

## Not verified
- T5's own session end: this session cannot see whether the runner saves a leftover for it after it ends; the next run.log lines will show it.
