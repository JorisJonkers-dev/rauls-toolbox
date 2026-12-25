// SPDX-License-Identifier: GPL-3.0-only

//! Which cells somebody was in, and when each is reset.

use std::collections::BTreeSet;

use nvdata_resolve::FormId;
use nvsim_core::{Change, HashState, Refusal, Start, StateHash, StoreKey, Tick};

use super::clock::{clock, impossible};
use crate::events::reset;
use crate::forms::cell::{is_cell, never_resets};
use crate::{Moment, TimeEvent};

/// After how many whole hours of the game a cell expires. `[documented]`, claim C7 of
/// `specs/world/time-and-cell-reset.md`: the setting iHoursToRespawnCell. A plugin can change it, and the simulation
/// does not read the settings of the game yet.
const HOURS_TO_RESPAWN: u64 = 72;

/// What the game knows of a cell that somebody was in.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Visit {
    /// How many players are in it.
    pub inside: u32,
    /// The whole hours that the game had lasted when the last one left.
    pub left: Option<u64>,
    /// Whether a script has marked it as expired.
    pub marked: bool,
    /// The tick in which it was reset last.
    pub reset_in: Option<Tick>,
}

impl Visit {
    /// Whether the cell has expired. The hours run from the moment of leaving and count as whole ones, so 72 whole hours
    /// are enough: `[documented]`, claim C8 of `specs/world/time-and-cell-reset.md`. Another page counts from the last
    /// entry (C9); the request `cell-expiry-start` decides between the two.
    fn has_expired(self, now: Moment) -> bool {
        let hours = |left| now.whole_hours().saturating_sub(left);
        let by_time = self
            .left
            .is_some_and(|left| hours(left) >= HOURS_TO_RESPAWN);
        self.inside == 0 && (self.marked || by_time)
    }
}

impl HashState for Visit {
    fn hash_state(&self, hash: &mut StateHash) {
        hash.put(&self.inside);
        hash.put(&self.left);
        hash.put(&self.marked);
        hash.put(&self.reset_in);
    }
}

/// Every cell that somebody was in. One without an entry was never visited, so it cannot expire: `[documented]`, claim
/// C10 of the same page.
pub const CELLS: StoreKey<Visit> = StoreKey::new("time.cells");

/// Adds the store of this file. The build calls it.
pub fn register(start: &mut Start<'_>) {
    start.store(CELLS, []);
}

/// A player enters a cell, which is loaded for that. When it has expired it is reset now and not before:
/// `[documented]`, claim C13 of `specs/world/time-and-cell-reset.md`. One event says so, and [`Visit::reset_in`] names
/// this tick, by which other domains reset what is theirs. Returns whether it was reset.
///
/// # Errors
///
/// Returns [`Refusal::Impossible`] with the reason when there is no such cell. Nothing is changed then.
pub fn enter_cell<E: From<TimeEvent>>(
    change: &mut Change<'_, E>,
    cell: FormId,
) -> Result<bool, Refusal> {
    let mut visit = visit(change, cell)?;
    let resets = visit.has_expired(clock(change).now()) && !never_resets(change.forms(), cell);
    visit.inside = visit.inside.saturating_add(1);
    visit.left = None;
    if resets {
        visit.marked = false;
        visit.reset_in = Some(change.tick());
    }
    change.write(CELLS).insert(cell, visit);
    if resets {
        change.emit(TimeEvent::from(reset::Event { cell }).into());
    }
    Ok(resets)
}

/// A player leaves a cell. When nobody else is in it, its hours begin.
///
/// # Errors
///
/// Returns [`Refusal::Impossible`] with the reason when there is no such cell or nobody is in it. Nothing is changed
/// then.
pub fn leave_cell<E>(change: &mut Change<'_, E>, cell: FormId) -> Result<(), Refusal> {
    let mut visit = visit(change, cell)?;
    let left = visit.inside.checked_sub(1);
    visit.inside = left.ok_or_else(|| impossible(format!("nobody is in the cell {cell}")))?;
    if visit.inside == 0 {
        visit.left = Some(clock(change).now().whole_hours());
    }
    change.write(CELLS).insert(cell, visit);
    Ok(())
}

