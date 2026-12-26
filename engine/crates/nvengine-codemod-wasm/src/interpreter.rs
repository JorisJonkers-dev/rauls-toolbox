// SPDX-License-Identifier: GPL-3.0-only

//! The interpreters that the engine brings for mods that are only text: which ones, and inside which
//! limits.

use std::fmt;
use std::sync::Arc;

use nvbase_digest::Sha256;
use nvengine_codemod::{Budget, RuntimeKind, Trap};

use crate::instance::Compiled;
use crate::program::CompileLimits;
use crate::state::{Held, State, why};

/// An interpreter that the engine brings for a language. A program is taken as one only when its
/// digest is that of one of these.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Interpreter {
    /// What it runs.
    pub runtime: RuntimeKind,
    /// The digest of its program.
    pub digest: Sha256,
    /// What it may take.
    pub limits: InterpreterLimits,
}

/// The interpreters of this engine. There is none yet, so no mod in a text language runs.
pub(crate) const INTERPRETERS: &[Interpreter] = &[];

/// What an interpreter may take.
///
/// These limits are its own because it is no stranger: it is one file that the engine knows. What
/// its mods may do stays what the host of the mods says.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InterpreterLimits {
    /// The most that is compiled.
    pub compile: CompileLimits,
    /// The memory that the interpreter takes for itself.
    pub memory_bytes: u64,
}

impl InterpreterLimits {
    /// The most that any of the languages needed that were tried: Luau, Python by `CPython` and by
    /// `RustPython`, and Ruby by mruby and by `CRuby`. An interpreter gets the numbers that it needs
    /// itself, and these are the largest ones that make sense.
    pub const LARGEST: Self = Self {
        compile: CompileLimits {
            bytes: 32 * 1024 * 1024,
            functions: 25_000,
            code_bytes: 16 * 1024 * 1024,
            work_at_once: 2_100_000_000,
            work: 7_500_000_000,
            data: 15_000,
            instances: 40,
        },
        memory_bytes: 32 * 1024 * 1024,
    };
}

/// The engine does not take a program as an interpreter. The words say why.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NotBrought(pub(crate) String);

impl fmt::Display for NotBrought {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "the interpreter was not taken: {}", self.0)
    }
}

impl std::error::Error for NotBrought {}

/// An interpreter that was compiled. There is one for all mods of its language.
pub struct Brought {
    pub known: Interpreter,
    pub compiled: Compiled,
}

impl Brought {
    /// Looks whether an instance can be made inside the memory that it has for itself.
    ///
    /// # Errors
    ///
    /// Returns why not.
    pub fn check(&self) -> Result<(), Trap> {
        let most = self.known.limits.memory_bytes;
        let budget = Budget {
            steps: 0,
            memory_bytes: most,
            commands: 0,
            calls: 0,
        };
        let state = State {
            numbers: Arc::default(),
            budget,
            held: Held { most, bytes: 0 },
        };
        let made = self.compiled.instantiate(state).map(drop);
        made.map_err(|error| why(&error, budget))
    }
}
