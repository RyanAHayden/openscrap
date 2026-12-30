# Updates

How openscrap finds out whether GitHub has a newer release, and how it downloads that release's file.

The check is in `src/update.rs`. Its tests are in `tests/update_check.rs`.

The module has no window. Nothing in the app calls it yet. The download is in its own section below. Later parts of F102 do the popup.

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

## The download

The code is in `src/update/download.rs`. The tests are in `tests/update_download.rs`.

### Which file

- A Windows copy in the folder that the installer recorded gets the setup file, `openscrap-X.Y.Z-windows-x64-setup.exe`.
- The installer records its folder as `InstallLocation` under `HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\openscrap`.
- The two folders are compared as real folders on disk. How a path is written does not matter.
- Any other Windows copy gets the `.zip`. That includes an unpacked copy beside an installed one.
- Linux gets `openscrap-X.Y.Z-linux-x64.tar.gz`.
- A Mac gets no file. A build from source gets no file.
- Why a mark: a program's place cannot tell a download from a build from source, since a Linux user may move the program alone anywhere. So the packaging scripts set `OPENSCRAP_PACKAGED=1` while they build.

### Where it goes

- Windows: `%LOCALAPPDATA%\openscrap\updates`.
- Linux: `$XDG_CACHE_HOME/openscrap/updates`, or `~/.cache/openscrap/updates` when `XDG_CACHE_HOME` is not set.

### Order

1. `SHA256SUMS.txt` comes first. It gives the SHA-256 that the file must have.
2. The file comes next, as `NAME.part`. Its SHA-256 is worked out as the bytes arrive.
3. The `.part` file gets its real name only when its SHA-256 is right.

- Anything wrong, too long, or cut off is deleted.
- A right file already there is not downloaded again. `SHA256SUMS.txt` is still asked for.
- Downloads of other versions, and leftover `.part` files, are deleted. So at most one is kept.
- A lock file keeps two openscraps from downloading at once. The second one stops with `Underway`.

### Time limits

- There is no limit on the whole download.
- 30 s without a new byte gives up as offline.
- When the first address is https, every redirect must be https too. GitHub sends on to another server, so that one is checked as well.

### What the SHA-256 protects against

- It protects against damaged or cut-off downloads.
- It does not protect against someone who can change the release itself. The sums come from the same place as the file.

## Checked

- Looked at once by hand with curl on 2026-12-29. The fields were as listed above.
- The tests use a local stand-in server, not GitHub.
