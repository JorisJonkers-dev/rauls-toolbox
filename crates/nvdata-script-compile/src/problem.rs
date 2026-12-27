// SPDX-License-Identifier: GPL-3.0-only

//! What is wrong with a script, in words for the person who wrote it.

use std::fmt;

use nvdata_script::decode::MAX_NESTING;

use crate::MAX_TEXT;
use crate::words::{MAX_LINE, Place};

/// The most characters of a word that a problem repeats.
const SHOWN: usize = 40;

/// One mistake.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problem {
    /// Where it is.
    pub place: Place,
    /// The word it is about, cut when it is long. Empty at the end of a line.
    pub word: String,
    /// What is wrong.
    pub what: What,
    /// A name that is nearly the word.
    pub near: Option<String>,
}

impl Problem {
    pub(crate) fn new(place: Place, word: &str, what: What) -> Self {
        let mut shown: String = word.chars().take(SHOWN).collect();
        if shown.len() < word.len() {
            shown.push('…');
        }
        Self {
            place,
            word: shown,
            what,
            near: None,
        }
    }

    pub(crate) fn near(self, near: Option<String>) -> Self {
        Self { near, ..self }
    }
}

impl fmt::Display for Problem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "line {}", self.place.line)?;
        if !self.word.is_empty() {
            write!(f, ", `{}`", self.word)?;
        }
        write!(f, ": {}", self.what)?;
        match &self.near {
            Some(near) => write!(f, "; did you mean `{near}`?"),
            None => Ok(()),
        }
    }
}

impl std::error::Error for Problem {}

