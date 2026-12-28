# Spell checker (F61)

Findings and decisions from F61. No original program was run for this (clean-room). The page's fields and
defaults come from `research/ui-inventory.md` section 5, "Spell Checker". Everything else is our decision,
because research was silent. Terms are in GLOSSARY.md: Spell checker, Main dictionary, Custom dictionary,
Text Properties, Preferences.

## The Spelling window

- The Spelling button in the Caption, Ribbon Text and Journal Text windows opens it at the first wrong word.
- It shows the wrong word in its text, with about 60 letters either side. The wrong word is red.
- "Change to:" holds the word to put in its place. It is selected when the window opens.
- "Suggestions:" lists what may have been meant. A click puts one in "Change to:". A double-click changes the word at once.
- Buttons: Ignore, Ignore All, Add, Change, Change All, Suggest, Close.
- Change and Change All are greyed while "Change to:" is empty. Suggest is greyed once suggestions are shown.
- Enter is Change, unless a button or a suggestion has the focus. Escape is Close.
- Change All changes the same word, as typed, from the current one to the end of the text.
- Add puts the word in the custom dictionary. Ignore All ignores it until openscrap closes.
- After each answer the window goes to the next wrong word. When none is left, it closes and says the check is complete.
- With "Always suggest corrections" on (the default), suggestions come at once and the first one goes into "Change to:". Off, they come only when Suggest is pressed.

## As you type

- With "Check spelling as you type" on (the default), each wrong word gets a red wave under it.
- The word being typed is not marked until it is finished: the caret must move on, past a space or a mark.
- A marked word is corrected with the Spelling button, or with the right-click menu (see "The right-click menu (F87)" below).
- With no dictionary, no word is marked.

## The right-click menu (F87)

- Right-click a wrong word in the Caption, Ribbon Text or Journal Text box. A menu opens.
- The menu has up to five suggestions. With none, a greyed "(no suggestions)" shows.
- Then a line, Ignore All, Add to Dictionary, a line, and Check Spelling....
- A suggestion takes the word's place. The caret goes after it. Ctrl+Z in the box takes it back.
- Ignore All and Add to Dictionary do what Ignore All and Add do in the Spelling window. If the word cannot be added, a note says why.
- Check Spelling... opens the Spelling window at the text's first wrong word, as the Spelling button does.
- The menu opens only on a wrong word. It needs "Check spelling as you type" on, and a dictionary. On a right word or the empty part of the box, nothing opens.
- The word still being typed has no wave. A right-click on it moves the caret into it, so it gets the menu too.
- Suggestions come even with "Always suggest corrections" off. A right-click asks for them.
- Escape closes only the menu. Typing that changes the word while the menu is open closes it.
- Decision: not an Extra. It is part of the Spell checker. It is only another way to the suggestions, Ignore All, Add and the Spelling window that the Spell checker already has, for words that "Check spelling as you type" marks.
- Research is silent on whether the original had such a menu. That is not known.

## What is left alone

These are not marked:

- Words with fewer than two letters: initials, "a" and "I".
- Words with a number in them (with "Ignore words with numbers" on, the default).
- Words in UPPERCASE (with "Ignore words in UPPERCASE" on, the default).
- Internet and e-mail addresses, file paths, and names with a dot and a known ending such as .com or .jpg (with "Ignore Internet and file addresses" on, the default).
- Endings that are also words, such as `.it` or `.us`, are not in the list. A space may be missing after the dot.
- A capital after the dot, as in "lake.It", starts a new sentence. It is not an address.
- Text in scripts with no spaces between words: Thai, Lao, Khmer, Myanmar, Japanese and Chinese.
- Words in the custom dictionary, and words from Ignore All. They are not wrong.

## Auto-correct

