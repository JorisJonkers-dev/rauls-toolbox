// SPDX-License-Identifier: GPL-3.0-only

//! Which functions scripts call, and by which number a compiled script calls each.
//!
//! No page states these numbers. A plugin keeps the text of a script beside its compiled bytes, so the name at a place of
//! the text and the number at the same place of the bytes belong together, when the text says what the bytes say. That is
//! compared for the whole script, statement by statement, and a script whose text differs anywhere pairs nothing. A wrong
//! pair is worse than none, so a name with two numbers is told and not paired either.
//!
//! [`Calls`] holds what one mod calls. [`Tally`] joins the mods, pairs the names with the numbers and gives a [`Count`],
//! which has names of functions and numbers and nothing else of a script. Nothing here reads a file.

mod calls;
mod count;
mod fit;
mod known;
mod page;
mod words;

#[cfg(test)]
mod tests;

pub use calls::{Calls, Script, Scripts};
pub use count::{Called, Count, Doubt, Tally, Unnamed, Unpaired, Uses};
pub use fit::Misfit;
pub use known::{Game, Known, KnownFunction};
