// SPDX-License-Identifier: GPL-3.0-only

//! Why a menu file is refused, and what was found on the way in one that is not.

use std::fmt;

/// A file that is refused, with the line.
///
/// `Display` says it to the person who can mend the file, and names the file and the element. `Debug`, here and in the
/// other types of this crate, holds nothing that a file says, so that no text of a game gets into a log.
#[derive(Clone, PartialEq, Eq)]
pub struct MenuProblem {
    /// The file, by the name under which it was opened.
    pub file: String,
    /// The line, counted from 1; 0 when it is about the whole file.
    pub line: u32,
    /// What is wrong.
    pub why: Why,
}

impl std::error::Error for MenuProblem {}

impl fmt::Display for MenuProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", Short(&self.file))?;
        if self.line > 0 {
            write!(f, ", line {}", self.line)?;
        }
        write!(f, ": {}", self.why)
    }
}

impl fmt::Debug for MenuProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (file, line, why) = (Length(&self.file), self.line, &self.why);
        write!(f, "MenuProblem(file {file:?}, line {line}: {why:?})")
    }
}

/// What makes a file one that is not read.
#[derive(Clone, PartialEq, Eq)]
pub enum Why {
    /// The file has more bytes than one may have.
    TooLarge {
        /// How many it has.
        bytes: usize,
        /// How many it may have.
        most: usize,
    },
    /// The files of the menu have more bytes together than they may have.
    TooLargeTogether {
        /// How many they may have.
        most: usize,
    },
    /// There are more elements than a menu may have.
    TooManyElements {
        /// How many it may have.
        most: usize,
    },
    /// Elements lie deeper in each other than they may.
    TooDeep {
        /// How deep they may lie.
        most: usize,
    },
    /// The file ends before an element is closed.
    NotClosed {
        /// The element.
        name: String,
    },
    /// A tag, a comment or a block of plain text has no end.
    NoEnd,
    /// The value of an attribute has no second quotation mark.
    NoQuote,
    /// No element at the top is a menu.
    NoMenu,
    /// A file that a menu puts in is not there.
    Missing,
    /// A file that a menu puts in is one of those that it stands in itself.
    Circle,
    /// The menu puts in more files than it may.
    TooManyFiles {
        /// How many it may put in.
        most: usize,
    },
    /// Files lie deeper in each other than they may.
    TooNested {
        /// How deep they may lie.
        most: usize,
    },
}

impl Why {
    /// Every kind by a fixed word, in the order in which [`kind`](Self::kind) can give them.
    pub const KINDS: &'static [&'static str] = &[
        "too large",
        "too many elements",
        "too deep",
        "not closed",
        "no end",
        "no quotation mark",
        "no menu",
        "missing",
        "circle of files",
        "too many files",
    ];

    /// The kind as a fixed word, without anything from the file.
    #[must_use]
    pub fn kind(&self) -> &'static str {
        Self::KINDS[match self {
            Self::TooLarge { .. } | Self::TooLargeTogether { .. } => 0,
            Self::TooManyElements { .. } => 1,
            Self::TooDeep { .. } => 2,
            Self::NotClosed { .. } => 3,
            Self::NoEnd => 4,
            Self::NoQuote => 5,
            Self::NoMenu => 6,
            Self::Missing => 7,
            Self::Circle => 8,
            Self::TooManyFiles { .. } | Self::TooNested { .. } => 9,
        }]
    }
}

impl fmt::Display for Why {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooLarge { bytes, most } => {
                write!(f, "the file has {bytes} bytes, and at most {most} are read")
            }
            Self::TooLargeTogether { most } => {
                write!(
                    f,
                    "the files of the menu have more than {most} bytes together"
                )
            }
            Self::TooManyElements { most } => {
                write!(f, "the menu has more than {most} elements")
            }
            Self::TooDeep { most } => write!(f, "more than {most} elements lie in each other"),
            Self::NotClosed { name } => {
                write!(f, "the element {} is not closed", Short(name))
            }
            Self::NoEnd => write!(f, "a tag, a comment or a block of text has no end"),
            Self::NoQuote => write!(f, "the value of an attribute has no second quotation mark"),
            Self::NoMenu => write!(f, "no element at the top is a menu"),
            Self::Missing => write!(f, "the file is not there"),
            Self::Circle => write!(f, "the file would put itself in"),
            Self::TooManyFiles { most } => {
                write!(f, "the menu puts in more than {most} files")
            }
            Self::TooNested { most } => write!(f, "more than {most} files lie in each other"),
        }
    }
}

impl fmt::Debug for Why {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotClosed { name } => {
                write!(f, "{}: {:?}", self.kind(), Length(name))
            }
            // The others say only numbers.
            _ => write!(f, "{self}"),
        }
    }
}

/// Something in a file that is wrong or unknown and that did not stop the reading.
#[derive(Clone, PartialEq, Eq)]
pub struct Note {
    /// The place of the file in [`MenuDoc::files`](crate::MenuDoc::files).
    pub file: usize,
    /// The line, counted from 1.
    pub line: u32,
    /// What was found.
    pub what: Fault,
}

