// SPDX-License-Identifier: GPL-3.0-only

//! A whole session over the links: a host and three players in a made-up world.
//!
//! The rules of a session have their tests in `nvsim-coop`. This one shows that they hold over this link, for which no
//! test of one of the two crates is enough.

use std::time::Duration;

use nvbase_digest::Sha256;
use nvdata_testkit::rng::Rng;
use nvsim_coop::{
    CharacterId, Host, HostSetup, JoinSetup, PlayedGame, PluginPin, Session, SessionEvent,
};
use nvsim_core::{PeerId, Precision, Tick};
use nvsim_game::{Command, Simulation};
use nvsim_net::WhyOver;
use nvsim_testkit::{Replay, id, systems};
use nvsim_world::commands::{move_, place};
use nvsim_world::{Space, WorldCommand};

use super::net::{HOST, Machine, Net, Relay, Turn, Weather};
use crate::code::Code;
use crate::ended::Ended;

/// A small world in which everything moves in every tick.
fn game() -> Simulation {
    Replay::from_seed(7).start(systems(None))
}

/// What everybody plays.
fn played() -> PlayedGame {
    let game = game();
    let plugins = game.keys().order().iter().map(|name| PluginPin {
        name: name.clone(),
        file: Sha256::of(b"made up"),
    });
    PlayedGame {
        game: "Made up".to_owned(),
        plugins: plugins.collect(),
    }
}

fn tick(simulation: &Simulation) -> Tick {
    simulation.sim().world().tick()
}

/// Every bit of the state.
fn state(simulation: &Simulation) -> Sha256 {
    simulation.sim().world().hash(Precision::Exact)
}

/// One machine of the session.
struct Seat {
    session: Session,
    link: Machine,
    said: Vec<SessionEvent>,
}

impl Seat {
    fn new(session: Session, link: Machine) -> Self {
        Self {
            session,
            link,
            said: Vec::new(),
        }
    }

    fn frame(&mut self, now: Duration) {
        self.link.turn();
        let said = self.session.poll(now, &mut self.link);
        let offered = |event: &SessionEvent| matches!(event, SessionEvent::Offered(_));
        if said.iter().any(offered) {
            self.session.accept(&mut self.link);
        }
        self.said.extend(said);
    }

    fn plays(&self) -> bool {
        let joined = |event: &SessionEvent| matches!(event, SessionEvent::Joined(_));
        self.said.iter().any(joined)
    }
}

struct Table {
    net: Net,
    relay: Option<Relay>,
    code: Code,
    /// The first one is the host.
    seats: Vec<Seat>,
    rng: Rng,
}

impl Table {
    /// A host. With `weather`, everybody reaches it only through a relay that is as bad as that.
    fn new(seed: u64, weather: Option<Weather>) -> Self {
        let net = Net::new();
        let (link, code) = net.host();
        let (relay, code) = match weather {
            Some(weather) => {
                let (relay, code) = Relay::new(&net, seed, weather, &code);
                (Some(relay), code)
            }
            None => (None, code),
        };
        let host = Host::new(game(), HostSetup::new(played()));
        let host = Session::Host(Box::new(host));
        Self {
            net,
            relay,
            code,
            seats: vec![Seat::new(host, link)],
            rng: Rng::new(seed),
        }
    }

    /// Another machine joins with the code, and plays when this returns.
    fn join(&mut self) {
        self.knock();
        let end = self.net.time() + Duration::from_secs(60);
        while !self.seats.last().is_some_and(Seat::plays) {
            assert!(self.net.time() < end, "it does not get in");
            self.step(|_| true);
            // On a bad network every try to knock can be lost. Then both layers give up, and the player tries again.
            let last = self.seats.last().unwrap();
            let silent = SessionEvent::Over(WhyOver::Silent);
            if last.link.links.ended() == Some(Ended::NoAnswer) || last.said.contains(&silent) {
                self.seats.pop();
                self.knock();
            }
        }
    }

    fn knock(&mut self) {
        let link = self.net.guest(&self.code);
        // The host can still have the one who knocked before, so each brings another character.
        let millis = u64::try_from(self.net.time().as_millis()).unwrap();
        let character = CharacterId(millis * 100 + self.seats.len() as u64);
        let session = Session::join(game(), HOST, JoinSetup::new(character, played()));
        self.seats.push(Seat::new(session, link));
    }

