# R1: install the full Scrapbook MAX! 2 under Wine

## What I did
- Installed `context/installer/full/install-scrapbook-max.exe` silently (`/S`) into prefix `context/wine-full`. It is 2.0.7.0, so no update is needed.
- Mapped files, content counts, extensions, save locations and registry: `research/install-layout.md`.
- Ran the app on a private Xwayland display with screenshots and XTEST input: created a project (saved as `.sbm`), opened menus, Print Preview, Publish To > Images, Help.
- Updated the "The original" section of AGENTS.md. Filed R6 (find the unlock dialog) and R7 (file formats).

## What failed
- No display at first: Wine showed no window. `grim` screenshots hang here. Fix: rootful Xwayland `:9` and `import`.
- `WINEARCH=win32` is refused by Wine 11. The default prefix is fine.
- Could not find a way to the Unlock dialog (no menu item, no start-up prompt, no serial page in the installer). The key was never typed in; it was not printed anywhere.
- Print Preview > Print opened the real printer dialog: I cancelled it, nothing printed.

## Not verified
- Activation: the unlock dialog was never reached, so the licensed state is unknown and the Key.txt pair (serial, activation code) is a guess from the dialog text.
- "No trial nag": the app showed only the register box, but I could not tell whether it is licensed.
- Gallery pack extension, `.izp`/`.jpi` formats: not read.
- Updater (Check for Update): not run; the vendor's server was not tried.
