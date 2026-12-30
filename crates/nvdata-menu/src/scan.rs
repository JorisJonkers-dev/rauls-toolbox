// SPDX-License-Identifier: GPL-3.0-only

//! The text of a file as tags and texts, with the line of each.
//!
//! This is the part of XML that a menu file uses. It reads more than XML allows where only one meaning is possible, and
//! says so in a note, because files of mods are written by hand.

use crate::problem::{Fault, Notes, Why};

/// One piece of a file.
#[derive(Clone, Copy, PartialEq, Eq)]
#[cfg_attr(test, derive(Debug))]
pub(crate) enum Piece<'a> {
    /// An element begins.
    Open {
        name: &'a str,
        attributes: &'a str,
        /// It is closed by the same tag.
        empty: bool,
    },
    /// An element ends.
    Close { name: &'a str },
    /// Text as it is written, entities included.
    Text(&'a str),
    /// Text in which nothing has a meaning of its own.
    Plain(&'a str),
}

#[derive(Clone)]
pub(crate) struct Scanner<'a> {
    text: &'a str,
    at: usize,
    at_line: u32,
    /// The line in which the last piece begins.
    pub line: u32,
    /// The place of the file, for the notes.
    pub file: usize,
}

const COMMENT: &str = "<!--";
const PLAIN: &str = "<![CDATA[";

impl<'a> Scanner<'a> {
    pub fn new(text: &'a str, file: usize) -> Self {
        Self {
            text,
            at: 0,
            at_line: 1,
            line: 1,
            file,
        }
    }

    /// The next piece, or nothing at the end of the file.
    pub fn next(&mut self, notes: &mut Notes) -> Result<Option<Piece<'a>>, Why> {
        loop {
            self.line = self.at_line;
            let rest = &self.text[self.at..];
            let Some(open) = rest.find('<') else {
                return Ok((!rest.is_empty()).then(|| Piece::Text(self.take(rest.len()))));
            };
            if open > 0 {
                return Ok(Some(Piece::Text(self.take(open))));
            }
            if let Some(comment) = rest.strip_prefix(COMMENT) {
                let end = comment.find("-->").ok_or(Why::NoEnd)?;
                if comment[..end].contains("--") {
                    notes.add(self.file, self.line, Fault::HyphensInComment);
                }
                self.take(COMMENT.len() + end + 3);
            } else if let Some(plain) = rest.strip_prefix(PLAIN) {
                let end = plain.find("]]>").ok_or(Why::NoEnd)?;
                self.take(PLAIN.len() + end + 3);
                return Ok(Some(Piece::Plain(&plain[..end])));
            } else if rest.starts_with("<?") {
                let end = rest.find("?>").ok_or(Why::NoEnd)?;
                self.take(end + 2);
            } else if rest.starts_with("<!") {
                // What a declaration defines has no part in a menu: entities are fixed words of the program (C2).
                let end = end_of_declaration(rest).ok_or(Why::NoEnd)?;
                self.take(end);
            } else if let Some(close) = rest.strip_prefix("</") {
                let end = close.find(['<', '>']).ok_or(Why::NoEnd)?;
                if close.as_bytes()[end] == b'<' {
                    return Err(Why::NoEnd);
                }
                self.take(2 + end + 1);
                return Ok(Some(Piece::Close {
                    name: close[..end].trim(),
                }));
            } else if rest[1..].starts_with(begins_a_name) {
                return self.open(rest, notes).map(Some);
            } else {
                notes.add(self.file, self.line, Fault::BareMark);
                return Ok(Some(Piece::Text(self.take(1))));
            }
        }
    }

    fn open(&mut self, rest: &'a str, notes: &mut Notes) -> Result<Piece<'a>, Why> {
        if let Some(name) = closed_at_once(rest) {
            notes.add(self.file, self.line, Fault::NoLastMark(name.to_owned()));
            self.take(1 + name.len());
            return Ok(Piece::Open {
                name,
                attributes: "",
                empty: false,
            });
        }
        let end = end_of_tag(rest)?;
        self.take(end + 1);
        let inside = &rest[1..end];
        let (inside, empty) = match inside.strip_suffix('/') {
            Some(inside) => (inside, true),
            None => (inside, false),
        };
        let name = inside.split(blank).next().unwrap_or_default();
        Ok(Piece::Open {
            name,
            attributes: &inside[name.len()..],
            empty,
        })
    }

    fn take(&mut self, length: usize) -> &'a str {
        let taken = &self.text[self.at..self.at + length];
        self.at += length;
        let lines = taken.bytes().filter(|byte| *byte == b'\n').count();
        self.at_line = self
            .at_line
            .saturating_add(u32::try_from(lines).unwrap_or(u32::MAX));
        taken
    }
}

