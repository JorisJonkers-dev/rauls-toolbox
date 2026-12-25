// SPDX-License-Identifier: GPL-3.0-only

//! The rules of the language, each in one place, so that a measurement changes one function.
//!
//! `values` is `specs/script/language-variables-and-values.md` here, `calls` is
//! `specs/script/language-expressions-and-calls.md` and `blocks` is `specs/script/language-script-types-and-blocks.md`.
//! A rule that no page settles says `[hypothesis]` and names the request that waits for a measurement.

use nvdata_resolve::FormId;
use nvdata_script::ir::Op;
use nvdata_script::unit::VarType;

use super::{Held, Why};

/// The code of the block type `GameMode` in a compiled script. `[hypothesis]`: no page that was read gives the codes.
/// `observation:script-block-codes` reads them from the data files of a player.
pub const GAME_MODE: u16 = 0;

/// From here on a number of this width has no fraction, and turning it into a whole number of 64 bits could fail.
const ALL_WHOLE: f64 = 9_007_199_254_740_992.0;

/// Whether a condition with this value holds: 0 does not, and neither does a variable that holds no form. Everything
/// else does, so a form does. `[documented]`: values C9 and C11, calls C5.
#[must_use]
pub fn is_true(held: Held) -> bool {
    held != Held::NOTHING
}

/// The whole number that is stored where a whole number is expected. It is rounded down: `[documented]`, values C6.
///
/// - A negative number is rounded away from zero, to the lower number. `[hypothesis]`: the page shows positive ones
///   only (`observation:script-arithmetic-edges`).
/// - The result is as wide as a double-precision number, so whole numbers up to 2 to the power 53 are exact.
///   `[documented]` in values C7, against calls C25, which speaks of 32 bits: `observation:script-int-variable-width`
///   settles it.
#[must_use]
#[allow(clippy::cast_possible_truncation, clippy::cast_precision_loss)]
pub fn whole(number: f64) -> f64 {
    if number.abs() >= ALL_WHOLE {
        return number;
    }
    // A cast cuts off towards zero on every machine. The rounding functions of the platform are not asked.
    let cut = number as i64 as f64;
    if cut > number { cut - 1.0 } else { cut }
}

/// The whole number that a function takes, and that the remainder is made of: rounded like [`whole`]. One that does not
/// fit 64 bits is refused, because every other number in its place would be wrong and nobody would see it.
///
/// # Errors
///
/// Returns [`Why::NotANumber`] for such a number.
#[allow(clippy::cast_possible_truncation, clippy::cast_precision_loss)]
pub fn integer(number: f64) -> Result<i64, Why> {
    let whole = whole(number);
    let fits = whole >= i64::MIN as f64 && whole < -(i64::MIN as f64);
    fits.then_some(whole as i64).ok_or(Why::NotANumber)
}

/// Whether two references, or two forms, are the same for the operators `==` and `!=`. `[documented]` that they compare
/// them (values C10). `[hypothesis]` that they do so exactly: `observation:script-reference-equality` asks whether two
/// high ids can look equal.
#[must_use]
pub fn same_form(left: FormId, right: FormId) -> bool {
    left == right
}

/// A number as the operators take it: in single precision. `[documented]` for the original by the page of a plugin that
/// changes it, claim C21 of `specs/script/jip-utility.md`. A number that is only stored keeps its full width.
#[allow(clippy::cast_possible_truncation)]
fn single(held: Held) -> Result<f32, Why> {
    held.as_number().map(|number| number as f32)
}

