# F97: words of the craft are not marked

## Reported

- The bundled English dictionary marks scrapbooking as wrong in a scrapbooking app.

## What was done

- openscrap has a short list of words of the craft, of our own. It has 15 nouns and 21 other words.
- The list is in src/app/spelling/craft_words.rs. It is copied from no list.
- Each English main dictionary gets the words after it is read, in memory. This includes a system one, or one added in Preferences.
- A word is added only where that dictionary lacks it. No dictionary file is changed, nor the custom dictionary.
- Code is called where main dictionaries are read, in src/app/spelling.rs.

## Decisions

- Adding the words to the main dictionary, rather than a separate check, means they get suggestions too. scrapboking gives scrapbooking.
- Singular, plural and 's only for the nouns, so that scrapbooked's stays wrong.
- Left out: brand names such as Cricut. Spellings that differ by country, such as watercolored and journaled.
- A dictionary is English by its file's name (en, or en followed by _ or -), or else when it has five common English words. So one called english.dic counts too. Other languages do not get the words.

## Tests

- tests/app_spelling_craft_words.rs types scrapbooking in a caption with the bundled dictionary. It sees no wave.
- The same test types scrapboking. It sees a wave, and the suggestion scrapbooking.
- The same test checks that a small en_GB dictionary gets the words, and a fr_FR one does not.
- Unit tests in craft_words.rs.
- The spec review found that english.dic was missed, and that journaled was on the list against our own rule. Both are fixed.

## Not verified

- With real English dictionaries other than the bundled one (such as LibreOffice's en_GB). The test uses a small made-up en_GB.
