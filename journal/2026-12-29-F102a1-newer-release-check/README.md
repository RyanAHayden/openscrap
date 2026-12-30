# F102a1: newer release check

Result: openscrap can now ask GitHub whether a newer release exists. Nothing in the app calls it yet.

## Change

- File: `src/update.rs` (new). It asks, reads the answer, and says whether a release is newer.
- File: `src/lib.rs`. One line: `pub mod update;`.
- File: `tests/update_check.rs` (new). The tests use a local stand-in server.
- File: `research/updates.md` (new). What is asked, what is read, and why.

## Decisions

- Versions are compared as numbers. Drafts, pre-releases and tags with a suffix never count. A running preview is older than its final version.
- 403, 429 and 5xx mean busy. It asks once and does not retry.
- 404 is a broken answer, not "nothing newer".
- 20 s for the whole question. 4 MB for the answer.
- A missing field is a broken answer. Empty notes (`null`) are fine.

The reasons are in `research/updates.md`.

## Checked

- The tests in `tests/update_check.rs` pass against a local stand-in server.
- The real answer of GitHub was looked at once by hand with curl on 2026-12-29. It showed `tag_name`, `draft`, `prerelease`, `html_url` and `assets` as expected. It said v0.1.0 was latest.
- The module itself asked the real GitHub once over https, from a throwaway program that is not kept. As version 0.0.1 it was given 0.1.0 with its notes, page and four files; as version 99.0.0 it was given nothing.
- Clippy on the library and this test file: no warnings.

## Not verified

- A real GitHub rate-limit answer. The 403 and 429 come from GitHub's documentation.
- Windows and Mac runs. CI does those.
- Clippy on the whole workspace and the full suite. The merge gate runs them.
