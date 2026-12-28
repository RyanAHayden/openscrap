# F90: an English (US) main dictionary

Reported: with no system dictionary, spelling marked no word. A machine with no English dictionary had no spell checking.

## What

- openscrap now brings an English (US) main dictionary in `assets/Dictionaries/`: `en_US.dic`, `en_US.aff` and the upstream `README_en_US.txt`.
- The files are unchanged from upstream. The readme holds the copyright notices and stays beside them.
- It is built into the program like the other built-in content, under `content/Dictionaries` in the user's data folder.

## Source

- SCOWL (English Speller Database), Hunspell en_US, size 60, version 2026.02.25: https://wordlist.aspell.net/dicts/
- Fetched 2026-12-28 from the SourceForge zip. SHA-256 of the zip is `ac8e73310e951d88c52c2cf2ba54ceaca34f8486a81630ac8a75dc5f931179f9`.
- 47,551 entries, 509 KB.
- Licence in `assets/LICENSES.md`, section "Dictionary: English (US)". The word list is by Kevin Atkinson, with part by Benjamin Titze. The affix file is by Geoff Kuenning, BSD-style.

## Order

- A system dictionary for the user's language still comes first. This includes one for another country: for en-US, a system en_ZA goes before ours.
- Ours is used only when the system has none that fits.
- It fits any English setting, and an unknown language (none, C or POSIX).
- It fits en-GB too. So colour is marked there. An en_GB system dictionary, or one added in Preferences, fixes that.
- For other languages, such as French, it is not used by itself. Preferences > Spell Checker still says "No dictionary was found for your language", but en_US is in the Add list.
- In Preferences > Spell Checker > Add, of two with one name, the system's is listed.
- The settings file does not name the built-in one while it is the usual one: `main dictionaries = system`.

## Decisions

- Size 60, not "large". Upstream says "large" has more errors and rare words, such as "calender", that hide slips.
- No Dictionaries folder for the user. Add > From a file... does that.
- A debug build reads `assets/` in place. A release build unpacks the built-in content, as for the other content.

## Code

- `ContentRoot::dictionaries` in `src/builtin_content.rs`.
- `Spelling.builtin` and `usual_main` in `src/app/spelling.rs`, and `page.rs`.
- Set in `App::use_content`.

## Tests

- `with_no_system_dictionary_the_english_one_it_brings_is_used` in tests/app_spelling.rs. It checks the fallback for en-US, en-GB, C and no language, that teh is marked and the is not, and that the Spelling window offers the. For French it is not used, but can be added.
- `a_system_dictionary_comes_before_the_one_it_brings` in tests/app_spelling.rs. A system en_US or en_ZA comes first.
- `the_dictionary_it_brings_has_its_licence` in tests/app_spelling.rs. The readme keeps its copyright notices, and `LICENSES.md` lists the files.

## Checks

- The three tests pass, and so do the rest of the tests, the format check and clippy.
- Release build, with a temporary test (not kept): the three files are unpacked to `content/Dictionaries`, and the
  dictionary is read in 13 ms.
- Of the 60 slips that Auto-correct knows, 59 work with this dictionary. The other is favourtie, as favourite is British.
- scrapbook, grandma, selfie and email are right. scrapbooking is marked: the word list lacks it. Filed as a follow-up.

On Windows Server 2025 (the windows-vm container, en-US, no LibreOffice), over ssh:

- A temporary test (not kept) in a release build started the app as for a user (`App::load_user`), with its data folders
  in a folder of the test. The dictionary was unpacked to `openscrap\content\Dictionaries`.
- The Spell Checker page listed en_US. "the" had no wave, "teh" had one.
- 12 of the 15 tests of tests/app_spelling.rs passed there, B48's two among them. The other three read `assets/` from
  the repo, which is not on that machine.
- The test's folders were removed, and the VM was stopped, as found.

## Not verified

- macOS, by running the app: the only Mac is off limits to agents. The folder is found by the same code as the fonts and pictures there.
- The real window by hand, on any system. The tests drive the app's window without a screen, on Windows too.
