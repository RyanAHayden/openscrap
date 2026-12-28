//! What is put right in a word as soon as it is typed.

use super::words::{every_word, is_uppercase, left_alone};
use super::{Spelling, SpellingOptions};

/// Slips of the hand, and what was meant. Only those where it is sure: any other word is only
/// marked. They count when the dictionary has the right one and not the wrong one.
const SLIPS: [(&str, &str); 60] = [
    ("adn", "and"),
    ("agian", "again"),
    ("alot", "a lot"),
    ("arent", "aren't"),
    ("beacuse", "because"),
    ("beautifull", "beautiful"),
    ("becuase", "because"),
    ("begining", "beginning"),
    ("beleive", "believe"),
    ("birhtday", "birthday"),
    ("brithday", "birthday"),
    ("calender", "calendar"),
    ("chirstmas", "Christmas"),
    ("christams", "Christmas"),
    ("couldnt", "couldn't"),
    ("definately", "definitely"),
    ("didnt", "didn't"),
    ("doesnt", "doesn't"),
    ("dont", "don't"),
    ("familly", "family"),
    ("favourtie", "favourite"),
    ("foward", "forward"),
    ("freind", "friend"),
    ("freinds", "friends"),
    ("happend", "happened"),
    ("havent", "haven't"),
    ("hasnt", "hasn't"),
    ("hte", "the"),
    ("isnt", "isn't"),
    ("jsut", "just"),
    ("knwo", "know"),
    ("liek", "like"),
    ("neice", "niece"),
    ("occured", "occurred"),
    ("realy", "really"),
    ("recieve", "receive"),
    ("recieved", "received"),
    ("seperate", "separate"),
    ("shouldnt", "shouldn't"),
    ("suprise", "surprise"),
    ("taht", "that"),
    ("teh", "the"),
    ("thats", "that's"),
    ("thier", "their"),
    ("thsi", "this"),
    ("tiem", "time"),
    ("togehter", "together"),
    ("tommorow", "tomorrow"),
    ("tommorrow", "tomorrow"),
    ("truely", "truly"),
    ("untill", "until"),
    ("vaccation", "vacation"),
    ("waht", "what"),
    ("wasnt", "wasn't"),
    ("whats", "what's"),
    ("wich", "which"),
    ("wierd", "weird"),
    ("wiht", "with"),
    ("wouldnt", "wouldn't"),
    ("yuo", "you"),
];

/// Whether this ends the word before it.
pub(super) fn ends_word(one: char) -> bool {
    one.is_whitespace() || ".,;:!?)\"\u{201d}".contains(one)
}

/// The first letter of the word large, the others as they are.
fn capital(word: &str) -> String {
    let mut letters = word.chars();
    letters.next().map(|one| one.to_uppercase().chain(letters).collect()).unwrap_or_default()
}

/// What the word that ends just before the text's last letter is to be: where it is, and what goes
/// there. `None` when it stays as it was typed.
pub(super) fn correct(
    spelling: &Spelling,
    options: &SpellingOptions,
    text: &str,
) -> Option<(std::ops::Range<usize>, String)> {
    let end = text.char_indices().next_back().filter(|(_, one)| ends_word(*one))?.0;
    let at = every_word(text, options).pop().filter(|word| word.end == end)?;
    let typed = &text[at.clone()];
    if spelling.is_own(typed) {
        return None;
    }
    let mut word = typed.to_string();
    let looked_up = !left_alone(typed, options);
    if spelling.has_dictionary() && looked_up && !spelling.is_right(typed) {
        if options.two_capitals {
            word = one_capital(&word).filter(|one| spelling.is_right(one)).unwrap_or(word);
        }
        if options.auto_correct && !spelling.is_right(&word) {
            word = meant(&word)
                .filter(|meant| meant.split(' ').all(|one| spelling.is_right(one)))
                .unwrap_or(word);
        }
    }
    if options.capitalize_sentences && starts_sentence(&text[..at.start]) {
        word = capital(&word);
    }
    (word != typed).then_some((at, word))
}

/// `THis` as `This`: two capitals, and then only small letters.
fn one_capital(word: &str) -> Option<String> {
    let mut letters = word.chars();
    let (first, second) = (letters.next()?, letters.next()?);
    let rest = letters.as_str();
    let small = rest.chars().any(char::is_lowercase) && !rest.chars().any(char::is_uppercase);
    let two = first.is_uppercase() && second.is_uppercase() && small;
    two.then(|| std::iter::once(first).chain(second.to_lowercase()).chain(rest.chars()).collect())
}

/// What was meant by a slip in [`SLIPS`], with the capitals that were typed.
fn meant(word: &str) -> Option<String> {
    let small = word.to_lowercase();
    let (_, meant) = SLIPS.iter().find(|(slip, _)| *slip == small)?;
    Some(if is_uppercase(word) {
        meant.to_uppercase()
    } else if word.starts_with(char::is_uppercase) {
        capital(meant)
    } else {
        meant.to_string()
    })
}

/// Whether a sentence starts after this.
fn starts_sentence(before: &str) -> bool {
    let quotes = |one: char| "\"'\u{201c}\u{201d}\u{2018}\u{2019}()".contains(one);
    let said = before.trim_end_matches(quotes);
    let ended = said.trim_end();
    // An empty line starts a new paragraph. One new line may only be where the person broke the line.
    let new_line = said[ended.len()..].matches('\n').count() > 1;
    let ended = ended.trim_end_matches(quotes);
    ended.is_empty()
        || new_line
        || said.ends_with(char::is_whitespace)
            && ended.ends_with(['.', '!', '?'])
            && !ended.ends_with("..")
}
