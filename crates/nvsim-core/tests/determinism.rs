// SPDX-License-Identifier: GPL-3.0-only

//! The same commands give the same state after every tick, however the world was put together and in whatever order
//! the commands arrived. This goes through the public API only, as a game crate uses it.

use nvdata_resolve::FormId;
use nvsim_core::{
    Access, Answered, Change, CommandEnvelope, CommandSource, EventRecord, Gate, HashState, Origin,
    PeerId, Precision, Refusal, Schedule, SimLoop, SimSystem, SimWorld, StateHash, StoreKey,
    Stores, SystemId, Tick, TickClock,
};
use proptest::prelude::*;

/// How high a thing hangs. Machines may differ in its last bit.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Height(f32);

impl HashState for Height {
    fn hash_state(&self, hash: &mut StateHash) {
        hash.rounded(self.0, 1.0 / 256.0);
    }
}

const HEIGHTS: StoreKey<Height> = StoreKey::new("made-up.heights");
const AIRBORNE: StoreKey<u32> = StoreKey::new("made-up.airborne");
const THINGS: u32 = 8;

fn form(local: u32) -> FormId {
    FormId::from_parts(2, local).unwrap()
}

#[derive(Debug, Clone, PartialEq)]
enum Order {
    Lift(u32, u8),
    Put(u32),
    Take(u32),
}

#[derive(Debug, Clone, PartialEq)]
enum Happened {
    Lifted(FormId),
    Landed(FormId),
    Counted(u32),
}

fn apply(order: &Order, change: &mut Change<'_, Happened>) -> Result<Option<FormId>, Refusal> {
    let gone = || Refusal::Impossible {
        reason: "there is no such thing".to_owned(),
    };
    match *order {
        Order::Lift(local, quarters) => {
            let mut heights = change.write(HEIGHTS);
            let height = heights.get_mut(form(local)).ok_or_else(gone)?;
            height.0 += f32::from(quarters) * 0.25;
            change.emit(Happened::Lifted(form(local)));
            Ok(None)
        }
        Order::Put(local) => {
            if change.read(HEIGHTS).get(form(local)).is_some() {
                return Err(Refusal::Impossible {
                    reason: "it is there already".to_owned(),
                });
            }
            change.write(HEIGHTS).insert(form(local), Height(0.0));
            Ok(Some(form(local)))
        }
        Order::Take(local) => {
            change.write(HEIGHTS).remove(form(local)).ok_or_else(gone)?;
            Ok(None)
        }
    }
}

/// Lets everything that hangs sink by a quarter.
struct Sink;

impl SimSystem<Happened> for Sink {
    fn id(&self) -> SystemId {
        SystemId("sink")
    }

    fn access(&self) -> Access {
        Access::new().writes(HEIGHTS)
    }

    fn run(&self, change: &mut Change<'_, Happened>) {
        let hanging: Vec<FormId> = change
            .read(HEIGHTS)
            .iter()
            .filter(|(_, height)| height.0 > 0.0)
            .map(|(id, _)| id)
            .collect();
        for id in hanging {
            let mut landed = false;
            if let Some(height) = change.write(HEIGHTS).get_mut(id) {
                height.0 = (height.0 - 0.25).max(0.0);
                landed = height.0 == 0.0;
            }
            if landed {
                change.emit(Happened::Landed(id));
            }
        }
    }
}

/// Counts what hangs, after it sank.
struct Count;

impl SimSystem<Happened> for Count {
    fn id(&self) -> SystemId {
        SystemId("count")
    }

    fn access(&self) -> Access {
        Access::new().reads(HEIGHTS).writes(AIRBORNE)
    }

    fn run(&self, change: &mut Change<'_, Happened>) {
        let hanging = change
            .read(HEIGHTS)
            .iter()
            .filter(|(_, height)| height.0 > 0.0)
            .count();
        let hanging = u32::try_from(hanging).unwrap_or(u32::MAX);
        if change.write(AIRBORNE).insert(form(0), hanging) != Some(hanging) {
            change.emit(Happened::Counted(hanging));
        }
    }
}

/// Lets everything through, and looks at four commands of a source in a tick.
struct FourEach;

impl Gate<Order> for FourEach {
    fn check(&self, _: &CommandEnvelope<Order>) -> Result<(), Refusal> {
        Ok(())
    }

    fn most_in_a_tick(&self, _: &CommandSource) -> u32 {
        4
    }
}

