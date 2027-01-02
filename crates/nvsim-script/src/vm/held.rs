// SPDX-License-Identifier: GPL-3.0-only

//! What a variable of a script holds.

use std::fmt;

use nvdata_resolve::FormId;
use nvsim_core::{HashState, StateHash};

use super::Why;

/// What a variable holds, and what a part of an expression gives: a number, or a form.
///
/// A variable that holds no form holds the number 0, and every variable starts like that: `[documented]`, claims C4
/// and C11 of `specs/script/language-variables-and-values.md`. A form is never a number here, because an id is wider
/// than a number of a script is exact (ADR 0049).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Held {
    /// A finite number. Zero has no sign.
    Number(f64),
    /// A form: a reference, or what references stand for.
    Form(FormId),
}

impl Held {
    /// The number 0, no form, and what is not true.
    pub const NOTHING: Self = Self::Number(0.0);

    /// A number that came out of a calculation or from outside.
    ///
    /// # Errors
    ///
    /// Returns [`Why::NotANumber`] for an infinite one and for one that is not a number. What the original stores then
    /// is not known, so the script stops: `[hypothesis]`, `observation:script-arithmetic-edges`.
    pub fn number(number: f64) -> Result<Self, Why> {
        // The sum turns the zero with a sign into the other one, so that equal values have equal hashes.
        let finite = number.is_finite().then_some(Self::Number(number + 0.0));
        finite.ok_or(Why::NotANumber)
    }

    /// The number, when it is one.
    ///
    /// # Errors
    ///
    /// Returns [`Why::NoNumber`] for a form.
    pub const fn as_number(self) -> Result<f64, Why> {
        match self {
            Self::Number(number) => Ok(number),
            Self::Form(form) => Err(Why::NoNumber(form)),
        }
    }

    /// The form that a call or a variable is asked of.
    ///
    /// # Errors
    ///
    /// Returns [`Why::HoldsNothing`] for 0 and [`Why::NotAForm`] for another number.
    pub fn as_form(self) -> Result<FormId, Why> {
        match self {
            Self::Form(form) => Ok(form),
            Self::NOTHING => Err(Why::HoldsNothing),
            Self::Number(_) => Err(Why::NotAForm),
        }
    }
}

impl fmt::Display for Held {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Number(number) => number.fmt(f),
            Self::Form(form) => write!(f, "the form {form}"),
        }
    }
}

impl HashState for Held {
    fn hash_state(&self, hash: &mut StateHash) {
        match self {
            Self::Number(number) => {
                hash.put(&0_u8);
                hash.put(&number.to_bits());
            }
            Self::Form(form) => {
                hash.put(&1_u8);
                hash.put(form);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_zero_with_a_sign_is_stored_without_one() {
        // Zero has no sign: -0.0 and 0.0 compare equal, so they must also hash equal, and both are stored as 0.0.
        for zero in [0.0, -0.0] {
            let held = Held::number(zero).expect("zero is finite");
            assert_eq!(held, Held::Number(0.0));
            assert_eq!(
                held.as_number().expect("a number").to_bits(),
                0.0f64.to_bits(),
                "{zero:?}"
            );
        }
    }
}
