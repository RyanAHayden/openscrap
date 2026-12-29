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

## State left

- The local tag `v0.2.0` in this machine's repository.

## Not verified

- The release workflow and the release page. Nothing was pushed.
- That the large photo test passes on GitHub's CI with T58.
- The downloads were not built or started.