impl fmt::Debug for Note {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self { file, line, what } = self;
        write!(f, "Note(file {file}, line {line}: {what:?})")
    }
}

/// What was found, and what became of it.
#[derive(Clone, PartialEq, Eq)]
pub enum Fault {
    /// A file that is put in was left out.
    LeftOut(Box<MenuProblem>),
    /// An element that puts a file in names none; it was left out.
    NoFileName,
    /// An element at the top beside the menu; it was left out.
    BesideMenu(String),
    /// An element in a trait or an operator that is no operator; it was left out.
    NoOperator(String),
    /// Text that stands directly in an object, or after an operator; it was left out.
    LooseText,
    /// An attribute that is given twice; the last one counts.
    TwiceGiven(String),
    /// An attribute without a value, or a value without quotation marks; it was read as far as it goes.
    BareAttribute(String),
    /// A mark that begins a tag or an entity and that does neither; it was read as text.
    BareMark,
    /// Two hyphens in the middle of a comment; the comment was passed over.
    HyphensInComment,
    /// The tag of an element lacks its last mark, and the element is closed right after it; it was read as an empty one.
    NoLastMark(String),
    /// A trait is closed by its first tag once more, without the slash; it was read as closed (C67).
    NoSlash(String),
    /// An element is closed under another name; the innermost one of its sort was closed (C67).
    OtherName(String),
    /// A trait or an operator has no closing tag; it was read up to where something begins that cannot stand in it, or to the
    /// end of what is around it.
    NotClosed(String),
    /// A closing tag has nothing to close; it was passed over (C67).
    NothingToClose(String),
}

impl Fault {
    /// Every kind by a fixed word, in the order in which [`kind`](Self::kind) can give them.
    pub const KINDS: &'static [&'static str] = &[
        "file left out",
        "no file name",
        "beside the menu",
        "no operator",
        "loose text",
        "attribute twice",
        "bare attribute",
        "bare mark",
        "hyphens in comment",
        "no last mark",
        "no slash",
        "other name",
        "not closed",
        "nothing to close",
    ];

    /// The kind as a fixed word, without anything from the file.
    #[must_use]
    pub fn kind(&self) -> &'static str {
        Self::KINDS[match self {
            Self::LeftOut(_) => 0,
            Self::NoFileName => 1,
            Self::BesideMenu(_) => 2,
            Self::NoOperator(_) => 3,
            Self::LooseText => 4,
            Self::TwiceGiven(_) => 5,
            Self::BareAttribute(_) => 6,
            Self::BareMark => 7,
            Self::HyphensInComment => 8,
            Self::NoLastMark(_) => 9,
            Self::NoSlash(_) => 10,
            Self::OtherName(_) => 11,
            Self::NotClosed(_) => 12,
            Self::NothingToClose(_) => 13,
        }]
    }

    /// Whether a strict reader of XML refuses a file for it.
    #[must_use]
    pub fn is_against_xml(&self) -> bool {
        matches!(
            self,
            Self::BesideMenu(_)
                | Self::TwiceGiven(_)
                | Self::BareAttribute(_)
                | Self::BareMark
                | Self::HyphensInComment
                | Self::NoLastMark(_)
                | Self::NoSlash(_)
                | Self::OtherName(_)
                | Self::NotClosed(_)
                | Self::NothingToClose(_)
        )
    }
}

impl fmt::Display for Fault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::LeftOut(problem) => write!(f, "a file was left out: {problem}"),
            Self::NoFileName => write!(f, "an element that puts a file in names none"),
            Self::BesideMenu(name) => {
                write!(
                    f,
                    "the element {} stands beside the menu and was left out",
                    Short(name)
                )
            }
            Self::NoOperator(name) => {
                write!(
                    f,
                    "the element {} is no operator and was left out",
                    Short(name)
                )
            }
            Self::LooseText => write!(f, "a text that belongs to nothing was left out"),
            Self::TwiceGiven(name) => {
                write!(
                    f,
                    "the attribute {} is given twice, and the last one counts",
                    Short(name)
                )
            }
            Self::BareAttribute(name) => {
                write!(
                    f,
                    "the attribute {} has no value in quotation marks",
                    Short(name)
                )
            }
            Self::BareMark => write!(f, "a mark of the format stands in a text"),
            Self::HyphensInComment => write!(f, "a comment has two hyphens in its middle"),
            Self::NoLastMark(name) => {
                write!(f, "the tag {} lacks its last mark", Short(name))
            }
            Self::NoSlash(name) => {
                write!(f, "the tag that closes {} lacks its slash", Short(name))
            }
            Self::OtherName(name) => {
                write!(f, "an element is closed under the name {}", Short(name))
            }
            Self::NotClosed(name) => {
                write!(f, "the element {} is not closed", Short(name))
            }
            Self::NothingToClose(name) => {
                write!(f, "the closing tag {} has nothing to close", Short(name))
            }
        }
    }
}

