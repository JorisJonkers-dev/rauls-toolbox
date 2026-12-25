// SPDX-License-Identifier: GPL-3.0-only

//! What a mod keeps, in the real simulation: it declares its data, changes it with commands and reads
//! it back, in this game and after a load.

use nvdata_script::Function;
use nvengine_codemod::{
    CodeModHost, Disabled, EngineRows, ModStatus, News, Offer, change_data, data_rows, read_data,
};
use nvsim_core::{Grants, ModId, SimWorld};
use nvsim_game::{Command, Event, Setup, Simulation};
use nvsim_moddata::{DataValue, ModData, kept};
use nvsim_script::{CallError, Value};
use nvsim_testkit::{Plugins, id as form, object, placed, schema};

use crate::made_up::{Files, Journal, MadeUpRuntime, agreed, id, manifest, notes, start_with};

/// The engine as a mod sees it, which has no other rows than those for data.
struct World<'a>(&'a SimWorld<Command, Event>);

impl EngineRows<Command> for World<'_> {
    fn read(&mut self, caller: &ModId, row: &Function, args: &[Value]) -> Result<Value, CallError> {
        let kept = kept(self.0.stores());
        read_data(kept, caller, row, args).expect("a row for data")
    }

    fn command(&mut self, _: &ModId, row: &Function, args: &[Value]) -> Result<Command, CallError> {
        let command = change_data(row, args).expect("a row for data");
        command.map(Command::from)
    }
}

/// A game with mods in it.
pub struct Game {
    pub sim: Simulation,
    pub host: CodeModHost<Command>,
    journal: Journal,
    /// The notes of the last tick.
    pub notes: Vec<String>,
}

