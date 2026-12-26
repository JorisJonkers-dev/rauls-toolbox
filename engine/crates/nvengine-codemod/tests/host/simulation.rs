// SPDX-License-Identifier: GPL-3.0-only

//! The host around the ticks of the real simulation: what a mod sends goes through the gate, is
//! applied in the next tick, and comes back as an answer, an event and a changed row.

use nvdata_resolve::FormId;
use nvdata_script::Function;
use nvengine_codemod::{Caller, CodeModHost, EngineRows, EventKind, Happened, News, RowKind};
use nvsim_core::{
    Change, EventRecord, EventSeq, Forms, Grants, Projection, Refusal, Schedule, SimLoop, SimWorld,
    StoreKey, Stores, TickClock,
};
use nvsim_script::{CallError, Value};

use crate::made_up::{Running, SetCount, asks_for_all, notes, rows, set_count};

const COUNTS: StoreKey<u64> = StoreKey::new("made-up.counts");

/// The event of the made-up game: a form has a new count.
struct Counted(FormId, u64);

fn form(which: i64) -> FormId {
    FormId::from_parts(0, u32::try_from(which).unwrap()).unwrap()
}

fn int(count: u64) -> Value {
    Value::Int(i64::try_from(count).unwrap())
}

fn apply(command: &SetCount, change: &mut Change<'_, Counted>) -> Result<Option<FormId>, Refusal> {
    let Ok(count) = u64::try_from(command.count) else {
        let reason = "a count cannot be below zero".to_owned();
        return Err(Refusal::Impossible { reason });
    };
    let form = form(command.which);
    let made = change.write(COUNTS).insert(form, count).is_none();
    change.emit(Counted(form, count));
    Ok(made.then_some(form))
}

/// The rows of the counts, as mods get them.
struct Counts;

impl Projection for Counts {
    type Value = u64;
    type Row = Vec<Value>;
    const STORE: StoreKey<u64> = COUNTS;

    fn row(_: FormId, count: &u64, _: Forms<'_>) -> Vec<Value> {
        vec![int(*count)]
    }
}

/// The engine as a mod sees it: the world after the tick.
struct World<'a>(&'a SimWorld<SetCount, Counted>);

impl EngineRows<SetCount> for World<'_> {
    fn read(&mut self, _: Caller<'_>, _: &Function, args: &[Value]) -> Result<Value, CallError> {
        let which = args[0].as_int().unwrap();
        let count = self.0.stores().get(COUNTS).get(form(which));
        Ok(int(count.copied().unwrap_or(0)))
    }

    fn command(
        &mut self,
        _: Caller<'_>,
        _: &Function,
        args: &[Value],
    ) -> Result<SetCount, CallError> {
        set_count(args)
    }

    fn has_form(&mut self, _: FormId) -> bool {
        true
    }
}

/// Makes three ticks with two mods around them, behind this gate. In the first tick a script calls a
/// function of the first mod, which sends two commands. Gives what the mods saw.
fn play(gate: impl FnOnce(&CodeModHost<SetCount>) -> Grants) -> Vec<String> {
    let sends = b"call CountOf 1\n[Half]\ncall SetCount 1 5\ncall SetCount 2 -5\ngive 0.5";
    let mut running = Running::new(&[
        (asks_for_all("sends", ""), sends),
        (asks_for_all("listens", ""), b""),
    ]);
    let host = &mut running.host;
    let functions = host.functions();
    let half = functions.map(|(id, _)| id).nth(rows().len()).unwrap();

    let mut stores = Stores::new();
    stores.add(COUNTS).unwrap();
    let schedule = Schedule::new([]).unwrap();
    let world = SimWorld::new(stores, schedule, apply, gate(host), 4).unwrap();
    let (mut counts, _) = world.subscribe::<Counts>();
    let mods = host.ids().cloned().collect();
    let mut sim = SimLoop::new(world, TickClock::default(), mods);
    let mut read = EventSeq(0);
    for tick in 1..=3 {
        host.begin(sim.next_tick());
        if tick == 1 {
            let world = &mut World(sim.world());
            host.call_function(world, half, &[Value::Float(0.0)])
                .unwrap();
        }
        sim.run(1, |mut stepped| {
            let world = stepped.world;
            let records = world.events().since(read).unwrap();
            let events: Vec<_> = records
                .map(|record| EventRecord {
                    tick: record.tick,
                    seq: record.seq,
                    cause: record.cause,
                    origin: record.origin.clone(),
                    event: Happened {
                        kind: EventKind(0),
                        about: Some(record.event.0),
                        values: vec![int(record.event.1)],
                    },
                })
                .collect();
            read = world.events().end();
            let news = News {
                events: &events,
                changes: &[(RowKind(0), world.project(&mut counts))],
                answers: &stepped.report.answers,
            };
            let turn = host.deliver(&mut World(world), &news);
            assert_eq!(notes(&turn), [""; 0]);
            for command in turn.commands {
                stepped.queue(command).unwrap();
            }
        });
    }
    running.saw()
}

#[test]
fn what_a_mod_sends_is_applied_in_the_next_tick_and_comes_back_as_an_answer_and_as_news() {
    assert_eq!(
        play(|host| host.grants(Grants::new())),
        [
            "sends: SetCount = ticket 1",
            "sends: SetCount = ticket 2",
            "sends: tick 2; ticket 1 applied in 2; ticket 2 refused, a count cannot be below zero; \
             event [Int(5)]; row Added([Int(5)])",
            "sends: CountOf = Int(5)",
            "listens: tick 2; event [Int(5)]; row Added([Int(5)])",
        ]
    );
}

/// The host lets a command go because the mod has the permission of the row. The gate of the
/// simulation asks again, with grants of its own.
#[test]
fn the_gate_refuses_a_command_of_a_mod_without_a_grant() {
    let missing = "refused, the permission `world.write` is missing";
    assert_eq!(
        play(|_| Grants::new()),
        [
            "sends: SetCount = ticket 1".to_owned(),
            "sends: SetCount = ticket 2".to_owned(),
            format!("sends: tick 2; ticket 1 {missing}; ticket 2 {missing}"),
            "sends: CountOf = Int(0)".to_owned(),
        ]
    );
}
