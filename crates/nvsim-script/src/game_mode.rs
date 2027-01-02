// SPDX-License-Identifier: GPL-3.0-only

//! The scripts of a tick.

use std::cell::RefCell;
use std::sync::Arc;

use nvdata_resolve::FormId;
use nvsim_core::{Access, Change, Forms, SimSystem, SystemId};

use crate::forms::holder;
use crate::forms::script::{Script, ScriptForm};
use crate::in_play::{InPlay, Own};
use crate::stores::next::{begin_at, next};
use crate::stores::stops::note;
use crate::vm::{Limits, Stop, Why, rules, run};
use crate::{Around, FunctionTable, Players, script_of};

/// How many steps the scripts of one tick may take together before the rest of them waits for the next tick. The last
/// one that began ends all the same, so a tick can take the steps of one script more. The README has what that costs.
pub const STEPS_OF_A_TICK: u32 = 100_000;

/// The name of the system [`GameMode`], for whoever states an order after it without naming the type of its world.
pub const GAME_MODE_ID: SystemId = SystemId("script.game_mode");

/// Runs the block `GameMode` of the script of every placed reference that is loaded, once in every tick.
///
/// - **When.** Such a block runs once in every frame in which the reference is loaded: `[documented]`, claim C9 of
///   `specs/script/language-script-types-and-blocks.md`. A tick is a frame here, and the simulation has no menu. One that is
///   disabled runs too: `[documented]`, claim C12.
/// - **What is loaded** says whoever makes the system, because this crate knows no cells: see [`GameMode::of_loaded`]. That a
///   disabled or a persistent reference far away does not run either is a `[hypothesis]`
///   (`observation:script-disabled-reference-unloaded-cell`).
/// - **In which order.** In the order of the ids of the references, which is the same on every machine. `[hypothesis]`:
///   no page says it (`observation:script-order-in-a-frame`).
/// - **After a stop.** The script begins again in the next tick. `[hypothesis]`, by the same request.
/// - **How much.** When the scripts have taken [`STEPS_OF_A_TICK`], the rest waits, and the next tick begins with it. So
///   a tick ends, and every script gets its turn. The game has no such rule; it takes a longer frame.
pub struct GameMode<A: Around> {
    functions: Arc<FunctionTable>,
    loaded: Loaded<A::Event>,
    limits: Limits,
    steps: u32,
}

/// Which references are loaded.
enum Loaded<E> {
    /// Every one. These are those of the plugins that have something to run. They follow from the plugins and never change.
    Every(Vec<FormId>),
    /// Those that this gives.
    Now(Box<LoadedNow<E>>),
}