/// Says in which cells somebody is now, and that nobody is in any other. A cell that is new in the list is entered, like
/// with [`enter_cell`], and one that is not in it any more is left.
///
/// It compares the list with [`CELLS`] and asks for no arrivals, so what a load or a missing plugin did meanwhile is put
/// right as well. Whoever knows where the players are calls it in every tick. A form that is no cell is passed over.
pub fn only_in<E: From<TimeEvent>>(change: &mut Change<'_, E>, now: &BTreeSet<FormId>) {
    let visits = change.read(CELLS).iter();
    let inside = visits.filter(|(_, visit)| visit.inside > 0);
    let inside: BTreeSet<FormId> = inside.map(|(cell, _)| cell).collect();
    for cell in inside.difference(now) {
        let hours = clock(change).now().whole_hours();
        let visit = change.read(CELLS).get(*cell).copied().unwrap_or_default();
        let (inside, left) = (0, Some(hours));
        let visit = Visit {
            inside,
            left,
            ..visit
        };
        change.write(CELLS).insert(*cell, visit);
    }
    for cell in now.difference(&inside) {
        // It is refused only for what is no cell, and then there is nothing to reset.
        let _ = enter_cell(change, *cell);
    }
}

/// Marks a cell as expired. Nothing happens to it before somebody enters it the next time: `[documented]`, claim C12 of
/// `specs/world/time-and-cell-reset.md`. A cell that nobody was in cannot expire by claim C10, so its mark is dropped.
///
/// # Errors
///
/// Returns [`Refusal::Impossible`] with the reason when there is no such cell. Nothing is changed then.
pub fn expire_cell<E>(change: &mut Change<'_, E>, cell: FormId) -> Result<(), Refusal> {
    let visit = visit(change, cell)?;
    let was_visited = change.read(CELLS).get(cell).is_some();
    if was_visited && !visit.marked {
        let marked = true;
        change.write(CELLS).insert(cell, Visit { marked, ..visit });
    }
    Ok(())
}

