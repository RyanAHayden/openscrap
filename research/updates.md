# Newer release check

How openscrap finds out whether GitHub has a newer release.

The code is in `src/update.rs`. The tests are in `tests/update_check.rs`.

The module has no window. Nothing in the app calls it yet. Later parts of F102 do the download and the popup.

## What is asked

- One address: `https://api.github.com/repos/RyanAHayden/openscrap/releases/latest`. No key.
- openscrap sends `User-Agent: openscrap`, and nothing else of its own.
- It does not send the version that runs.
- It does not send anything about the system or the user.
- HTTP adds its own `Host`, `Accept`, `Accept-Encoding` and `Connection` headers.

## What is read

The answer is JSON. These fields are read:

- `tag_name`: the version, as `v0.3.0`. The `v` is taken off.
- `draft` and `prerelease`: `true` means the release does not count.
- `body`: the notes, in Markdown.
- `html_url`: the page of the release, for a browser.
- `assets`: the files. For each one, `name`, `size` (in bytes) and `browser_download_url`.

Other fields are ignored.

## What counts as newer

- A version has three numbers, as `0.3.0`.
- The numbers are compared as numbers. So `0.10.0` is newer than `0.9.0`.
- Drafts and pre-releases never count.
- A tag with a suffix, such as `v0.3.0-preview.1`, never counts.
- A running preview is older than its final version. A running `0.3.0-preview.1` is told of `0.3.0`.
- Why: a preview is not meant for every user.

## When GitHub is busy

- 403, 429 and 5xx mean busy.
- GitHub uses 403 for its hourly limit of 60 questions per internet address without a login.
- openscrap asks once. It does not retry.
- The caller tries again another day.
- Why: the limit is per hour. A retry at once would only use up more of it.

## When the answer is wrong

- 404 is a broken answer. It does not mean "nothing newer".
- Why: a running openscrap comes from a release. So a 404 means the project moved or is hidden. Saying "this is the newest" would be false.
- Any other status code is broken too.
- A missing field is a broken answer.
- The one exception is the notes. GitHub sends `null` for a release with none. Notes that are `null`, missing or
  no text count as empty: they are no reason to hide a newer release.
- An answer that is cut off is "offline": the connection was lost.

## Limits

- The whole question may take 20 s. Longer than that is "offline".
- The answer may be 4 MB at most. A longer one is refused, and counts as broken.

## The three results

- Offline: GitHub cannot be reached, or the question takes longer than 20 s.
- Busy: 403, 429 or 5xx.
- Broken: any other status, an answer that is not as it should be, or an answer over 4 MB.

## Checked

- Looked at once by hand with curl on 2026-12-29. The fields were as listed above.
- The tests use a local stand-in server, not GitHub.