impl Game {
    /// A new game with these mods, which all came from `came_from`. Nobody opened their data yet.
    pub fn of(profile: &[Files<'_>], came_from: &str) -> Self {
        Self::behind(profile, came_from, |host| host.grants(Grants::new()))
    }

    /// The same behind this gate.
    fn behind(
        profile: &[Files<'_>],
        came_from: &str,
        gate: impl FnOnce(&CodeModHost<Command>) -> Grants,
    ) -> Self {
        let mut runtime = MadeUpRuntime::default();
        let offer = Offer {
            rows: data_rows(),
            ..Offer::default()
        };
        let granted = agreed(profile);
        let started = start_with(&mut runtime, offer, &granted, profile, came_from);
        assert_eq!(started.not_loaded, []);
        let host = started.host;

        let records = [object(1), placed(0x10, 1, [0.0; 3])];
        let plugins = Plugins::new(&[("Base.esm", &[], &records)]);
        let setup = Setup {
            order: plugins.order().clone(),
            records: plugins.records(),
            schema: schema(),
            plan_digest: [0; 32].into(),
            mods: host.ids().cloned().collect(),
            grants: gate(&host),
            systems: Vec::new(),
        };
        let started = Simulation::start(setup, |plugin| plugins.open(plugin));
        Self {
            sim: started.unwrap().0,
            host,
            journal: runtime.journal,
            notes: Vec::new(),
        }
    }

    /// The same after its first tick, in which every mod got its data.
    pub fn new(profile: &[Files<'_>]) -> Self {
        let mut game = Self::of(profile, "a page");
        let commands = game.host.open_data(&ModData::default());
        game.queue(commands);
        game.tick(&[]);
        assert_eq!((game.saw().len(), game.notes.len()), (0, 0));
        game
    }

    pub fn queue(&mut self, commands: Vec<nvsim_core::CommandEnvelope<Command>>) {
        for command in commands {
            self.sim.sim_mut().queue(command).unwrap();
        }
    }

    /// Makes a tick in which a script calls these functions of mods, each with an input.
    pub fn tick(&mut self, calls: &[(&str, Value)]) {
        let host = &mut self.host;
        let sim = self.sim.sim_mut();
        host.begin(sim.next_tick());
        for (name, input) in calls {
            let mut functions = host.functions();
            let (function, _) = functions.find(|(_, row)| row.name == *name).expect(name);
            drop(functions);
            let world = &mut World(sim.world());
            host.call_function(world, function, std::slice::from_ref(input))
                .unwrap();
        }
        let mut said = Vec::new();
        sim.run(1, |mut stepped| {
            let news = News {
                answers: &stepped.report.answers,
                ..News::default()
            };
            let turn = host.deliver(&mut World(stepped.world), &news);
            said = notes(&turn);
            for command in turn.commands {
                stepped.queue(command).unwrap();
            }
        });
        self.notes = said;
    }

    /// What the mods saw since the last time.
    pub fn saw(&self) -> Vec<String> {
        self.journal.take()
    }

    pub fn status(&self, mod_: &str) -> ModStatus {
        self.host.get(&id(mod_)).unwrap().status()
    }

    /// The number of the game that the mod keeps under `visits`.
    pub fn visits(&self, mod_: &str) -> Option<i64> {
        let kept = kept(self.sim.sim().world().stores());
        match kept.get(&id(mod_), None, "visits") {
            Ok(Some(DataValue::Int(visits))) => Some(*visits),
            _ => None,
        }
    }
}

/// What a mod declares: `visits` and `words` of the game, and `mood` of each form.
pub const VALUES: &str = "visits = { kind = \"int\" }\nwords = { kind = \"text\" }\n\
                          mood = { kind = \"text\", each = \"form\" }\n";

/// The manifest of a mod with this data, and with functions that take a text or a number.
pub fn keeps(id: &str, schema: u32, values: &str, more: &str) -> String {
    let function = |name: &str, ty: &str| {
        format!(
            "[[function]]\nname = \"{name}\"\nsummary = \"\"\nreturns = \"nothing\"\n\
             params = [{{ name = \"input\", type = \"{ty}\" }}]\n"
        )
    };
    let functions = function("Keep", "int") + &function("Read", "int") + &function("Fail", "int");
    manifest(
        id,
        &format!(
            "permissions = [\"mod_data.read\", \"mod_data.write\"]\n{functions}\
             [data]\nschema = {schema}\n[data.values]\n{values}{more}"
        ),
    )
}

const PROGRAM: &[u8] = b"[Keep]\ncall SetModDataInt visits input\n\
    [Read]\ncall ModDataInt visits\n\
    [Fail]\ncall SetModDataInt visits input\nremember\nfail";

#[test]
fn what_a_mod_keeps_is_there_in_the_next_tick_and_a_call_that_fails_changes_nothing() {
    let mut game = Game::new(&[(keeps("made-up", 1, VALUES, ""), PROGRAM)]);
    let (keep, read, fail) = ("made-up:Keep", "made-up:Read", "made-up:Fail");
    let int = Value::Int;
    game.tick(&[(keep, int(5)), (read, int(0))]);
    // The mod sees how it was until the command is applied, and never hears of the one that opened
    // its data.
    assert_eq!(
        game.saw(),
        [
            "made-up: SetModDataInt = ticket 2",
            "made-up: ModDataInt = Int(0)",
        ]
    );
    game.tick(&[(read, int(0)), (fail, int(9))]);
    assert_eq!(
        game.saw(),
        [
            "made-up: ModDataInt = Int(0)",
            "made-up: SetModDataInt = ticket 3",
            "made-up: remembers 1",
            "made-up: tick 3; ticket 2 applied in 3; missing",
        ]
    );
    // The memory of the mod is gone with the call that failed. What it kept is not.
    game.tick(&[(read, int(0)), (fail, int(9)), (read, int(0))]);
    assert_eq!(
        game.saw(),
        [
            "made-up: ModDataInt = Int(5)",
            "made-up: SetModDataInt = ticket 4",
            "made-up: remembers 1",
            "made-up: ModDataInt = Int(5)",
            "made-up: tick 4; missing",
        ]
    );
    assert_eq!(game.visits("made-up"), Some(5));
}

#[test]
fn a_mod_sees_and_changes_its_own_data_also_when_another_one_calls_it() {
    let uses = "[Keep]\ncall SetModDataInt visits input\n\
                [Read]\ncall ModDataInt visits\ncall one:Read 0";
    let mut game = Game::new(&[
        (keeps("one", 1, VALUES, ""), PROGRAM),
        (
            keeps("two", 1, VALUES, "[depends]\none = \"1.0\"\n"),
            uses.as_bytes(),
        ),
    ]);
    let [one, two] = [("one:Keep", Value::Int(1)), ("two:Keep", Value::Int(2))];
    game.tick(&[one, two]);
    game.tick(&[]);
    game.saw();
    game.tick(&[("two:Read", Value::Int(0))]);
    assert_eq!(
        game.saw(),
        [
            "two: ModDataInt = Int(2)",
            "one: ModDataInt = Int(1)",
            "two: one:Read = Nothing",
        ]
    );
    assert_eq!((game.visits("one"), game.visits("two")), (Some(1), Some(2)));
}

/// What a mod gets to know when it calls these rows, and then in the tick after the next.
fn told(steps: &[&str]) -> Vec<String> {
    let mut all = Vec::new();
    for step in steps {
        let program = format!("[Keep]\ncall {step}");
        let profile = [(keeps("made-up", 1, VALUES, ""), program.as_bytes())];
        let mut game = Game::new(&profile);
        game.tick(&[("made-up:Keep", Value::Int(1))]);
        game.tick(&[]);
        all.push(game.saw().join(" | ").replace("made-up: ", ""));
    }
    all
}

#[test]
fn what_a_mod_did_not_declare_like_that_is_refused_with_a_reason() {
    let form = form(0, 0x10).as_u64();
    let reads = [
        (
            "ModDataInt other",
            "the mod declared no data with the name `other`",
        ),
        (
            "ModDataInt words",
            "`words` is a text, and not a whole number",
        ),
        (
            "HasModData mood",
            "`mood` is kept for each form, and no form was named",
        ),
        ("ModDataText mood -1", "this number is of no form"),
    ];
    for (row, reason) in reads {
        let [told] = &told(&[row])[..] else {
            unreachable!()
        };
        assert!(
            told.starts_with("refused: ") && told.ends_with(reason),
            "{told}"
        );
    }
    let long = format!("SetModDataText words {}", "w".repeat(80));
    let writes = [
        (
            "SetModDataInt words 1",
            "`words` is a text, and not a whole number",
        ),
        (
            "SetModDataInt visits 1 7",
            "`visits` is one value for the game, and a form was named",
        ),
        (
            "SetModDataText mood calm 153",
            "there is no form with the id 00000099",
        ),
        (&long, "the mod can keep 60 bytes, and no more"),
    ];
    for (row, reason) in writes {
        let [told] = &told(&[row])[..] else {
            unreachable!()
        };
        assert!(
            told.ends_with(&format!("ticket 2 refused, {reason}")),
            "{told}"
        );
    }
    let fine = format!("SetModDataText mood calm {form}");
    let has = format!("HasModData mood {form}");
    assert_eq!(
        told(&[&fine, &has]),
        [
            "SetModDataText = ticket 2 | tick 3; ticket 2 applied in 3",
            "HasModData = Int(0)",
        ]
    );
}

#[test]
fn a_mod_whose_data_nobody_opened_does_not_run() {
    let needs = "[depends]\nmade-up = \"1.0\"\n";
    let mut game = Game::of(
        &[
            (keeps("made-up", 1, VALUES, ""), PROGRAM),
            (manifest("uses", needs), b""),
        ],
        "a page",
    );
    game.tick(&[("made-up:Keep", Value::Int(1))]);
    assert_eq!(game.saw(), [""; 0]);
    let why = "nobody opened it before the first tick".to_owned();
    let disabled = ModStatus::Disabled(Disabled::Data(why));
    assert_eq!(game.status("made-up"), disabled);
    assert_eq!(
        game.notes[..2],
        [
            "[made-up] the mod is disabled until the next start: it cannot use its data: nobody opened it before the \
             first tick",
            "[uses] the mod is disabled until the next start: it needs `made-up`, which is disabled",
        ]
    );
}

#[test]
fn a_mod_is_disabled_when_the_simulation_refuses_to_open_its_data() {
    let profile = [(keeps("made-up", 1, VALUES, ""), PROGRAM)];
    let mut game = Game::behind(&profile, "a page", |_| Grants::new());
    let commands = game.host.open_data(&ModData::default());
    game.queue(commands);
    game.tick(&[]);
    assert_eq!(
        game.notes,
        [
            "[made-up] the mod is disabled until the next start: it cannot use its data: the permission \
             `mod_data.write` is missing"
        ]
    );
    assert_eq!(game.saw(), [""; 0]);
}