/// Gives the references that are loaded in this tick.
type LoadedNow<E> = dyn Fn(&Change<'_, E>) -> Vec<FormId> + Send + Sync;

/// Whether a reference has something to run in every tick in which it is loaded: its script has the block for it, or cannot
/// be read, which is said when it is its turn. It follows from the forms alone.
#[must_use]
pub fn runs_in_a_tick<A: Around>(forms: Forms<'_>, reference: FormId) -> bool {
    Scripted::of::<A>(forms, reference).is_some()
}

/// The script of a quest that runs while the quest runs: the one its record names itself, when it is there and has the
/// block `GameMode` or cannot be read, which is said when it is its turn. A quest stands for no object, so the script of
/// an object counts not. `[documented]`: claims C8 and C16 of `specs/script/language-script-types-and-blocks.md`.
#[must_use]
pub fn quest_script(forms: Forms<'_>, quest: FormId) -> Option<FormId> {
    if forms.kind(quest)?.signature() != *b"QUST" {
        return None;
    }
    Scripted::of_quest(forms, quest).map(|it| it.script)
}

/// Runs the block `GameMode` of the script of a quest, once, and returns how many steps it took.
///
/// It runs on nobody, and `players` says whom it means by "the player". Its variables stay in the state under the quest,
/// so they are there at the next run and can be read from elsewhere while the quest is stopped: claim C18 of
/// `specs/script/language-script-types-and-blocks.md`. The limits are [`Limits::DEFAULT`], as with a script of
/// [`GameMode`], and a stop is noted like theirs. A quest without such a script takes nothing.
pub fn run_quest<A: Around>(
    change: &mut Change<'_, A::Event>,
    functions: &FunctionTable,
    quest: FormId,
    players: &Players,
) -> u32 {
    let Some(it) = Scripted::of_quest(change.forms(), quest) else {
        return 0;
    };
    // The script of a quest runs on nobody.
    it.run_kept::<A>(change, functions, None, Limits::DEFAULT, players)
}

/// A reference and its script.
struct Scripted {
    reference: FormId,
    script: FormId,
    form: Arc<Script>,
}

impl Scripted {
    /// The reference with its script, when that has a block for this or cannot be read.
    fn of<A: Around>(forms: Forms<'_>, reference: FormId) -> Option<Self> {
        let script = script_of::<A>(forms, reference)?;
        Self::of_script(forms, reference, script)
    }

    /// The quest with the script that its record names itself, when that has a block for this or cannot be read.
    fn of_quest(forms: Forms<'_>, quest: FormId) -> Option<Self> {
        let script = holder::script(forms, quest)?;
        Self::of_script(forms, quest, script)
    }

    fn of_script(forms: Forms<'_>, reference: FormId, script: FormId) -> Option<Self> {
        let form = Arc::clone(forms.get::<ScriptForm>(script)?.script());
        let runs = form
            .plan
            .as_ref()
            .map_or(true, |plan| plan.has(rules::GAME_MODE));
        runs.then_some(Self {
            reference,
            script,
            form,
        })
    }

    /// Runs the block once and returns how much it took: its steps, and one for beginning. The variables stay in the
    /// state under `reference` and `script`, so they are there at the next run. `on` is whom a function is called on when
    /// the script names none.
    fn run_kept<A: Around>(
        &self,
        change: &mut Change<'_, A::Event>,
        functions: &FunctionTable,
        on: Option<FormId>,
        limits: Limits,
        players: &Players,
    ) -> u32 {
        let mut change = change.for_script(self.reference);
        let origin = change.origin().clone();
        let (steps, stop) = match &self.form.plan {
            Ok(plan) => {
                let mut host = InPlay::<A> {
                    change: RefCell::new(change),
                    origin,
                    functions,
                    players,
                    on,
                    form: &self.form,
                    own: Own::Kept {
                        reference: self.reference,
                        script: self.script,
                    },
                };
                let references = &self.form.references;
                let ran = run(plan, references, rules::GAME_MODE, limits, &mut host);
                change = host.change.into_inner();
                (ran.steps, ran.stop)
            }
            Err(none) => {
                let why = Why::NoProgram(*none);
                (0, Some(Stop { place: 0, why }))
            }
        };
        if let Some(stop) = stop {
            note(&mut change, self.script, stop);
        }
        steps + 1
    }
}

impl<A: Around> GameMode<A> {
    /// The name of the system.
    pub const ID: SystemId = GAME_MODE_ID;

    /// The system for the scripts among these forms, which are those of the plugins. Every reference counts as loaded, which
    /// is right for a world of one place and nothing far away. There is no system when there is no script, because then
    /// nothing can ever run.
    #[must_use]
    pub fn new(functions: impl Into<Arc<FunctionTable>>, forms: Forms<'_>) -> Option<Self> {
        let every = || {
            let ids = A::references(forms).filter(|id| runs_in_a_tick::<A>(forms, *id));
            Loaded::Every(ids.collect())
        };
        Self::with(functions, forms, every)
    }

    /// The same for a world in which only some references are loaded. `loaded` gives them at the start of every tick: those for
    /// which [`runs_in_a_tick`] says yes, each once and in the order of the ids. It follows from the state alone, so every
    /// machine gives the same ones. How long a tick takes depends on them and not on how many references there are.
    #[must_use]
    pub fn of_loaded(
        functions: impl Into<Arc<FunctionTable>>,
        forms: Forms<'_>,
        loaded: impl Fn(&Change<'_, A::Event>) -> Vec<FormId> + Send + Sync + 'static,
    ) -> Option<Self> {
        Self::with(functions, forms, || Loaded::Now(Box::new(loaded)))
    }

    fn with(
        functions: impl Into<Arc<FunctionTable>>,
        forms: Forms<'_>,
        loaded: impl FnOnce() -> Loaded<A::Event>,
    ) -> Option<Self> {
        forms.ids_of::<ScriptForm>().next()?;
        Some(Self {
            functions: functions.into(),
            loaded: loaded(),
            limits: Limits::DEFAULT,
            steps: STEPS_OF_A_TICK,
        })
    }

    /// The references whose scripts have their turn in this tick, in the order of their ids.
    fn whose_turn(&self, change: &Change<'_, A::Event>) -> Vec<FormId> {
        match &self.loaded {
            Loaded::Now(loaded) => loaded(change),
            Loaded::Every(placed) => {
                let forms = change.forms();
                let made = A::made(forms).filter(|id| runs_in_a_tick::<A>(forms, *id));
                let mut every: Vec<_> = placed.iter().copied().chain(made).collect();
                every.sort_unstable();
                every
            }
        }
    }

    /// Runs one script and returns how much of the tick that took: its steps, and one for beginning. A reference that is
    /// not in the world takes nothing: a script of this tick can have taken it away.
    fn one(&self, change: &mut Change<'_, A::Event>, of: FormId, players: &Players) -> u32 {
        if !A::is_placed(change, of) {
            return 0;
        }
        let Some(it) = Scripted::of::<A>(change.forms(), of) else {
            return 0;
        };
        it.run_kept::<A>(
            change,
            &self.functions,
            Some(it.reference),
            self.limits,
            players,
        )
    }
}

impl<A: Around> SimSystem<A::Event> for GameMode<A> {
    fn id(&self) -> SystemId {
        Self::ID
    }

    fn access(&self) -> Access {
        Access::new().runs_scripts()
    }

    fn run(&self, change: &mut Change<'_, A::Event>) {
        let all = self.whose_turn(change);
        // The one that was to be the first can have gone. Then the next one after it is.
        let first = next(change).map_or(0, |next| all.partition_point(|id| *id < next));
        let (last, begin) = all.split_at(first);
        // Nothing that a script does changes who is here.
        let players = A::players(change);
        let mut left = self.steps;
        let mut waits = None;
        for reference in begin.iter().chain(last) {
            if left == 0 {
                waits = Some(*reference);
                break;
            }
            left = left.saturating_sub(self.one(change, *reference, &players));
        }
        begin_at(change, waits);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::capabilities::SoundPlayed;
    use crate::stores::variables::VARIABLES;
    use crate::testing::{Game, Places, change};
    use crate::vm::{Held, NoProgram};
    use crate::{ScriptEvent, Value};
    use nvdata_testkit::plugin_file::RecordSpec;
    use nvsim_core::Stores;
    use nvsim_testkit::script::{Arg, Line, On, Part, Script, Var, count, num, scripted, set};
    use nvsim_testkit::{id, placed};

    /// The references with the ids 10 to 1A, each with the script `made`.
    fn game(made: &Script) -> Game {
        let mut records = vec![made.record(0x20), scripted(7, 0x20)];
        records.extend((0x10..=0x1A).map(|local| placed(local, 7, [0.0; 3])));
        Game::new(&[("Base.esm", &[], &records)])
    }

    /// One tick with room for this many steps, and what was said.
    fn tick(game: &Game, stores: &mut Stores, steps: u32) -> Vec<ScriptEvent> {
        let system = GameMode::<Places>::new(crate::built_in(), Forms::new(&game.table));
        let system = GameMode {
            steps,
            ..system.unwrap()
        };
        change(stores, |change| SimSystem::run(&system, change)).1
    }

    /// One tick in which only these are loaded, with room for this many steps.
    fn tick_of(game: &Game, stores: &mut Stores, steps: u32, loaded: &[FormId]) {
        let loaded = loaded.to_vec();
        let forms = Forms::new(&game.table);
        let system =
            GameMode::<Places>::of_loaded(crate::built_in(), forms, move |_| loaded.clone());
        let system = GameMode {
            steps,
            ..system.unwrap()
        };
        change(stores, |change| SimSystem::run(&system, change));
    }

    /// The references that have counted, with how far.
    fn counted(stores: &Stores) -> Vec<(u32, Held)> {
        let all = stores.get(VARIABLES).iter();
        all.map(|(id, all)| (id.local().get(), all.get(1)))
            .collect()
    }

    #[test]
    fn a_tick_without_room_goes_on_with_the_rest_in_the_next_one() {
        // Four steps and one for the reference. The world of these tests has no reference with an odd id.
        let script = Script::new().int("n").block(rules::GAME_MODE, [count("n")]);
        let game = game(&script);
        let mut stores = game.stores();
        let n = |times: [f64; 6]| {
            let all = (0x10..).step_by(2).zip(times);
            let ran = all.filter(|(_, times)| *times > 0.0);
            ran.map(|(local, times)| (local, Held::Number(times)))
                .collect::<Vec<_>>()
        };
        // 5 for the first, nothing for the one that is not there, 5 for the next one, which ends all the same.
        let said = tick(&game, &mut stores, 7);
        assert_eq!(said, [ScriptEvent::Waits(id(0, 0x13))]);
        assert_eq!(counted(&stores), n([1.0, 1.0, 0.0, 0.0, 0.0, 0.0]));
        // It goes on there, round to the start, and says nothing new.
        assert_eq!(tick(&game, &mut stores, 24), []);
        assert_eq!(counted(&stores), n([2.0, 1.0, 1.0, 1.0, 1.0, 1.0]));
        // With room for all, each runs once, whichever is first.
        assert_eq!(tick(&game, &mut stores, 1000), []);
        assert_eq!(counted(&stores), n([3.0, 2.0, 2.0, 2.0, 2.0, 2.0]));
        assert_eq!(
            tick(&game, &mut stores, 1),
            [ScriptEvent::Waits(id(0, 0x11))]
        );
    }

    #[test]
    fn only_what_is_loaded_runs_and_goes_on_with_what_it_had() {
        let script = Script::new().int("n").block(rules::GAME_MODE, [count("n")]);
        let game = game(&script);
        let mut stores = game.stores();
        let [one, other] = [0x10, 0x14].map(|local| id(0, local));
        for loaded in [&[one, other][..], &[other], &[], &[one]] {
            tick_of(&game, &mut stores, 1000, loaded);
        }
        let two = Held::Number(2.0);
        assert_eq!(counted(&stores), [(0x10, two), (0x14, two)]);
        // The reference of the last one is in no world, and that of the first has no script.
        let ids = [0x10, 0x11, 0x20].map(|local| id(0, local));
        let forms = Forms::new(&game.table);
        assert_eq!(
            ids.map(|id| runs_in_a_tick::<Places>(forms, id)),
            [true, true, false]
        );
    }

    #[test]
    fn nobody_waits_for_ever_when_every_tick_is_full_and_the_loaded_ones_change() {
        let script = Script::new().int("n").block(rules::GAME_MODE, [count("n")]);
        let game = game(&script);
        let mut stores = game.stores();
        let ids: Vec<_> = (0x10..=0x1A).step_by(2).map(|local| id(0, local)).collect();
        let times = |stores: &Stores, id| match stores.get(VARIABLES).get(id).map(|it| it.get(1)) {
            Some(Held::Number(times)) => times,
            _ => 0.0,
        };
        let mut rng = nvdata_testkit::rng::Rng::new(9);
        // For each: whether it is loaded, and since how many ticks it is without its turn.
        let mut all: Vec<_> = ids.iter().map(|id| (*id, true, 0)).collect();
        let mut longest = 0;
        for _ in 0..2000 {
            // Some come and go again and again, and the others stay.
            for (_, is_loaded, waits) in all.iter_mut().step_by(2) {
                *is_loaded = rng.below(3) > 0;
                *waits = if *is_loaded { *waits } else { 0 };
            }
            let loaded: Vec<_> = all.iter().filter(|it| it.1).map(|it| it.0).collect();
            let before: Vec<_> = ids.iter().map(|id| times(&stores, *id)).collect();
            // There is room for one script.
            tick_of(&game, &mut stores, 1, &loaded);
            for ((id, is_loaded, waits), before) in all.iter_mut().zip(before) {
                let has_run = times(&stores, *id) > before;
                *waits = if has_run || !*is_loaded {
                    0
                } else {
                    *waits + 1
                };
                longest = longest.max(*waits);
            }
        }
        // In the worst case each of the five others comes first once.
        assert!((3..=5).contains(&longest), "{longest}");
    }

    #[test]
    fn a_variable_of_another_reference_is_its_own() {
        // Every script raises the variable of the last reference, and asks an object without a script at the end.
        let last = Var::Of(On::Form(0x1A), 1);
        let one_more = vec![Part::Var(last), num("1"), nvsim_testkit::script::op("+")];
        let script = Script::new().int("n").block(
            rules::GAME_MODE,
            [
                Line::Set(last, one_more),
                set("n", [Part::Var(Var::Of(On::Form(0x20), 1))]),
            ],
        );
        let game = game(&script);
        let mut stores = game.stores();
        let said = tick(&game, &mut stores, 1000);
        assert_eq!(counted(&stores), [(0x1A, Held::Number(6.0))]);
        let ScriptEvent::Stopped(stopped) = &said[0] else {
            panic!("{said:?}")
        };
        assert_eq!(stopped.stop.why, Why::NoScript(id(0, 0x20)));
        assert_eq!(said.len(), 1, "six stops at one place are said once");
    }

    /// Two functions that nobody has, with numbers that no page gave.
    const PLAYERS_AND_DOMAINS: &str = r#"
origin = "example"
[[function]]
name = "MadeUpRingAll"
opcode = 0xFF50
returns = "nothing"
source = "synthetic"
summary = "Rings at everybody who gets a gift of the one on whom it is called."
needs = ["sound"]
built = true

[[function]]
name = "MadeUpStageAndCount"
opcode = 0xFF51
returns = "int"
source = "synthetic"
summary = "Gives ten times the stage of a quest, and how many of it the first player has."
params = [{ name = "quest", type = "form" }]
needs = ["quests", "inventory"]
built = true
"#;

    #[test]
    fn a_script_of_a_tick_reaches_everyone_who_plays_and_every_domain() {
        let group = nvdata_script::parse_group("made_up", PLAYERS_AND_DOMAINS).unwrap();
        let rows = nvdata_script::Catalogue::from_groups(vec![group]);
        let mut table = FunctionTable::new(rows, &crate::capabilities::WITH_A_TRAIT);
        table.register("MadeUpRingAll", |ctx, _| {
            for one in ctx.who_gets(ctx.reference()?) {
                ctx.sound()?.play(id(0, 7), Some(one));
            }
            Ok(Value::Nothing)
        });
        table.register("MadeUpStageAndCount", |ctx, args| {
            let quest = crate::form_at(args, 0, "quest")?;
            let stage = ctx.quests()?.stage(quest)?.unwrap_or(0);
            let count = ctx.inventory()?.count(id(0, 0x30), quest)?;
            Ok(Value::Int(10 * stage + i64::from(count)))
        });
        let quest = vec![Arg::Ref(On::Form(7))];
        let script = Script::new().int("n").block(
            rules::GAME_MODE,
            [
                // No plugin has the player.
                Line::Call(On::Form(0x14), 0xFF50, vec![]),
                set("n", [Part::Call(On::Own, 0xFF51, quest)]),
            ],
        );
        let records = [
            script.record(0x20),
            scripted(7, 0x20),
            placed(0x10, 7, [0.0; 3]),
        ];
        let game = Game::new(&[("Base.esm", &[], &records)]);
        let mut stores = game.stores();
        let system = GameMode::<Places>::new(table, Forms::new(&game.table)).unwrap();
        let said = change(&mut stores, |change| SimSystem::run(&system, change)).1;
        let sound = id(0, 7);
        let rang = [0x30, 0x31].map(|local| {
            let at = Some(id(0, local));
            ScriptEvent::SoundPlayed(SoundPlayed { sound, at })
        });
        assert_eq!(said, rang);
        assert_eq!(counted(&stores), [(0x10, Held::Number(74.0))]);
    }

    #[test]
    fn a_game_without_a_script_has_no_system() {
        let game = Game::new(&[("Base.esm", &[], &[placed(0x10, 7, [0.0; 3])])]);
        let system = GameMode::<Places>::new(crate::built_in(), Forms::new(&game.table));
        assert!(system.is_none());
    }

    const QUEST: u32 = 0x40;

    /// A quest that names the script `made` itself, with the record of the script, compiled or not.
    fn quest_with(made: &Script, compiled: bool) -> Game {
        let record = if compiled {
            made.record(0x20)
        } else {
            made.record_with(0x20, None)
        };
        let quest = RecordSpec::new(b"QUST", QUEST).sub(b"SCRI", &0x20_u32.to_le_bytes());
        Game::new(&[("Base.esm", &[], &[record, quest])])
    }

    #[test]
    fn a_quest_runs_its_own_script_and_keeps_its_variables() {
        let script = Script::new().int("n").block(rules::GAME_MODE, [count("n")]);
        let game = quest_with(&script, true);
        let mut stores = game.stores();
        let forms = Forms::new(&game.table);
        let quest = id(0, QUEST);
        assert_eq!(quest_script(forms, quest), Some(id(0, 0x20)));
        // The script itself is no quest.
        assert_eq!(quest_script(forms, id(0, 0x20)), None);
        let players = Players::of_a_quest(None, Vec::new());
        let table = crate::built_in();
        for expected in [1.0, 2.0, 3.0] {
            let (steps, said) = change(&mut stores, |change| {
                run_quest::<Places>(change, &table, quest, &players)
            });
            assert!(steps > 0 && said.is_empty(), "{steps} {said:?}");
            let all = stores.get(VARIABLES).get(quest).unwrap();
            assert_eq!(all.get(1), Held::Number(expected), "kept between two runs");
        }
    }

    #[test]
    fn a_quest_without_a_runnable_script_has_none() {
        let script = Script::new().int("n").block(rules::GAME_MODE, [count("n")]);
        let result = Script::new().int("n").result([count("n")]);
        let quest = |local: u32, script: u32| {
            RecordSpec::new(b"QUST", local).sub(b"SCRI", &script.to_le_bytes())
        };
        let records = [
            script.record(0x20),
            result.record(0x21),
            RecordSpec::new(b"QUST", 0x40),
            quest(0x41, 0x20),
            quest(0x42, 0x21),
            quest(0x43, 0x99),
        ];
        let game = Game::new(&[("Base.esm", &[], &records)]);
        let forms = Forms::new(&game.table);
        let found = [0x40, 0x41, 0x42, 0x43].map(|local| quest_script(forms, id(0, local)));
        assert_eq!(found, [None, Some(id(0, 0x20)), None, None]);
    }

    #[test]
    fn a_quest_script_that_cannot_be_read_is_noted_once() {
        let script = Script::new().int("n").block(rules::GAME_MODE, [count("n")]);
        let game = quest_with(&script, false);
        let mut stores = game.stores();
        let quest = id(0, QUEST);
        let forms = Forms::new(&game.table);
        assert_eq!(quest_script(forms, quest), Some(id(0, 0x20)));
        let players = Players::default();
        let table = crate::built_in();
        let run = |stores: &mut Stores| {
            change(stores, |change| {
                run_quest::<Places>(change, &table, quest, &players)
            })
            .1
        };
        let first = run(&mut stores);
        let ScriptEvent::Stopped(stopped) = &first[0] else {
            panic!("{first:?}")
        };
        assert_eq!(stopped.stop.why, Why::NoProgram(NoProgram::NotCompiled));
        assert_eq!(stopped.times, 1);
        assert_eq!(first.len(), 1);
        // A script without a program is said once and not again.
        assert_eq!(run(&mut stores), []);
        assert_eq!(run(&mut stores), []);
    }

    #[test]
    fn a_quest_without_a_script_takes_nothing() {
        let records = [RecordSpec::new(b"QUST", QUEST)];
        let game = Game::new(&[("Base.esm", &[], &records)]);
        let mut stores = game.stores();
        let quest = id(0, QUEST);
        let (steps, said) = change(&mut stores, |change| {
            run_quest::<Places>(change, &crate::built_in(), quest, &Players::default())
        });
        assert_eq!((steps, said.len()), (0, 0));
    }
}
