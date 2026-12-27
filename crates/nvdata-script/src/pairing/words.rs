// SPDX-License-Identifier: GPL-3.0-only

//! The text of a script as lines of words, and what kind of statement each line is.
//!
//! Only as much of the language is read as it takes to say which line belongs to which statement of the compiled bytes. The
//! rules are those of `specs/script/language-*.md`, `xnvse-expressions.md` and `xnvse-loops-and-language.md`.

use std::collections::BTreeSet;

/// The signs of more than one character, and then the others.
const SIGNS: &[&str] = &[
    ":=", "::", "==", "!=", "<=", ">=", "<<", ">>", "<-", "->", "=>", "&&", "||", "+=", "-=", "*=",
    "/=", "%=", "^=", "|=", "&=", "+", "-", "*", "/", "%", "^", "=", "<", ">", "!", "$", "#", "&",
    "|", ":", ".", ",", "(", ")", "[", "]", "{", "}", "~",
];
/// The signs that store a value in what stands before them.
const STORES: &[&str] = &["=", ":=", "+=", "-=", "*=", "/=", "%=", "^=", "|=", "&="];
/// The words that declare a variable: claim C1 of `language-variables-and-values.md`.
const TYPES: &[&str] = &[
    "short",
    "long",
    "int",
    "float",
    "ref",
    "array_var",
    "string_var",
];

/// What stands in a line.
#[derive(Clone, Copy, PartialEq)]
#[cfg_attr(test, derive(Debug))]
pub(super) enum Piece<'t> {
    /// Letters, digits and `_`, and not digits alone.
    Word(&'t str),
    Number(f64),
    /// What stands between two quotes.
    Quoted(&'t str),
    /// One of [`SIGNS`], or `?` for any other character.
    Sign(&'static str),
}

/// A piece, and whether something stands right before it.
#[derive(Clone, Copy, PartialEq)]
#[cfg_attr(test, derive(Debug))]
pub(super) struct Bit<'t> {
    pub piece: Piece<'t>,
    pub touches: bool,
}

impl<'t> Bit<'t> {
    pub fn word(&self) -> Option<&'t str> {
        match self.piece {
            Piece::Word(word) => Some(word),
            _ => None,
        }
    }

    pub fn is_sign(&self, sign: &str) -> bool {
        matches!(self.piece, Piece::Sign(own) if own == sign)
    }

    fn is_word(&self, word: &str) -> bool {
        self.word()
            .is_some_and(|own| own.eq_ignore_ascii_case(word))
    }
}

/// What kind of statement a line is.
#[derive(Clone, Copy, PartialEq, Eq)]
#[cfg_attr(test, derive(Debug))]
pub(super) enum Kind {
    ScriptName,
    /// A variable is declared. The bytes have no statement for it.
    Variable,
    Begin,
    End,
    Set,
    If,
    ElseIf,
    Else,
    EndIf,
    Return,
    /// Anything else that begins with a word.
    Call,
    /// `x = 1` and its like, the short form of `Let` (`xnvse-loops-and-language.md`, C17).
    Store,
    /// It begins with a sign or a number, and no statement does.
    Unknown,
}

/// A line without the word that says its kind. A nameless function that goes over several lines is one line.
pub(super) struct Line<'t> {
    pub kind: Kind,
    pub bits: Vec<Bit<'t>>,
}

/// The text of a script.
pub(super) struct Text<'t> {
    pub lines: Vec<Line<'t>>,
    /// The names of the variables that it declares, in lower case.
    pub variables: BTreeSet<String>,
    /// It is of the second language of the extender, whose statements are not told apart here.
    pub second_language: bool,
}

impl<'t> Text<'t> {
    pub fn read(text: &'t str) -> Self {
        let second_language = is_of_the_second_language(text);
        let mut read = Self {
            lines: Vec::new(),
            variables: BTreeSet::new(),
            second_language,
        };
        // So many nameless functions are open.
        let mut open = 0_usize;
        for bits in lines_of(text, second_language) {
            read.declare(&bits);
            let inside = open > 0;
            for (at, bit) in bits.iter().enumerate() {
                if bit.is_word("begin") && (at > 0 || inside) {
                    open += 1;
                } else if at == 0 && bit.is_word("end") {
                    open = open.saturating_sub(1);
                }
            }
            match read.lines.last_mut() {
                Some(line) if inside => line.bits.extend(bits),
                _ => read.lines.push(line_of(bits)),
            }
        }
        read
    }

