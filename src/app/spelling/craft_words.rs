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
const OTHERS: [&str; 22] = [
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
    "journaled",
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

/// Whether this is an English dictionary, by its name: `en`, `en_GB`, `en_US-large`.
fn is_english(file: &Path) -> bool {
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
    if !is_english(file) {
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
            assert!(is_english(Path::new(&format!("/d/{name}.dic"))), "{name}");
        }
        for name in ["de_DE", "eno", "fr", "hyph_en_US", ""] {
            assert!(!is_english(Path::new(&format!("/d/{name}.dic"))), "{name}");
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
