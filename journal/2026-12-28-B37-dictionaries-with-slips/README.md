# B37: LibreOffice's dictionaries with slips are read

All eight LibreOffice dictionaries with slips now work, Danish and Turkish among them. All 99 are read.

## The bug

- Where: the main dictionaries. Eight of LibreOffice's 99 have slips: bn_BD, br_FR, da_DK, es_UY, mn_MN, ne_NP, ta_IN, tr_TR.
- spellbook 0.4.2 refused to read them. So openscrap could not use them.

## The fix

- New code in src/app/spelling/dictionaries/slips.rs.
- When spellbook refuses a dictionary, the slips are put right in the text it read, never in the file. Then it tries once more.
- A dictionary without slips is read as before.
- The rules, and which dictionary has each, are in research/spelling.md, section "Dictionaries with slips (B37)". They are not repeated here.

## Proof

- Reproduced: yes. Before the fix (failed on main, commit 325f9cb):
  - The ignored test `real_ones` on a fresh clone of LibreOffice/dictionaries (commit 79195b0) stopped at bn_BD with `failed to parse .aff file on line 142: invalid digit found in string`.
  - All 8 tests of the new tests/app_spelling_real_dictionaries.rs, run against main's dictionaries.rs, failed with `words marked, left: 0, right: 1`.
  - Each uses a small dictionary of our own with one language's slip. It types `walks wolks ` in a Caption in the app and presses Spelling.
- After: all 8 pass. The 10 unit tests in slips.rs pass.
- `real_ones` passes on all 99: 93 in one run, and the 6 that lie one folder deeper (sv_FI, sv_SE, ca, ca-valencia, ckb, fr) in a second run with those in one folder.
- The comparison with Hunspell's program was a throwaway test, not kept. No LibreOffice file is in git.

## What failed or misled

- bn_BD had a second slip (the missing bracket, .aff line 646 on) hidden behind the first. It showed only after the first was fixed.

## Not verified

- How the eight look in the app's window with their real files. The app tests use our small ones. The real ones were read and checked by the same reading code.
- Suggestions in those languages are not judged by a speaker.
- A dictionary with a slip of another kind is still refused.
