// SPDX-License-Identifier: GPL-3.0-only

//! [`NearLight`]: the system that keeps the light near the players up to date.

use std::collections::{BTreeMap, BTreeSet};

use nvdata_resolve::FormId;
use nvsim_core::{
    Access, Change, EventLog, EventSeq, Forms, SimSystem, Start, Store, StoreKey, Stores, SystemId,
    Tick,
};
use nvsim_world::forms::reference::{all, find};
use nvsim_world::stores::attended::{CENTRES, Near, SIDE};
use nvsim_world::stores::disabled::{DISABLED, Disabled, is_enabled};
use nvsim_world::stores::positions::POSITIONS;
use nvsim_world::stores::spaces::{SPACES, space_of};
use nvsim_world::stores::turns::{TURNS, turn_of};
use nvsim_world::{CellPlace, Position, Space, Turn};

use crate::LampMark;
use crate::forms::cell::LIKE_OUTSIDE;
use crate::forms::placed::OwnLight;
use crate::stores::lamps::{LAMPS, Lamps, RADII, is_lamp};
use crate::stores::near::{HANGING, HangingLamp, LitRoom, ROOMS, STRAYS, Stray};
use crate::stores::rooms::{CELLS, LINKS, Rooms, TEMPLATES};

/// Works out the light of every room in which a player is, and every lamp near a player.
///
/// It runs at the end of a tick, after everything that can move, switch or change a light, and looks only at what
/// changed in this tick. When somebody goes into another cell it looks at all lamps of the cells near a player.
#[derive(Debug)]
pub struct NearLight {
    /// The lamps of the plugins by the cell in which they hang first. Nothing in play changes it.
    first: BTreeMap<CellPlace, Vec<FormId>>,
}

impl NearLight {
    /// Its name.
    pub const ID: SystemId = SystemId("light.near");

    /// The system for a game with these forms.
    #[must_use]
    pub fn new(forms: Forms<'_>) -> Self {
        let mut first = BTreeMap::<_, Vec<_>>::new();
        for (id, _) in hung(forms) {
            if let Some(place) = first_place(forms, id) {
                first.entry(place).or_default().push(id);
            }
        }
        Self { first }
    }
}

impl<E> SimSystem<E> for NearLight {
    fn id(&self) -> SystemId {
        Self::ID
    }

    fn access(&self) -> Access {
        let access = Access::new().reads(CENTRES).reads(SIDE);
        let access = access.reads(POSITIONS).reads(SPACES).reads(TURNS);
        let access = Lamps::access(Rooms::access(access.reads(DISABLED)));
        access.writes(ROOMS).writes(HANGING).writes(STRAYS)
    }

    fn run(&self, change: &mut Change<'_, E>) {
        let Some(touched) = Touched::of(change) else {
            everything(change);
            return;
        };
        stray(change, &touched.moved);
        if touched.players {
            let near = near(change);
            let first = self.first.iter().filter(|(place, _)| near.has(**place));
            let lamps = first.flat_map(|(_, lamps)| lamps).copied();
            let strays = change.read(STRAYS).iter().map(|(id, _)| id);
            let hanging = hanging(change, lamps.chain(strays));
            replace(change, HANGING, &hanging);
        } else {
            let mut lamps = touched.references;
            if !touched.lamps.is_empty() {
                let hanging = change.read(HANGING).iter();
                let of_those = hanging.filter(|(_, hangs)| touched.lamps.contains(&hangs.lamp));
                lamps.extend(of_those.map(|(id, _)| id));
            }
            let now = hanging(change, lamps.iter().copied());
            for id in lamps {
                put(change, HANGING, id, now.get(&id).copied());
            }
        }
        if touched.players || touched.rooms {
            let rooms = lit(change);
            replace(change, ROOMS, &rooms);
        }
    }
}

/// What this tick has touched so far.
struct Touched {
    /// Whether a player went into another cell, came or left.
    players: bool,
    /// Whether anything of a room or a template was set.
    rooms: bool,
    /// The lamps of which something was set.
    lamps: BTreeSet<FormId>,
    /// The references that were moved, also into another space, that came or left.
    moved: BTreeSet<FormId>,
    /// These, and those that were turned or switched or that got a radius.
    references: BTreeSet<FormId>,
}

impl Touched {
    /// Nothing when a store does not know any more what this tick has changed.
    fn of<E>(change: &Change<'_, E>) -> Option<Self> {
        let since = Tick(change.tick().0.saturating_sub(1));
        let rooms = [
            ids(change.read(CELLS), since)?,
            ids(change.read(TEMPLATES), since)?,
            ids(change.read(LINKS), since)?,
        ];
        let players = [
            ids(change.read(CENTRES), since)?,
            ids(change.read(SIDE), since)?,
        ];
        let mut moved = ids(change.read(POSITIONS), since)?;
        moved.append(&mut ids(change.read(SPACES), since)?);
        let mut references = moved.clone();
        references.append(&mut ids(change.read(TURNS), since)?);
        references.append(&mut ids(change.read(DISABLED), since)?);
        references.append(&mut ids(change.read(RADII), since)?);
        Some(Self {
            players: players.iter().any(|ids| !ids.is_empty()),
            rooms: rooms.iter().any(|ids| !ids.is_empty()),
            lamps: ids(change.read(LAMPS), since)?,
            moved,
            references,
        })
    }
}

/// What changed in a store after this tick.
fn ids<T>(store: &Store<T>, since: Tick) -> Option<BTreeSet<FormId>> {
    let changes = store.changed_since(since);
    let lists = [changes.added, changes.changed, changes.removed];
    (!changes.full).then(|| lists.into_iter().flatten().collect())
}

