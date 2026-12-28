//! Dictionaries in use have slips that Hunspell reads past and spellbook does not: a table with
//! another number of rows than it says, letters in a flag that is a number, half a flag. This puts
//! them right in the text, as Hunspell takes them where it does. What was decided is in
//! `research/spelling.md`.

use std::collections::HashSet;

/// Rules that are one flag.
const ONE_FLAG: [&str; 16] = [
    "FORBIDDENWORD",
    "CIRCUMFIX",
    "KEEPCASE",
    "NEEDAFFIX",
    "NOSUGGEST",
    "SUBSTANDARD",
    "WARN",
    "COMPOUNDFLAG",
    "COMPOUNDBEGIN",
    "COMPOUNDMIDDLE",
    "COMPOUNDEND",
    "ONLYINCOMPOUND",
    "COMPOUNDPERMITFLAG",
    "COMPOUNDFORBIDFLAG",
    "COMPOUNDROOT",
    "FORCEUCASE",
];
/// Hunspell keeps the flags from here on for itself.
const KEPT: usize = 65510;

/// The rules and the words of a dictionary, with the slips put right.
pub(super) fn put_right(rules: &str, words: &str) -> (String, String) {
    let flags = Flags::new(rules, words);
    (put_rules_right(rules, &flags), put_words_right(words, &flags))
}

/// How flags are written, by the `FLAG` line.
#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Letter,
    TwoLetters,
    Number,
}

struct Flags {
    kind: Kind,
    /// Sets of flags have numbers (`AF`), used in place of the flags.
    numbered: bool,
    /// The number for flag 0, which spellbook does not take: one that nothing else has.
    zero: u16,
}

impl Flags {
    fn new(rules: &str, words: &str) -> Flags {
        let value = |key: &str| {
            rules.lines().find_map(|line| {
                let mut fields = line.split_whitespace();
                (fields.next() == Some(key)).then(|| fields.next().unwrap_or(""))
            })
        };
        let kind = match value("FLAG") {
            Some("long") => Kind::TwoLetters,
            Some("num") => Kind::Number,
            _ => Kind::Letter,
        };
        let mut used = vec![false; KEPT];
        if kind == Kind::Number {
            let numbers = [rules, words].into_iter();
            for number in numbers.flat_map(|text| text.split(|c: char| !c.is_ascii_digit())) {
                let place = number.parse().ok().and_then(|number: usize| used.get_mut(number));
                place.into_iter().for_each(|used| *used = true);
            }
        }
        let zero = used.iter().rposition(|used| !used).unwrap_or(KEPT - 1) as u16;
        Flags { kind, numbered: value("AF").is_some(), zero }
    }

    /// The number this starts with, as `17` in `17X`.
    fn number(&self, text: &str) -> Option<u16> {
        let end = text.find(|c: char| !c.is_ascii_digit()).unwrap_or(text.len());
        let number = text[..end].parse().ok()?;
        Some(if number == 0 { self.zero } else { number })
    }

    fn one(&self, text: &str) -> Option<String> {
        match self.kind {
            Kind::Letter => Some(text.to_string()),
            Kind::TwoLetters => (text.len() >= 2).then(|| text.to_string()),
            Kind::Number => self.number(text).map(|number| number.to_string()),
        }
    }

    /// The flags of a word or an affix.
    fn all(&self, text: &str) -> String {
        if self.numbered && text.bytes().all(|byte| byte.is_ascii_digit()) {
            return text.to_string();
        }
        match self.kind {
            Kind::Letter => text.to_string(),
            Kind::TwoLetters => {
                let mut text = text.to_string();
                while text.len() % 2 == 1 {
                    text.pop();
                }
                text
            }
            Kind::Number => {
                let numbers = text.split(',').filter_map(|one| self.one(one));
                numbers.collect::<Vec<_>>().join(",")
            }
        }
    }

    /// An affix or a part of a word, with the flags after its slash put right.
    fn after_slash(&self, text: &str) -> String {
        let Some((part, own)) = text.split_once('/') else { return text.to_string() };
        match (part, self.all(own).as_str()) {
            ("", "") => "0".to_string(),
            (part, "") => part.to_string(),
            (part, own) => format!("{part}/{own}"),
        }
    }

