// SPDX-License-Identifier: GPL-3.0-only

//! People walk in a session of several machines over a bad link, and all of them have the same game.

use std::time::Duration;

use nvbase_digest::Sha256;
use nvdata_resolve::FormId;
use nvsim_actors::commands::{leave, steer};
use nvsim_actors::stores::players::{PLAYERS, body_of};
use nvsim_actors::{ActorCommand, CharacterId, Walk};
use nvsim_coop::{
    Characters, HOST, Host, HostSetup, JoinSetup, PlayedGame, PluginPin, Session, SessionEvent,
};
use nvsim_core::{
    Access, Change, CommandSource, Grants, PeerId, Precision, SimSystem, SystemId, Tick,
};
use nvsim_game::{Command, Event, Simulation};
use nvsim_testkit::village::functions;
use nvsim_testkit::{ChaosNet, ChaosTransport, Weather};
use nvsim_world::Space;
use nvsim_world::stores::positions::{POSITIONS, move_reference};
use nvsim_world::stores::spaces::{SPACES, space_of};

use crate::people::{ANN, COUNTER, ERRAND, SHOP, things, to};
use crate::place::{of, simulation};
use crate::street::{FENCE, HOUSE, comes, comes_inside, model, plugins_with, stands};

/// A fence in the south of the street, to the north of the player who is there.
const RAIL: u32 = 0x35;
const HERE: [f32; 3] = [1500.0, 650.0, 0.0];

type Systems = Vec<Box<dyn SimSystem<Event>>>;

/// The game of one machine: Ann goes from the house through the street into the shop.
fn game(systems: Systems) -> Simulation {
    let (mut outside, rooms, others) = things(&[to(COUNTER).record(ERRAND)]);
    outside.push(stands(RAIL, FENCE, [1500.0, 750.0, 0.0], 0.0));
    let plugins = plugins_with(outside, rooms, &others);
    let guests = (1..4).map(|guest| CommandSource::Peer(PeerId(guest)));
    let all = Grants::new().with_everything(CommandSource::Peer(HOST));
    let grants = guests.fold(all, |grants, guest| nvsim_game::plays(grants, &guest));
    simulation(&plugins, functions(), grants, systems).with_models(model)
}

/// The host is in the house, the next one in the street, and the third in the shop.
struct Places;

impl Characters for Places {
    fn enter(&mut self, peer: PeerId, _: CharacterId) -> Option<Command> {
        let at = [100.0, 300.0, 0.0];
        let command = match peer.0 {
            0 => comes_inside(0, HOUSE, at),
            2 => comes_inside(2, SHOP, at),
            guest => comes(guest, HERE),
        };
        Some(command.into())
    }

    fn leave(&mut self, player: PeerId, _: Option<FormId>) -> Option<Command> {
        Some(ActorCommand::from(leave::Command { player }).into())
    }
}

struct Seat {
    session: Session,
    link: ChaosTransport,
    said: Vec<SessionEvent>,
}

struct Table {
    net: ChaosNet,
    seats: Vec<Seat>,
}

/// What a session compares of this game. Its plugin is in no file, so every machine says the same of it.
fn played(game: &Simulation) -> PlayedGame {
    let plugins = game.keys().order().iter().map(|name| PluginPin {
        name: name.clone(),
        file: Sha256::of(b"made up"),
    });
    PlayedGame {
        game: "Made up".to_owned(),
        plugins: plugins.collect(),
    }
}

impl Table {
    /// A host, and then a guest for each of these lists of systems. Everybody plays.
    fn new(seed: u64, guests: Vec<Systems>) -> Self {
        let net = ChaosNet::new(seed, Weather::STORM);
        let first = game(Vec::new());
        let played = played(&first);
        let setup = HostSetup {
            characters: Box::new(Places),
            ..HostSetup::new(played.clone())
        };
        let mut host = Host::new(first, setup);
        host.send(&Places.enter(HOST, CharacterId(70)).unwrap())
            .unwrap();
        let seat = |session, link| Seat {
            session,
            link,
            said: Vec::new(),
        };
        let seats = vec![seat(Session::Host(Box::new(host)), net.machine())];
        let mut table = Self { net, seats };
        for (guest, systems) in (71..).zip(guests) {
            let link = table.net.machine();
            let (_, back) = table.net.connect(&table.seats[0].link, &link);
            let setup = JoinSetup::new(CharacterId(guest), played.clone());
            let session = Session::join(game(systems), back, setup);
            table.seats.push(seat(session, link));
            let plays = |event: &SessionEvent| matches!(event, SessionEvent::Joined(_));
            table.until(|table| table.seats.last().unwrap().said.iter().any(plays));
        }
        table
    }