/// What an operator with two sides gives. The comparisons and the logical operators give 1 or 0: `[documented]`, calls
/// C9 and C10. Both sides were worked out before; that the right one is worked out when the left one decides already is a
/// `[hypothesis]` (`observation:script-arithmetic-edges`).
///
/// # Errors
///
/// Returns [`Why::NoNumber`] for a calculation with a form, and [`Why::NotANumber`] for a division by zero and for a
/// result that is too large.
pub fn operate(op: Op, left: Held, right: Held) -> Result<Held, Why> {
    let yes = |holds: bool| Ok(Held::Number(if holds { 1.0 } else { 0.0 }));
    match op {
        Op::Eq => return yes(equal(left, right)?),
        Op::Ne => return yes(!equal(left, right)?),
        Op::And => return yes(is_true(left) && is_true(right)),
        Op::Or => return yes(is_true(left) || is_true(right)),
        _ => {}
    }
    let (l, r) = (single(left)?, single(right)?);
    let result = match op {
        Op::Lt => return yes(l < r),
        Op::Le => return yes(l <= r),
        Op::Gt => return yes(l > r),
        Op::Ge => return yes(l >= r),
        Op::Add => l + r,
        Op::Sub => l - r,
        Op::Mul => l * r,
        // The fraction of a division of whole numbers stays until it is stored. `[hypothesis]`: no page says it, and
        // values C6 fits both (`observation:script-arithmetic-edges`).
        Op::Div => l / r,
        Op::Mod => return remainder(left, right),
        Op::Neg | Op::Eq | Op::Ne | Op::And | Op::Or => return Err(Why::Damaged),
    };
    Held::number(f64::from(result))
}

/// Whether two values are equal. A form equals no number: `[documented]` for 0, values C11, and a `[hypothesis]` for any
/// other number (`observation:script-arithmetic-edges`).
fn equal(left: Held, right: Held) -> Result<bool, Why> {
    Ok(match (left, right) {
        (Held::Form(left), Held::Form(right)) => same_form(left, right),
        // Equal numbers of single precision, as `single` says. Neither is a value that is not a number.
        #[allow(clippy::float_cmp)]
        (Held::Number(_), Held::Number(_)) => single(left)? == single(right)?,
        _ => false,
    })
}

/// The remainder of a division: `[documented]`, calls C8, and for whole numbers by claim C7 of
/// `specs/script/xnvse-math.md`, which says so of the same operator in the extender. Both sides are rounded like any
/// number where a whole one is expected, and the result has the sign of the left side: `[hypothesis]`,
/// `observation:script-arithmetic-edges`.
#[allow(clippy::cast_precision_loss)]
fn remainder(left: Held, right: Held) -> Result<Held, Why> {
    let part = |held: Held| held.as_number().and_then(integer);
    let rest = part(left)?.checked_rem(part(right)?);
    Held::number(rest.ok_or(Why::NotANumber)? as f64)
}

/// The same number with the other sign.
///
/// # Errors
///
/// Returns [`Why::NoNumber`] for a form.
pub fn negate(held: Held) -> Result<Held, Why> {
    held.as_number().and_then(|number| Held::number(-number))
}

/// What a variable of this type holds after this value was stored in it. A whole number is rounded down (values C6). A
/// float and a reference have one type in the record, `[observed]` in values C19, so such a variable takes both. That a
/// form does not go into an int is a `[hypothesis]` (`observation:script-arithmetic-edges`).
///
/// A float variable keeps the full width. `[hypothesis]`: values C7 says so of an int only
/// (`observation:script-int-variable-width`).
///
/// # Errors
///
/// Returns [`Why::NoNumber`] for a form in an int, and [`Why::OfTheExtender`] for a type that only the extender has.
pub fn stored(ty: VarType, held: Held) -> Result<Held, Why> {
    match ty {
        VarType::Integer => held.as_number().and_then(|n| Held::number(whole(n))),
        VarType::FloatOrRef | VarType::RefVar => Ok(held),
        VarType::StringVar | VarType::ArrayVar | VarType::Other(_) => Err(Why::OfTheExtender),
    }
}

/// What a global holds after this number was stored in it: a number of single precision, whatever its type is.
/// `[documented]`: values C16. One whose type is short or long is rounded down like an int: `[hypothesis]`, because the
/// same claim does not say of which type the globals are that have a fraction (`observation:script-arithmetic-edges`).
///
/// # Errors
///
/// Returns [`Why::NotANumber`] when the number is too large.
#[allow(clippy::cast_possible_truncation)]
pub fn stored_in_global(is_whole: bool, number: f64) -> Result<f32, Why> {
    let number = if is_whole { whole(number) } else { number };
    let narrow = number as f32 + 0.0;
    narrow.is_finite().then_some(narrow).ok_or(Why::NotANumber)
}
