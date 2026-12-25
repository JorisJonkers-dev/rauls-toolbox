// SPDX-License-Identifier: GPL-3.0-only

//! What a run needs from outside.

use nvdata_resolve::FormId;

use super::{Held, Why};
use crate::{CallError, FunctionTable, Value};

/// What a script reaches outside itself: variables, globals and functions.
///
/// It exists so that a run knows no store and no clock. A test gives it a few maps, and the system that runs the scripts
/// of a game gives it the state of the simulation. A variable is asked for by its number in the script that declares it.
pub trait Host {
    /// What a variable holds: of the script that runs, or of the script of another reference.
    ///
    /// # Errors
    ///
    /// Returns [`Why`] when there is no such variable.
    fn variable(&self, of: Option<FormId>, index: u32) -> Result<Held, Why>;

    /// Stores a value in a variable, which can change it: see [`rules::stored`](super::rules::stored).
    ///
    /// # Errors
    ///
    /// Returns [`Why`] when there is no such variable or it cannot hold the value. Nothing is changed then.
    fn set_variable(&mut self, of: Option<FormId>, index: u32, value: Held) -> Result<(), Why>;

    /// What a global holds.
    ///
    /// # Errors
    ///
    /// Returns [`Why::NoGlobal`] when the form is none.
    fn global(&self, global: FormId) -> Result<f32, Why>;

    /// Stores a number in a global, which can change it: see
    /// [`rules::stored_in_global`](super::rules::stored_in_global).
    ///
    /// # Errors
    ///
    /// Returns [`Why`] when the form is no global or cannot hold the number. Nothing is changed then.
    fn set_global(&mut self, global: FormId, number: f64) -> Result<(), Why>;

    /// Whether there is a form with this id.
    fn is_there(&self, form: FormId) -> bool;

    /// The functions that a script can call.
    fn functions(&self) -> &FunctionTable;

    /// Calls the function with this opcode on a reference, or on the one that the script runs on when it names none:
    /// `[documented]`, claim C15 of `specs/script/language-expressions-and-calls.md`.
    ///
    /// # Errors
    ///
    /// Like [`FunctionTable::call_opcode`].
    fn call(&mut self, on: Option<FormId>, opcode: u32, args: &[Value])
    -> Result<Value, CallError>;
}
