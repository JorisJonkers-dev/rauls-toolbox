// SPDX-License-Identifier: GPL-3.0-only

//! The scripts of a tick.

use std::cell::RefCell;
use std::marker::PhantomData;
use std::sync::Arc;

use nvdata_resolve::FormId;
use nvsim_core::{Access, Change, Forms, Origin, SimSystem, SystemId};

use crate::capabilities::{EventSound, EventUi, NullLog};
use crate::forms::script::{Script, ScriptForm};
use crate::stores::globals::{GLOBALS, set_global};
use crate::stores::next::{begin_at, next};
use crate::stores::stops::note;
use crate::stores::variables::{set_variable, variable};
use crate::vm::{Held, Host, Limits, Stop, Why, rules, run};
use crate::{Around, BodyCtx, CallError, FunctionTable, Players, Value, script_of};

/// How many steps the scripts of one tick may take together before the rest of them waits for the next tick. The last
/// one that began ends all the same, so a tick can take the steps of one script more. The README has what that costs.
pub const STEPS_OF_A_TICK: u32 = 100_000;

/// Runs the block `GameMode` of every script of a placed reference, once in every tick.
///
/// - **When.** Such a block runs once in every frame in which the reference is loaded and the game goes on:
///   `[documented]`, claims C7 and C9 of `specs/script/language-script-types-and-blocks.md`. A tick is a frame here, the
///   simulation has no menu, and it does not know yet what is loaded, so every reference in the world counts as loaded.
///   One that is disabled runs too, by claim C12, and nothing here can be disabled yet.
/// - **In which order.** In the order of the ids of the references, which is the same on every machine. `[hypothesis]`:
///   no page says it (`observation:script-order-in-a-frame`).
/// - **After a stop.** The script begins again in the next tick. `[hypothesis]`, by the same request.
/// - **How much.** When the scripts have taken [`STEPS_OF_A_TICK`], the rest waits, and the next tick begins with it. So
///   a tick ends, and every script gets its turn. The game has no such rule; it takes a longer frame.
pub struct GameMode<A> {
    functions: FunctionTable,
    /// The references of the plugins that have something to run, in the order of their ids. It follows from the plugins
    /// and never changes.
    placed: Vec<Scripted>,
    limits: Limits,
    steps: u32,
    around: PhantomData<fn() -> A>,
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
}

impl GameMode<()> {
    /// The name of the system.
    pub const ID: SystemId = SystemId("script.game_mode");
}

impl<A: Around> GameMode<A> {
    /// The system for the scripts among these forms, which are those of the plugins. There is none when they have no
    /// script, because then nothing can ever run.
    #[must_use]
    pub fn new(functions: FunctionTable, forms: Forms<'_>) -> Option<Self> {
        forms.ids_of::<ScriptForm>().next()?;
        let placed = A::references(forms).filter_map(|id| Scripted::of::<A>(forms, id));
        Some(Self {
            functions,
            placed: placed.collect(),
            limits: Limits::DEFAULT,
            steps: STEPS_OF_A_TICK,
            around: PhantomData,
        })
    }

    /// Runs one script and returns how much of the tick that took: its steps, and one for beginning. A reference that is
    /// not in the world takes nothing.
    fn one(&self, change: &mut Change<'_, A::Event>, it: &Scripted, players: &Players) -> u32 {
        if !A::is_placed(change, it.reference) {
            return 0;
        }
        let mut change = change.for_script(it.reference);
        let origin = change.origin().clone();
        let (steps, stop) = match &it.form.plan {
            Ok(plan) => {
                let mut host = InPlay::<A> {
                    change: RefCell::new(change),
                    origin,
                    functions: &self.functions,
                    players,
                    it,
                };
                let references = &it.form.references;
                let ran = run(plan, references, rules::GAME_MODE, self.limits, &mut host);
                change = host.change.into_inner();
                (ran.steps, ran.stop)
            }
            Err(none) => {
                let why = Why::NoProgram(*none);
                (0, Some(Stop { place: 0, why }))
            }
        };
        if let Some(stop) = stop {
            note(&mut change, it.script, stop);
        }
        steps + 1
    }
}

impl<A: Around> SimSystem<A::Event> for GameMode<A> {
    fn id(&self) -> SystemId {
        GameMode::ID
    }

    fn access(&self) -> Access {
        Access::new().runs_scripts()
    }

