// SPDX-License-Identifier: GPL-3.0-only

//! Why a script cannot go on.

use std::fmt;

use nvdata_resolve::FormId;

use crate::CallError;

/// Why a script stopped before its end. What it did before that stays done.
///
/// The original says nothing when a script stops: `[documented]` for a call on a variable that holds no reference,
/// claim C12 of `specs/script/language-variables-and-values.md`. Here the event log says it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Why {
    /// The run took as many steps as one may.
    TooManySteps(u32),
    /// Blocks stand in each other, or values wait in an expression, deeper than this.
    TooDeep(usize),
    /// The bytes of the script say nothing here that anybody knows.
    Damaged,
    /// The record has no program at all, for this reason.
    NoProgram(NoProgram),
    /// The list of references of the script has no entry with this number.
    NoEntry(u16),
    /// An entry of that list names a form that no plugin has, or whose plugin is not there.
    NoForm(Option<FormId>),
    /// The script of this reference, or the one that runs, has no variable with this number.
    NoVariable {
        /// The other reference, when it is not a variable of the script that runs.
        of: Option<FormId>,
        /// The number.
        index: u32,
    },
    /// This form has no script whose variables could be asked for.
    NoScript(FormId),
    /// This form is no global.
    NoGlobal(FormId),
    /// A variable that should hold a reference holds nothing.
    HoldsNothing,
    /// A form is needed, and this is a number.
    NotAForm,
    /// A number is needed, and this is a form.
    NoNumber(FormId),
    /// A calculation gave no number, such as a division by zero, or one that is too large.
    NotANumber,
    /// The variable is of a kind that only the script extender knows.
    OfTheExtender,
    /// The call of a function failed.
    Call(CallError),
    /// A function gives nothing that an expression can go on with.
    NoResult(String),
}

/// Why a record has no program.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoProgram {
    /// It has no compiled bytes.
    NotCompiled,
    /// It has more of them than anybody reads.
    TooLong(usize),
}

impl From<CallError> for Why {
    fn from(error: CallError) -> Self {
        Self::Call(error)
    }
}

impl fmt::Display for Why {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooManySteps(most) => write!(f, "it took more than {most} steps"),
            Self::TooDeep(most) => write!(f, "it is nested more than {most} deep"),
            Self::Damaged => f.write_str("its bytes cannot be read here"),
            Self::NoProgram(NoProgram::NotCompiled) => f.write_str("it was never compiled"),
            Self::NoProgram(NoProgram::TooLong(bytes)) => {
                write!(f, "it has {bytes} bytes, which is too long for a script")
            }
            Self::NoEntry(entry) => write!(f, "it has no reference with the number {entry}"),
            Self::NoForm(Some(form)) => write!(f, "there is no form {form}"),
            Self::NoForm(None) => f.write_str("it names a form of a plugin that is not there"),
            Self::NoVariable { of: None, index } => {
                write!(f, "it has no variable with the number {index}")
            }
            Self::NoVariable {
                of: Some(form),
                index,
            } => write!(
                f,
                "the script of {form} has no variable with the number {index}"
            ),
            Self::NoScript(form) => write!(f, "{form} has no script with variables"),
            Self::NoGlobal(form) => write!(f, "{form} is no global"),
            Self::HoldsNothing => f.write_str("a variable that should hold a reference is empty"),
            Self::NotAForm => f.write_str("a number stands where a form is needed"),
            Self::NoNumber(form) => {
                write!(f, "the form {form} stands where a number is needed")
            }
            Self::NotANumber => f.write_str(
                "a calculation gave no number, such as a division by zero, or one that is too large",
            ),
            Self::OfTheExtender => {
                f.write_str("the variable is of a kind that only the script extender knows")
            }
            Self::Call(error) => error.fmt(f),
            Self::NoResult(function) => {
                write!(f, "`{function}` gives nothing that can be calculated with")
            }
        }
    }
}

impl std::error::Error for Why {}
