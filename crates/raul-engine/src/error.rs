// SPDX-License-Identifier: GPL-3.0-only

use std::fmt;

use nvplay_contract::protocol::Verb;

/// Why an engine did not do what was asked. The reasons are those of the engine, in its words.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EngineError {
    /// The program could not be started, gave no answer in time, or Raul could not write the plan for it.
    DidNotRun(String),
    /// The engine does not do this yet.
    Lacks(Verb),
    /// There is no valid ownership record for the game.
    NotOwned(Vec<String>),
    /// The launch plan no longer matches what is on disk. A new plan may help.
    StalePlan(Vec<String>),
    /// The engine failed while doing it.
    Failed(Vec<String>),
    /// The engine and Raul do not understand each other: one of them is too old, or broken.
    Contract(String),
    /// The program ended without a word about why.
    Crashed(String),
}

impl fmt::Display for EngineError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (words, reasons) = match self {
            Self::DidNotRun(why) => return write!(f, "the engine did not run: {why}"),
            Self::Lacks(verb) => return write!(f, "this engine cannot do `{verb}` yet"),
            Self::Contract(why) => {
                return write!(
                    f,
                    "Raul and this engine do not understand each other: {why}"
                );
            }
            Self::Crashed(why) => return write!(f, "the engine crashed: {why}"),
            Self::NotOwned(reasons) => ("the engine found no proof that you own the game", reasons),
            Self::StalePlan(reasons) => ("the game changed since Raul prepared it", reasons),
            Self::Failed(reasons) => ("the engine failed", reasons),
        };
        f.write_str(words)?;
        if !reasons.is_empty() {
            write!(f, ": {}", reasons.join("; "))?;
        }
        Ok(())
    }
}

impl std::error::Error for EngineError {}
