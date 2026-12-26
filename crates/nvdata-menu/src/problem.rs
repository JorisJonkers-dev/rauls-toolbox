// SPDX-License-Identifier: GPL-3.0-only

//! Why a menu file is refused, and what was found on the way in one that is not.

use std::fmt;

/// A file that is refused, with the line.
#[derive(Debug, Clone, PartialEq, Eq)]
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

/// What makes a file one that is not read.
#[derive(Debug, Clone, PartialEq, Eq)]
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
    /// An element is closed while another one is open.
    Crossed {
        /// The element that is closed.
        closed: String,
        /// The one that is open.
        open: String,
        /// The line in which that one begins.
        line: u32,
    },
    /// An element is closed that was never opened.
    NeverOpened {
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
        "crossed",
        "never opened",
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
            Self::Crossed { .. } => 4,
            Self::NeverOpened { .. } => 5,
            Self::NoEnd => 6,
            Self::NoQuote => 7,
            Self::NoMenu => 8,
            Self::Missing => 9,
            Self::Circle => 10,
            Self::TooManyFiles { .. } | Self::TooNested { .. } => 11,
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
            Self::Crossed { closed, open, line } => write!(
                f,
                "the element {} is closed while {} from line {line} is still open",
                Short(closed),
                Short(open)
            ),
            Self::NeverOpened { name } => {
                write!(
                    f,
                    "the element {} is closed and was never opened",
                    Short(name)
                )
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

/// Something in a file that is wrong or unknown and that did not stop the reading.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Note {
    /// The place of the file in [`MenuDoc::files`](crate::MenuDoc::files).
    pub file: usize,
    /// The line, counted from 1.
    pub line: u32,
    /// What was found.
    pub what: Fault,
}

/// What was found, and what became of it.
#[derive(Debug, Clone, PartialEq, Eq)]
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
        }
    }
}

/// A name from a file for a message: not too long and without marks that move the cursor.
struct Short<'a>(&'a str);

impl fmt::Display for Short<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        const MOST: usize = 80;
        for (at, letter) in self.0.chars().enumerate() {
            if at == MOST {
                return write!(f, "...");
            }
            write!(f, "{}", if letter.is_control() { ' ' } else { letter })?;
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
    use super::{Fault, MenuProblem, Why};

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
