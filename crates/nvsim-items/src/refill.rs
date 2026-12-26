// SPDX-License-Identifier: GPL-3.0-only

//! Containers go back to what they start with when their cell is reset.

use std::collections::BTreeSet;

use nvdata_resolve::FormId;
use nvsim_core::{Access, Change, SimSystem, SystemId, Tick};
use nvsim_time::stores::cells::CELLS;
use nvsim_world::forms::reference::ReferenceForm;

use crate::ItemEvent;
use crate::events::reset;
use crate::forms::stock::respawns;
use crate::stores::held::HELD;

/// In which cell a reference stands, when it is known. Whoever joins the domains answers from the state, because the cells
/// near the players are not known here.
pub type CellOf<E> = fn(&Change<'_, E>, FormId) -> Option<FormId>;

/// Forgets what the containers of a cell hold that is reset in this tick, when they have the mark respawns. Whoever
/// looks into one next finds what its base form gives, with the lists drawn anew. A container without the mark keeps what
/// it has. `[hypothesis]`, claim C20 of `specs/world/time-and-cell-reset.md`, with the request that waits for it.
///
/// It walks over the containers that somebody has looked into, and only in a tick in which a cell is reset.
#[derive(Debug, Clone)]
pub struct Refill<E> {
    known: Access,
    cell_of: CellOf<E>,
}

impl<E> Refill<E> {
    /// Its name.
    pub const ID: SystemId = SystemId("items.refill");

    /// The system with a function that knows the cells. `known` states the stores that it reads.
    #[must_use]
    pub const fn new(known: Access, cell_of: CellOf<E>) -> Self {
        Self { known, cell_of }
    }
}

impl<E: From<ItemEvent>> SimSystem<E> for Refill<E> {
    fn id(&self) -> SystemId {
        Self::ID
    }

    /// Every system that lets somebody enter a cell runs before it, because it reads what they write.
    fn access(&self) -> Access {
        self.known.clone().reads(CELLS).writes(HELD)
    }

    fn run(&self, change: &mut Change<'_, E>) {
        let now = change.tick();
        let cells = change.read(CELLS);
        let changes = cells.changed_since(Tick(now.0.saturating_sub(1)));
        let written = changes.added.into_iter().chain(changes.changed);
        let is_reset = |cell: &FormId| cells.get(*cell).is_some_and(|it| it.reset_in == Some(now));
        let reset: BTreeSet<FormId> = written.filter(is_reset).collect();
        if reset.is_empty() {
            return;
        }
        let forms = change.forms();
        let held = change.read(HELD).iter().map(|(holder, _)| holder);
        let refilled = held.filter(|holder| {
            let base = forms.get::<ReferenceForm>(*holder).map(|form| form.base);
            let cell = (self.cell_of)(change, *holder);
            base.is_some_and(|base| respawns(forms, base))
                && cell.is_some_and(|cell| reset.contains(&cell))
        });
        for holder in refilled.collect::<Vec<_>>() {
            change.write(HELD).remove(holder);
            change.emit(ItemEvent::from(reset::Event { holder }).into());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commands::{add, look, move_, remove, seed};
    use crate::rows::held::HeldRow;
    use crate::testing::{
        ANN, BOX, CELL, CHEST, COIN, CRATE, CUP, Game, OTHER_CELL, SMITH, bare, entry, list, made,
        of, person, placed, room,
    };
    use crate::{Contents, Thing};
    use nvdata_testkit::plugin_file::RecordSpec;
    use nvsim_core::CommandSource;
    use nvsim_time::TimeCommand;
    use nvsim_time::commands::{enter, leave, pass};
    use nvsim_world::WorldCommand;
    use nvsim_world::commands::place;

    const LIST: u32 = 0x60;
    /// A container without the mark, and one of it that is in no cell that is reset here.
    const SAFE: u32 = 0x61;
    const SAFE_BOX: u32 = 0x62;

    /// Two chests with the mark and a list of cups and coins, a safe without it, and somebody with three cups.
    fn world() -> Vec<RecordSpec> {
        let draws = [(1, CUP, 1), (1, COIN, 1)];
        vec![
            bare(*b"CONT", CHEST)
                .sub(b"CNTO", &entry(LIST, 40))
                .sub(b"DATA", &[2, 0, 0, 0, 0]),
            bare(*b"CONT", SAFE)
                .sub(b"CNTO", &entry(LIST, 40))
                .sub(b"DATA", &[0; 5]),
            list(LIST, 0, 2, &draws),
            bare(*b"MISC", CUP),
            bare(*b"CMNY", COIN),
            bare(*b"NPC_", SMITH).sub(b"CNTO", &entry(CUP, 3)),
            bare(*b"CELL", CELL),
            bare(*b"CELL", OTHER_CELL),
            placed(BOX, CHEST, [0.0; 3]),
            placed(CRATE, CHEST, [0.0; 3]),
            placed(SAFE_BOX, SAFE, [0.0; 3]),
            person(ANN, SMITH),
        ]
    }

    fn game(seed: u64) -> Game {
        let mut game = Game::of(&[("Base.esm", &[], &world())]);
        assert!(game.problems.is_empty(), "{:?}", game.problems);
        game.does(seed::Command { seed }).unwrap();
        game
    }

    fn look(game: &mut Game, holder: u32) -> Vec<(Thing, u32)> {
        let holder = of(holder);
        game.does(look::Command { holder }).unwrap();
        game.holds(holder).unwrap()
    }

    fn time(game: &mut Game, command: impl Into<TimeCommand>) {
        game.send_as(CommandSource::Lab, command.into());
        let answers = game.tick();
        assert!(
            matches!(answers[0], nvsim_core::Answer::Applied { .. }),
            "{answers:?}"
        );
    }

    /// Somebody was in this cell, leaves it, and comes back after four days.
    fn reset(game: &mut Game, cell: u32) {
        let cell = of(cell);
        time(game, enter::Command { cell });
        time(game, leave::Command { cell });
        time(game, pass::Command { hours: 96.0 });
        time(game, enter::Command { cell });
    }

    #[test]
    fn a_seed_gives_the_same_things_and_a_reset_gives_others() {
        let (mut game, mut again, mut other) = (game(7), game(7), game(8));
        assert_eq!(game.holds(of(BOX)), None);
        let first = look(&mut game, BOX);
        assert_eq!(first, look(&mut again, BOX));
        assert_ne!(first, look(&mut other, BOX));
        // The numbers of this seed, written down so that a system that draws others is found.
        let counts: Vec<_> = first.iter().map(|(_, count)| *count).collect();
        assert_eq!(counts, [18, 22]);
        // Looking again changes nothing.
        assert_eq!(first, look(&mut game, BOX));
        // The numbers come one after the other, so the order in which people look counts as well.
        let crate_ = look(&mut game, CRATE);
        assert_eq!(crate_, look(&mut again, CRATE));

        let (mut rows, _) = game.sim.world().subscribe::<HeldRow>();
        reset(&mut game, CELL);
        assert_eq!(game.holds(of(BOX)), None);
        assert_eq!(game.sim.world().project(&mut rows).removed, [of(BOX)]);
        let holder = of(BOX);
        assert_eq!(game.said().last(), Some(&reset::Event { holder }.into()));
        assert_ne!(first, look(&mut game, BOX));
        assert_eq!(game.holds(of(CRATE)), Some(crate_), "it is in another cell");
        reset(&mut again, CELL);
        assert_eq!(game.holds(of(BOX)).unwrap(), look(&mut again, BOX));
    }

    #[test]
    fn at_a_reset_a_container_with_the_mark_loses_all_and_no_other_does() {
        let mut game = game(1);
        let holds = [BOX, CRATE, SAFE_BOX, ANN].map(|holder| look(&mut game, holder));
        assert_eq!(holds[3], [(Thing::plain(of(CUP)), 3)]);
        for to in [BOX, CRATE, SAFE_BOX] {
            let (from, to, thing) = (of(ANN), of(to), Thing::plain(of(CUP)));
            let count = 1;
            let gives = move_::Command {
                from,
                to,
                thing,
                count,
            };
            game.does(gives).unwrap();
        }
        let safe = game.holds(of(SAFE_BOX));
        reset(&mut game, OTHER_CELL);
        assert!(game.holds(of(BOX)).is_some());
        assert_eq!(game.holds(of(CRATE)), None);
        assert_eq!(game.holds(of(SAFE_BOX)), safe);
        assert_eq!(game.holds(of(ANN)), Some(vec![]));
    }

    #[test]
    fn at_a_reset_the_body_of_a_player_keeps_all() {
        let mut game = game(1);
        let (base, at) = (of(SMITH), [0.0; 3]);
        let space = room();
        game.send_as(
            CommandSource::Lab,
            WorldCommand::from(place::Command { base, space, at }),
        );
        assert_eq!(game.tick().len(), 1);
        let holder = made(0);
        let gives = add::Command {
            holder,
            thing: Thing::plain(of(COIN)),
            count: 2,
        };
        game.does(gives).unwrap();
        let _ = look(&mut game, CRATE);
        let before = game.holds(holder);
        assert_eq!(before.as_ref().map(Vec::len), Some(2));
        // The chest that stands in the same cell loses its things.
        reset(&mut game, OTHER_CELL);
        assert_eq!(game.holds(of(CRATE)), None);
        assert_eq!(game.holds(holder), before);
    }

    #[test]
    fn the_first_move_works_out_what_was_there_and_a_refused_one_draws_nothing() {
        let mut game = game(1);
        let cups = |game: &Game, holder| {
            let contents = game.stores().get(HELD).get(of(holder));
            contents.map(|contents| contents.count_of(&of(CUP)))
        };
        let thing = Thing::plain(of(CUP));
        let (from, to) = (of(BOX), of(ANN));
        let moves = |count| move_::Command {
            from,
            to,
            thing,
            count,
        };
        let refusal = game.does(moves(41)).unwrap_err();
        assert!(refusal.contains("and not 41"), "{refusal}");
        assert_eq!((cups(&game, BOX), cups(&game, ANN)), (None, None));
        game.does(moves(1)).unwrap();
        let left = cups(&game, BOX).unwrap();
        assert_eq!(cups(&game, ANN), Some(4));
        // The same as in a game in which the refused command was never sent.
        let mut other = self::game(1);
        look(&mut other, BOX);
        assert_eq!(cups(&other, BOX), Some(left + 1));

        // One takes the last cup of all, and one that is there as well gets none.
        let (holder, count) = (from, left);
        let takes = remove::Command {
            holder,
            thing,
            count,
        };
        game.does(takes.clone()).unwrap();
        assert!(game.does(takes).is_err());
        let most = Contents::<FormId>::MOST;
        let (holder, count) = (of(CRATE), most);
        let fills = add::Command {
            holder,
            thing,
            count,
        };
        assert!(game.does(fills).unwrap_err().contains("has no room"));
    }

    #[test]
    fn a_game_that_was_saved_goes_on_like_one_that_was_not() {
        let play = |saves: bool| {
            let mut game = game(3);
            let mut hashes = Vec::new();
            let cell = of(CELL);
            for round in 0..40_u32 {
                match round % 8 {
                    0 => time(&mut game, enter::Command { cell }),
                    1 | 4 => drop(look(&mut game, BOX)),
                    2 => time(&mut game, leave::Command { cell }),
                    3 => drop(look(&mut game, CRATE)),
                    5 => time(&mut game, pass::Command { hours: 80.0 }),
                    6 => drop(look(&mut game, ANN)),
                    _ => drop(game.tick()),
                }
                hashes.push(game.hash());
                if saves {
                    let mut next = Game::of(&[("Base.esm", &[], &world())]);
                    next.load(&game.save());
                    game = next;
                }
            }
            hashes
        };
        assert_eq!(play(true), play(false));
    }

    #[test]
    fn a_year_adds_nothing_for_containers_that_nobody_looks_into() {
        let mut records = world();
        let many = 0x1000..0x1400;
        records.extend(many.map(|local| placed(local, CHEST, [0.0; 3])));
        let mut game = Game::of(&[("Base.esm", &[], &records)]);
        look(&mut game, BOX);
        for _ in 0..12 {
            reset(&mut game, OTHER_CELL);
            time(
                &mut game,
                leave::Command {
                    cell: of(OTHER_CELL),
                },
            );
            time(&mut game, pass::Command { hours: 730.5 });
        }
        let now = nvsim_time::stores::clock::clock_in(game.stores()).now();
        assert!(now.whole_hours() > 365 * 24);
        assert_eq!(game.stores().get(HELD).len(), 1);
    }
}
