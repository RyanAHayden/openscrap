# T39: Browse and Delete on Windows

Browse and Delete work on real Windows, for the cases tried. Three flaws were found and filed: B19, B20 and B21. No product code was changed. macOS was not run.

## What I did

- Ran Browse and Delete in the Select A Scrapbook window on Windows Server 2025 (build 26100), in the windows-vm.
- Ran openscrap from a scheduled task in the VM's console session. `ui.py` in this folder sent mouse and keys and took screenshots.
- The app crashes at start with no graphics card (B19). So the checks used a throwaway build with the page renderer switched off. Browse and Delete code in it was unchanged. That copy is not in git.
- Results are in `research/opening.md`, under "Browse and the Recycle Bin on Windows [seen T39]".
- Tried Microsoft's WARP 1.0.23 from NuGet beside the program. It said "dx12 found no adapters". Not looked into.
- macOS: not run. The trash crate's code deletes through Finder with osascript, so macOS may ask once for permission. That is from reading the code only.

## Filed

- B19 (normal): openscrap crashes at start on Windows with no graphics card.
- B20 (low): Cancel in the Select A Scrapbook window leaves the Browse file window open, behind openscrap.
- B21 (low): a refused Recycle Bin delete shows raw program text in the Notice.

## What failed or misled

- My helper's first ssh call swallowed the steps, so early clicks were never sent. `ssh -n` fixed it.
- The driver's double-click was too slow for openscrap's list. OK was used instead.
- tar on Windows garbled a non-ASCII name in a test file.

## Machines not used

- The MacBook is off limits to agents, according to the desktop's ACCESS.md. I read that rule only after trying `ssh mba` four times and pinging it. Every try timed out, so nothing ran on it. This machine has no ACCESS.md of its own: read the desktop's first.
- The work laptop (Windows) did not answer; Tailscale last saw it 3 days ago. The Steam Deck and the T490 did not answer either, and they run Linux. The NAS was not tried: it is Linux too.
- GitHub's macOS runners were not started. The git fence refuses pushing a branch before `done` (see T2's journal).
- The macOS check that did run was `cargo check --target aarch64-apple-darwin`. It passes.

## VM state

- The test files, the scheduled task, openscrap's settings folder and the test items in the Recycle Bin were removed. The bin was empty before.
- The container was stopped again, as it was found.

## Not verified

- macOS Browse and Trash. This needs a person at a Mac, or a macOS CI job.
- The unchanged build on Windows with a real graphics card.
- A Windows 10 or 11 desktop, and a physical mouse.
- A scrapbook on a drive with no Recycle Bin (such as a network share), or too big for it. The trash crate's code says it refuses rather than deleting for good. Not tried.
- Double-click in the list on Windows.

## Notes

- agent-runner added "still broken after" notes to B19 and B20, pointing to B12 and F38. They are the runner's wording and were left as they are.