/// Blank in the sense of XML. A space that may not break a line is a letter like any other.
pub(crate) fn blank(letter: char) -> bool {
    matches!(letter, ' ' | '\t' | '\r' | '\n')
}

fn begins_a_name(letter: char) -> bool {
    letter.is_ascii_alphabetic() || letter == '_' || letter == ':' || !letter.is_ascii()
}

/// The name in the tag at the start of `text` when that lacks its last mark and the tag that closes the same element comes right
/// after it. The game has such a line in its own display while playing, and shows the menu all the same.
fn closed_at_once(text: &str) -> Option<&str> {
    let (name, after) = text[1..].split_once("</")?;
    let is_name =
        !name.is_empty() && !name.contains(|letter| blank(letter) || "<>/=".contains(letter));
    (is_name
        && after
            .strip_prefix(name)?
            .trim_start_matches(blank)
            .starts_with('>'))
    .then_some(name)
}

/// The place of the mark that ends the tag at the start of `text`.
fn end_of_tag(text: &str) -> Result<usize, Why> {
    let mut quote = None;
    // A quotation mark counts only after an equals sign, so that a mark in a value without quotation marks does no harm.
    let mut value = false;
    for (at, byte) in text.bytes().enumerate().skip(1) {
        match (quote, byte) {
            (Some(open), _) if byte == open => quote = None,
            (Some(_), b'<') => return Err(Why::NoQuote),
            (Some(_), _) => {}
            (None, b'>') => return Ok(at),
            (None, b'<') => return Err(Why::NoEnd),
            (None, b'"' | b'\'') if value => {
                quote = Some(byte);
                value = false;
            }
            (None, b'=') => value = true,
            (None, _) if byte.is_ascii_whitespace() => {}
            (None, _) => value = false,
        }
    }
    Err(if quote.is_some() {
        Why::NoQuote
    } else {
        Why::NoEnd
    })
}

/// The length of the declaration at the start of `text`, with what stands in its square brackets. Marks in quotation
/// marks and in comments do not count. When a quotation mark has no second one, they all count.
fn end_of_declaration(text: &str) -> Option<usize> {
    let end = |quotes: bool| {
        let mut brackets = 0_usize;
        let mut quote = None;
        let mut comment = 0;
        for (at, byte) in text.bytes().enumerate() {
            if at < comment {
                continue;
            }
            match (quote, byte) {
                (Some(open), _) if byte == open => quote = None,
                (None, b'"' | b'\'') if quotes => quote = Some(byte),
                (None, b'<') if text[at..].starts_with(COMMENT) => {
                    let inside = at + COMMENT.len();
                    comment = inside + text[inside..].find("-->")? + 3;
                }
                (None, b'[') => brackets += 1,
                (None, b']') => brackets = brackets.saturating_sub(1),
                (None, b'>') if brackets == 0 => return Some(at + 1),
                _ => {}
            }
        }
        None
    };
    end(true).or_else(|| end(false))
}

/// The attributes of a tag, one after the other.
pub(crate) struct Attributes<'a>(pub &'a str);

/// One attribute: its name, its value as it is written, and whether that stands in quotation marks.
pub(crate) type Attribute<'a> = (&'a str, &'a str, bool);

impl<'a> Iterator for Attributes<'a> {
    type Item = Attribute<'a>;