    /// A compound rule, as `(ab)*(cd)?`, with only what is a flag in it.
    fn compound(&self, text: &str) -> String {
        if self.kind == Kind::Letter {
            return text.to_string();
        }
        let mut rule = String::new();
        let mut parts = text.split('(');
        parts.next();
        for part in parts {
            let Some((flag, rest)) = part.split_once(')') else { continue };
            let two = flag.len() == 2 && flag.is_ascii();
            let Some(flag) = self.one(flag).filter(|_| two || self.kind == Kind::Number) else {
                continue;
            };
            let times = rest.chars().next().filter(|c| matches!(c, '*' | '?'));
            rule.push_str(&format!("({flag})"));
            rule.extend(times);
        }
        rule
    }
}

/// What a word must end with for an affix, with the bracket that is missing: `^ab]c` is `[^ab]c`.
fn condition(text: &str) -> String {
    let (mut right, mut open) = (String::new(), None);
    // Where the last set of letters ended.
    let mut after = 0;
    for letter in text.chars() {
        match letter {
            '[' if open.is_none() => open = Some(right.len()),
            ']' => {
                if open.take().is_none() {
                    right.insert(after, '[');
                }
                after = right.len() + 1;
            }
            _ => {}
        }
        right.push(letter);
    }
    if open.is_some() {
        right.push(']');
    }
    right
}

/// Lines that belong together under a line with their number.
struct Table {
    /// Its first line, but for the number.
    head: String,
    rows: Vec<String>,
}

fn put_rules_right(rules: &str, flags: &Flags) -> String {
    let mut lines: Vec<Result<String, Table>> = Vec::new();
    let add = |lines: &mut Vec<Result<String, Table>>, head: &str, row: String| {
        let tables = lines.iter_mut().rev().filter_map(|line| line.as_mut().err());
        // A row of no table is left out.
        if let Some(table) = tables.into_iter().find(|table| {
            table.head.strip_prefix(head).is_some_and(|rest| matches!(rest, "" | " Y" | " N"))
        }) {
            table.rows.push(row);
        }
    };
    // The affixes that have a table.
    let mut affixes = HashSet::new();
    let is_number = |field: &str| field.starts_with(|c: char| c.is_ascii_digit());
    for line in rules.lines() {
        let fields: Vec<&str> = line.split_whitespace().collect();
        match fields[..] {
            [] => {}
            [first, ..] if first.starts_with('#') => {}
            [key @ ("PFX" | "SFX"), flag, ref rest @ ..] => {
                let Some(flag) = flags.one(flag) else { continue };
                let head = format!("{key} {flag}");
                match rest {
                    [both @ ("Y" | "N"), count @ ..]
                        if count.iter().take(1).all(|c| is_number(c))
                            && !affixes.contains(&head) =>
                    {
                        affixes.insert(head.clone());
                        lines.push(Err(Table { head: format!("{head} {both}"), rows: Vec::new() }));
                    }
                    [strip, affix, more @ ..] => {
                        let affix = flags.after_slash(affix);
                        // What comes after it is about the affix, and is not used.
                        let when = more.first().map_or(String::new(), |when| condition(when));
                        let row = format!("{head} {strip} {affix} {when}");
                        add(&mut lines, &head, row);
                    }
                    _ => {}
                }
            }
            [
                key @ ("REP"
                | "ICONV"
                | "OCONV"
                | "CHECKCOMPOUNDPATTERN"
                | "MAP"
                | "BREAK"
                | "AF"
                | "COMPOUNDRULE"),
                first,
                ref more @ ..,
            ] => {
                let there = lines.iter().flat_map(|line| line.as_ref().err());
                if is_number(first) && there.into_iter().all(|table| table.head != key) {
                    lines.push(Err(Table { head: key.to_string(), rows: Vec::new() }));
                    continue;
                }
                let first = match key {
                    "COMPOUNDRULE" => flags.compound(first),
                    "AF" => flags.all(first),
                    _ => first.to_string(),
                };
                let mut more = more.iter().map(|field| field.to_string()).collect::<Vec<_>>();
                let first = if key == "CHECKCOMPOUNDPATTERN" {
                    more.iter_mut().take(1).for_each(|field| *field = flags.after_slash(field));
                    flags.after_slash(&first)
                } else {
                    first
                };
                let one = matches!(key, "MAP" | "BREAK" | "AF" | "COMPOUNDRULE");
                if !first.is_empty() && (one || !more.is_empty()) {
                    add(&mut lines, key, format!("{key} {first} {}", more.join(" ")));
                }
            }
            [key, flag, ..] if ONE_FLAG.contains(&key) => {
                lines.extend(flags.one(flag).map(|flag| Ok(format!("{key} {flag}"))));
            }
            _ => lines.push(Ok(line.to_string())),
        }
    }
    let mut text = String::with_capacity(rules.len());
    for line in lines {
        match line {
            Ok(line) => text.push_str(&line),
            Err(table) => {
                text.push_str(&format!("{} {}", table.head, table.rows.len()));
                for row in table.rows {
                    text.push('\n');
                    text.push_str(row.trim_end());
                }
            }
        }
        text.push('\n');
    }
    text
}