/// Works out all of it from nothing but the other stores. A load does it, because a save holds none of it.
///
/// # Panics
///
/// Panics when these stores were changed in a tick already.
pub(crate) fn begin(stores: &mut Stores) {
    let mut events = EventLog::<()>::new(1, EventSeq(0));
    let mut change = Change::new(stores, &mut events, Tick(0), Start::ORIGIN);
    everything(&mut change);
}

fn everything<E>(change: &mut Change<'_, E>) {
    let lamps: BTreeSet<_> = hung(change.forms()).map(|(id, _)| id).collect();
    stray(change, &lamps);
    let hanging = hanging(change, lamps.into_iter());
    replace(change, HANGING, &hanging);
    let rooms = lit(change);
    replace(change, ROOMS, &rooms);
}

/// Every reference to a lamp, also one that was made in play, with the lamp.
fn hung(forms: Forms<'_>) -> impl Iterator<Item = (FormId, FormId)> {
    let references = all(forms).map(|(id, reference)| (id, reference.base));
    references.filter(move |(_, base)| is_lamp(forms, *base))
}

/// The cell in which a reference was put first.
fn first_place(forms: Forms<'_>, reference: FormId) -> Option<CellPlace> {
    let form = find(forms, reference)?;
    CellPlace::at(form.space?, form.position)
}

/// Marks the lamps among these that are not in their first cell. One that is not in the world is in no cell.
fn stray<E>(change: &mut Change<'_, E>, moved: &BTreeSet<FormId>) {
    for id in moved {
        let forms = change.forms();
        if !find(forms, *id).is_some_and(|reference| is_lamp(forms, reference.base)) {
            continue;
        }
        let (positions, spaces) = (change.read(POSITIONS), change.read(SPACES));
        let now = positions.get(*id).and_then(|position| {
            let space = space_of(forms, spaces, *id)?;
            CellPlace::at(space, *position)
        });
        let first = first_place(forms, *id).filter(|_| !id.is_run_time());
        let is_stray = now.is_some() && now != first;
        put(change, STRAYS, *id, is_stray.then_some(Stray));
    }
}

fn near<E>(change: &Change<'_, E>) -> Near {
    Near::of(change.read(CENTRES), change.read(SIDE))
}

/// Those of these references that are lamps near a player, as they are now.
fn hanging<E>(
    change: &Change<'_, E>,
    references: impl Iterator<Item = FormId>,
) -> BTreeMap<FormId, HangingLamp> {
    let look = Look {
        forms: change.forms(),
        lamps: Lamps::of(change),
        near: near(change),
        positions: change.read(POSITIONS),
        spaces: change.read(SPACES),
        turns: change.read(TURNS),
        disabled: change.read(DISABLED),
    };
    references
        .filter_map(|id| Some((id, look.at(id)?)))
        .collect()
}

/// Everything that says how a lamp hangs.
struct Look<'a> {
    forms: Forms<'a>,
    lamps: Lamps<'a>,
    near: Near,
    positions: &'a Store<Position>,
    spaces: &'a Store<Space>,
    turns: &'a Store<Turn>,
    disabled: &'a Store<Disabled>,
}

impl Look<'_> {
    fn at(&self, id: FormId) -> Option<HangingLamp> {
        let shines = self.lamps.hanging(id)?;
        let position = *self.positions.get(id)?;
        let space = space_of(self.forms, self.spaces, id)?;
        self.near.holds(space, position).then_some(())?;
        let starts_off = LampMark::OffAtStart.is_in(shines.marks);
        let own = self.forms.get::<OwnLight>(id);
        Some(HangingLamp {
            lamp: find(self.forms, id)?.base,
            shines,
            is_on: is_enabled(self.disabled, id) && !starts_off,
            glow: own.and_then(OwnLight::glow),
            space,
            position,
            turn: turn_of(self.forms, self.turns, id),
        })
    }
}

/// The light of every room in which a player is. One whose record is damaged is a room without a light.
fn lit<E>(change: &Change<'_, E>) -> BTreeMap<FormId, LitRoom> {
    let rooms = Rooms::of(change);
    let centres = change.read(CENTRES).iter();
    let cells = centres.filter_map(|(_, centre)| match centre {
        CellPlace::Room(cell) => Some(*cell),
        CellPlace::Grid(..) => None,
    });
    let lit = |cell| LitRoom {
        light: rooms.light(cell),
        is_like_outside: rooms
            .cell(cell)
            .is_some_and(|cell| cell.marks.has(LIKE_OUTSIDE)),
    };
    cells.map(|cell| (cell, lit(cell))).collect()
}

/// Makes a store hold these values and no other.
fn replace<T: Copy + PartialEq + 'static, E>(
    change: &mut Change<'_, E>,
    store: StoreKey<T>,
    values: &BTreeMap<FormId, T>,
) {
    let before = change.read(store).iter().map(|(id, _)| id);
    let gone: Vec<_> = before.filter(|id| !values.contains_key(id)).collect();
    for id in gone {
        change.write(store).remove(id);
    }
    for (id, value) in values {
        put(change, store, *id, Some(*value));
    }
}

/// Gives a form this value or none. What is as it should be is not touched, so nobody is told of it.
fn put<T: Copy + PartialEq + 'static, E>(
    change: &mut Change<'_, E>,
    store: StoreKey<T>,
    id: FormId,
    value: Option<T>,
) {
    if change.read(store).get(id).copied() == value {
        return;
    }
    match value {
        Some(value) => change.write(store).insert(id, value),
        None => change.write(store).remove(id),
    };
}

#[cfg(test)]
mod tests;
