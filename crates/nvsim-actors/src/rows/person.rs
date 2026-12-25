// SPDX-License-Identifier: GPL-3.0-only

//! What the picture gets of a person.

use nvdata_resolve::FormId;
use nvsim_core::{Forms, PeerId, Projection, StoreKey};
use nvsim_world::Position;

use crate::stores::persons::PERSONS;
use crate::{Look, Velocity};

/// A person in the world at the end of a tick, by the reference that is their body. The tick is in the delivery:
/// [`ProjectionDelta::tick`](nvsim_core::ProjectionDelta::tick). What the reference looks like is in its
/// [`ReferenceRow`](nvsim_world::rows::reference::ReferenceRow).
///
/// A picture that stands between two ticks shows what is up to one tick old. A person who comes into the world is `added`
/// and one who leaves it is `removed`, so nothing in the row says so.
///
/// It gets more fields later, such as how a person sits or aims. So another crate makes one with
/// [`PersonRow::standing`] and sets what is different.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct PersonRow {
    /// Where the middle of the feet is.
    pub position: Position,
    /// How the body is turned, and how far up the person looks.
    pub look: Look,
    /// How fast the body moves in the world, with everything that carries or pushes it. The README has the formula.
    pub velocity: Velocity,
    /// Whether the body stands on something. One that jumps or falls does not.
    pub on_ground: bool,
    /// What happened to the body so far.
    pub happened: Happened,
    /// The number of the player who plays this person, or nobody. Every machine of a session gives the same one.
    pub player: Option<PeerId>,
}

/// How often something happened to a body. The counters only grow, and after the last number comes 0.
///
/// A reader keeps the row that it saw last and asks [`Happened::since`] for what is new. So it misses nothing when it is
/// told of several ticks at a time. The first row that it sees of a person is nothing new, whatever the counters say:
/// they count from a moment that is another one on each machine.
///
/// What else happens in a moment, such as a use or a hit, becomes one more counter here, and is 0 until it happens.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct Happened {
    /// It left the ground because the person wanted to jump. One that only runs over an edge does not jump.
    pub jumps: u16,
    /// It stood on something again.
    pub landings: u16,
}

impl Happened {
    /// How often each thing happened after `before`, which is from an earlier row of the same person.
    ///
    /// The counters of a person who left the world and came back begin at 0 again. So a reader who is told that a row was
    /// `added` takes it as its new `before`, also when it knows the person. One who is told of the leaving and the coming in
    /// one delivery sees a counter that went back, and that is nothing new either.
    #[must_use]
    pub const fn since(self, before: Self) -> Self {
        Self {
            jumps: steps(before.jumps, self.jumps),
            landings: steps(before.landings, self.landings),
        }
    }
}

/// How far a counter went that comes to 0 after its last number. More than half of all numbers is a step back.
const fn steps(before: u16, now: u16) -> u16 {
    let steps = now.wrapping_sub(before);
    if steps > u16::MAX / 2 { 0 } else { steps }
}

impl PersonRow {
    /// Somebody whom nobody plays, who stands still on the ground and to whom nothing has happened.
    #[must_use]
    pub fn standing(position: Position, look: Look) -> Self {
        Self {
            position,
            look,
            velocity: Velocity::default(),
            on_ground: true,
            happened: Happened::default(),
            player: None,
        }
    }
}

impl Projection for PersonRow {
    type Value = Self;
    type Row = Self;
    const STORE: StoreKey<Self> = PERSONS;

    fn row(_: FormId, person: &Self, _: Forms<'_>) -> Self {
        *person
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nvsim_core::{
        Change, Grants, Guarded, Permission, Precision, Refusal, Schedule, SimWorld, Start, Stores,
        Tick,
    };

    /// A game without a command and without an event.
    #[derive(Debug, Clone)]
    enum Never {}

    impl Guarded for Never {
        fn permission(&self) -> Permission {
            match *self {}
        }
    }

    fn row(x: f32) -> PersonRow {
        PersonRow::standing(Position::new([x, 2.0, 3.0]).unwrap(), Look::level(7))
    }

    fn stores(persons: &[(FormId, PersonRow)]) -> Stores {
        let table = std::sync::Arc::default();
        let mut start = Start::new(&table);
        crate::stores::register(&mut start);
        let mut stores = start.finish().unwrap();
        let mut rows = stores.get_mut(PERSONS).at(Tick(0), &Start::ORIGIN);
        for (id, person) in persons {
            rows.insert(*id, *person);
        }
        stores
    }

    /// A world with rows that were written by hand, as the picture can be built with.
    #[test]
    fn a_reader_gets_the_row_of_every_person() {
        let persons = [1, 2].map(|local| (FormId::from_parts(0, local).unwrap(), row(1.0)));
        let apply =
            |_: &Never, _: &mut Change<'_, Never>| -> Result<Option<FormId>, Refusal> { Ok(None) };
        let systems = Schedule::default();
        let world = SimWorld::new(stores(&persons), systems, apply, Grants::new(), 4).unwrap();
        let (_, first) = world.subscribe::<PersonRow>();
        assert_eq!(first.added, persons);
    }

    #[test]
    fn a_reader_who_looks_away_misses_nothing_that_happened() {
        let seen = Happened {
            jumps: u16::MAX,
            landings: 4,
        };
        let now = Happened {
            jumps: 1,
            landings: 4,
        };
        let new = now.since(seen);
        assert_eq!((new.jumps, new.landings), (2, 0));
        assert_eq!(now.since(now), Happened::default());
        // The person left and came back in between.
        assert_eq!(Happened::default().since(now), Happened::default());
    }

    #[test]
    fn a_row_is_no_state() {
        let id = FormId::from_parts(0, 1).unwrap();
        let digest = |x| stores(&[(id, row(x))]).digest(Precision::Exact);
        assert_eq!(digest(1.0), digest(2.0));
    }
}