fn put_words_right(words: &str, flags: &Flags) -> String {
    let mut text = String::with_capacity(words.len());
    for (row, line) in words.lines().enumerate() {
        // The first is the number of words.
        if row == 0 {
            text.push_str(line);
        } else {
            text.push_str(&put_word_right(line.trim(), flags));
        }
        text.push('\n');
    }
    text
}

fn put_word_right(line: &str, flags: &Flags) -> String {
    let mut line = line.to_string();
    let mut from = 1;
    while let Some(at) = slash(&line, from) {
        let rest = &line[at + 1..];
        let old = &rest[..rest.find(char::is_whitespace).unwrap_or(rest.len())];
        let new = flags.all(old);
        if new == old && !old.is_empty() {
            break;
        }
        // No number at all: the slash is one of the word's own, as in A/S.
        let no_flags = !old.is_empty() && !old.contains(|c: char| c.is_ascii_digit());
        if flags.kind == Kind::Number && no_flags {
            line.insert(at, '\\');
            from = at + 2;
            continue;
        }
        let new = if new.is_empty() { new } else { format!("/{new}") };
        line.replace_range(at..at + 1 + old.len(), &new);
        break;
    }
    line
}

/// Where the flags of a word start: at a slash that is not the word's own (`\/`), nor in what is
/// told about the word after it (`po:noun`).
fn slash(line: &str, from: usize) -> Option<usize> {
    let end = line.find('\t').unwrap_or(line.len());
    let mut slashes = line[..end].match_indices('/').map(|(at, _)| at);
    let at = slashes.find(|&at| at >= from && !line[..at].ends_with('\\'))?;
    let told = |field: &str| {
        let mut letters = field.chars();
        let mut small = || letters.next().is_some_and(char::is_lowercase);
        small() && small() && letters.next() == Some(':')
    };
    (!line[..at].split_whitespace().skip(1).any(told)).then_some(at)
}

#[cfg(test)]
mod tests {
    use super::*;
    use spellbook::Dictionary;

    /// The dictionary as openscrap has it, when spellbook does not read it as it is.
    fn read(rules: &str, words: &str) -> Dictionary {
        let as_is = Dictionary::new(rules, words);
        assert!(as_is.is_err(), "there is no slip in it");
        let (rules, words) = put_right(rules, words);
        let read = Dictionary::new(&rules, &words);
        read.unwrap_or_else(|why| panic!("{why}\n{rules}\n{words}"))
    }

    fn check(dictionary: &Dictionary, right: &[&str], wrong: &[&str]) {
        for word in right {
            assert!(dictionary.check(word), "{word} is right");
        }
        for word in wrong {
            assert!(!dictionary.check(word), "{word} is wrong");
        }
    }

    #[test]
    fn a_number_of_rows_with_something_after_it() {
        // As in bn_BD.
        let read = read("SFX X Y 2$\nSFX X 0 s .\nSFX X 0 ed .\n", "1\nwalk/X\n");
        check(&read, &["walk", "walks", "walked"], &["walking"]);
    }

    #[test]
    fn a_table_with_more_or_fewer_rows_than_it_says() {
        // As in es_UY: one less, and another table after it.
        let rules = "SFX A Y 2\nSFX A 0 s .\nSFX B Y 1\nSFX B 0 ed .\n";
        check(&read(rules, "1\nwalk/AB\n"), &["walk", "walks", "walked"], &[]);
        // As in ta_IN: one more.
        let rules = "SFX A Y 1\nSFX A 0 s .\nSFX A 0 ing .\n\nSFX B Y 1\nSFX B 0 ed .\n";
        check(&read(rules, "1\nwalk/AB\n"), &["walk", "walks", "walked", "walking"], &[]);
        // An empty line in a table, and one that says more than there is at the end.
        let rules = "REP 3\nREP f ph\n\nREP ph f\nSFX A Y 9\nSFX A 0 s .\n";
        check(&read(rules, "1\nwalk/A\n"), &["walk", "walks"], &[]);
    }