- With "Auto-correct text as you type" on (the default), a slip is put right when the word ends: at a space, a mark, or Enter.
- Only a short list of sure slips, 60 in all, of our own. For example "teh" becomes "the", "dont" becomes "don't", "alot" becomes "a lot".
- The slips are English only. There is no list of ours for other languages, so with another language's dictionary auto-correct does practically nothing.
- Only when the dictionary has the right word and not the typed one. Each part of the right word must be known.
- The capitals typed stay: "Teh" becomes "The". "TEH" becomes "THE" only when "Ignore words in UPPERCASE" is off, as an uppercase word is otherwise left alone.
- Not the first suggestion. That would change names.
- Words in the custom dictionary, and ignored words, are never changed.
- Ctrl+Z in the box takes the change back.

## Two capitals

- "THis" becomes "This": two capitals at the start, then small letters only.
- Only when the word is not right and the changed one is.
- Option "Correct two initial capitals", on by default.

## Capitalize sentences

- Off by default. The first letter of a word is made a capital when the word starts a sentence.
- A sentence starts at the start of the text, after an empty line, or after a space that follows . ! or ?. Not after "..". A single line break does not start one, as the person may only have broken the line.
- A word the dictionary does not know is changed too: "iPhone" becomes "IPhone".
- Quotes and brackets before the word are skipped.
- Words in the custom dictionary are not changed.

## Suggestions

- Up to 8 from the main dictionaries. Then up to 3 from the custom dictionary, if they are at most two letters away and fewer than half the word's letters.
- With "Suggest from main dictionaries only" on, only the main ones.
- A word longer than 50 letters gets no suggestions. They would take too long.

## Dictionaries

- A main dictionary is a Hunspell .dic file, with an .aff file of the same name beside it.
- They are looked for in the folders below, and in each folder's own folders one level down. LibreOffice keeps each one in its own folder. Of two with one name, the first is taken.
- Linux: the folder in DICPATH; then the hunspell and myspell folders under the data folder (`$XDG_DATA_HOME`, or `~/.local/share`), under `/usr/local/share` and under `/usr/share`; then LibreOffice's extensions folder under `/usr/lib`, `/usr/lib64` and `/opt`.
- Windows: then LibreOffice's share/extensions folder under Program Files, 64-bit and 32-bit.
- macOS: then `~/Library/Spelling`, `/Library/Spelling`, `/opt/homebrew/share/hunspell`, LibreOffice's extensions in its app, and `/usr/local/share/hunspell`.
- The usual dictionary is the one for the system's language (sys-locale), such as `en-US` or `de_DE.UTF-8`. The best match is the same language and country. Then the language as at home (`de_DE` for `de`). Then any dictionary for the language.
- English is covered by openscrap's own en_US when the system has no dictionary that fits. This also covers an unknown language: none, C or POSIX. See "English dictionary (F90)" below.
- For other languages, such as French, openscrap's en_US is not used by itself. With none for the language, pressing Spelling shows a notice that says so, not the Spelling window. No word is marked.
- A main dictionary is read beside the first text window that needs it, on a thread (B48). The red waves follow when it is there, with nothing more typed. Until then no word is marked and no slip is auto-corrected. The Spelling button and OK in Preferences after a spelling change wait for the same reading. They do not start another one. It is kept, and read again only when the list changes. One that could not be read is tried again next time.
- Encoding: the `SET` line of the .aff file. With no `SET` line, windows-1252, as Hunspell has it. A name that is not known is reported as a problem.
- On the Spell Checker page, the list "Main Dictionaries" holds them in order. Suggestions come from the first to the last.
- Openscrap brings one main dictionary, English (US), as a fallback for English. See "English dictionary (F90)" below.
- The user has no Dictionaries folder of openscrap's own. A dictionary elsewhere is added with Add > From a file... on the Spell Checker page.
- The Windows and macOS LibreOffice folders were confirmed with LibreOffice 26.8.4: Windows in the app, macOS from its installer only.
- All 99 of LibreOffice's dictionaries are read. Eight have slips that spellbook 0.4.2 refuses, so openscrap puts them right in the text it reads. Fixed in B37. See "Dictionaries with slips (B37)" below.

