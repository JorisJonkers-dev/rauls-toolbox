// SPDX-License-Identifier: GPL-3.0-only

//! The scripts of the quests, which run while their quest runs.
//!
//! A quest whose record names a script runs its block `GameMode` once in its delay, while it runs: claims C16 and C17
//! of `specs/script/language-script-types-and-blocks.md`. When the runs fall is kept in [`stores::scripts`], so a save
//! and the hash of the state have them. The game around runs the scripts and says how many ticks a second has,
//! through [`Around`].

use nvsim_core::{Access, Change, Forms, SimSystem, SystemId};
use nvsim_script::{GAME_MODE_ID, Players, STEPS_OF_A_TICK, quest_script};

use crate::Around;
use crate::forms::quest::Quest;
use crate::stores::players::{PLAYERS, everyone};
use crate::stores::progress::{QUESTS, is_running};
use crate::stores::scripts::{SCRIPTS, delay_of, pop_due, schedule, with_scripts};

/// Runs the block `GameMode` of the script of every quest that runs, once in its delay, in the order of the ids of the
/// quests.
///
/// - **Which quests.** Those whose record names a script that can run and that run themselves: `[documented]`, claims
///   C16 and C17 of `specs/script/language-script-types-and-blocks.md`. A completed quest goes on running until it is
///   stopped, so its script runs on.
/// - **When.** Once in the delay of the quest, counted in whole ticks at the rate of the game: claim C17. When the
///   first run falls after the quest begins, and whether a delay goes on or begins anew after a stop, is a
///   `[hypothesis]` with the request `observation:quest-script-delay`. While the world rests the system rests with it,
///   like every system of its phase.
/// - **In which order.** In the order of the ids of the quests, which is the same on every machine. `[hypothesis]`: no
///   page says it (`observation:quest-script-delay`).
/// - **Who plays.** Nobody's action led to the run, so the script means every player who is here by "the player", as
///   the scripts of stages do: P9 and P17 of `docs/design/README.md`.
/// - **How much.** One run has the limits that a run of the scripts of the world has, and a stop is noted like theirs.
///   Together the runs of one tick have the budget of a tick that the scripts of the world have, [`STEPS_OF_A_TICK`]
///   steps, taken from the same place: what does not fit waits for the next tick, in the same order, and the wait is
///   kept in the save and the hash, like the runs themselves. The last run that began ends all the same.
pub struct QuestScripts<A> {
    around: A,
    steps: u32,
}

impl<A: Around> QuestScripts<A> {
    /// The name of the system.
    pub const ID: SystemId = SystemId("quests.game_mode");

    /// The system for these forms, when some quest names a script that can run. There is none when no quest does,
    /// because then nothing can ever run.
    #[must_use]
    pub fn of(around: A, forms: Forms<'_>) -> Option<Self> {
        let any = forms
            .ids_of::<Quest>()
            .any(|id| quest_script(forms, id).is_some());
        any.then_some(Self {
            around,
            steps: STEPS_OF_A_TICK,
        })
    }
}

impl<A: Around> SimSystem<A::Event> for QuestScripts<A> {
    fn id(&self) -> SystemId {
        Self::ID
    }

    fn access(&self) -> Access {
        // After the scripts of the world: two systems that run scripts share every store, so their order is stated.
        Access::new().runs_scripts().after(GAME_MODE_ID)
    }