    /// Lets a millisecond pass. Each of these machines has a frame every ten milliseconds, one after the other.
    fn step(&mut self, has_a_frame: impl Fn(&Seat) -> bool) {
        self.net.advance(Duration::from_millis(1));
        let now = self.net.time();
        let turn = usize::try_from(now.as_millis() % 10).unwrap();
        if let Some(seat) = self.seats.get_mut(turn)
            && has_a_frame(seat)
        {
            seat.frame(now);
        }
        let mut all: Vec<&mut dyn Turn> = Vec::new();
        if let Some(relay) = &mut self.relay {
            relay.turn();
            all.push(relay);
        }
        all.extend(
            self.seats
                .iter_mut()
                .map(|seat| -> &mut dyn Turn { &mut seat.link }),
        );
        self.net.arrive(&mut all);
    }

    /// Lets time pass while everybody plays.
    fn play(&mut self, time: Duration) {
        let end = self.net.time() + time;
        while self.net.time() < end {
            if self.rng.below(20) == 0 {
                let seat = self.rng.below(u32::try_from(self.seats.len()).unwrap());
                let command = a_command(&mut self.rng);
                let session = &mut self.seats[seat as usize].session;
                session.send(&command).unwrap();
            }
            self.step(|_| true);
        }
    }

    /// Lets every machine go on to the same tick, and checks that they all have the same state there. None of them
    /// needed a repair.
    fn all_are_equal(&mut self) {
        let last = Tick(tick(self.seats[0].session.simulation()).0 + 60);
        let end = self.net.time() + Duration::from_secs(20);
        let is_behind = |seat: &Seat| tick(seat.session.simulation()) < last;
        while self.seats.iter().any(is_behind) {
            assert!(self.net.time() < end, "a machine does not get to {last}");
            self.step(is_behind);
        }
        let state_of_host = state(self.seats[0].session.simulation());
        for seat in &self.seats {
            let simulation = seat.session.simulation();
            assert_eq!((tick(simulation), state(simulation)), (last, state_of_host));
            let repaired = |event: &SessionEvent| matches!(event, SessionEvent::Repaired(_));
            assert!(!seat.said.iter().any(repaired));
        }
    }
}

fn a_command(rng: &mut Rng) -> Command {
    let to = [(); 3].map(|()| f32::from(u16::try_from(rng.below(4096)).unwrap()) - 2048.0);
    if rng.below(4) == 0 {
        let base = id(0, 1);
        let (space, at) = (Space::Inside(id(0, Replay::ROOM)), to);
        return WorldCommand::from(place::Command { base, space, at }).into();
    }
    let reference = id(0, 0x10 + rng.below(12));
    WorldCommand::from(move_::Command { reference, to }).into()
}

/// Three players join one after the other while the others play. One leaves, one is cut off, and the rest goes on.
fn a_session(seed: u64, weather: Option<Weather>) {
    let mut table = Table::new(seed, weather);
    for _ in 0..3 {
        table.join();
        table.play(Duration::from_secs(1));
    }
    table.play(Duration::from_secs(5));
    table.all_are_equal();
    assert!(tick(table.seats[0].session.simulation()) > Tick(500));

    let leaves = &mut table.seats[3];
    let said = leaves.session.leave(&mut leaves.link);
    assert_eq!(said.last(), Some(&SessionEvent::Over(WhyOver::Left)));
    // Its program goes on until the goodbye has arrived.
    let end = table.net.time() + Duration::from_secs(5);
    while table.seats[3].link.links.is_closing() {
        assert!(table.net.time() < end, "the goodbye does not arrive");
        table.step(|_| true);
    }
    drop(table.seats.pop());
    table.play(Duration::from_secs(1));
    let left = |peer, why| SessionEvent::Left(PeerId(peer), why);
    assert!(table.seats[0].said.contains(&left(3, WhyOver::Left)));

    // Nobody hears of this one any more, not even that it is gone.
    drop(table.seats.pop());
    table.play(Duration::from_secs(12));
    let said = &table.seats[0].said;
    let gone = [WhyOver::Silent, WhyOver::Behind].map(|why| left(2, why));
    assert!(gone.iter().any(|gone| said.contains(gone)), "{said:?}");
    table.all_are_equal();
    let over = |event: &SessionEvent| matches!(event, SessionEvent::Over(_));
    assert!(!table.seats.iter().any(|seat| seat.said.iter().any(over)));
}

#[test]
fn four_machines_stay_equal_over_a_good_network() {
    a_session(1, None);
}

#[test]
fn four_machines_stay_equal_over_a_bad_network() {
    a_session(2, Some(Weather::STORM));
}