## English dictionary (F90)

- Openscrap brings an English (US) main dictionary: SCOWL Hunspell en_US, size 60, version 2026.02.25. Its files, source and licence are in `assets/Dictionaries/` and `assets/LICENSES.md`.
- Size 60, not "large". Upstream says "large" has more errors and rare words such as "calender", which hide slips.
- Order: a system dictionary for the user's language still comes first, also one for another country. For en-US, the system's en_ZA goes before ours.
- Ours is used only when the system has none that fits.
- It fits any English setting, en-GB too. So colour is marked on en-GB. An en_GB system dictionary, or one added in Preferences, fixes that.
- It also fits an unknown language (none, C or POSIX).
- For other languages, such as French, it is not used by itself. Preferences > Spell Checker still says "No dictionary was found for your language", but en_US is in the Add list.
- In Preferences > Spell Checker > Add, of two dictionaries with one name, the system's is listed.
- The settings file does not name the built-in one while it is the usual one: `main dictionaries = system`.
- Shipping: a debug build reads `assets/` in place. A release build carries it inside the program and unpacks it to `content/Dictionaries` in the user's data folder, with the rest of the built-in content. Windows and macOS get it the same way.
- Code: `ContentRoot::dictionaries` in `src/builtin_content.rs`; `Spelling.builtin` and `usual_main` in `src/app/spelling.rs`; set in `App::use_content`; the page in `page.rs`.

## Craft words (F97)