    /// Notes the variables that are declared anywhere in a line.
    fn declare(&mut self, bits: &[Bit<'t>]) {
        let mut a_name = false;
        for bit in bits {
            match bit.word() {
                Some(word) if a_name => {
                    self.variables.insert(word.to_ascii_lowercase());
                    a_name = false;
                }
                Some(word) => a_name = is_one_of(TYPES, word),
                None => a_name = false,
            }
        }
    }

    /// The words at which a function can be called, wherever they stand in these pieces. Which of them are functions, only a
    /// list of functions can say.
    pub fn callable(&self, bits: &[Bit<'t>]) -> Vec<&'t str> {
        let sign = |at: Option<usize>, sign| {
            at.and_then(|at| bits.get(at))
                .is_some_and(|bit| bit.is_sign(sign))
        };
        let mut words = Vec::new();
        for (at, bit) in bits.iter().enumerate() {
            let Some(word) = bit.word() else { continue };
            let before = at.checked_sub(1);
            let is_variable =
                !sign(before, ".") && self.variables.contains(&word.to_ascii_lowercase());
            // In the second language the arguments of a call stand in brackets, also when there are none.
            let is_called = !self.second_language || sign(Some(at + 1), "(");
            if !is_variable && !sign(before, "->") && is_called {
                words.push(word);
            }
        }
        words
    }
}

fn is_one_of(words: &[&str], word: &str) -> bool {
    words.iter().any(|one| one.eq_ignore_ascii_case(word))
}

/// The word `name`, a name and a semicolon: `xnvse-loops-and-language.md`, C20.
fn is_of_the_second_language(text: &str) -> bool {
    let mut words = text.trim_start().splitn(2, char::is_whitespace);
    let is_name = words
        .next()
        .is_some_and(|word| word.eq_ignore_ascii_case("name"));
    let Some(rest) = words.next().filter(|_| is_name) else {
        return false;
    };
    let rest = rest.trim_start();
    let after = rest.trim_start_matches(is_of_a_word);
    after.len() < rest.len() && after.trim_start().starts_with(';')
}

fn is_of_a_word(one: char) -> bool {
    one.is_ascii_alphanumeric() || one == '_'
}

/// The pieces of every line that has any. Comments are left out.
fn lines_of(text: &str, second_language: bool) -> Vec<Vec<Bit<'_>>> {
    let comment = if second_language { "//" } else { ";" };
    let mut lines = Vec::new();
    let mut line = Vec::new();
    let mut rest = text;
    let mut touches = false;
    while let Some(first) = rest.chars().next() {
        let mut long = first.len_utf8();
        let mut piece = None;
        if first == '\n' {
            lines.push(std::mem::take(&mut line));
        }
        if first.is_whitespace() || first == '\0' {
        } else if rest.starts_with(comment) {
            long = rest.find('\n').unwrap_or(rest.len());
        } else if rest.starts_with("/*") {
            long = rest.find("*/").map_or(rest.len(), |end| end + 2);
            if rest[..long].contains('\n') {
                lines.push(std::mem::take(&mut line));
            }
        } else if first == '"' {
            let inside = &rest[1..];
            let end = inside.find(['"', '\n']).unwrap_or(inside.len());
            long = 1 + end + usize::from(inside[end..].starts_with('"'));
            piece = Some(Piece::Quoted(&inside[..end]));
        } else if let Some((number, its)) = number_at(rest) {
            long = its;
            piece = Some(Piece::Number(number));
        } else if is_of_a_word(first) {
            long = rest.find(|one| !is_of_a_word(one)).unwrap_or(rest.len());
            piece = Some(Piece::Word(&rest[..long]));
        } else {
            let sign = SIGNS.iter().find(|sign| rest.starts_with(**sign));
            long = sign.map_or(long, |sign| sign.len());
            piece = Some(Piece::Sign(sign.unwrap_or(&"?")));
        }
        line.extend(piece.map(|piece| Bit { piece, touches }));
        touches = piece.is_some();
        rest = &rest[long..];
    }
    lines.push(line);
    lines.retain(|line| !line.is_empty());
    lines
}

/// A number and its length: digits with at most one dot, and no letter after them.
fn number_at(text: &str) -> Option<(f64, usize)> {
    let digits = |text: &str| text.bytes().take_while(u8::is_ascii_digit).count();
    let mut long = digits(text);
    if text[long..].starts_with('.') {
        let behind = digits(&text[long + 1..]);
        if long + behind > 0 {
            long += 1 + behind;
        }
    }
    let ends = !text[long..].starts_with(is_of_a_word);
    let number = text[..long].parse().ok().filter(|_| ends)?;
    Some((number, long))
}

fn line_of(mut bits: Vec<Bit<'_>>) -> Line<'_> {
    // A dot with nothing before it is left out, and the call has no reference: `[observed]`, 16 scripts of the two games.
    if matches!(&*bits, [dot, word, ..] if dot.is_sign(".") && word.word().is_some()) {
        bits.remove(0);
    }
    let kind = kind_of(&bits);
    if !matches!(kind, Kind::Call | Kind::Store | Kind::Unknown) {
        bits.remove(0);
    }
    Line { kind, bits }
}

fn kind_of(bits: &[Bit<'_>]) -> Kind {
    let Some(first) = bits.first().and_then(Bit::word) else {
        return Kind::Unknown;
    };
    let stores = |bit: &Bit<'_>| STORES.iter().any(|sign| bit.is_sign(sign));
    match first.to_ascii_lowercase().as_str() {
        "scn" | "scriptname" => Kind::ScriptName,
        "begin" => Kind::Begin,
        "end" => Kind::End,
        "set" => Kind::Set,
        "if" => Kind::If,
        "elseif" => Kind::ElseIf,
        "else" => Kind::Else,
        "endif" => Kind::EndIf,
        "return" => Kind::Return,
        word if is_one_of(TYPES, word) => {
            if bits.iter().any(stores) {
                Kind::Store
            } else {
                Kind::Variable
            }
        }
        _ if bits.get(target_ends(bits)).is_some_and(stores) => Kind::Store,
        _ => Kind::Call,
    }
}

/// Where a variable, with what stands in brackets, behind a dot or behind an arrow, ends at the beginning of a line.
fn target_ends(bits: &[Bit<'_>]) -> usize {
    let mut at = 1;
    let mut open = 0_usize;
    while let Some(bit) = bits.get(at) {
        if bit.is_sign("[") {
            open += 1;
        } else if bit.is_sign("]") {
            open = open.saturating_sub(1);
        } else if bit.is_sign(".") || bit.is_sign("->") {
            at += 1;
        } else if open == 0 {
            break;
        }
        at += 1;
    }
    at
}
