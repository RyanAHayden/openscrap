# T54: LibreOffice's dictionaries on the Mac's Spell Checker page

Not checked on a Mac: none is open to agents. On Linux, with openscrap's Mac folder list switched on and LibreOffice's real Mac files at the Mac path, the Spell Checker page lists the dictionaries. No product code changed. No bug found.

## What I did

- Downloaded `LibreOffice_26.8.4_MacOS_aarch64.dmg` from the official download site. Its SHA-256 matched the published one.
- Unpacked it with 7-Zip 23.01. Its extensions folder has 29 .dic/.aff pairs: dict-en 5, dict-es 23, dict-fr 1.
- Made a debug build with one temporary change in `src/app/spelling/dictionaries.rs`: the `cfg!(target_os = "macos")` branch of `folders()` was forced on. Taken out again right after the build. Not committed.
- Ran it in a sandbox with LibreOffice.app mounted read-only at `/Applications/LibreOffice.app`, a Mac-style home folder and `LANG en_US.UTF-8`. Drove the window with xdotool on a private display.
- Edit > Preferences... > Spell Checker:
  - Main Dictionaries had en_US. Its ScreenTip began `/Applications/LibreOffice.app/Contents/Resources/extensions/dict-en/en_U`.
  - Add list, top: en_AU, en_CA, en_GB, en_ZA, es_AR and more.
  - Add list, scrolled to the end: es_UY, es_VE, fr, then From a file...
  - No hyphenation file in the parts seen.
- Screenshots were looked at, not kept.

## Machines considered

- The only Mac: off limits to agents. Not contacted.
- The NAS is Linux. The Windows VM is covered by T53. The iOS Simulator runs iPhone apps, not Mac windows.
- A handheld and a work laptop did not answer over ssh (timed out). A Linux test laptop's name did not resolve. What the work laptop runs is not known.
- GitHub's Mac runners: not used. The repo is private, so they would use the owner's paid minutes (T50's decision). The git fence also refuses pushing a branch before `done`.

## What failed or misled

- `cargo check --target aarch64-apple-darwin` stopped in the build script of aws-lc-sys, a C dependency. The output kept did not show why. So the Mac build was not type-checked in this task. T39 recorded that this check passed on 2026-12-26.
- `/usr/bin/cargo` has no Mac target. The rustup-installed cargo has one.
- The page renderer did not start on the private display, so the Status bar said pictures cannot be drawn. It does not touch this page.

## Not verified

- The page on macOS itself. This needs a person with a Mac. Steps: install LibreOffice in Applications, start openscrap, Edit > Preferences... > Spell Checker. Expect the dictionary for the Mac's language in Main Dictionaries, and others under Add.
- What only a Mac can show: whether macOS lets openscrap read inside LibreOffice.app, and which language macOS reports. The language is read from the preferred languages there; in this run it came from LANG.
- That openscrap builds for the Mac today. See above.
- The middle of the Add list, between es_CO and es_PE.
- The Intel Mac LibreOffice installer. Only the Apple silicon one was unpacked.
- A LibreOffice installed outside /Applications.
