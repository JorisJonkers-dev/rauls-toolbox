// SPDX-License-Identifier: GPL-3.0-only

//! [`Attend`]: the system that finds the cells near the players, and [`Around`]: what it asks of the other domains.

use std::collections::BTreeMap;

use nvdata_resolve::FormId;
use nvsim_core::{Access, Change, Forms, SimSystem, StoreKey, SystemId};

use crate::events::{cell_left, cell_reached};
use crate::forms::cell::CellForm;
use crate::stores::attended::{ATTENDED, CENTRES, SIDE, side};
use crate::{CellPlace, Position, Space, WorldEvent};

/// A player who is in the world.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Body {
    /// The reference that is the body.
    pub id: FormId,
    /// What its position counts in.
    pub space: Space,
    /// Where it stands.
    pub at: Position,
}

/// Where the players are.
///
/// This domain knows references and cells, and nobody who plays. Whoever joins the domains answers from their stores, and a
/// test answers with a list. The answer follows from the state alone.
pub trait Around<E>: Send + Sync {
    /// Adds the stores that [`Around::players`] reads.
    fn access(&self, access: Access) -> Access;

    /// The body of every player who is in the world in this tick, each once and in any order. A body that is in no space
    /// is not in the list. That one attends nothing, and neither does a body in a space that no plugin has.
    fn players(&self, change: &Change<'_, E>) -> Vec<Body>;
}

/// Finds the cells near the players, and says of each once that a player has reached it and once that everybody left.
///
/// It runs after the commands, so whoever joins, leaves or goes through a door in them counts in this tick. What acts only
/// near a player runs after it: see [`Near`](crate::stores::attended::Near).
#[derive(Debug)]
pub struct Attend<A> {
    around: A,
    cells: Cells,
}

impl<A> Attend<A> {
    /// Its name.
    pub const ID: SystemId = SystemId("world.attend");

    /// The system with these answers, for a game with these forms.
    #[must_use]
    pub fn new(around: A, forms: Forms<'_>) -> Self {
        let cells = Cells::of(forms);
        Self { around, cells }
    }
}

impl<E: From<WorldEvent>, A: Around<E>> SimSystem<E> for Attend<A> {
    fn id(&self) -> SystemId {
        Self::ID
    }

    fn access(&self) -> Access {
        let own = Access::new().reads(SIDE).writes(CENTRES).writes(ATTENDED);
        self.around.access(own)
    }

    fn run(&self, change: &mut Change<'_, E>) {
        let before = change.read(CENTRES);
        let forms = change.forms();
        let players = self.around.players(change).into_iter();
        let players = players.filter(|body| body.space.is_there(forms).is_ok());
        let centres = players.filter_map(|Body { id, space, at }| {
            let kept = before.get(id).copied();
            let kept = kept.filter(|centre| centre.still_holds(space, at));
            Some((id, kept.or_else(|| CellPlace::at(space, at))?))
        });
        let centres: BTreeMap<_, _> = centres.collect();
        // The set is always made anew: it depends on who is there, on the side, and after a load on the plugins too.
        let reach = side(change.read(SIDE)).reach();
        let near = |centre: &CellPlace| self.cells.around(*centre, reach);
        let attended: BTreeMap<_, _> = centres.values().flat_map(near).collect();
        replace(change, CENTRES, &centres);
        let (left, reached) = replace(change, ATTENDED, &attended);
        for cell in left {
            change.emit(WorldEvent::from(cell_left::Event { cell }).into());
        }
        for cell in reached {
            change.emit(WorldEvent::from(cell_reached::Event { cell }).into());
        }
    }
}

/// Makes a store hold these values and no other. What is as it should be is not touched. Gives the ids that have no value
/// any more, and those that had none.
fn replace<T: Copy + PartialEq + 'static, E>(
    change: &mut Change<'_, E>,
    store: StoreKey<T>,
    values: &BTreeMap<FormId, T>,
) -> (Vec<FormId>, Vec<FormId>) {
    let before = change.read(store);
    let ids = before.iter().map(|(id, _)| id);
    let gone: Vec<_> = ids.filter(|id| !values.contains_key(id)).collect();
    let differs = |(id, value): &(&FormId, &T)| before.get(**id) != Some(*value);
    let written: Vec<_> = values.iter().filter(differs).collect();
    let is_new = |id: &FormId| before.get(*id).is_none();
    let new = written.iter().map(|(id, _)| **id).filter(is_new).collect();
    for id in &gone {
        change.write(store).remove(*id);
    }
    for (id, value) in written {
        change.write(store).insert(*id, *value);
    }
    (gone, new)
}

/// Every cell of the plugins that has a place, in the order of the places. Nothing in play changes it. When two cells have
/// one place, both are there.
#[derive(Debug)]
struct Cells(Vec<(CellPlace, FormId)>);

impl Cells {
    fn of(forms: Forms<'_>) -> Self {
        let cells = forms.ids_of::<CellForm>();
        let cells = cells.filter_map(|id| Some((forms.get::<CellForm>(id)?.place(id)?, id)));
        let mut cells: Vec<_> = cells.collect();
        cells.sort_unstable();
        Self(cells)
    }

    /// The cells of the square around `centre` that reaches so many cells in each direction, or the room alone.
    fn around(&self, centre: CellPlace, reach: u8) -> impl Iterator<Item = (FormId, CellPlace)> {
        // The cells of one column stand together, from the south to the north.
        let columns: Vec<_> = match centre {
            CellPlace::Grid(world, [x, y]) => {
                let ends = |number: i32| {
                    let reach = i32::from(reach);
                    (number.saturating_sub(reach), number.saturating_add(reach))
                };
                let ((west, east), (south, north)) = (ends(x), ends(y));
                let place = |x, y| CellPlace::Grid(world, [x, y]);
                let column = |x| (place(x, south), place(x, north));
                (west..=east).map(column).collect()
            }
            CellPlace::Room(_) => vec![(centre, centre)],
        };
        let cells = columns.into_iter().flat_map(|(first, last)| {
            let from = self.0.partition_point(|(place, _)| *place < first);
            let cells = self.0[from..].iter();
            cells.take_while(move |(place, _)| *place <= last)
        });
        cells.map(|(place, id)| (*id, *place))
    }
}

#[cfg(test)]
mod tests;
