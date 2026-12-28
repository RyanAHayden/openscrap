# V1: openscrap 0.1.0, the first public release

https://github.com/RyanAHayden/openscrap/releases/tag/v0.1.0

- The tag `v0.1.0` is on main's 3a44d0b. The workflow built and published it at the first try, in about 7 minutes.
- A preview for Windows came out before it, by hand: `v0.1.0-preview.1`, marked as a prerelease, built on this machine
  from the B49 branch. Its tag does not start the workflow.

## Checks

- The page has the setup.exe, the Windows zip, the Linux tar.gz and `SHA256SUMS.txt`. All three sums match.
- In the Windows VM (Windows Server 2025), the setup.exe downloaded from the page installed silently. openscrap started
  from its Start menu entry with no console window. The uninstaller removed the program.
- `check.ps1` is the script that ran there.

## VM state

- Started for this and stopped again, as it was found. The test files are removed. openscrap's unpacked content in
  `AppData\Local` stays, as before.

## Not verified

- Windows 10 or 11 desktop, and the warning Windows shows for an unsigned download.
- The Linux download was not started on another system.
