// SPDX-License-Identifier: GPL-3.0-only

//! Script text becomes a program: the plain language of the scripts of Fallout 3 and New Vegas.
//!
//! [`Compiler::compile`] gives the same [`Program`] that the decoder of `nvdata-script` gives for a compiled script,
//! so what runs or shows one takes the other. What a program does not hold stands beside it in [`Compiled`]: the name
//! of the script, its variables and its reference list.
//!
//! What the language accepts comes from public pages. The specs under `specs/script/` have the claims, and each rule
//! here names its claim. Where no page says what the original does, the script has a [`Problem`] with the words "not
//! known" ([`NotKnown`]), and in two cases a [`Note`] beside the program ([`Guess`]). The README has the list.
//!
//! The language of the script extender is not compiled yet. A script that uses it has one problem that says so.
//!
//! The crate reads nothing itself. The caller has the text, and tells through [`Forms`] and [`Numbers`] what the names
//! in it mean.

#![forbid(unsafe_code)]
#![allow(
    dead_code,
    reason = "the parts that use these words come with the next commits"
)]

mod blocks;
mod near;
mod outline;
mod problem;
pub mod words;

use nvdata_script::unit::ScriptKind;

pub use problem::{Guess, NotKnown, Note, Problem, What};

/// The longest script text, in bytes. The limit is ours: no page gives one for a script of a plugin. A file of the
/// script runner has at most 16,384 (jip-script-runner), so this leaves room.
pub const MAX_TEXT: usize = 1 << 20;

/// What kind of script a text is. The text does not say it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shape {
    /// A script with a name, variables and blocks, of this type.
    Script(ScriptKind),
    /// The lines of a result script, such as that of a quest stage: statements only.
    Result,
}