impl fmt::Debug for Fault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::LeftOut(problem) => write!(f, "file left out: {problem:?}"),
            Self::BesideMenu(name)
            | Self::NoOperator(name)
            | Self::TwiceGiven(name)
            | Self::BareAttribute(name)
            | Self::NoLastMark(name)
            | Self::NoSlash(name)
            | Self::OtherName(name)
            | Self::NotClosed(name)
            | Self::NothingToClose(name) => write!(f, "{}: {:?}", self.kind(), Length(name)),
            Self::NoFileName | Self::LooseText | Self::BareMark | Self::HyphensInComment => {
                f.write_str(self.kind())
            }
        }
    }
}

/// How long a text from a file is, for a log, which must not hold the text itself.
pub(crate) struct Length<'a>(pub &'a str);

impl fmt::Debug for Length<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} bytes", self.0.len())
    }
}

/// A name from a file for a message: not too long, and without marks that move the cursor, begin a line or turn the
/// direction of the text round.
pub(crate) struct Short<'a>(pub &'a str);

impl fmt::Display for Short<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        const MOST: usize = 80;
        for (at, letter) in self.0.chars().enumerate() {
            if at == MOST {
                return write!(f, "...");
            }
            let moves = letter.is_control()
                || matches!(letter, '\u{200e}' | '\u{200f}' | '\u{2028}'..='\u{202e}' | '\u{2066}'..='\u{2069}');
            write!(f, "{}", if moves { ' ' } else { letter })?;
        }
        Ok(())
    }
}

/// The notes of one menu, at most as many as the limit says.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Notes {
    pub list: Vec<Note>,
    pub more: usize,
    pub most: usize,
}

impl Notes {
    pub fn add(&mut self, file: usize, line: u32, what: Fault) {
        if self.list.len() < self.most {
            self.list.push(Note { file, line, what });
        } else {
            self.more += 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Fault, MenuProblem, Note, Why};

    #[test]
    fn a_message_names_the_file_and_the_line_and_never_more_than_a_line_of_text() {
        let problem = MenuProblem {
            file: "menus/made\nup.xml".into(),
            line: 12,
            why: Why::NotClosed {
                name: "x".repeat(500),
            },
        };
        let text = problem.to_string();
        assert!(text.starts_with("menus/made up.xml, line 12: the element xxx"));
        assert!(text.len() < 160, "{text}");
        assert!(!text.contains('\n'));
        let whole = MenuProblem { line: 0, ..problem };
        assert!(
            whole
                .to_string()
                .starts_with("menus/made up.xml: the element")
        );
    }

    #[test]
    fn a_name_cannot_move_the_cursor_or_begin_a_line() {
        for mark in [
            '\n', '\r', '\u{1b}', '\u{9b}', '\u{2028}', '\u{202e}', '\u{2067}',
        ] {
            let problem = MenuProblem {
                file: format!("made{mark}up"),
                line: 0,
                why: Why::NoEnd,
            };
            assert!(problem.to_string().starts_with("made up: "), "{mark:?}");
        }
    }

    #[test]
    fn a_log_gets_nothing_that_a_file_says() {
        let secret = || "secret\nname".to_owned();
        let problem = |why| MenuProblem {
            file: secret(),
            line: 3,
            why,
        };
        for (why, is) in [
            (Why::NotClosed { name: secret() }, "not closed: 11 bytes"),
            (Why::Missing, "the file is not there"),
        ] {
            let is = format!("MenuProblem(file 11 bytes, line 3: {is})");
            assert_eq!(format!("{:?}", problem(why.clone())), is);
            let what = Fault::LeftOut(Box::new(problem(why)));
            let note = Note {
                file: 1,
                line: 4,
                what,
            };
            let is = format!("Note(file 1, line 4: file left out: {is})");
            assert_eq!(format!("{note:?}"), is);
        }
        for (fault, is) in [
            (Fault::BesideMenu(secret()), "beside the menu: 11 bytes"),
            (Fault::NoOperator(secret()), "no operator: 11 bytes"),
            (Fault::TwiceGiven(secret()), "attribute twice: 11 bytes"),
            (Fault::BareAttribute(secret()), "bare attribute: 11 bytes"),
            (Fault::NoLastMark(secret()), "no last mark: 11 bytes"),
            (Fault::NoSlash(secret()), "no slash: 11 bytes"),
            (Fault::OtherName(secret()), "other name: 11 bytes"),
            (Fault::NotClosed(secret()), "not closed: 11 bytes"),
            (
                Fault::NothingToClose(secret()),
                "nothing to close: 11 bytes",
            ),
            (Fault::BareMark, "bare mark"),
        ] {
            assert_eq!(format!("{fault:?}"), is);
        }
    }

    #[test]
    fn the_kind_of_a_fault_holds_nothing_of_the_file() {
        for (fault, kind) in [
            (Fault::NoFileName, "no file name"),
            (Fault::BesideMenu("secret".into()), "beside the menu"),
            (Fault::HyphensInComment, "hyphens in comment"),
        ] {
            assert_eq!(fault.kind(), kind);
        }
    }
}
