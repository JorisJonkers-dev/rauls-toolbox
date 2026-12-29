// SPDX-License-Identifier: GPL-3.0-only

//! The words of a script text, line by line, each with its place.
//!
//! A statement is one line. Capitals mean nothing (language-expressions-and-calls C1), so whoever compares two words
//! leaves them out. The signs of the script extender's language are read as words too, as [`Sign::Extended`]: the
//! readers behind this one can take them when that language is built.

use nvdata_script::ir::Op;

use crate::problem::{Found, NotKnown, Problem, What};

/// The longest line, in characters: `[documented]`, xnvse-loops-and-language C15.
pub const MAX_LINE: usize = 512;

/// Where a word stands. Both numbers count from 1, and a column is a character.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Place {
    /// The line.
    pub line: u32,
    /// The character in the line.
    pub column: u32,
}

/// What a word is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Kind {
    /// A name, or a word of the language: letters, digits and `_`.
    Name,
    /// A number: digits, a point with digits behind it, or both.
    Number,
    /// What stands between two quotation marks, without them.
    Text,
    /// What stands behind a semicolon: language-expressions-and-calls C2.
    Comment,
    /// A sign.
    Sign(Sign),
}

/// A sign.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Sign {
    /// `(`
    Open,
    /// `)`
    Close,
    /// `,`
    Comma,
    /// `.`
    Point,
    /// An operator of the plain language, never [`Op::Neg`]: a minus sign is [`Op::Sub`] wherever it stands.
    Op(Op),
    /// A sign that only the language of the script extender has.
    Extended,
    /// A sign that no page names.
    Unknown,
}

/// One word.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Word<'a> {
    /// The word as it is written.
    pub text: &'a str,
    /// What it is.
    pub kind: Kind,
    /// Where it begins.
    pub place: Place,
    /// Whether it touches the word before it.
    pub joined: bool,
}

impl Word<'_> {
    /// Whether it is this name, in any capitals.
    #[must_use]
    pub fn is(&self, name: &str) -> bool {
        self.kind == Kind::Name && self.text.eq_ignore_ascii_case(name)
    }

    /// Whether it is this sign.
    #[must_use]
    pub fn is_sign(&self, sign: Sign) -> bool {
        self.kind == Kind::Sign(sign)
    }
}

/// One line that holds a word or a comment.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Line<'a> {
    /// Its words, without the comment.
    pub words: Vec<Word<'a>>,
    /// Its comment.
    pub comment: Option<Word<'a>>,
    /// The place behind its last word.
    pub end: Place,
    /// Whether every word could be read. When not, a problem says why, and nothing else needs to be said of the line.
    pub sound: bool,
}

/// The signs that only the language of the script extender has, the long ones first: `[documented]`,
/// xnvse-expressions C3 to C5 and C10, the block comments of language-expressions-and-calls C3 and the two slashes of
/// xnvse-loops-and-language C20.
///
/// The arrow of a loop (`<-`) is not here, because in the plain language it is "less than" before a number below 0.
/// The word in front of the loop says what it is.
const EXTENDED: &[&str] = &[
    ":=", "::", "->", "<<", ">>", "+=", "-=", "*=", "/=", "%=", "^=", "|=", "&=", "/*", "*/", "//",
    "[", "]", "{", "}", "$", "#", "!", "&", "|", "^", ":", "=",
];

/// Cuts a text into lines of words, and says which words cannot be read. A line ends with a line feed, a carriage
/// return or both.
///
/// The compiler does this itself. This is for whoever shows a text, such as an editor with colours.
#[must_use]
pub fn read(text: &str) -> (Vec<Line<'_>>, Vec<Problem>) {
    let mut found = Found::default();
    let lines = lines(text, &mut found);
    (lines, found.finish())
}

/// The lines of a text. What cannot be read is added to the problems of the script.
pub(crate) fn lines<'a>(text: &'a str, found: &mut Found) -> Vec<Line<'a>> {
    let mut out = Vec::new();
    let every = nvdata_text::lines(text).flat_map(|line| line.split('\r'));
    for (number, line) in (1..).zip(every) {
        let mut scan = Scan {
            rest: line,
            place: Place {
                line: number,
                column: 1,
            },
            words: Vec::new(),
            comment: None,
            end: Place {
                line: number,
                column: 1,
            },
            sound: true,
            found,
        };
        scan.line();
        if !scan.words.is_empty() || scan.comment.is_some() {
            out.push(Line {
                words: scan.words,
                comment: scan.comment,
                end: scan.end,
                sound: scan.sound,
            });
        }
    }
    out
}

/// One line while it is read.
struct Scan<'a, 'f> {
    rest: &'a str,
    place: Place,
    words: Vec<Word<'a>>,
    comment: Option<Word<'a>>,
    end: Place,
    sound: bool,
    found: &'f mut Found,
}

