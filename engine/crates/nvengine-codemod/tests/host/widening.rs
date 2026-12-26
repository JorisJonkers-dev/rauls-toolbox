// SPDX-License-Identifier: GPL-3.0-only

//! The lamp mod of the SDK in a made-up game, in which every lamp has a radius of its own.
//!
//! The rows are those of the function table. What stands behind the two for the radius is made up: they
//! take the lamp that hangs somewhere. In the table that is the reference on which a script calls them,
//! and a mod cannot say that yet.

use std::sync::Arc;

use nvdata_resolve::FormId;
use nvdata_script::{Catalogue, Function};
use nvengine_codemod::{
    Caller, CodeModHost, EngineRows, EventKind, Happened, Limits, ModFiles, News, Offer, Offered,
    Setup, change_data, data_rows, read_data,
};
use nvsim_core::{
    Change, CommandEnvelope, CommandSource, EventRecord, EventSeq, FormKinds, FormTable, Grants,
    Guarded, Level, Permission, Precision, Refusal, Schedule, SimLoop, SimWorld, Start, StoreKey,
    TickClock,
};
use nvsim_moddata::{DataValue, ModDataCommand, ModDataEvent, kept, stores};
use nvsim_script::{CallError, Value};
use nvsim_testkit::{Plugins, id as form, object, placed, schema};

use crate::lamps::{Lamps, MANIFEST};
use crate::made_up::{READ, WRITE, agreed, id, notes};
use crate::native::Native;
use crate::watched::Watched;

const RADII: StoreKey<f32> = StoreKey::new("made-up.radii");

/// A lamp, and something else that can be switched on.
const LAMP: u32 = 0x10;
const FAN: u32 = 0x11;

/// What can be asked of the game.
enum Act {
    Switch(FormId, bool),
    Radius(FormId, f32),
    Data(ModDataCommand),
}

impl From<ModDataCommand> for Act {
    fn from(command: ModDataCommand) -> Self {
        Self::Data(command)
    }
}

impl Guarded for Act {
    fn permission(&self) -> Permission {
        match self {
            Self::Switch(..) => WRITE,
            Self::Radius(..) => Permission::new("light", Level::Write),
            Self::Data(command) => command.permission(),
        }
    }
}

/// What happens in it.
enum Event {
    Switched(FormId, bool),
    Data,
}

impl From<ModDataEvent> for Event {
    fn from(_: ModDataEvent) -> Self {
        Self::Data
    }
}

fn apply(act: &Act, change: &mut Change<'_, Event>) -> Result<Option<FormId>, Refusal> {
    match act {
        Act::Switch(form, on) => {
            change.emit(Event::Switched(*form, *on));
        }
        Act::Radius(lamp, radius) => {
            change.write(RADII).insert(*lamp, *radius);
        }
        Act::Data(command) => return command.apply(change),
    }
    Ok(None)
}

/// The engine as the mod sees it.
struct World<'a>(&'a SimWorld<Act, Event>);

impl EngineRows<Act> for World<'_> {
    fn read(
        &mut self,
        caller: Caller<'_>,
        row: &Function,
        args: &[Value],
    ) -> Result<Value, CallError> {
        if let Some(read) = read_data(kept(self.0.stores()), caller, row, args) {
            return read;
        }
        let [Value::Form(Some(lamp))] = args else {
            panic!("`{}` with {args:?}", row.name);
        };
        let radius = self.0.stores().get(RADII).get(*lamp);
        let radius = radius.map(|radius| Value::Float((*radius).into()));
        radius.ok_or_else(|| CallError::Failed("this is no lamp".to_owned()))
    }

    fn command(&mut self, _: Caller<'_>, row: &Function, args: &[Value]) -> Result<Act, CallError> {
        if let Some(command) = change_data(row, args) {
            return command.map(Act::Data);
        }
        let [Value::Float(radius), Value::Form(Some(lamp))] = args else {
            panic!("`{}` with {args:?}", row.name);
        };
        #[expect(clippy::cast_possible_truncation, reason = "the game keeps 32 bits")]
        let radius = *radius as f32;
        Ok(Act::Radius(*lamp, radius))
    }

    fn has_form(&mut self, form: FormId) -> bool {
        self.0.stores().forms().record_kind(form).is_some()
    }
}

/// What the game has after a tick: the radius of the lamp, the steps that the mod counted for it, and
/// all of its state.
#[derive(Debug, PartialEq)]
pub struct After {
    radius: f32,
    steps: Option<i64>,
    state: String,
}

fn offer() -> Offer {
    let table = Catalogue::builtin().unwrap();
    let light = table.functions();
    let light = light.filter(|row| ["GetRadius", "SetRadius"].contains(&&*row.name));
    let mut rows = data_rows();
    rows.extend(light.cloned());
    assert_eq!(rows.len(), 10);
    let (name, permission) = ("enabled", READ);
    Offer {
        rows,
        events: vec![Offered { name, permission }],
        ..Offer::default()
    }
}