    fn next(&mut self) -> Option<Attribute<'a>> {
        let text = self.0.trim_start_matches(blank);
        if text.is_empty() {
            self.0 = text;
            return None;
        }
        let end = text
            .find(|letter| blank(letter) || letter == '=')
            .unwrap_or(text.len());
        let (name, after) = text.split_at(end);
        let Some(value) = after.trim_start_matches(blank).strip_prefix('=') else {
            self.0 = after;
            return Some((name, "", false));
        };
        let value = value.trim_start_matches(blank);
        for quote in ['"', '\''] {
            if let Some((inside, rest)) = value
                .strip_prefix(quote)
                .and_then(|value| value.split_once(quote))
            {
                self.0 = rest;
                return Some((name, inside, true));
            }
        }
        let end = value.find(blank).unwrap_or(value.len());
        let (value, rest) = value.split_at(end);
        self.0 = rest;
        Some((name, value, false))
    }
}

/// Puts the characters in for the entities that XML itself has and for numbers of characters. Any other entity stays as
/// it is written, because it is a word of the program (C2).
pub(crate) fn letters(text: &str, into: &mut String) {
    let mut rest = text;
    while let Some(at) = rest.find('&') {
        into.push_str(&rest[..at]);
        rest = &rest[at..];
        if let Some((name, length)) = entity(rest) {
            match letter_of(name) {
                Some(letter) => into.push(letter),
                None => into.push_str(&rest[..length]),
            }
            rest = &rest[length..];
        } else {
            into.push('&');
            rest = &rest[1..];
        }
    }
    into.push_str(rest);
}

/// The entity at the start of `text`: its name and its length with both marks.
pub(crate) fn entity(text: &str) -> Option<(&str, usize)> {
    let inside = text.strip_prefix('&')?;
    let end = inside.find(|letter: char| {
        !(letter.is_ascii_alphanumeric() || matches!(letter, '_' | '#' | '-' | '.'))
    })?;
    (end > 0 && inside.as_bytes()[end] == b';').then(|| (&inside[..end], end + 2))
}