    fn run(&self, change: &mut Change<'_, A::Event>) {
        let now = change.tick().0;
        let rate = self.around.ticks_per_second(change);
        // The quests that began running since the last tick get their first run, one delay from now.
        let began = with_scripts(change, |scripts| std::mem::take(&mut scripts.starts));
        for quest in began {
            let seconds = delay_of(change.read(SCRIPTS), change.forms(), quest);
            let at = now.saturating_add(ticks_of(seconds, rate));
            with_scripts(change, |scripts| schedule(scripts, quest, at));
        }
        // The quests whose delay is over, in the order of their ids, while the budget of the tick lasts. What does not
        // fit stays scheduled, so it runs in the next tick, in the same order.
        let mut left = self.steps;
        while left > 0 {
            let Some(quest) = with_scripts(change, |scripts| pop_due(scripts, now)) else {
                break;
            };
            let forms = change.forms();
            let runs = is_running(change.read(QUESTS), forms, quest);
            if !runs || quest_script(forms, quest).is_none() {
                // A damaged save can schedule a run for a quest that does not run or has no script.
                continue;
            }
            // Nobody's action led to this run, so everyone who is here gets what it gives, as with a stage script.
            let players = Players::of_a_quest(None, everyone(change.read(PLAYERS)));
            let steps = self.around.run_quest_script(change, quest, &players);
            left = left.saturating_sub(steps);
            // The script can have stopped the quest itself, which takes it out of the schedule.
            let forms = change.forms();
            if is_running(change.read(QUESTS), forms, quest) {
                let seconds = delay_of(change.read(SCRIPTS), forms, quest);
                let at = now.saturating_add(ticks_of(seconds, rate));
                with_scripts(change, |scripts| schedule(scripts, quest, at));
            }
        }
    }
}