/// What is wrong.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum What {
    /// Something else has to stand here.
    Expected(&'static str),
    /// No page says what the original does with it.
    NotKnown(NotKnown),
    /// It belongs to the language of the script extender. A script with this problem has no other one.
    Extended,
    /// The text is longer than this crate takes.
    TextTooLong,
    /// The line is longer than the original takes.
    LineTooLong,
    /// Too many blocks or brackets inside each other.
    TooDeep,
    /// More than a program can count.
    TooMany(&'static str),
    /// A sign that the language does not have.
    UnknownSign,
    /// A text without its second quotation mark.
    OpenText,
    /// A script without its name.
    NoScriptName,
    /// The name of the script stands behind something else, or a second time.
    ScriptNameNotFirst,
    /// Two variables have one name. The line is the one of the first.
    VariableTwice(u32),
    /// A variable has the name of a form.
    VariableIsAForm,
    /// A variable is declared behind the first block, or inside one.
    VariableTooLate,
    /// A statement stands outside every block.
    OutsideBlocks,
    /// A word that only a script with blocks has.
    NotInAResultScript,
    /// A block inside another one.
    BlockInABlock,
    /// It is never closed; this word is missing.
    NotClosed(&'static str),
    /// It closes or continues something that is not open; this word is missing in front of it.
    NothingOpen(&'static str),
    /// `ElseIf` or `Else` behind the `Else` of the same `If`.
    BehindElse,
    /// No block type has the name.
    NoSuchBlock,
    /// The block type takes no parameter.
    NoParameter,
    /// This type of script cannot have the block type.
    NotInThisScript(&'static str),
    /// Nothing has the name.
    NoSuchName,
    /// No function has the name. The list of functions is not complete, so the function may exist all the same.
    NoSuchFunction,
    /// The word begins no statement, and no function has the name.
    NoSuchStatement,
    /// No function has the name, and no variable of the script of the form.
    NoSuchMember,
    /// The script, or the script of the form, has no such variable.
    NoSuchVariable,
    /// No form has the name.
    NoSuchForm,
    /// The word is none of its list, which has this name.
    NoSuchCode(String),
    /// The function is documented, and its row, which says what it takes, is not written yet.
    NoRow,
    /// Only a form or a `ref` variable can stand before a point.
    NotAReference,
    /// The function returns nothing that could be used.
    GivesNothing,
    /// A function as the parameter of another one.
    CallAsParameter,
    /// A parameter is missing.
    MissingParameter(String),
    /// A parameter is of another kind.
    WrongParameter {
        /// The parameter's name.
        name: String,
        /// What it has to be.
        expected: &'static str,
    },
    /// The function takes this many parameters and no more.
    TooManyParameters(usize),
    /// The number does not fit.
    NumberTooLarge,
}

impl fmt::Display for What {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Expected(what) => write!(f, "expected {what}"),
            Self::NotKnown(what) => write!(f, "not known: {}", what.text()),
            Self::Extended => f.write_str(
                "this belongs to the language of the script extender, which cannot be compiled yet",
            ),
            Self::TextTooLong => write!(f, "the script is longer than {MAX_TEXT} bytes"),
            Self::LineTooLong => write!(f, "the line is longer than {MAX_LINE} characters"),
            Self::TooDeep => write!(f, "more than {MAX_NESTING} inside each other"),
            Self::TooMany(what) => write!(f, "a script holds at most {} {what}", u16::MAX),
            Self::UnknownSign => f.write_str("the script language has no such sign"),
            Self::OpenText => f.write_str("the text has no quotation mark at its end"),
            Self::NoScriptName => {
                f.write_str("expected `ScriptName` and the name of the script before anything else")
            }
            Self::ScriptNameNotFirst => {
                f.write_str("the name of the script stands once, before anything else")
            }
            Self::VariableTwice(line) => {
                write!(f, "line {line} already declares a variable of this name")
            }
            Self::VariableIsAForm => {
                f.write_str("a form has this name, so a variable cannot have it")
            }
            Self::VariableTooLate => {
                f.write_str("variables are declared at the top of the script, before every block")
            }
            Self::OutsideBlocks => {
                f.write_str("a statement stands between `Begin` and `End`, and no block is open")
            }
            Self::NotInAResultScript => f.write_str("a result script has no name and no blocks"),
            Self::BlockInABlock => {
                f.write_str("a block cannot stand in another one: is an `End` missing before it?")
            }
            Self::NotClosed(word) => write!(f, "this has no `{word}`"),
            Self::NothingOpen(word) => write!(f, "there is no `{word}` that belongs to this"),
            Self::BehindElse => f.write_str("expected `EndIf`, because `Else` is the last part"),
            Self::NoSuchBlock => f.write_str("there is no such block type"),
            Self::NoParameter => f.write_str("this block type takes no parameter"),
            Self::NotInThisScript(kind) => write!(f, "{kind} cannot have this block type"),
            Self::NoSuchName => {
                f.write_str("no variable, no form and no function of the list has this name")
            }
            Self::NoSuchFunction => f.write_str("the list of functions has none with this name"),
            Self::NoSuchStatement => {
                f.write_str("no statement begins like this, and the list of functions has none with this name")
            }
            Self::NoSuchMember => f.write_str(
                "the list of functions has none with this name, and the script of the form has no such variable",
            ),
            Self::NoSuchVariable => f.write_str("there is no variable with this name"),
            Self::NoSuchForm => f.write_str("there is no form with this name"),
            Self::NoSuchCode(kind) => write!(f, "this is no word of the list `{kind}`"),
            Self::NoRow => f.write_str(
                "the function exists, and what it takes is not written in the catalogue yet",
            ),
            Self::NotAReference => {
                f.write_str("only a form or a `ref` variable can stand before a point")
            }
            Self::GivesNothing => f.write_str("the function returns no value"),
            Self::CallAsParameter => f.write_str(
                "a function cannot be a parameter: put its value in a variable first",
            ),
            Self::MissingParameter(name) => write!(f, "the parameter `{name}` is missing"),
            Self::WrongParameter { name, expected } => {
                write!(f, "the parameter `{name}` has to be {expected}")
            }
            Self::TooManyParameters(0) => f.write_str("the function takes no parameters"),
            Self::TooManyParameters(1) => f.write_str("the function takes one parameter"),
            Self::TooManyParameters(most) => {
                write!(f, "the function takes at most {most} parameters")
            }
            Self::NumberTooLarge => f.write_str("the number is too large"),
        }
    }
}

/// What no page says, so that the compiler does not guess. The answers have to come from an observation
/// (docs/research-method.md).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NotKnown {
    /// A minus sign in front of a variable, a call or a bracket.
    MinusInFront,
    /// A minus sign and a number behind a call that can take another number.
    MinusBehindACall,
    /// `a == b == c`.
    ComparisonOfAComparison,
    /// `5.`, and `5.5a`.
    NumberShape,
    /// A name with letters other than a to z, or that begins with a digit.
    NameShape,
    /// One name for a variable and a function, or for a function and a form.
    TwoMeanings,
    /// `rThing.variable`
    VariableOfARefVariable,
    /// The number of a function.
    NumberOfTheFunction,
    /// The number of a block type.
    NumberOfTheBlock,
    /// A parameter of a block type whose page is not saved, or whose page has none while another one shows it.
    ParameterOfTheBlock,
    /// A block without the parameter that its page shows.
    BlockWithoutItsParameter,
    /// A text without quotation marks.
    TextWithoutMarks,
    /// A word of a list, such as an actor value, between quotation marks.
    WordInMarks,
    /// The values behind a message.
    ValuesOfAMessage,
    /// A variable that a result script declares.
    VariableInAResultScript,
}

impl NotKnown {
    /// Every one.
    pub const ALL: [Self; 15] = [
        Self::MinusInFront,
        Self::MinusBehindACall,
        Self::ComparisonOfAComparison,
        Self::NumberShape,
        Self::NameShape,
        Self::TwoMeanings,
        Self::VariableOfARefVariable,
        Self::NumberOfTheFunction,
        Self::NumberOfTheBlock,
        Self::ParameterOfTheBlock,
        Self::BlockWithoutItsParameter,
        Self::TextWithoutMarks,
        Self::WordInMarks,
        Self::ValuesOfAMessage,
        Self::VariableInAResultScript,
    ];

    /// What is not known, and what to write instead where there is something.
    #[must_use]
    pub fn text(self) -> &'static str {
        match self {
            Self::MinusInFront => {
                "whether a minus sign can stand before anything but a number. Write `-1 *` before it"
            }
            Self::MinusBehindACall => {
                "whether this is a parameter below 0 or a subtraction. Put a comma before the parameter, or \
                 a space behind the minus sign"
            }
            Self::ComparisonOfAComparison => {
                "which of two comparisons in a row comes first. Put one of them in brackets"
            }
            Self::NumberShape => {
                "whether a number can end with anything but a digit. Write `5` and not `5.`"
            }
            Self::NameShape => {
                "whether a name can begin with a digit or have letters other than a to z"
            }
            Self::TwoMeanings => "which one is meant, because two things have this name",
            Self::VariableOfARefVariable => {
                "whether a variable of another script can be reached through a `ref` variable. \
                 Write the name of the form"
            }
            Self::NumberOfTheFunction => "the number that stands for this function in a program",
            Self::NumberOfTheBlock => "the number that stands for this block type in a program",
            Self::ParameterOfTheBlock => "whether this block type takes a parameter",
            Self::BlockWithoutItsParameter => {
                "whether this block type can stand without its parameter"
            }
            Self::TextWithoutMarks => {
                "whether a text can stand without quotation marks. Write it between two of them"
            }
            Self::WordInMarks => {
                "whether such a word can stand between quotation marks. Write it without them"
            }
            Self::ValuesOfAMessage => "how the values behind a message are written",
            Self::VariableInAResultScript => "whether a result script can declare a variable",
        }
    }
}