    fn run(&self, change: &mut Change<'_, A::Event>) {
        let forms = change.forms();
        let made = A::references(forms).filter(|id| id.is_run_time());
        let made: Vec<Scripted> = made.filter_map(|id| Scripted::of::<A>(forms, id)).collect();
        let mut all: Vec<&Scripted> = self.placed.iter().chain(&made).collect();
        all.sort_by_key(|it| it.reference);

        let first = next(change).map_or(0, |id| all.partition_point(|it| it.reference < id));
        let (last, begin) = all.split_at(first);
        // Nothing that a script does changes who is here.
        let players = A::players(change);
        let mut left = self.steps;
        let mut waits = None;
        for it in begin.iter().chain(last) {
            if left == 0 {
                waits = Some(it.reference);
                break;
            }
            left = left.saturating_sub(self.one(change, it, &players));
        }
        begin_at(change, waits);
    }
}

/// The state of the simulation, for one script. What the script does carries its reference as the origin.
struct InPlay<'c, 'w, A: Around> {
    change: RefCell<Change<'w, A::Event>>,
    origin: Origin,
    functions: &'c FunctionTable,
    players: &'c Players,
    it: &'c Scripted,
}

impl<A: Around> InPlay<'_, '_, A> {
    /// The reference and the script of which a variable is asked, and whether they are the ones that run.
    fn whose(&self, of: Option<FormId>) -> Result<(FormId, FormId), Why> {
        let Some(of) = of else {
            return Ok((self.it.reference, self.it.script));
        };
        let script = script_of::<A>(self.change.borrow().forms(), of);
        Ok((of, script.ok_or(Why::NoScript(of))?))
    }
}

impl<A: Around> Host for InPlay<'_, '_, A> {
    fn variable(&self, of: Option<FormId>, index: u32) -> Result<Held, Why> {
        let (reference, script) = self.whose(of)?;
        let change = self.change.borrow();
        let declared = if of.is_none() {
            self.it.form.variable(index)
        } else {
            let form = change.forms().get::<ScriptForm>(script);
            form.and_then(|form| form.script().variable(index))
        };
        declared.ok_or(Why::NoVariable { of, index })?;
        Ok(variable(&change, reference, script, index))
    }

    fn set_variable(&mut self, of: Option<FormId>, index: u32, value: Held) -> Result<(), Why> {
        let (reference, script) = self.whose(of)?;
        let done = set_variable(self.change.get_mut(), reference, script, index, value);
        done.map_err(|why| match why {
            Why::NoVariable { index, .. } => Why::NoVariable { of, index },
            why => why,
        })
    }

    fn global(&self, global: FormId) -> Result<f32, Why> {
        let change = self.change.borrow();
        let number = change.read(GLOBALS).get(global).copied();
        number.ok_or(Why::NoGlobal(global))
    }

    fn set_global(&mut self, global: FormId, number: f64) -> Result<(), Why> {
        set_global(self.change.get_mut(), global, number)
    }

    fn is_there(&self, form: FormId) -> bool {
        self.change.borrow().forms().record_kind(form).is_some()
    }

    fn functions(&self) -> &FunctionTable {
        self.functions
    }

    fn call(
        &mut self,
        on: Option<FormId>,
        opcode: u32,
        args: &[Value],
    ) -> Result<Value, CallError> {
        let (mut ui, mut sound) = (EventUi::new(&self.change), EventSound::new(&self.change));
        let mut world = A::world(&self.change);
        let mut inventory = A::inventory(&self.change);
        let mut quests = A::quests(&self.change);
        // Nobody reads the lines for the developer yet.
        let mut log = NullLog;
        let mut ctx = BodyCtx::new(&mut log, &self.origin)
            .on(on.unwrap_or(self.it.reference))
            .with_players(self.players)
            .with_ui(&mut ui)
            .with_sound(&mut sound)
            .with_world(&mut world);
        if let Some(inventory) = &mut inventory {
            ctx = ctx.with_inventory(inventory);
        }
        if let Some(quests) = &mut quests {
            ctx = ctx.with_quests(quests);
        }
        self.functions.call_opcode(&mut ctx, opcode, args)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ScriptEvent;
    use crate::capabilities::SoundPlayed;
    use crate::stores::variables::VARIABLES;
    use crate::testing::{Game, Places, change};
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
}
