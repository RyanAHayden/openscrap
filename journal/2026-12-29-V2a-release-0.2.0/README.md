# V2a: openscrap 0.2.0, the tag

- The release notes are in `notes.md` here. They finish the draft V2 left on `leftover/V2`. They add the line on the four menu commands C8 removed.
- The version is 0.2.0 in `Cargo.toml` and `Cargo.lock`. V2 put that on main in af1609b.
- The annotated tag `v0.2.0` is made locally, on main's f9f94b6, with `notes.md` as its message.
- Tag f9f94b6, the newest commit on main when the notes were checked. B54 and C14 landed after it and go in the next release.
- Dark Mode is left out of the notes. It is an extra, off by default, and some parts are still to come.
- No CHANGELOG. The project keeps none; the tag's message holds the notes.

## Blocked

- The tag is not on origin. `git push origin v0.2.0` was refused by the runner's git fence, which blocks every `git push` from a task session. The runner has no command for pushing a tag.
- Not worked around. A person must push the tag. This task waits on that push.

## Checks

- `Cargo.toml` and `Cargo.lock` at f9f94b6 both say 0.2.0.
- The runner's gate passed on f9f94b6 before it landed.
- No `v0.2.0` on origin.
- main's GitHub run on f9f94b6 was cancelled by a newer push, so it gave no result.
- CI failed on `leftover/V2` and `task/B54` in the test `a_large_photo_is_read_beside_the_window`. Both branches lacked T58, which changed the large photo tests. f9f94b6 has T58.

## Second session, after the answer "Done"

- The person answered "Done" to a question with three choices. That does not say which one they did.
- Checked on GitHub: there is no `v0.2.0` tag and no 0.2.0 release. The latest release is 0.1.0.
- The git fence is still on. `git push --dry-run origin v0.2.0` was refused with "the git fence: no `git push` here". Nothing was pushed. It was not worked around.
- The tag exists only in this machine's repository. The first ask did not say so. A push from another computer would fail for lack of the tag. That may be what happened. This is a guess.
- The local tag still points at f9f94b6, on main. Its notes still fit that commit. Main has 199 newer commits. They go in the next release.
- Asked again, with the exact commands and where to run them. The runner reopens V2a by itself once release 0.2.0 exists.

## State left

- The local tag `v0.2.0` in this machine's repository.

## Not verified

- The release workflow and the release page. Nothing was pushed.
- That GitHub's CI passes on f9f94b6 itself. It passed on a later main commit that contains it (3b46ced, D10).
- The downloads were not built or started.
