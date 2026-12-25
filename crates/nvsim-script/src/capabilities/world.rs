// SPDX-License-Identifier: GPL-3.0-only

//! The capability `world`: what is placed in the world.

use nvdata_resolve::FormId;

use crate::CallError;

/// Changes what is placed in the world, for a script.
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
}

/// Moves nothing and refuses nothing.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct NullWorld;

impl World for NullWorld {
    fn move_to(&mut self, _: FormId, _: [f32; 3]) -> Result<(), CallError> {
        Ok(())
    }
}

/// Keeps every move and refuses none.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct RecordingWorld {
    /// The moves, the oldest first.
    pub moves: Vec<(FormId, [f32; 3])>,
}

impl World for RecordingWorld {
    fn move_to(&mut self, reference: FormId, xyz: [f32; 3]) -> Result<(), CallError> {
        self.moves.push((reference, xyz));
        Ok(())
    }
}