/// Makes a tick for each of these, in which the player switches things on or off, with this program of
/// the mod around it.
pub fn play(mut runtime: Watched, program: &[u8], ticks: &[&[(u32, bool)]]) -> Vec<After> {
    let records = [
        object(1),
        placed(LAMP, 1, [0.0; 3]),
        placed(FAN, 1, [0.0; 3]),
    ];
    let plugins = Plugins::new(&[("Lamps.esp", &[], &records)]);
    let setup = Setup {
        offer: offer(),
        plugins: plugins.order(),
        granted: &agreed(&[(MANIFEST.to_owned(), program)]),
        limits: Limits::DEFAULT,
        profile: &[ModFiles {
            manifest: MANIFEST,
            program,
            came_from: "a page",
        }],
    };
    let started = CodeModHost::start(&mut runtime, &setup);
    assert_eq!(started.not_loaded, []);
    let mut host = started.host;

    let open = |plugin: &_| plugins.open(plugin);
    let kinds = FormKinds::new();
    let (table, _) =
        FormTable::build(&kinds, plugins.order(), plugins.records(), schema(), open).unwrap();
    let table = Arc::new(table);
    let mut start = Start::new(&table);
    stores::register(&mut start);
    let lamp = form(0, LAMP);
    start.store(RADII, [(lamp, 100.0)]);
    let grants = host.grants(Grants::new().with_everything(CommandSource::Input));
    let stores = start.finish().unwrap();
    let world = SimWorld::new(stores, Schedule::new([]).unwrap(), apply, grants, 4).unwrap();
    let mods = host.ids().cloned().collect();
    let mut sim = SimLoop::new(world, TickClock::default(), mods);
    let world = sim.world();
    let opened = host.open_data(&mut World(world), kept(world.stores()), &[].into());
    for command in opened.commands {
        sim.queue(command).unwrap();
    }

    let (mut after, mut read, mut seq) = (Vec::new(), EventSeq(0), 0);
    for switched in ticks {
        for (which, on) in *switched {
            seq += 1;
            let envelope = CommandEnvelope {
                source: CommandSource::Input,
                seq,
                tick: sim.next_tick(),
                command: Act::Switch(form(0, *which), *on),
            };
            sim.queue(envelope).unwrap();
        }
        host.begin(sim.next_tick());
        sim.run(1, |mut stepped| {
            let world = stepped.world;
            let records = world.events().since(read).unwrap();
            let events: Vec<_> = records
                .filter_map(|record| match record.event {
                    Event::Switched(about, on) => Some(EventRecord {
                        tick: record.tick,
                        seq: record.seq,
                        cause: record.cause,
                        origin: record.origin.clone(),
                        event: Happened {
                            kind: EventKind(0),
                            about: Some(about),
                            values: vec![Value::Int(on.into())],
                        },
                    }),
                    Event::Data => None,
                })
                .collect();
            read = world.events().end();
            let news = News {
                events: &events,
                answers: &stepped.report.answers,
                ..News::default()
            };
            let turn = host.deliver(&mut World(world), &news);
            assert_eq!(notes(&turn), [""; 0]);
            let steps = kept(world.stores()).get(&id("lamps"), Some(lamp), "steps");
            after.push(After {
                radius: *world.stores().get(RADII).get(lamp).unwrap(),
                steps: steps.unwrap().map(|steps| match steps {
                    DataValue::Int(steps) => *steps,
                    other => panic!("{other:?}"),
                }),
                state: world.hash(Precision::Exact).to_string(),
            });
            for command in turn.commands {
                stepped.queue(command).unwrap();
            }
        });
    }
    after
}

/// What the tests do with the lamp in turn: five uses, and what counts as none.
pub const USES: [&[(u32, bool)]; 8] = [
    &[(LAMP, true)],
    &[(LAMP, false), (FAN, true)],
    // Twice in one tick is one step.
    &[(LAMP, true), (LAMP, true)],
    &[(LAMP, true)],
    &[(LAMP, true)],
    &[(LAMP, true)],
    &[],
    &[],
];

/// The game with the mod as Rust compiled it for this machine.
pub fn here() -> Vec<After> {
    let runtime = Watched::around(Box::new(Native::<Lamps>::default()));
    play(runtime, b"", &USES)
}

/// The mod is told of a use after its tick, and what it makes of that comes with the next one.
#[test]
fn a_lamp_gets_wider_three_times_and_then_no_more() {
    let after = here();
    let of_lamp: Vec<_> = after.iter().map(|now| (now.radius, now.steps)).collect();
    let (first, second, third) = ((150.0, Some(1)), (225.0, Some(2)), (337.5, Some(3)));
    assert_eq!(
        of_lamp,
        [
            (100.0, None),
            first,
            first,
            second,
            third,
            third,
            third,
            third
        ]
    );
}

#[test]
fn two_hosts_with_the_lamp_mod_have_the_same_state_after_every_tick() {
    assert_eq!(here(), here());
}
