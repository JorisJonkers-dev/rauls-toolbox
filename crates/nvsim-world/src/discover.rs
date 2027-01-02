// SPDX-License-Identifier: GPL-3.0-only

//! [`Discover`]: the system that finds the places whose marks come near a player, and how near one must come.

use nvdata_resolve::FormId;
use nvsim_core::{Access, Change, Forms, SimSystem, SystemId};

use crate::events::found;
use crate::forms::mark::MarkForm;
use crate::position::STEP;
use crate::stores::disabled::{DISABLED, is_enabled};
use crate::stores::places::{FOUND, Found, VISITED, Visited};
use crate::stores::positions::POSITIONS;
use crate::stores::spaces::{SPACES, space_of};
use crate::{Around, Body, CellPlace, Position, WorldEvent};

/// How near a player must come to find a place of a small mark: 1024 units, a quarter of a cell.
///
/// No page that was read gives a number for any size of mark, so each of the three constants here is a choice of
/// this engine and a `[hypothesis]`: claims C5 to C7 of `specs/world/places.md`, to be settled by the request
/// `specs/observations/place-discovery-distance.md`.
pub const SMALL: f32 = 1024.0;

/// How near a player must come to find a place of a middle mark: 4096 units, one cell. A `[hypothesis]`, as [`SMALL`].
pub const MEDIUM: f32 = 4096.0;

/// How near a player must come to find a place of a large mark: 16384 units, four cells. A `[hypothesis]`, as
/// [`SMALL`]. It is also the largest distance that is used: a radius above it is capped at it, see [`capped`].
pub const LARGE: f32 = 16384.0;

/// How many cells around a player are searched for marks: one more than the largest distance that is used spans, so
/// that a mark on the border of a cell is not lost. It follows from [`LARGE`] and the width of a cell.
#[allow(
    clippy::cast_possible_truncation,
    reason = "a cell is a whole number of units"
)]
const REACH: i32 = (LARGE / nvdata_land::cell::CELL_UNITS) as i32 + 1;

// The reach covers the largest distance that is used, in whole cells.
const _: () = assert!(REACH as f64 * nvdata_land::cell::CELL_UNITS as f64 >= LARGE as f64);

/// The radius of a mark as the engine uses it: its own, or [`SMALL`] when the record has none, and never more than
/// [`LARGE`], the largest distance that is used. A radius above that is capped here, in this one place, so that a
/// place that is visited is always found as well and the cells that are looked at follow from the largest distance.
/// That the game caps it this way is a `[hypothesis]`: claims C4 and C8 of `specs/world/places.md`.
#[must_use]
fn capped(radius: Option<f32>) -> f32 {
    radius.unwrap_or(SMALL).min(LARGE)
}

/// How near a player must come to find the place of a mark with this radius: the smallest named size that covers the
/// radius as [`capped`] gives it, so that finding is never nearer than visiting. That the game rounds it up this way
/// is a `[hypothesis]`: claim C4 of `specs/world/places.md`.
#[must_use]
fn near(radius: Option<f32>) -> f32 {
    match capped(radius) {
        radius if radius <= SMALL => SMALL,
        radius if radius <= MEDIUM => MEDIUM,
        _ => LARGE,
    }
}

/// How near a player must come to have visited the place of a mark with this radius: the radius as [`capped`] gives
/// it, never more than the distance that finds it, so that a place that is visited is always found as well. That the
/// game does it this way is a `[hypothesis]`: claim C8 of `specs/world/places.md`.
#[must_use]
fn visited(radius: Option<f32>) -> f32 {
    capped(radius)
}

/// Whether one position is within `near` of another in the same space, asked in the whole steps of [`STEP`] in which
/// two machines compare a position, so that both agree at the border. That the distance goes over X, Y and Z together
/// is a `[hypothesis]`: claim C9 of `specs/world/places.md`.
fn within(one: Position, other: Position, near: f32) -> bool {
    // A step is a power of two, so the division is exact. The cast stops at the ends of the range.
    #[allow(clippy::cast_possible_truncation)]
    let near = (f64::from(near) / f64::from(STEP)).round() as i64;
    let (one, other) = (one.steps(), other.steps());
    let mut sum = 0_i128;
    for axis in 0..3 {
        let difference = i128::from(one[axis]) - i128::from(other[axis]);
        if difference.abs() > i128::from(near) {
            return false;
        }
        sum += difference * difference;
    }
    sum <= i128::from(near) * i128::from(near)
}

/// Finds the places whose marks come near a player, says of each once that it was found, and keeps which were found
/// and which were visited.
///
/// It runs after the commands, so whoever moved in them counts in this tick. It never searches all the marks of a
/// land: [`Marks`] keeps them by the cell in which their plugin put them, and only the marks in the cells around each
/// player are asked, as many cells as the largest distance that is used spans. A mark that play has moved is still
/// asked by the cell of its plugin, so one that came from far away is not found; that limit is a choice of this
/// engine, open to change. A mark that is switched off is not found, as reach, items and ground ask it too. A place
/// that is visited is always found as well, and said first. A mark whose record says it is visible from the start is
/// found when the game starts, without an event, by [`register`](crate::stores::places::register).
#[derive(Debug)]
pub struct Discover<A> {
    around: A,
    marks: Marks,
}