    #[test]
    fn a_bracket_that_is_missing() {
        // As in bn_BD.
        let rules = "SFX A Y 3\nSFX A y ies ^aeo]y\nSFX A 0 s [aeo]y\nSFX A 0 es [sx\n";
        let words = "3\ncity/A\nday/A\nbox/A\n";
        check(&read(rules, words), &["cities", "days", "boxes"], &["citys", "daies", "dayes"]);
    }

    #[test]
    fn half_a_flag_of_two_letters() {
        // As in br_FR.
        let rules = "FLAG long\nSFX m0 Y 1\nSFX m0 0 s .\nSFX d1 Y 1\nSFX d1 0 ed .\n";
        let words = "3\nwalk/m01 po:v st:walk #walks\ntalk/m0d1 po:v\nrun/m\n";
        let right = ["walk", "walks", "talks", "talked", "run"];
        check(&read(rules, words), &right, &["walked", "runs"]);
    }

    #[test]
    fn letters_where_a_flag_is_a_number() {
        // As in ne_NP: the letters are left out.
        let rules = "FLAG num\nSFX 1 Y 1\nSFX 1 0 er/17X,x .\nSFX 17 Y 1\nSFX 17 0 s .\n";
        check(&read(rules, "1\nwalk/1\n"), &["walk", "walker", "walkers"], &["walks"]);
        // As in da_DK: the slash is the word's own.
        let words = "4\nA/S\nkm/t/x\nwalk/1,,2 al:a/b\ntalk po:x/y\n";
        let read = read("FLAG num\nSFX 1 Y 1\nSFX 1 0 s .\n", words);
        check(&read, &["A/S", "km/t/x", "walk", "walks", "talk"], &["A", "km", "talks"]);
    }

    #[test]
    fn flag_zero() {
        // As in tr_TR. The number it gets is no other flag's.
        let rules = "FLAG num\nSFX 0 N 1\nSFX 0 0 s .\nSFX 65509 N 1\nSFX 65509 0 ed .\n";
        let read = read(rules, "3\nwalk/0\ntalk/65509,0\nrun/65509\n");
        check(&read, &["walk", "walks", "talks", "talked"], &["walked", "runs"]);
    }

    #[test]
    fn a_flag_in_a_compound_pattern() {
        let rules = "FLAG num\nCOMPOUNDMIN 1\nCOMPOUNDFLAG 1\nCHECKCOMPOUNDPATTERN 1\n\
                     CHECKCOMPOUNDPATTERN e/0 t/17X\n";
        let read = read(rules, "3\none/1,0\ntwo/1,17\nten/1\n");
        check(&read, &["oneten", "twoone"], &["onetwo"]);
    }

    #[test]
    fn a_row_that_looks_like_the_start_of_a_table() {
        // It takes off a Y and puts on 2.
        let rules = "SFX A Y 1\nSFX A Y 2 Y\nSFX A 0 s .\n";
        check(&read(rules, "1\nWAY/A\n"), &["WAY", "WA2", "WAYs"], &[]);
    }

    #[test]
    fn a_compound_rule_with_more_than_flags() {
        // As in mn_MN: only the flags in brackets count.
        let rules = "FLAG long\nCOMPOUNDMIN 1\nCOMPOUNDRULE 3\nCOMPOUNDRULE (nn)*[a0,a1]\n\
                     COMPOUNDRULE (nn)*%?\nCOMPOUNDRULE [a0]\n";
        let read = read(rules, "3\none/nn\ntwo/nn\nwalk/a0\n");
        check(&read, &["one", "onetwo", "twotwoone", "walk"], &["onewalk", "walkone"]);
    }

    #[test]
    fn what_has_no_slip_stays_as_it_is() {
        let rules = "SET UTF-8\nFLAG num\nBREAK 0\nNEEDAFFIX 3\nMAP 1\nMAP ab\nSFX 1 Y 1\n\
                     SFX 1 y ies/2 [^a]y\n";
        let words = "3\ncity/1\n1\\/2\t[x/y]\nNew York/3 po:x\n";
        assert_eq!(put_right(rules, words), (rules.to_string(), words.to_string()));
        // Sets of flags with numbers: a word has the number, not the flags.
        let rules = "FLAG long\nAF 1\nAF abcd\n";
        assert_eq!(put_right(rules, "1\ncity/1\n"), (rules.to_string(), "1\ncity/1\n".to_string()));
    }
}