/// How many ticks a delay of these seconds is, at this rate. A very small delay runs in effect every frame, so one
/// tick at least: claim C17 of `specs/script/language-script-types-and-blocks.md`. How a fraction of a tick is counted
/// is a `[hypothesis]`: no page says it (`observation:quest-script-delay`).
fn ticks_of(seconds: f32, rate: u32) -> u64 {
    let ticks = f64::from(seconds) * f64::from(rate);
    // The delay is finite and above 0, and the cast saturates instead of wrapping.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let rounded = ticks.round() as u64;
    rounded.max(1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc, Mutex};

    use nvdata_resolve::FormId;
    use nvsim_conditions::{Question, Reach, Unanswered};
    use nvsim_core::{EventLog, EventSeq, Origin, Stores, Tick};
    use nvsim_script::vm::rules::GAME_MODE;
    use nvsim_testkit::script::{Script, count};

    use crate::stores::progress::mark_quest;
    use crate::stores::scripts::Scripts;
    use crate::testing::{ByHand, Game, bare, of};
    use crate::{Mark, QuestEvent};

    const SCRIPT: u32 = 0x20;
    const QUEST: u32 = 0x10;
    const OTHER: u32 = 0x11;

    /// The game around, which records the quest scripts that run, and can stop the quest of a run, as a script can.
    #[derive(Clone, Default)]
    struct Recording {
        ran: Arc<Mutex<Vec<FormId>>>,
        by_hand: ByHand,
        stops: bool,
        /// How many steps each run takes.
        steps: u32,
    }

    impl Around for Recording {
        type Event = QuestEvent;

        fn ask(
            &self,
            change: &Change<'_, QuestEvent>,
            question: &Question,
        ) -> Result<f32, Unanswered> {
            self.by_hand.ask(change, question)
        }

        fn global(&self, change: &Change<'_, QuestEvent>, global: FormId) -> Option<f32> {
            self.by_hand.global(change, global)
        }

        fn reach(
            &self,
            change: &Change<'_, QuestEvent>,
            from: FormId,
            to: Reach,
        ) -> Result<Option<FormId>, Unanswered> {
            self.by_hand.reach(change, from, to)
        }

        fn run(
            &self,
            change: &mut Change<'_, QuestEvent>,
            script: &crate::Script,
        ) -> Result<(), String> {
            self.by_hand.run(change, script)
        }

        fn run_quest_script(
            &self,
            change: &mut Change<'_, QuestEvent>,
            quest: FormId,
            _: &Players,
        ) -> u32 {
            self.ran.lock().unwrap().push(quest);
            if self.stops {
                mark_quest(change, quest, Mark::Running, false).unwrap();
            }
            self.steps
        }
    }

    /// A game with two quests that name the script, with these delays in their records.
    fn game(delays: [f32; 2]) -> Game {
        let script = Script::new()
            .int("n")
            .block(GAME_MODE, [count("n")])
            .record(SCRIPT);
        let quest = |local: u32, delay: f32| {
            let data: Vec<u8> = [0, 0, 0, 0]
                .into_iter()
                .chain(delay.to_le_bytes())
                .collect();
            bare(*b"QUST", local)
                .sub(b"SCRI", &SCRIPT.to_le_bytes())
                .sub(b"DATA", &data)
        };
        Game::of(&[script, quest(QUEST, delays[0]), quest(OTHER, delays[1])])
    }

    /// One tick over these stores: what `does` does, and then the system.
    fn tick(
        stores: &mut Stores,
        around: &Recording,
        at: u64,
        does: impl FnOnce(&mut Change<'_, QuestEvent>),
    ) {
        let mut events = EventLog::new(4, EventSeq(0));
        let origin = Origin::System(SystemId("test"));
        let mut change = Change::new(stores, &mut events, Tick(at), origin);
        does(&mut change);
        let system =
            QuestScripts::of(around.clone(), change.forms()).expect("a quest has a script");
        SimSystem::run(&system, &mut change);
    }

    /// One tick with room for this many steps: what `does` does, and then the system.
    fn tick_of(
        stores: &mut Stores,
        around: &Recording,
        at: u64,
        steps: u32,
        does: impl FnOnce(&mut Change<'_, QuestEvent>),
    ) {
        let mut events = EventLog::new(4, EventSeq(0));
        let origin = Origin::System(SystemId("test"));
        let mut change = Change::new(stores, &mut events, Tick(at), origin);
        does(&mut change);
        let system =
            QuestScripts::of(around.clone(), change.forms()).expect("a quest has a script");
        let system = QuestScripts { steps, ..system };
        SimSystem::run(&system, &mut change);
    }

    /// Makes the ticks from `from` to `to` inclusive, doing nothing in them.
    fn run_to(stores: &mut Stores, around: &Recording, from: u64, to: u64) {
        for at in from..=to {
            tick(stores, around, at, |_| {});
        }
    }

    fn ran(around: &Recording) -> Vec<FormId> {
        around.ran.lock().unwrap().clone()
    }

    fn kept(stores: &Stores) -> Scripts {
        stores
            .get(SCRIPTS)
            .get(crate::stores::waiting::HOME)
            .cloned()
            .unwrap_or_default()
    }

    #[test]
    fn a_quest_runs_its_script_once_in_its_delay() {
        let game = game([1.0, 0.0]);
        let mut stores = game.first_stores();
        let around = Recording::default();
        let (one, other) = (of(QUEST), of(OTHER));
        // Both begin running in the first tick. A second has 60 ticks.
        tick(&mut stores, &around, 1, |change| {
            mark_quest(change, one, Mark::Running, true).unwrap();
            mark_quest(change, other, Mark::Running, true).unwrap();
        });
        run_to(&mut stores, &around, 2, 60);
        assert_eq!(ran(&around), []);
        // The first run falls one delay after the quest began.
        tick(&mut stores, &around, 61, |_| {});
        assert_eq!(ran(&around), [one]);
        run_to(&mut stores, &around, 62, 120);
        assert_eq!(ran(&around), [one]);
        tick(&mut stores, &around, 121, |_| {});
        assert_eq!(ran(&around), [one, one]);
        // The other quest has the default delay of 5 seconds, which is 300 ticks.
        run_to(&mut stores, &around, 122, 300);
        assert_eq!(ran(&around), [one, one, one, one]);
        // In the tick in which both are due, the one with the smaller id runs first.
        tick(&mut stores, &around, 301, |_| {});
        assert_eq!(ran(&around), [one, one, one, one, one, other]);
    }

    #[test]
    fn a_quest_that_stops_runs_no_more_and_begins_its_delay_anew() {
        let game = game([1.0, 1.0]);
        let mut stores = game.first_stores();
        let around = Recording::default();
        let one = of(QUEST);
        tick(&mut stores, &around, 1, |change| {
            mark_quest(change, one, Mark::Running, true).unwrap();
        });
        run_to(&mut stores, &around, 2, 30);
        tick(&mut stores, &around, 31, |change| {
            mark_quest(change, one, Mark::Running, false).unwrap();
        });
        // The run that was scheduled for the 61st tick is gone.
        run_to(&mut stores, &around, 32, 100);
        assert_eq!(ran(&around), []);
        assert_eq!(kept(&stores), Scripts::default());
        // Begun again, the delay begins anew.
        tick(&mut stores, &around, 101, |change| {
            mark_quest(change, one, Mark::Running, true).unwrap();
        });
        run_to(&mut stores, &around, 102, 160);
        assert_eq!(ran(&around), []);
        tick(&mut stores, &around, 161, |_| {});
        assert_eq!(ran(&around), [one]);
    }

    #[test]
    fn a_script_that_stops_its_quest_is_not_scheduled_again() {
        let game = game([1.0, 1.0]);
        let mut stores = game.first_stores();
        let around = Recording {
            stops: true,
            ..Recording::default()
        };
        let one = of(QUEST);
        tick(&mut stores, &around, 1, |change| {
            mark_quest(change, one, Mark::Running, true).unwrap();
        });
        run_to(&mut stores, &around, 2, 61);
        assert_eq!(ran(&around), [one]);
        assert!(!is_running(stores.get(QUESTS), stores.forms(), one));
        run_to(&mut stores, &around, 62, 200);
        assert_eq!(ran(&around), [one]);
        assert_eq!(kept(&stores), Scripts::default());
    }

    #[test]
    fn a_run_scheduled_for_a_quest_that_does_not_run_is_dropped() {
        let game = game([1.0, 1.0]);
        let mut stores = game.first_stores();
        let around = Recording::default();
        let one = of(QUEST);
        // A damaged save can schedule a run for a quest that does not run.
        tick(&mut stores, &around, 1, |change| {
            with_scripts(change, |scripts| schedule(scripts, one, 5));
        });
        tick(&mut stores, &around, 5, |_| {});
        assert_eq!(ran(&around), []);
        assert_eq!(kept(&stores), Scripts::default());
    }

    #[test]
    fn no_quest_with_a_script_means_no_system() {
        let quest = bare(*b"QUST", QUEST).sub(b"DATA", &[0, 0]);
        let game = Game::of(&[quest]);
        let stores = game.first_stores();
        let around = Recording::default();
        assert!(QuestScripts::of(around, stores.forms()).is_none());
    }

    #[test]
    fn what_does_not_fit_the_budget_of_a_tick_waits_for_the_next_one() {
        let game = game([1.0, 1.0]);
        let mut stores = game.first_stores();
        // Each run takes 5 steps, and a tick has room for 5: one run fits, and the last one that began ends all the same.
        let around = Recording {
            steps: 5,
            ..Recording::default()
        };
        let (one, other) = (of(QUEST), of(OTHER));
        tick_of(&mut stores, &around, 1, 5, |change| {
            mark_quest(change, one, Mark::Running, true).unwrap();
            mark_quest(change, other, Mark::Running, true).unwrap();
        });
        for at in 2..=60 {
            tick_of(&mut stores, &around, at, 5, |_| {});
        }
        // Both are due in the 61st tick, but only the one with the smaller id runs there; the other stays scheduled.
        tick_of(&mut stores, &around, 61, 5, |_| {});
        assert_eq!(ran(&around), [one]);
        assert_eq!(kept(&stores).next.get(&one), Some(&121));
        assert_eq!(kept(&stores).next.get(&other), Some(&61));
        // It runs in the next tick, in the same order, and is scheduled again from there.
        tick_of(&mut stores, &around, 62, 5, |_| {});
        assert_eq!(ran(&around), [one, other]);
        assert_eq!(kept(&stores).next.get(&other), Some(&122));
        // Both are due again one delay after their own last run, and again only one fits in a tick.
        for at in 63..=120 {
            tick_of(&mut stores, &around, at, 5, |_| {});
        }
        assert_eq!(ran(&around), [one, other]);
        tick_of(&mut stores, &around, 121, 5, |_| {});
        assert_eq!(ran(&around), [one, other, one]);
        tick_of(&mut stores, &around, 122, 5, |_| {});
        assert_eq!(ran(&around), [one, other, one, other]);
    }
}
