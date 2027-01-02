// SPDX-License-Identifier: GPL-3.0-only

//! [`Around`]: what this domain asks of the others.

use nvdata_resolve::FormId;
use nvsim_conditions::{Condition, Doubt};
use nvsim_core::{Access, Change};

use crate::grounds::Spot;

/// Somebody who does what he does by himself.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Person {
    /// The reference that is his body.
    pub id: FormId,
    /// The record from which he is made, which has the list of his tasks.
    pub base: FormId,
    /// Where he is.
    pub spot: Spot,
    /// Where a plugin put him, or where he came into the world.
    pub home: Spot,
    /// Which way he looks when he has never wanted anything, in steps of which a whole turn has 65,536.
    pub look: u16,
}

/// A place on a piece of furniture for one person, as it stands in the world: claims C2 to C4 of
/// `specs/nif/furniture.md`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Mark {
    /// The number of its kind.
    pub kind: u8,
    /// Where somebody stands before he sits down there.
    pub spot: Spot,
    /// Which way he looks then, in steps of which a whole turn has 65,536.
    pub look: u16,
}

/// The people, their places, and what they know of the game.
///
/// This domain does not know which cells are attended, and no function of a condition. Whoever joins the domains answers for
/// that from their stores, and a test answers with a list. Every answer follows from the state alone.
pub trait Around<E>: Send + Sync {
    /// Adds the stores that the other functions read, and those that [`Around::through`] and [`Around::put`] write to.
    fn access(&self, access: Access) -> Access;

    /// Everybody in an attended cell whom no player plays, in the order of the ids. Whoever is not in the list stands still
    /// and goes on when he is in it again. Nothing when the whole world stands still in this tick, as in a conversation.
    fn people(&self, change: &Change<'_, E>) -> Option<Vec<Person>>;

    /// Where a reference is now, when it is in the world.
    fn spot(&self, change: &Change<'_, E>, reference: FormId) -> Option<Spot>;

    /// Whether a reference is switched on. One that is switched off stands where it stood and is not drawn: claim C28 of
    /// `specs/script/showoff-misc.md`. That nobody sits on it is claim C32 of `specs/actors/tasks-of-a-person.md`.
    fn is_on(&self, change: &Change<'_, E>, reference: FormId) -> bool;

    /// Whether these conditions hold for a person, who is their subject: `nvsim_conditions::judge` with whoever answers the
    /// functions.
    ///
    /// # Errors
    ///
    /// Returns a [`Doubt`] when nobody can say. The task is left out then.
    fn holds(
        &self,
        change: &Change<'_, E>,
        person: FormId,
        conditions: &[Condition],
    ) -> Result<bool, Doubt>;

    /// Puts a person behind the door that he stands at, and gives whether that is done. When it is not, he gives up and says
    /// so.
    fn through(&self, change: &mut Change<'_, E>, person: FormId, door: FormId, to: Spot) -> bool;

    /// The marks of a piece of furniture in the order of its model, where it stands now. None for one without a model or
    /// without marks. An answer follows from the files and the state.
    fn marks(&self, change: &Change<'_, E>, furniture: FormId) -> Vec<Mark>;

    /// Where somebody is and which way he looks when he begins the animation in the file `comes` at this mark and rests in
    /// the pose of the file `rests` after it. Nothing when the files do not bring anybody anywhere, or cannot be read.
    fn after(&self, mark: &Mark, comes: &str, rests: &str) -> Option<(Spot, u16)>;

    /// Puts a person there at once, turned this way, and gives whether that is done. What holds a body does not count.
    fn put(&self, change: &mut Change<'_, E>, person: FormId, to: Spot, look: u16) -> bool;
}
