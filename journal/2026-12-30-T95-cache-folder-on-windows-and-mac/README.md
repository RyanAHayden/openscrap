# T95: The cache folder test passes on Windows; the Mac half is ready, not run

## The test

- `what_was_found_is_kept_in_this_systems_own_folder_for_it` in `tests/online_search_user_folder.rs`, new.
- The test starts itself again as a program whose user folder is a temporary folder, with a space and an é in its name:
  - Windows: LOCALAPPDATA
  - Mac: HOME
  - Linux: HOME and XDG_CACHE_HOME
- It searches with what the app itself uses, against a server the test runs itself.
- It does one Clipart Search and one Stock Photo Search, and checks that both lists and the small picture are in the documented folder.
- Then a new start, with the server gone, finds them again.
- On Linux and Mac it also checks that only the user can read the folder.
- The user's own cache is not touched.
- No product code changed. No flaw was found.

## Results

- Linux: passed.
- Windows: passed, in 0.18 s. Run once as it is now, and once before Stock Photo Search was added after the spec review.

## How it ran on Windows

- Machine: the desktop's shared windows-vm, Windows Server 2025 evaluation, build 26100, no graphics card.
- Taken under its lock as `openscrap-T95`.
- Build: debug `x86_64-pc-windows-gnu`, stripped.

## The real app on Windows

- Driven by `real.py` in this folder, as a scheduled task in the console session.
- Before the run there was no cache folder.
- Object > Embellishment > Clipart Search, "flower", real internet: 20 found.
- Then `%LOCALAPPDATA%\openscrap\cache\online-search` held 21 files, 137,549 bytes: the list and 20 small pictures.
- The folder's rights: only the user, Administrators and SYSTEM.
- Then the app was closed and blocked in Windows' firewall.
- After a new start, "flower" showed the same 20, with pictures.
- "zebra" said "The online search cannot be reached". So the block worked.

## What misled

- A screenshot 1 s after Enter still showed the start text.
- Pictures over time showed all pictures by 2 s. The VM draws about a second late, and typed letters lag too.
- Not a flaw of the app.

## Mac

- Not run.
- GitHub's Mac runners only run pushed code. A session may not push: the runner's git fence stops it.
- No check on `main` looks at this folder.
- The MacBook is off limits and was not contacted.
- The other ssh hosts are not Macs. The iOS simulator is not macOS.
- Nothing is handed to a person.
- Follow-up: T98 runs the test through `one-test` once this is on `main`.

## State left behind

- None.
- On the VM, removed: the cache folder, the firewall rule, the scheduled task and `C:\t95`.
- On the desktop, removed: the copies.
- The VM was stopped, as it was before. The lock was released.
- openscrap's older content and settings folders on the VM were left as found.

## Not verified

- macOS, until T98 has run.
- Stock Photo Search in the real window on Windows. The new test covers it there, with a server of the test's own.
- Windows 10 or 11.
- A user name with non-English letters as a real Windows account. Only a folder name with é was tested.