/// The same world, put together from one end or from the other.
fn sim(turned: bool) -> SimLoop<Order, Happened> {
    let mut stores = Stores::new();
    let mut systems: Vec<Box<dyn SimSystem<Happened>>> = vec![Box::new(Sink), Box::new(Count)];
    let mut locals: Vec<u32> = (1..=THINGS / 2).collect();
    if turned {
        stores.add(AIRBORNE).unwrap();
        stores.add(HEIGHTS).unwrap();
        systems.reverse();
        locals.reverse();
    } else {
        stores.add(HEIGHTS).unwrap();
        stores.add(AIRBORNE).unwrap();
    }
    let loader = Origin::System(SystemId("loader"));
    for local in locals {
        let height = Height(f32::from(u8::try_from(local).unwrap()) * 0.5);
        stores
            .get_mut(HEIGHTS)
            .at(Tick(0), &loader)
            .insert(form(local), height);
    }
    let world = SimWorld::new(stores, Schedule::new(systems).unwrap(), apply, FourEach, 2).unwrap();
    let mods = ["zebra", "apple"].map(|id| id.parse().unwrap()).into();
    SimLoop::new(world, TickClock::default(), mods)
}

/// What a machine can compare after a tick.
#[derive(Debug, PartialEq)]
struct After {
    exact: String,
    rounded: String,
    answers: Vec<Answered>,
    events: Vec<EventRecord<Happened>>,
}

fn play(sim: &mut SimLoop<Order, Happened>, ticks: u32) -> Vec<After> {
    let mut afters = Vec::new();
    let mut read = sim.world().events().end();
    sim.run(ticks, |stepped| {
        let events = stepped
            .world
            .events()
            .since(read)
            .unwrap()
            .cloned()
            .collect();
        read = stepped.world.events().end();
        afters.push(After {
            exact: stepped.world.hash(Precision::Exact).to_hex(),
            rounded: stepped.world.hash(Precision::Rounded).to_hex(),
            answers: stepped.report.answers,
            events,
        });
    });
    afters
}

fn sources() -> impl Strategy<Value = CommandSource> {
    prop_oneof![
        Just(CommandSource::Input),
        (0_u16..3).prop_map(|id| CommandSource::Peer(PeerId(id))),
        prop::sample::select(vec!["zebra", "apple", "mango"])
            .prop_map(|id| CommandSource::CodeMod(id.parse().unwrap())),
        Just(CommandSource::Console),
        Just(CommandSource::Lab),
    ]
}

fn orders() -> impl Strategy<Value = Order> {
    prop_oneof![
        (1..=THINGS, 0_u8..12).prop_map(|(local, quarters)| Order::Lift(local, quarters)),
        (1..=THINGS).prop_map(Order::Put),
        (1..=THINGS).prop_map(Order::Take),
    ]
}

const TICKS: u32 = 12;

proptest! {
    #[test]
    fn the_same_commands_give_the_same_hash_after_every_tick(
        sent in prop::collection::vec((sources(), 1..=u64::from(TICKS), orders()), 0..80),
        arrival in prop::collection::vec(any::<prop::sample::Index>(), 80),
    ) {
        // Each source sends in its own order. How the sources mix on the way is chance.
        let mut lanes: Vec<Vec<CommandEnvelope<Order>>> = Vec::new();
        let mut straight = sim(false);
        for (seq, (source, tick, command)) in (1_u64..).zip(sent) {
            let envelope = CommandEnvelope { source, seq, tick: Tick(tick), command };
            straight.queue(envelope.clone()).unwrap();
            match lanes.iter_mut().find(|lane| lane[0].source == envelope.source) {
                Some(lane) => lane.push(envelope),
                None => lanes.push(vec![envelope]),
            }
        }
        let mut turned = sim(true);
        for index in arrival.iter().cycle() {
            if lanes.is_empty() {
                break;
            }
            let lane = index.index(lanes.len());
            turned.queue(lanes[lane].remove(0)).unwrap();
            lanes.retain(|lane| !lane.is_empty());
        }

        let expected = play(&mut straight, TICKS);
        prop_assert_eq!(expected.len(), TICKS as usize);
        // The other world makes the same ticks in two goes.
        let mut afters = play(&mut turned, 5);
        afters.extend(play(&mut turned, TICKS - 5));
        for (tick, (after, expected)) in afters.iter().zip(&expected).enumerate() {
            prop_assert_eq!(after, expected, "after tick {}", tick + 1);
        }
        prop_assert_eq!(turned.world().schedule().stages(), straight.world().schedule().stages());
    }
}

#[test]
fn a_world_that_got_another_command_has_another_hash_from_that_tick_on() {
    let lift = |tick| CommandEnvelope {
        source: CommandSource::Input,
        seq: tick,
        tick: Tick(tick),
        command: Order::Lift(1, 40),
    };
    let (mut one, mut other) = (sim(false), sim(true));
    one.queue(lift(3)).unwrap();
    let (one, other) = (play(&mut one, 4), play(&mut other, 4));
    assert_eq!(one[..2], other[..2]);
    for tick in 2..4 {
        assert_ne!(one[tick].exact, other[tick].exact);
        assert_ne!(one[tick].rounded, other[tick].rounded);
    }
}
