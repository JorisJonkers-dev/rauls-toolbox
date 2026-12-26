// SPDX-License-Identifier: GPL-3.0-only

//! The capability `world`: what is placed in the world.

use std::collections::BTreeMap;

use nvdata_resolve::FormId;

use crate::CallError;

/// Asks and changes what is placed in the world, for a script.
///
/// It exists so that a script changes the world with the functions that a command uses, and with their checks (D13 of
/// `docs/design/README.md`): the domain of the world implements it, and nothing here can. So the bridge
/// comes from [`Around`](crate::Around).
pub trait World {
    /// Puts a reference at X, Y and Z.
    ///
    /// # Errors
    ///
    /// Returns [`CallError::Failed`] with the reason when the world refuses. Nothing is changed then.
    fn move_to(&mut self, reference: FormId, xyz: [f32; 3]) -> Result<(), CallError>;

    /// The way from one reference to another along X, Y and Z, in the units of the game. Nothing when one of them is not
    /// in the world, or when they are in two spaces, such as two inner cells.
    ///
    /// # Errors
    ///
    /// Returns [`CallError::Failed`] when this world cannot say where anything stands. So a script stops there, and does
    /// not take everything for far away.
    fn way(&self, _from: FormId, _to: FormId) -> Result<Option<[f64; 3]>, CallError> {
        let reason = "this world cannot say where anything stands";
        Err(CallError::Failed(reason.to_owned()))
    }

    /// Switches a reference on or off. Nothing happens to one for which an enable parent decides: `[documented]`, claim C28
    /// of `specs/script/showoff-misc.md`. That the script runs on then is a `[hypothesis]`.
    ///
    /// # Errors
    ///
    /// Returns [`CallError::Failed`] with the reason when the world refuses. Nothing is changed then.
    fn enable(&mut self, reference: FormId, on: bool) -> Result<(), CallError>;
}

/// Moves and switches nothing, and refuses nothing.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct NullWorld;

impl World for NullWorld {
    fn move_to(&mut self, _: FormId, _: [f32; 3]) -> Result<(), CallError> {
        Ok(())
    }

    fn enable(&mut self, _: FormId, _: bool) -> Result<(), CallError> {
        Ok(())
    }
}

/// Keeps every move and every switch and refuses none. A move changes no place.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct RecordingWorld {
    /// The moves, the oldest first.
    pub moves: Vec<(FormId, [f32; 3])>,
    /// What was switched on or off, the oldest first.
    pub switches: Vec<(FormId, bool)>,
    /// Where references stand, all in one space. A test fills it.
    pub places: BTreeMap<FormId, [f64; 3]>,
}

impl World for RecordingWorld {
    fn move_to(&mut self, reference: FormId, xyz: [f32; 3]) -> Result<(), CallError> {
        self.moves.push((reference, xyz));
        Ok(())
    }

    fn way(&self, from: FormId, to: FormId) -> Result<Option<[f64; 3]>, CallError> {
        let both = self.places.get(&from).zip(self.places.get(&to));
        Ok(both.map(|(from, to)| [0, 1, 2].map(|axis| to[axis] - from[axis])))
    }

    fn enable(&mut self, reference: FormId, on: bool) -> Result<(), CallError> {
        self.switches.push((reference, on));
        Ok(())
    }
}