- The bundled en_US has scrapbook but lacks scrapbooking, scrapbooker, cardstock and other words of the craft.
- openscrap has a short list of its own: 15 nouns (each also with s and 's) and 21 other words.
- We wrote the list ourselves. It is copied from no list. Every word on it is one the bundled dictionary lacks (a test checks that).
- The words are added in memory to each English main dictionary after it is read. That includes a system one, or one added in Preferences. A word is added only where that dictionary lacks it.
- No dictionary file is changed, nor the custom dictionary.
- A dictionary is English by its file's name: en, or en followed by _ or - (en_GB, en_US-large). One with another name, such as english.dic, is English when it has all of because, should, their, through and which. Other languages do not get the words.
- Because they are in the main dictionary, they are suggested too. scrapboking gives scrapbooking, also with "Suggest from main dictionaries only" on.
- Left out: brand names (Cricut), and spellings that differ by country (watercolored, journaled).
- Code: src/app/spelling/craft_words.rs, called where main dictionaries are read in src/app/spelling.rs.

## Dictionaries with slips (B37)

- 8 of LibreOffice's 99 have slips that spellbook 0.4.2 refuses: bn_BD, br_FR, da_DK, es_UY, mn_MN, ne_NP, ta_IN, tr_TR.
- When spellbook refuses a dictionary, openscrap puts the slips right in the text it read (never in the file) and tries once more.
- A dictionary without slips is read as it always was.
- If the second try fails too, the first error is shown. It has the file's own line number.
- Code: src/app/spelling/dictionaries/slips.rs.

Rules, with the dictionary that has each:

- A table's number of rows is counted, not believed. bn_BD writes `2$`, es_UY says one too many, ta_IN one too few.
- Empty lines in a table are skipped. A row of no table is left out.
- bn_BD also has conditions with a missing bracket: `^ab]c` is read as `[^ab]c`.
- Two-letter flags: an odd last letter is dropped, so `m01` is `m0` (br_FR), as Hunspell does.
- Number flags: the number at the start counts, so `17X` is 17 (ne_NP), as Hunspell does. A part with no number is dropped.
- With number flags, a slash with no number at all after it is one of the word's own: `A/S` (da_DK). Our decision: Hunspell would cut the word there.
- Flag 0 (tr_TR) gets a number that nothing else in the dictionary uses, as spellbook has no flag 0.
- Compound rules: only flags in brackets with their `*` or `?` count. `(nn)*[a0,a1]` is `(nn)*` (mn_MN), as Hunspell does.

Checks:

- Compared with Hunspell's own program on 3,331 to 12,000 words per language (words from the dictionary, and words with random endings).
- Hunspell, given the text before and after the repair, gives the same answers for six languages.
- For es_UY and ta_IN it stops at the slip. It refuses 45 and 38 of the words tried that it takes after the repair.
- Not followed up: in Danish, 21 of 5,831 words (mostly wrong compounds such as `centrumpartik`) are right for openscrap and wrong for Hunspell. Hunspell gives the same answer on the repaired text, so the difference is in spellbook, not the repair.
- Reading time in a release build: 0.02 to 0.6 s. Turkish 1.4 to 1.6 s, the slowest.

## Custom dictionary

- The file is `Custom.dic` beside the settings file, by default. Browse... picks another file, by its whole path with its name.
- UTF-8 only. A byte order mark at the start is allowed.
- One word a line. A count line, such as `3`, is allowed and ignored. Flags after a slash (`word/ABC`) are dropped.
- A missing file counts as empty.
- A file that cannot be read (not UTF-8, or another error) is never overwritten. The add is refused and the window says why.
- Add in the Spelling window adds the word at the end of the file.
- It is read again each time a text window or the Spelling window opens.

## Ignore All

- Ignored words are not marked until openscrap closes. They are not saved.
- An ignored word also covers the same word with a capital, in capitals, or with 's.

## Settings file lines

- Names are the page's labels in small letters, two of them shortened. A value is written only when it is not the default.
- `check spelling as you type = yes` (default yes).
- `auto-correct as you type` (yes), `always suggest corrections` (yes), `ignore words in uppercase` (yes).
- `ignore words with numbers` (yes), `ignore addresses` (yes), `correct two initial capitals` (yes).
- `suggest from main dictionaries only` (no), `capitalize sentences` (no).
- `custom dictionary = system`, or a full path. `system` means `Custom.dic` beside the settings file.
- `main dictionaries = system`, or `none`, or paths joined by ` | `. `system` means the one for the system's language. `none` means no main dictionary at all.
- Path codes: `#` is `%23`, `|` is `%7C`, a line break is `%0A` or `%0D`, and `%` is `%25`.
- A path must be whole (absolute). A line that cannot be used is reported, and that setting has its default.

## Libraries

- spellbook 0.4 (MPL-2.0, pure Rust, reads Hunspell .dic and .aff files) does the checks and the suggestions. It was picked over binding the Hunspell C library, so no C library has to be built or shipped on each system.
- encoding_rs decodes a dictionary's encoding.
- sys-locale reads the system's language.

## Differences from the inventory

- The "Suggest" button is ours. The inventory has no such button.
- The custom dictionary's default is beside the settings file. The inventory says the user's roaming app-data folder. On Windows that is the same folder. On Linux it is `~/.config/openscrap`.
- The inventory's first main dictionary is the install's SpellUS lexicon. Openscrap does not ship it. It brings an English (US) dictionary of its own (F90), used only when the system has none that fits.
- The auto-correct list, the suggestion limits, and how `Custom.dic` is written are ours. The original has a file of that name too, which was never opened.

## Measured

Release build, with LibreOffice's dictionaries. Each is read once per run.

- Reading: en_US 15 ms, hu_HU 78 ms, de_DE_frami 161 ms.
- Suggestions: 2 to 370 ms per word.
- B48, beside the text window: 60,000 made-up words read in 19 to 23 ms, the window opens in 3.6 to 3.9 ms. Release build, no graphics card, busy Linux machine.

## Not verified

- How the original's Spelling window looks, and what its auto-correct changes.
- The order of the tick boxes on the original's page. The inventory lists the ticked ones first.
- The dictionary folders on a Mac, in the app. Also Windows folders other than the usual 64-bit LibreOffice one.
- The system's own file window. The tests did not open it.
- Whether the original's text box had a right-click menu.
