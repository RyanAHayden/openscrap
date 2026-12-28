//! Words of the craft that English dictionaries lack, of our own. They count as right with any
//! English main dictionary; the dictionaries' files stay as they are.

use std::path::Path;

use spellbook::Dictionary;

use super::dictionaries;

/// Things and people: these are right with an s and with 's too.
const NOUNS: [&str; 15] = [
    "brayer",
    "cardmaker",
    "cardstock",
    "diecut",
    "inkpad",
    "minibook",
    "notecard",
    "papercraft",
    "papercrafter",
    "papermaker",
    "photobook",
    "photocorner",
    "photomontage",
    "scrapbooker",
    "scraplift",
];

/// The others: right only as they are here.
const OTHERS: [&str; 21] = [
    "cardmaking",
    "chipboards",
    "clipart",
    "collaged",
    "collaging",
    "deckled",
    "diecutting",
    "giftwrap",
    "glassine",
    "handlettered",
    "handlettering",
    "kraft",
    "papercrafting",
    "papermaking",
    "quilling",
    "scrapbooked",
    "scrapbooking",
    "scraplifted",
    "scraplifting",
    "vellums",
    "washi",
];

/// Words that only an English dictionary has all of.
const ENGLISH: [&str; 5] = ["because", "should", "their", "through", "which"];

/// Whether this is an English dictionary: by its name, or by its words when it is called
/// something else, such as `english.dic`.
fn is_english(dictionary: &Dictionary, file: &Path) -> bool {
    has_english_name(file) || ENGLISH.iter().all(|word| dictionary.check(word))
}

/// Whether it is called `en`, `en_GB`, `en_US-large` or so.
fn has_english_name(file: &Path) -> bool {
    let name = dictionaries::name(file);
    name.split(['_', '-']).next().is_some_and(|language| language.eq_ignore_ascii_case("en"))
}

/// Every form of the words.
fn all() -> impl Iterator<Item = String> {
    let nouns = NOUNS.iter().flat_map(|one| ["", "s", "'s"].map(|end| format!("{one}{end}")));
    nouns.chain(OTHERS.iter().map(|one| one.to_string()))
}

/// Add those that this dictionary lacks, when it is an English one.
pub(super) fn add_to(dictionary: &mut Dictionary, file: &Path) {
    if !is_english(dictionary, file) {
        return;
    }
    for word in all() {
        if !dictionary.check(&word) {
            // Only flags after a word can be refused, and these have none.
            let _ = dictionary.add(&word);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn english_by_name() {
        for name in ["en", "en_US", "en-GB", "EN_us", "en_US-large"] {
            assert!(has_english_name(Path::new(&format!("/d/{name}.dic"))), "{name}");
        }
        for name in ["de_DE", "eno", "fr", "hyph_en_US", ""] {
            assert!(!has_english_name(Path::new(&format!("/d/{name}.dic"))), "{name}");
        }
    }

    #[test]
    fn english_by_its_words() {
        let file = Path::new("/d/words.dic");
        for (words, english) in
            [("5\nbecause\nshould\ntheir\nthrough\nwhich\n", true), ("1\nbecause\n", false)]
        {
            let mut dictionary = Dictionary::new("SET UTF-8\n", words).unwrap();
            add_to(&mut dictionary, file);
            assert_eq!(dictionary.check("scrapbooking"), english, "{words}");
        }
    }

    /// The list stays short: a word the bundled dictionary has got by itself can go.
    #[test]
    fn the_bundled_dictionary_lacks_each_until_it_is_added() {
        let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/Dictionaries/en_US.dic");
        let mut dictionary = dictionaries::read(&file).unwrap();
        for word in NOUNS.iter().chain(&OTHERS) {
            assert!(!dictionary.check(word), "{word} is there already");
        }
        add_to(&mut dictionary, &file);
        for word in all() {
            assert!(dictionary.check(&word), "{word}");
        }
        assert!(!dictionary.check("scrapboking"));
    }
}