impl<'a> Scan<'a, '_> {
    /// Takes the first `bytes` of what is left. They end between two characters.
    fn take(&mut self, bytes: usize) -> &'a str {
        let (taken, rest) = self.rest.split_at(bytes);
        self.rest = rest;
        let characters = u32::try_from(taken.chars().count()).unwrap_or(u32::MAX);
        self.place.column = self.place.column.saturating_add(characters);
        taken
    }

    /// The length in bytes of the characters at the start that fit.
    fn run(&self, fits: impl Fn(char) -> bool) -> usize {
        self.rest.find(|c| !fits(c)).unwrap_or(self.rest.len())
    }

    fn push(&mut self, text: &'a str, kind: Kind, place: Place) {
        let joined = !self.words.is_empty() && self.end == place;
        self.words.push(Word {
            text,
            kind,
            place,
            joined,
        });
        self.end = self.place;
    }

    fn wrong(&mut self, place: Place, word: &str, what: What) {
        self.found.add(Problem::new(place, word, what));
        self.sound = false;
    }

    fn line(&mut self) {
        // Counted only when the bytes leave room for it: a character is at least one byte.
        if self.rest.len() > MAX_LINE && self.rest.chars().nth(MAX_LINE).is_some() {
            self.wrong(self.place, "", What::LineTooLong);
        }
        loop {
            let spaces = self.run(char::is_whitespace);
            self.take(spaces);
            let Some(first) = self.rest.chars().next() else {
                return;
            };
            let place = self.place;
            match first {
                ';' => {
                    let text = self.take(self.rest.len());
                    self.comment = Some(Word {
                        text: &text[1..],
                        kind: Kind::Comment,
                        place,
                        joined: false,
                    });
                }
                '"' => self.text(place),
                '0'..='9' => self.number(place),
                '.' if self.is_bare_fraction() => self.fraction(place, 0),
                c if in_a_name(c) => {
                    let word = self.take(self.run(in_a_name));
                    if !word.is_ascii() {
                        self.wrong(place, word, What::NotKnown(NotKnown::NameShape));
                    }
                    self.push(word, Kind::Name, place);
                }
                _ => self.sign(place, first),
            }
        }
    }

    /// Whether a point stands at the start of a number, as in `.5`, and not between two names. `[documented]`: the
    /// examples of <https://geckwiki.com/index.php?title=SetQuestDelay> and
    /// <https://geckwiki.com/index.php?title=BaseAddItemHealth>.
    fn is_bare_fraction(&self) -> bool {
        let follows_a_name = self
            .words
            .last()
            .is_some_and(|word| self.end == self.place && word.kind == Kind::Name);
        !follows_a_name && self.digits_from(1) > 0
    }

    /// How many digits stand behind the first `from` bytes.
    fn digits_from(&self, from: usize) -> usize {
        let digits = self.rest.as_bytes().iter().skip(from);
        digits.take_while(|byte| byte.is_ascii_digit()).count()
    }

    fn text(&mut self, place: Place) {
        // A semicolon between the marks is part of the text and begins no comment: `[documented]`, the example of
        // https://geckwiki.com/index.php?title=GetUserTime
        if let Some(length) = self.rest[1..].find('"') {
            let whole = self.take(length + 2);
            self.push(&whole[1..=length], Kind::Text, place);
        } else {
            let whole = self.take(self.rest.len());
            self.wrong(place, whole, What::OpenText);
            self.push(&whole[1..], Kind::Text, place);
        }
    }

    fn number(&mut self, place: Place) {
        let whole = self.run(in_a_name);
        let word = &self.rest[..whole];
        if !word.bytes().all(|byte| byte.is_ascii_digit()) {
            let word = self.take(whole);
            let digits = word.strip_prefix("0b").or_else(|| word.strip_prefix("0B"));
            let binary = digits.is_some_and(|digits| {
                !digits.is_empty() && digits.bytes().all(|digit| matches!(digit, b'0' | b'1'))
            });
            // `[documented]`: language-expressions-and-calls C23.
            if binary {
                self.wrong(place, word, What::Extended);
            } else if !word.is_ascii() {
                self.wrong(place, word, What::NotKnown(NotKnown::NameShape));
            }
            self.push(word, Kind::Name, place);
            return;
        }
        if self.rest[whole..].starts_with('.') {
            self.fraction(place, whole);
        } else {
            let word = self.take(whole);
            self.push(word, Kind::Number, place);
        }
    }

    /// Reads a number with a point behind its first `whole` bytes.
    fn fraction(&mut self, place: Place, whole: usize) {
        let behind = &self.rest[whole + 1..];
        let fraction = behind.find(|c| !in_a_name(c)).unwrap_or(behind.len());
        let digits = self.digits_from(whole + 1);
        let word = self.take(whole + 1 + fraction);
        if fraction == 0 || digits != fraction {
            self.wrong(place, word, What::NotKnown(NotKnown::NumberShape));
        }
        self.push(word, Kind::Number, place);
    }

    fn sign(&mut self, place: Place, first: char) {
        let one = first.len_utf8();
        let two = self.rest.chars().nth(1).map(|c| one + c.len_utf8());
        for length in two.into_iter().chain([one]) {
            let text = &self.rest[..length];
            let sign = match text {
                "(" => Sign::Open,
                ")" => Sign::Close,
                "," => Sign::Comma,
                "." => Sign::Point,
                _ if EXTENDED.contains(&text) => Sign::Extended,
                // The compiled form writes a negation as `~`. No page has that sign in a text.
                _ => match Op::parse(text).filter(|op| *op != Op::Neg) {
                    Some(op) => Sign::Op(op),
                    None => continue,
                },
            };
            let word = self.take(length);
            if sign == Sign::Extended {
                self.wrong(place, word, What::Extended);
            }
            self.push(word, Kind::Sign(sign), place);
            return;
        }
        let word = self.take(one);
        self.wrong(place, word, What::UnknownSign);
        self.push(word, Kind::Sign(Sign::Unknown), place);
    }
}

fn in_a_name(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

#[cfg(test)]
mod tests;