fn visit<E>(change: &Change<'_, E>, cell: FormId) -> Result<Visit, Refusal> {
    if !is_cell(change.forms(), cell) {
        return Err(impossible(format!("there is no cell with the id {cell}")));
    }
    let visit = change.read(CELLS).get(cell).copied();
    Ok(visit.unwrap_or_default())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::TimeCommand;
    use crate::commands::{enter, expire, leave, pass, set_scale};
    use crate::stores::clock::pass;
    use crate::testing::Game;
    use nvdata_testkit::plugin_file::RecordSpec;
    use nvsim_core::{EventLog, EventSeq, Origin, SystemId};
    use nvsim_testkit::id;

    /// A cell without a zone, one in a zone that never resets, and one in a zone that does.
    const CELL: u32 = 0x10;
    const KEPT: u32 = 0x11;
    const ZONED: u32 = 0x12;

    pub fn world() -> Vec<RecordSpec> {
        let zone = |local, flags| {
            let data = [0, 0, 0, 0, 0, 0, flags, 0];
            RecordSpec::new(b"ECZN", local).sub(b"DATA", &data)
        };
        let cell =
            |local, zone: u32| RecordSpec::new(b"CELL", local).sub(b"XEZN", &zone.to_le_bytes());
        vec![
            RecordSpec::new(b"CELL", CELL),
            zone(0x20, 1),
            zone(0x21, 2),
            cell(KEPT, 0x20),
            cell(ZONED, 0x21),
        ]
    }

    /// A game with these cells whose clock stands still.
    fn game() -> Game {
        let mut game = Game::of(&[("Base.esm", &[], &world())]);
        does(&mut game, set_scale::Command { scale: 0.0 });
        game
    }

    fn does(game: &mut Game, command: impl Into<TimeCommand>) {
        assert_eq!(game.refusal(command), None);
    }

    fn enter(game: &mut Game, cell: u32) -> bool {
        let cell = id(0, cell);
        does(game, enter::Command { cell });
        let events = game.sim.world().events();
        let kept = (0..).find_map(|seq| events.since(EventSeq(seq)).ok());
        let last = kept.unwrap().last().unwrap();
        let resets = last.tick == game.sim.world().tick();
        assert!(!resets || last.event == reset::Event { cell }.into());
        resets
    }

    fn leave(game: &mut Game, cell: u32) {
        let cell = id(0, cell);
        does(game, leave::Command { cell });
    }

    fn wait(game: &mut Game, hours: f32) {
        does(game, pass::Command { hours });
    }

    #[test]
    fn a_cell_expires_72_whole_hours_after_the_last_one_left() {
        let mut game = game();
        assert!(!enter(&mut game, CELL));
        // The hours inside do not count, and two are in it.
        assert!(!enter(&mut game, CELL));
        wait(&mut game, 100.75);
        leave(&mut game, CELL);
        wait(&mut game, 100.0);
        leave(&mut game, CELL);
        // He left at a quarter to the hour, so after 71.25 hours the clock has gone past 72 hours.
        wait(&mut game, 71.0);
        assert!(!enter(&mut game, CELL));
        leave(&mut game, CELL);
        wait(&mut game, 71.25);
        assert!(enter(&mut game, CELL));
        leave(&mut game, CELL);
        assert!(!enter(&mut game, CELL));
    }

    #[test]
    fn a_zone_can_keep_its_cell_from_being_reset() {
        let mut game = game();
        for (cell, resets) in [(KEPT, false), (ZONED, true)] {
            enter(&mut game, cell);
            leave(&mut game, cell);
            wait(&mut game, 1000.0);
            assert_eq!(enter(&mut game, cell), resets);
        }
    }

    #[test]
    fn whoever_knows_all_cells_with_players_enters_and_leaves_what_changed() {
        let game = game();
        let mut stores = game.first_stores();
        let mut events = EventLog::<TimeEvent>::new(4, EventSeq(0));
        let mut in_tick = |tick, hours, cells: &[u32]| {
            let origin = Origin::System(SystemId("a test"));
            let mut change = Change::new(&mut stores, &mut events, Tick(tick), origin);
            pass(&mut change, hours).unwrap();
            only_in(
                &mut change,
                &cells.iter().map(|cell| id(0, *cell)).collect(),
            );
            let cells = change.read(CELLS);
            [CELL, ZONED].map(|cell| cells.get(id(0, cell)).copied())
        };
        let entered = Visit {
            inside: 1,
            ..Visit::default()
        };
        // The zone is no cell, and nobody is told so in every tick.
        assert_eq!(in_tick(1, 0.0, &[CELL, 0x20]), [Some(entered), None]);
        assert_eq!(in_tick(2, 5.0, &[CELL]), [Some(entered), None]);
        let left = Visit {
            left: Some(5),
            ..Visit::default()
        };
        assert_eq!(in_tick(3, 0.0, &[ZONED]), [Some(left), Some(entered)]);
        assert_eq!(in_tick(4, 71.0, &[ZONED]), [Some(left), Some(entered)]);
        let reset = Visit {
            reset_in: Some(Tick(5)),
            ..entered
        };
        assert_eq!(in_tick(5, 1.0, &[CELL, ZONED])[0], Some(reset));
        let said = events.since(EventSeq(0)).unwrap();
        let resets = said.filter(|said| matches!(said.event, TimeEvent::Reset(_)));
        assert_eq!(resets.count(), 1);
    }

    #[test]
    fn a_marked_cell_is_reset_at_the_next_entry_and_once() {
        let mut game = game();
        let cell = id(0, CELL);
        does(&mut game, expire::Command { cell });
        assert!(!enter(&mut game, CELL), "nobody was in it");
        does(&mut game, expire::Command { cell });
        assert!(!enter(&mut game, CELL), "somebody is in it");
        leave(&mut game, CELL);
        leave(&mut game, CELL);
        assert!(enter(&mut game, CELL));
        leave(&mut game, CELL);
        assert!(!enter(&mut game, CELL));
    }

    #[test]
    fn what_is_no_cell_or_has_nobody_in_it_is_refused() {
        let mut game = game();
        let (cell, none) = (id(0, CELL), id(0, 0x20));
        let refusal = game.refusal(leave::Command { cell }).unwrap();
        assert_eq!(refusal, "nobody is in the cell 00000010");
        let told = "there is no cell with the id 00000020";
        assert_eq!(game.refusal(enter::Command { cell: none }).unwrap(), told);
        assert_eq!(game.refusal(leave::Command { cell: none }).unwrap(), told);
        assert_eq!(game.refusal(expire::Command { cell: none }).unwrap(), told);
        assert!(game.sim.world().stores().get(CELLS).is_empty());
    }

    #[test]
    fn a_game_that_was_saved_resets_the_same_cells() {
        let mut game = game();
        enter(&mut game, CELL);
        leave(&mut game, CELL);
        enter(&mut game, ZONED);
        let mut other = Game::of(&[("Base.esm", &[], &world())]);
        other.load(&game.save());
        assert_eq!(other.hash(), game.hash());
        for game in [&mut game, &mut other] {
            wait(game, 72.0);
            assert!(enter(game, CELL));
        }
        // A visit to a cell whose plugin is gone waits in the save.
        let mut without = Game::new();
        without.load(&game.save());
        assert!(without.sim.world().stores().get(CELLS).is_empty());
        let mut back = Game::of(&[("Base.esm", &[], &world())]);
        back.load(&without.save());
        assert_eq!(back.sim.world().stores().get(CELLS).len(), 2);
    }
}