/// The character of an entity of XML.
pub(crate) fn letter_of(name: &str) -> Option<char> {
    match name {
        "amp" => Some('&'),
        "lt" => Some('<'),
        "gt" => Some('>'),
        "quot" => Some('"'),
        "apos" => Some('\''),
        _ => {
            let number = name.strip_prefix('#')?;
            let number = match number.strip_prefix(['x', 'X']) {
                Some(hexadecimal) => u32::from_str_radix(hexadecimal, 16),
                None => number.parse(),
            };
            char::from_u32(number.ok()?).filter(|letter| *letter != '\0')
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Attributes, Piece, Scanner, letters};
    use crate::problem::{Fault, Notes, Why};

    fn scan(text: &str) -> Result<Vec<(u32, Piece<'_>)>, (u32, Why)> {
        let mut scanner = Scanner::new(text, 0);
        let mut notes = Notes::default();
        let mut pieces = Vec::new();
        loop {
            match scanner.next(&mut notes) {
                Ok(Some(piece)) => pieces.push((scanner.line, piece)),
                Ok(None) => return Ok(pieces),
                Err(why) => return Err((scanner.line, why)),
            }
        }
    }

    fn open<'a>(name: &'a str, attributes: &'a str, empty: bool) -> Piece<'a> {
        Piece::Open {
            name,
            attributes,
            empty,
        }
    }

    #[test]
    fn a_file_is_tags_and_texts_with_their_lines() {
        assert_eq!(
            scan("<?xml version=\"1.0\"?>\n<!-- a\nb --><a>\n5</a><b c='1'/>"),
            Ok(vec![
                (1, Piece::Text("\n")),
                (3, open("a", "", false)),
                (3, Piece::Text("\n5")),
                (4, Piece::Close { name: "a" }),
                (4, open("b", " c='1'", true)),
            ])
        );
        assert_eq!(scan(""), Ok(vec![]));
        assert_eq!(
            scan("<![CDATA[<a> & </b>]]>"),
            Ok(vec![(1, Piece::Plain("<a> & </b>"))])
        );
    }

    #[test]
    fn an_element_that_is_closed_at_once_may_lack_the_last_mark_of_its_tag() {
        let mut scanner = Scanner::new("<a>\n<b</b><c/></a>", 0);
        let mut notes = Notes {
            most: 5,
            ..Notes::default()
        };
        let mut pieces = Vec::new();
        while let Some(piece) = scanner.next(&mut notes).unwrap() {
            pieces.push(piece);
        }
        let middle = [
            open("b", "", false),
            Piece::Close { name: "b" },
            open("c", "", true),
        ];
        assert_eq!(pieces[2..5], middle);
        let notes: Vec<_> = notes
            .list
            .into_iter()
            .map(|note| (note.line, note.what))
            .collect();
        assert_eq!(notes, [(2, Fault::NoLastMark("b".to_owned()))]);
        // Nothing else says so clearly where the tag ends.
        for text in ["<b</c>", "<b x</b>", "<b<b></b>", "<b</b", "<b</bc>"] {
            assert_eq!(scan(text), Err((1, Why::NoEnd)), "{text}");
        }
    }

    #[test]
    fn a_declaration_is_passed_over_and_defines_nothing() {
        assert_eq!(
            scan("<!DOCTYPE m [ <!ENTITY a \"&a;&a;\"> ]><m/>"),
            Ok(vec![(1, open("m", "", true))])
        );
    }

    #[test]
    fn a_mark_in_quotation_marks_does_not_end_a_declaration() {
        for text in [
            "<!DOCTYPE m SYSTEM \"a>b\"><m/>",
            "<!DOCTYPE m [<!ENTITY a \"[\">]><m/>",
            "<!DOCTYPE m [<!-- it's ]> --> <!ENTITY a '>'>]><m/>",
            "<!DOCTYPE m [<!ENTITY a 'b>]><m/>",
        ] {
            assert_eq!(scan(text), Ok(vec![(1, open("m", "", true))]), "{text}");
        }
    }

    #[test]
    fn a_mark_that_begins_nothing_is_text() {
        assert_eq!(
            scan("1 < 2"),
            Ok(vec![
                (1, Piece::Text("1 ")),
                (1, Piece::Text("<")),
                (1, Piece::Text(" 2"))
            ])
        );
    }

    #[test]
    fn what_has_no_end_is_refused_with_the_line_in_which_it_begins() {
        for (text, why) in [
            ("\n<!-- a", Why::NoEnd),
            ("\n<![CDATA[ a", Why::NoEnd),
            ("\n<?xml", Why::NoEnd),
            ("\n<!DOCTYPE [ >", Why::NoEnd),
            ("\n</a", Why::NoEnd),
            ("\n</a <b>", Why::NoEnd),
            ("\n<a b=\"1\"", Why::NoEnd),
            ("\n<a <b>", Why::NoEnd),
            ("\n<a b=\"1></a>", Why::NoQuote),
            ("\n<a b='1>", Why::NoQuote),
        ] {
            assert_eq!(scan(text), Err((2, why)), "{text}");
        }
    }

    #[test]
    fn a_mark_in_a_value_does_not_end_the_tag() {
        assert_eq!(
            scan("<a b=\"x>y\" c = 'it\"s'>"),
            Ok(vec![(1, open("a", " b=\"x>y\" c = 'it\"s'", false))])
        );
        assert_eq!(
            scan("<a b=it's>"),
            Ok(vec![(1, open("a", " b=it's", false))])
        );
    }

    #[test]
    fn attributes_are_read_with_and_without_quotation_marks() {
        let read = |text| Attributes(text).collect::<Vec<_>>();
        assert_eq!(
            read(" a=\"1\" b = '2 3'\n c=4 d e=\"\""),
            [
                ("a", "1", true),
                ("b", "2 3", true),
                ("c", "4", false),
                ("d", "", false),
                ("e", "", true)
            ]
        );
        assert_eq!(read("  "), []);
        assert_eq!(read(" ="), [("", "", false)]);
        assert_eq!(read("a='1'b='2'"), [("a", "1", true), ("b", "2", true)]);
    }

    #[test]
    fn letters_are_put_in_and_words_of_the_program_stay() {
        let read = |text| {
            let mut into = String::new();
            letters(text, &mut into);
            into
        };
        assert_eq!(read("a &amp; b &lt;&gt;&quot;&apos;"), "a & b <>\"'");
        assert_eq!(read("&#65;&#x42;"), "AB");
        assert_eq!(read("&true; & co; &;"), "&true; & co; &;");
        assert_eq!(read("&#0;&#xD800;&#x;"), "&#0;&#xD800;&#x;");
        assert_eq!(read("&amp;lt;"), "&lt;");
    }
}
