// SPDX-License-Identifier: GPL-3.0-only

//! What a screen shows of the values of a player.

use nvdata_resolve::FormId;
use nvsim_core::{Forms, PeerId, Projection, StoreKey};

use crate::stores::values::SHOWN;
use crate::{ActorValue, People};

/// The values of a player who is in the world, by the reference that is their body, at the end of a tick. A screen takes
/// the row whose `player` is its own. Only bodies of players have one, and only those that a plugin describes as a person.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct ValuesRow {
    /// The number of the player, as in the [`PersonRow`](crate::PersonRow) of the same body.
    pub player: PeerId,
    /// By the number of the value.
    numbers: Vec<Option<Stands>>,
}

/// Where a value stands. A screen that shows health as a bar draws `now` of `whole`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Stands {
    /// Now, with the damage. It is not cut to the limits of the value: [`ActorValue::cut`] does that.
    pub now: f32,
    /// Without the damage.
    pub whole: f32,
}

impl ValuesRow {
    /// Where this value stands, or nothing when nobody knows: see [`NoNumber`](crate::NoNumber).
    #[must_use]
    pub fn of(&self, value: ActorValue) -> Option<Stands> {
        self.numbers[usize::from(value.code())]
    }

    /// The row of this body, or nothing when it is no person with a record.
    pub(crate) fn made(people: People<'_>, body: FormId, player: PeerId) -> Option<Self> {
        people.base(body, ActorValue::HEALTH).ok()?;
        let stands = |value| {
            let now = people.now(body, value).ok()?;
            let whole = people.whole(body, value).ok()?;
            Some(Stands { now, whole })
        };
        let numbers = ActorValue::all().map(stands).collect();
        Some(Self { player, numbers })
    }
}

impl Projection for ValuesRow {
    type Value = Self;
    type Row = Self;
    const STORE: StoreKey<Self> = SHOWN;

    fn row(_: FormId, values: &Self, _: Forms<'_>) -> Self {
        values.clone()
    }
}
