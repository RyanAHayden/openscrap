# B49: no console window beside openscrap on Windows

Started from the Start menu or Explorer, only openscrap's own window opens now. From a terminal, `--version` and errors
still print.

## What changed

- `src/main.rs`: `windows_subsystem = "windows"`.
- New `src/terminal.rs`: connects to the terminal openscrap was started from, and ignores Ctrl+C there.
- `tools/package_windows.py`: stops when `openscrap.exe` is a console program.
- `Cargo.toml`: the `Win32_System_Console` feature of `windows`.
- New `research/windows-terminal.md`: the decisions, and what is different in a terminal.

## Why F28's check missed it

F28's check runs the menus through egui_kittest on Linux. It never starts `openscrap.exe` on Windows, so it cannot see a
window that Windows itself opens.

## The check

In the Windows VM: Windows Server 2025, build 26100. Each time the setup.exe was installed with `/S`, openscrap was
started, and the new windows were listed and pictures taken (`ui.py`, run by `start.ps1`).

- Before the fix, the check FAILED on main (commit 55adb3c). A Windows Terminal window (`CASCADIA_HOSTING_WINDOW_CLASS`)
  opened beside openscrap's window in all three starts: the Start menu entry opened through Explorer, the program
  opened through Explorer, and "openscrap" typed in the Start menu.
- After the fix, the same check passes: only openscrap's window opens in all three.
- In a cmd terminal, after the fix (pictures looked at):
  - `openscrap.exe --version` prints "openscrap 0.1.0".
  - A bad argument prints the usage, and a missing project file prints its error. These come after the next prompt.
  - Sent to a file, the output and the errors are in the file. With only the output sent to a file, the errors still
    show in the terminal.
- Piped to another program: same output and exit codes (0 and 2) as before.
- The packaging check was tried on both programs: it refuses main's and accepts the new one.
- F91's crash message, with a build that crashes on purpose after 5 seconds, started from Explorer: the message window
  opened with no console window, `crash.txt` was written, and Enter closed the message.

## Noticed

- PowerShell's `$v = & .\openscrap.exe --version` got the version before, and gets nothing now.
- Two packaging runs at the same time write the same setup.exe, and it is then broken ("Installer integrity check has
  failed"). This happened here once. Run one at a time.
- Other users of the VM stopped it twice during these checks.

## Not verified

The person asked to finish at once, for the release. So these were left out:

- The start from the installer's last page. The first try did not get past the terms page: the driver (`more.py`) did
  not wait long enough. It starts the same program.
- Commands typed in a PowerShell window. In `ui.py` those keys went to cmd.
- That Ctrl+C in the terminal leaves openscrap open.
- PowerShell's capture through `| Out-String`.

Not possible here:

- A Windows 10 or 11 desktop.