/// A place where the compiler took the reading that is most likely, and no page says that it is the right one. The
/// program is made all the same.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Note {
    /// The operator that shows the guess.
    pub place: Place,
    /// Which guess.
    pub guess: Guess,
}

impl fmt::Display for Note {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "line {}: {}", self.place.line, self.guess)
    }
}

/// What the compiler guesses. `[hypothesis]`, both: no page ranks the operators of the plain language
/// (language-expressions-and-calls, open questions).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Guess {
    /// Operators of one rank are worked out from left to right.
    LeftToRight,
    /// `&&` is worked out before `||`, as in the language of the script extender (xnvse-expressions C3).
    AndBeforeOr,
}

impl fmt::Display for Guess {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::LeftToRight => {
                "it is a guess that this is worked out from left to right; brackets make it certain"
            }
            Self::AndBeforeOr => {
                "it is a guess that `&&` is worked out before `||`; brackets make it certain"
            }
        })
    }
}

/// The problems of one script while it is read.
#[derive(Debug, Default)]
pub(crate) struct Found {
    problems: Vec<Problem>,
    extended: Option<Problem>,
}

impl Found {
    /// Keeps a problem. Of those about the extended language only the first in the text stays.
    pub fn add(&mut self, problem: Problem) {
        if problem.what != What::Extended {
            self.problems.push(problem);
        } else if self
            .extended
            .as_ref()
            .is_none_or(|first| problem.place < first.place)
        {
            self.extended = Some(problem);
        }
    }

    /// Whether there is none.
    pub fn is_empty(&self) -> bool {
        self.problems.is_empty() && self.extended.is_none()
    }

    /// The problems in the order of the text. For a script in the extended language that is one: every other would
    /// come from reading it as something it is not.
    pub fn finish(mut self) -> Vec<Problem> {
        if let Some(extended) = self.extended {
            return vec![extended];
        }
        self.problems.sort_by_key(|problem| problem.place);
        self.problems
    }
}

#[cfg(test)]
mod tests;