    /// Lets 4 milliseconds pass for the machines that this names.
    fn step(&mut self, is_called: impl Fn(&Seat) -> bool) {
        self.net.advance(Duration::from_millis(4));
        let now = self.net.now();
        for seat in &mut self.seats {
            if is_called(seat) {
                let said = seat.session.poll(now, &mut seat.link);
                let offers = |event: &SessionEvent| matches!(event, SessionEvent::Offered(_));
                if said.iter().any(offers) {
                    seat.session.accept(&mut seat.link);
                }
                seat.said.extend(said);
            }
        }
    }

    fn until(&mut self, is_so: impl Fn(&Self) -> bool) {
        let end = self.net.now() + Duration::from_secs(60);
        while !is_so(self) {
            assert!(self.net.now() < end, "it never happens");
            self.step(|_| true);
        }
    }

    /// Every machine goes on for so many ticks and stops at the same one. Gives the state of each.
    fn states(&mut self, ticks: u64) -> Vec<(Tick, Sha256)> {
        let last = Tick(now(&self.seats[0]).0 + ticks);
        let end = self.net.now() + Duration::from_secs(60);
        while self.seats.iter().any(|seat| now(seat) < last) {
            assert!(self.net.now() < end, "a machine does not get to {last}");
            self.step(|seat| now(seat) < last);
        }
        let state = |seat: &Seat| {
            let world = seat.session.simulation().sim().world();
            (world.tick(), world.hash(Precision::Exact))
        };
        self.seats.iter().map(state).collect()
    }

    fn assert_same(&mut self, ticks: u64) {
        let states = self.states(ticks);
        assert_eq!(states, vec![states[0]; states.len()]);
    }

    fn repairs(&self) -> usize {
        let said = self.seats.iter().flat_map(|seat| &seat.said);
        let repairs = said.filter(|event| matches!(event, SessionEvent::Repaired(_)));
        repairs.count()
    }
}

fn now(seat: &Seat) -> Tick {
    seat.session.simulation().sim().world().tick()
}

fn at(seat: &Seat, reference: FormId) -> (Option<Space>, [f32; 3]) {
    let stores = seat.session.simulation().sim().world().stores();
    let space = space_of(stores.forms(), stores.get(SPACES), reference);
    let position = stores.get(POSITIONS).get(reference).unwrap();
    (space, position.xyz())
}

#[test]
fn ann_goes_the_same_way_on_two_and_on_four_machines() {
    for guests in [1, 3] {
        let mut table = Table::new(50 + guests, (0..guests).map(|_| Vec::new()).collect());
        let in_the_shop = Some(Space::Inside(of(SHOP)));
        let mut rounds = 0;
        while at(&table.seats[0], of(ANN)).0 != in_the_shop {
            assert!(rounds < 40, "she never comes into the shop");
            rounds += 1;
            table.assert_same(60);
        }
        table.assert_same(200);
        // With two machines nobody is in the shop, so she waits behind its door.
        let (_, [x, y, _]) = at(&table.seats[0], of(ANN));
        let is_there = (x - 400.0).hypot(y - 400.0) <= 12.0;
        assert_eq!(is_there, guests == 3, "{x} {y}");
        assert_eq!(table.repairs(), 0);
    }
}

/// Puts the fence where it does not belong, once and on one machine.
struct Wrong(Tick);

impl SimSystem<Event> for Wrong {
    fn id(&self) -> SystemId {
        SystemId("test.wrong")
    }

    fn access(&self) -> Access {
        Access::new().writes(POSITIONS)
    }

    fn run(&self, change: &mut Change<'_, Event>) {
        if change.tick() == self.0 {
            move_reference(change, of(RAIL), [2500.0, 750.0, 0.0]).unwrap();
        }
    }
}

#[test]
fn a_repair_puts_what_is_solid_right_too() {
    let wrong = Tick(400);
    let mut table = Table::new(60, vec![vec![Box::new(Wrong(wrong))]]);
    table.until(|table| now(&table.seats[1]) > wrong);
    let fence = |seat: &Seat| at(seat, of(RAIL)).1[0];
    assert_eq!([0, 1].map(|it| fence(&table.seats[it])), [1500.0, 2500.0]);
    table.until(|table| table.repairs() == 1);

    // The guest walks to the north for a second, and the fence holds them on both machines.
    let walk = Walk {
        direction: 0,
        share: 255,
    };
    for _ in 0..4 {
        let steers = steer::Command {
            walk,
            around: 0,
            up: 0,
            jump: false,
        };
        let command = ActorCommand::from(steers).into();
        table.seats[1].session.send(&command).unwrap();
        table.assert_same(20);
    }
    let stores = table.seats[0].session.simulation().sim().world().stores();
    let guest = body_of(stores.get(PLAYERS), PeerId(1)).unwrap();
    let (_, [_, y, _]) = at(&table.seats[0], guest);
    assert!((720.0..728.0).contains(&y), "{y}");
    assert_eq!(table.repairs(), 1);
}
