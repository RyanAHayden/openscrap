//! The words of a text that are looked up, and those that are left alone.

use std::ops::Range;

use super::SpellingOptions;

/// Endings that make a word with a dot in it an Internet or a file address. None that is a word
/// too, as `it` and `us`: a space may be missing after the dot.
const ENDINGS: [&str; 28] = [
    "com", "org", "net", "edu", "gov", "info", "biz", "io", "eu", "uk", "ca", "fr", "nl", "jpg",
    "jpeg", "png", "gif", "bmp", "tif", "tiff", "pdf", "docx", "txt", "sbm", "zip", "html", "mp3",
    "mp4",
];

/// Where the words of this text that are looked up are, in bytes.
pub(super) fn words(text: &str, options: &SpellingOptions) -> Vec<Range<usize>> {
    let mut found = every_word(text, options);
    found.retain(|word| !left_alone(&text[word.clone()], options));
    found
}

/// Where all of its words are, but for those in addresses that are ignored.
pub(super) fn every_word(text: &str, options: &SpellingOptions) -> Vec<Range<usize>> {
    let mut found = Vec::new();
    let mut from = 0;
    for part in text.split_inclusive(char::is_whitespace) {
        let start = from;
        from += part.len();
        if options.ignore_addresses && is_address(part) {
            continue;
        }
        let mut word: Option<usize> = None;
        for (at, one) in part.char_indices() {
            let after = &part[at + one.len_utf8()..];
            if word.is_some() && joins(one) && after.starts_with(char::is_alphabetic) {
                continue;
            }
            match (in_word(one), word) {
                (true, None) => word = Some(at),
                (false, Some(first)) => {
                    found.push(start + first..start + at);
                    word = None;
                }
                _ => {}
            }
        }
        if let Some(first) = word {
            found.push(start + first..from);
        }
    }
    found
}

/// Whether this is within a word when it stands between two letters.
fn joins(one: char) -> bool {
    matches!(one, '\'' | '\u{2019}' | '\u{b7}')
}

fn in_word(one: char) -> bool {
    one.is_alphanumeric()
        || matches!(one,
            // A soft hyphen, accents of their own, and what joins letters.
            '\u{ad}' | '\u{300}'..='\u{36f}' | '\u{200c}' | '\u{200d}'
            // The signs over and under Hebrew, Arabic and Indian letters.
            | '\u{591}'..='\u{5bd}' | '\u{64b}'..='\u{65f}'
            | '\u{900}'..='\u{963}' | '\u{966}'..='\u{df3}')
}

/// Whether this is written with no spaces between the words, so that they cannot be told apart.
fn has_no_spaces(one: char) -> bool {
    matches!(one, '\u{e00}'..='\u{eff}' | '\u{1000}'..='\u{109f}' | '\u{1780}'..='\u{17ff}'
        | '\u{3040}'..='\u{30ff}' | '\u{3400}'..='\u{9fff}' | '\u{20000}'..='\u{3ffff}')
}

/// Whether the word is not looked up at all.
pub(super) fn left_alone(word: &str, options: &SpellingOptions) -> bool {
    // An initial, or a number.
    word.chars().filter(|one| one.is_alphabetic()).nth(1).is_none()
        || word.chars().any(has_no_spaces)
        || options.ignore_uppercase && is_uppercase(word)
        || options.ignore_numbers && word.chars().any(char::is_numeric)
}

pub(super) fn is_uppercase(word: &str) -> bool {
    word.chars().any(char::is_uppercase) && !word.chars().any(char::is_lowercase)
}

/// Whether this, with no spaces in it, is an Internet, e-mail or file address.
fn is_address(part: &str) -> bool {
    let part = part.trim_matches(|one: char| !one.is_alphanumeric() && !matches!(one, '/' | '\\'));
    let small = part.to_lowercase();
    if small.contains("://") || small.starts_with("www.") || small.starts_with("\\\\") {
        return true;
    }
    if let Some((name, host)) = small.split_once('@') {
        return !name.is_empty() && !host.is_empty();
    }
    // C:\Photos, /home/me/photos
    let mut first = small.chars();
    let drive = first.next().is_some_and(|one| one.is_ascii_alphabetic());
    if drive && first.next() == Some(':') && matches!(first.next(), Some('\\' | '/')) {
        return true;
    }
    if small.starts_with('/') && small[1..].contains('/') {
        return true;
    }
    // A capital after the dot starts a sentence.
    let last = part.rsplit('.').next().unwrap_or("");
    if last.starts_with(char::is_uppercase) && last.contains(char::is_lowercase) {
        return false;
    }
    let host = small.split('/').next().unwrap_or("");
    let ends = |name: &str| {
        name.rsplit_once('.').is_some_and(|(name, end)| !name.is_empty() && ENDINGS.contains(&end))
    };
    ends(host) || ends(&small)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_looked_up() {
        let options = SpellingOptions::default();
        for (text, wanted) in [
            ("our family\u{2019}s days' out", &["our", "family\u{2019}s", "days", "out"][..]),
            ("rock-'n'-roll, \"yes\"", &["rock", "roll", "yes"]),
            (
                "cafe\u{301} \u{928}\u{92e}\u{938}\u{94d}\u{924}\u{947}",
                &["cafe\u{301}", "\u{928}\u{92e}\u{938}\u{94d}\u{924}\u{947}"],
            ),
            // No spaces between the words.
            ("\u{5bb6}\u{65cf} \u{e23}\u{e31}\u{e01}", &[]),
            ("https://a.org/x (www.site.example), me@home.example.", &[]),
            ("beach.jpg C:\\Photos\\sea /home/me/sea site.com/pictures", &[]),
            ("lake.it was the lake.Net", &["lake", "it", "was", "the", "lake", "Net"]),
            ("BEACH.JPG site.com", &[]),
            ("the end.Then and/or", &["the", "end", "Then", "and", "or"]),
            ("", &[]),
        ] {
            let found: Vec<&str> = words(text, &options).into_iter().map(|at| &text[at]).collect();
            assert_eq!(found, wanted, "{text}");
        }
    }
}