impl<A> Discover<A> {
    /// Its name.
    pub const ID: SystemId = SystemId("world.discover");

    /// The system with these answers, for a game with these forms.
    #[must_use]
    pub fn new(around: A, forms: Forms<'_>) -> Self {
        Self {
            around,
            marks: Marks::of(forms),
        }
    }
}

impl<E: From<WorldEvent>, A: Around<E>> SimSystem<E> for Discover<A> {
    fn id(&self) -> SystemId {
        Self::ID
    }

    fn access(&self) -> Access {
        let own = Access::new()
            .reads(POSITIONS)
            .reads(SPACES)
            .reads(DISABLED)
            .reads(FOUND)
            .writes(FOUND)
            .reads(VISITED)
            .writes(VISITED);
        self.around.access(own)
    }

    fn run(&self, change: &mut Change<'_, E>) {
        let forms = change.forms();
        let players = self.around.players(change);
        // Both lists stay empty until a place is found or visited, and an empty `Vec` allocates nothing: while
        // nothing is found, this step allocates nothing of its own.
        let (mut found_now, mut visited_now) = (Vec::new(), Vec::new());
        {
            let (positions, spaces) = (change.read(POSITIONS), change.read(SPACES));
            let disabled = change.read(DISABLED);
            let (found_yet, visited_yet) = (change.read(FOUND), change.read(VISITED));
            for Body { space, at, .. } in &players {
                if space.is_there(forms).is_err() {
                    continue;
                }
                let Some(centre) = CellPlace::at(*space, *at) else {
                    continue;
                };
                self.marks.for_each_around(centre, |id| {
                    let Some(mark) = forms
                        .get::<MarkForm>(id)
                        .and_then(|form| form.mark.as_ref())
                    else {
                        return;
                    };
                    if !is_enabled(disabled, id) {
                        return;
                    }
                    let Some(position) = positions.get(id) else {
                        return;
                    };
                    // Positions in two spaces are not comparable, so a mark in another space is not near.
                    if space_of(forms, spaces, id) != Some(*space) {
                        return;
                    }
                    if found_yet.get(id).is_none()
                        && !found_now.contains(&id)
                        && within(*at, *position, near(mark.radius))
                    {
                        found_now.push(id);
                    }
                    if visited_yet.get(id).is_none()
                        && !visited_now.contains(&id)
                        && within(*at, *position, visited(mark.radius))
                    {
                        visited_now.push(id);
                    }
                });
            }
        }
        // In the order of the references, as a set of them would give.
        found_now.sort_unstable();
        visited_now.sort_unstable();
        for id in found_now {
            change.write(FOUND).insert(id, Found);
            change.emit(WorldEvent::from(found::Event { place: id }).into());
        }
        for id in visited_now {
            // A place that is visited is always found as well, and said first: the distance that finds it covers the
            // one that visits it, so it is in `found_now` or was found before, and the first loop said so.
            change.write(VISITED).insert(id, Visited);
        }
    }
}

/// Every mark of the plugins by the cell in which its plugin put it, in the order of the places. Nothing in play
/// changes it. When two marks stand at one place, both are there. One whose reference stands in no cell is not
/// there, and no player finds it.
#[derive(Debug)]
struct Marks(Vec<(CellPlace, FormId)>);

impl Marks {
    fn of(forms: Forms<'_>) -> Self {
        let ids = forms.ids_of::<MarkForm>();
        let marks = ids.filter_map(|id| {
            forms.get::<MarkForm>(id)?.mark.as_ref()?;
            let reference = crate::forms::reference::find(forms, id)?;
            let place = CellPlace::at(reference.space?, reference.position)?;
            Some((place, id))
        });
        let mut marks: Vec<_> = marks.collect();
        marks.sort_unstable();
        Self(marks)
    }

    /// Asks each mark in the cells around `centre`, up to [`REACH`] cells in each direction, or the room alone.
    /// Nothing is allocated for the asking.
    fn for_each_around(&self, centre: CellPlace, mut ask: impl FnMut(FormId)) {
        // The marks of one column stand together, from the south to the north.
        let mut column = |first: CellPlace, last: CellPlace| {
            let from = self.0.partition_point(|(place, _)| *place < first);
            for (place, id) in &self.0[from..] {
                if *place > last {
                    break;
                }
                ask(*id);
            }
        };
        match centre {
            CellPlace::Grid(world, [x, y]) => {
                let ends =
                    |number: i32| (number.saturating_sub(REACH), number.saturating_add(REACH));
                let ((west, east), (south, north)) = (ends(x), ends(y));
                for x in west..=east {
                    column(
                        CellPlace::Grid(world, [x, south]),
                        CellPlace::Grid(world, [x, north]),
                    );
                }
            }
            CellPlace::Room(_) => column(centre, centre),
        }
    }
}

#[cfg(test)]
mod tests;
