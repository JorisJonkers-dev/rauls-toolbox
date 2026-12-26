// SPDX-License-Identifier: GPL-3.0-only

//! A host and its players in one test, over a bad link.

use std::time::Duration;

use nvbase_digest::Sha256;
use nvdata_resolve::{FormId, LoadOrder, LocalId};
use nvdata_testkit::rng::Rng;
use nvsim_actors::CharacterId;
use nvsim_core::{
    Access, Change, CommandSource, Grants, PeerId, Precision, SimSystem, SystemId, Tick,
};
use nvsim_game::{Command, Event, Setup, Simulation};
use nvsim_net::{
    Channel, LinkId, Loopback, Message, PlayedGame, PluginPin, Transport as _, loopback,
};
pub use nvsim_testkit::id;
use nvsim_testkit::{
    ChaosNet, ChaosTransport, Plugins, Weather, cell, object, placed, schema, systems,
};
use nvsim_world::commands::{move_, place};
use nvsim_world::stores::positions::POSITIONS;
use nvsim_world::{Position, Space, WorldCommand};

use crate::{Characters, Host, HostSetup, JoinSetup, Peer, Session, SessionEvent};

pub fn order(plugins: &[&str]) -> LoadOrder {
    LoadOrder::from_names(plugins).unwrap()
}

/// What is played with these plugins. Two files of one name are the same, unless a test says otherwise.
pub fn played(order: &LoadOrder) -> PlayedGame {
    let plugins = order.iter().map(|name| PluginPin {
        name: name.clone(),
        file: Sha256::of(name.folded().as_bytes()),
    });
    PlayedGame {
        game: "Made up".to_owned(),
        plugins: plugins.collect(),
    }
}

/// How a host starts that plays a [`game`].
pub fn hosts() -> HostSetup {
    HostSetup::new(played(&order(&["Base.esm"])))
}

/// What a machine brings that plays a [`game`].
pub fn joins() -> JoinSetup {
    JoinSetup::new(CHARACTER, played(&order(&["Base.esm"])))
}

/// A command that moves a reference.
pub fn moved(reference: FormId, to: [f32; 3]) -> Command {
    WorldCommand::from(move_::Command { reference, to }).into()
}

/// The cell in which references are placed.
pub const ROOM: u32 = 0x80;

/// A command that places a reference.
pub fn placed_at(base: FormId, at: [f32; 3]) -> Command {
    let space = Space::Inside(id(0, ROOM));
    WorldCommand::from(place::Command { base, space, at }).into()
}

/// The reference with this number, which stands in the cell `number / 4` along X.
pub fn reference(number: u32) -> FormId {
    id(0, 0x10 + number)
}

/// How many references the plugin places: four in each of six cells.
pub const REFERENCES: u32 = 24;

/// Where the plugin puts a reference.
pub fn first_place(number: u32) -> [f32; 3] {
    let steps = |number: u32| f32::from(u16::try_from(number).unwrap());
    [steps(number) * 512.0 + 10.0, 100.0, steps(number)]
}

type Systems = Vec<Box<dyn SimSystem<Event>>>;

/// The game of every machine, with these systems. The players may do everything.
pub fn game(systems: Systems) -> Simulation {
    let mut records = vec![object(1), object(2), cell(ROOM, None)];
    records.extend((0..REFERENCES).map(|number| placed(0x10 + number, 1, first_place(number))));
    let plugins = Plugins::new(&[("Base.esm", &[], &records)]);
    let setup = Setup {
        order: plugins.order().clone(),
        records: plugins.records(),
        schema: schema(),
        plan_digest: [7; 32].into(),
        mods: Vec::new(),
        grants: Grants::new().with_everything(CommandSource::Input),
        systems,
    };
    let started = Simulation::start(setup, |plugin| plugins.open(plugin));
    let (simulation, problems) = started.unwrap();
    assert_eq!(problems, []);
    simulation
}

/// Puts references where they do not belong, without a command and without an event. That stands for whatever makes one
/// machine differ.
#[derive(Debug, Clone)]
pub struct Wrong {
    /// The first tick in which it does that.
    pub first: Tick,
    /// After how many ticks it does it again. 0 is never.
    pub every: u64,
    pub references: Vec<FormId>,
    /// How far along X.
    pub by: f32,
}

impl SimSystem<Event> for Wrong {
    fn id(&self) -> SystemId {
        SystemId("test.wrong")
    }

    fn access(&self) -> Access {
        Access::new().writes(POSITIONS)
    }

    fn run(&self, change: &mut Change<'_, Event>) {
        let since = change.tick().0.checked_sub(self.first.0);
        if since != Some(0) && since.and_then(|since| since.checked_rem(self.every)) != Some(0) {
            return;
        }
        for reference in &self.references {
            let mut positions = change.write(POSITIONS);
            let [x, y, z] = positions.get(*reference).unwrap().xyz();
            let wrong = Position::new([x + self.by, y, z]).unwrap();
            positions.insert(*reference, wrong);
        }
    }
}

/// The game in which every reference moves in every tick and follows the one before it.
pub fn busy_game() -> Simulation {
    game(systems(None))
}

pub fn tick(simulation: &Simulation) -> Tick {
    simulation.sim().world().tick()
}

/// Every bit of the state.
pub fn state(simulation: &Simulation) -> Sha256 {
    simulation.sim().world().hash(Precision::Exact)
}

pub fn at(simulation: &Simulation, reference: FormId) -> Option<[f32; 3]> {
    let positions = simulation.sim().world().stores().get(POSITIONS);
    positions.get(reference).map(|position| position.xyz())
}

/// The character of each player is a reference to the object 2 that stands at the place of their number, and goes far
/// away when they leave.
pub struct Figures;

/// The character of a machine when it does not matter which.
pub const CHARACTER: CharacterId = CharacterId(7);

impl Characters for Figures {
    fn enter(&mut self, peer: PeerId, _: CharacterId) -> Option<Command> {
        Some(placed_at(id(0, 2), [f32::from(peer.0), 0.0, 0.0]))
    }

    fn leave(&mut self, peer: PeerId, character: Option<FormId>) -> Option<Command> {
        Some(moved(character?, [f32::from(peer.0), 0.0, -9000.0]))
    }
}

/// The reference that was made in play with this number.
pub fn made(number: u32) -> FormId {
    FormId::run_time(LocalId::new(number).unwrap())
}

/// One machine at the table.
pub struct Seat {
    pub session: Session,
    pub link: ChaosTransport,
    /// Everything that the session said.
    pub said: Vec<SessionEvent>,
    /// How long a frame of this machine takes, and when the next one begins.
    pub frame: Duration,
    next: Duration,
    /// Nobody calls this machine any more.
    pub gone: bool,
    /// The player agrees to the rules as soon as they are there.
    pub agrees: bool,
}

impl Seat {
    pub fn poll(&mut self, now: Duration) {
        let said = self.session.poll(now, &mut self.link);
        if self.agrees
            && said
                .iter()
                .any(|event| matches!(event, SessionEvent::Offered(_)))
        {
            self.session.accept(&mut self.link);
        }
        self.said.extend(said);
    }

    /// The player at this seat, who is not the host's, plays.
    pub fn plays(&self) -> bool {
        self.said
            .iter()
            .any(|event| matches!(event, SessionEvent::Joined(_)))
    }
}

/// A host, which is the first seat, and its players.
pub struct Table {
    pub net: ChaosNet,
    pub seats: Vec<Seat>,
    pub rng: Rng,
}

impl Table {
    pub fn new(seed: u64, weather: Weather, game: Simulation, setup: HostSetup) -> Self {
        let net = ChaosNet::new(seed, weather);
        let link = net.machine();
        let mut table = Self {
            net,
            seats: Vec::new(),
            rng: Rng::new(seed),
        };
        table.sit(Session::Host(Box::new(Host::new(game, setup))), link);
        table
    }

    /// Puts a machine at the table. Returns the seat.
    pub fn sit(&mut self, session: Session, link: ChaosTransport) -> usize {
        // Frames from 5 to 25 milliseconds, so that no two machines run alike.
        let frame = Duration::from_micros((5000 + self.rng.below(20_000)).into());
        self.seats.push(Seat {
            session,
            link,
            said: Vec::new(),
            frame,
            next: self.net.now(),
            gone: false,
            agrees: true,
        });
        self.seats.len() - 1
    }

    pub fn host(&mut self) -> &mut Host {
        let Session::Host(host) = &mut self.seats[0].session else {
            panic!("the first seat is the host's");
        };
        host
    }

    pub fn peer(&mut self, seat: usize) -> &mut Peer {
        let Session::Peer(peer) = &mut self.seats[seat].session else {
            panic!("the seat {seat} is a player's");
        };
        peer
    }

    /// Another link to the host. Returns the host's end of it, and the other one with the machine there.
    pub fn connect(&mut self) -> (LinkId, LinkId, ChaosTransport) {
        let link = self.net.machine();
        let (there, back) = self.net.connect(&self.seats[0].link, &link);
        (there, back, link)
    }

    /// A character that nobody at the table has.
    fn stranger(&self) -> CharacterId {
        CharacterId(1000 + self.seats.len() as u64)
    }

    /// A machine with this game that asks the host whether it may join. Returns the seat.
    pub fn knock(&mut self, game: Simulation) -> usize {
        let character = self.stranger();
        self.knock_as(game, character)
    }

    /// The same with the character of its player.
    pub fn knock_as(&mut self, game: Simulation, character: CharacterId) -> usize {
        let (_, back, link) = self.connect();
        let setup = JoinSetup {
            numbers: self.host().numbers().clone(),
            ..JoinSetup::new(character, played(game.keys().order()))
        };
        self.sit(Session::join(game, back, setup), link)
    }

    /// A player who joins with this game, and who plays when this returns. Returns the seat.
    pub fn add(&mut self, game: Simulation) -> usize {
        let character = self.stranger();
        self.add_as(game, character)
    }

    /// The same with the character of the player.
    pub fn add_as(&mut self, game: Simulation, character: CharacterId) -> usize {
        let seat = self.knock_as(game, character);
        let end = self.net.now() + Duration::from_secs(30);
        while !self.seats[seat].plays() {
            assert!(self.net.now() < end, "{:?}", self.seats[seat].said);
            self.step();
        }
        self.seats[seat].said.clear();
        seat
    }

    /// Lets a millisecond pass. Every machine whose frame begins then is called.
    pub fn step(&mut self) {
        self.net.advance(Duration::from_millis(1));
        let now = self.net.now();
        for seat in &mut self.seats {
            if now >= seat.next && !seat.gone {
                seat.next = now + seat.frame;
                seat.poll(now);
            }
        }
    }

    pub fn run(&mut self, time: Duration) {
        let end = self.net.now() + time;
        while self.net.now() < end {
            self.step();
        }
    }

    /// Lets time pass while the players send commands.
    pub fn play(&mut self, time: Duration, references: &[FormId]) {
        let end = self.net.now() + time;
        while self.net.now() < end {
            if self.rng.below(40) == 0 {
                let seats = u32::try_from(self.seats.len()).unwrap();
                let seat = usize::try_from(self.rng.below(seats)).unwrap();
                let command = a_command(&mut self.rng, references);
                // Whoever is not in the session cannot.
                let _ = self.seats[seat].session.send(&command);
            }
            self.step();
        }
    }

    /// Goes on for a second, stops every machine at the same tick, and gives the state of each that is not gone.
    pub fn states(&mut self) -> Vec<(Tick, Sha256)> {
        let last = Tick(tick(self.seats[0].session.simulation()).0 + 60);
        let end = self.net.now() + Duration::from_secs(20);
        // A machine that is called in every millisecond makes one tick at a time.
        loop {
            self.net.advance(Duration::from_millis(1));
            let now = self.net.now();
            assert!(now < end, "a machine does not get to {last}");
            let mut done = true;
            for seat in self.seats.iter_mut().filter(|seat| !seat.gone) {
                if tick(seat.session.simulation()) < last {
                    seat.poll(now);
                    done = false;
                }
            }
            if done {
                break;
            }
        }
        let seats = self.seats.iter().filter(|seat| !seat.gone);
        let simulations = seats.map(|seat| seat.session.simulation());
        simulations
            .map(|simulation| (tick(simulation), state(simulation)))
            .collect()
    }
}

/// A host and one other machine on a link that is always fine. The test says what else goes over it.
pub struct Pair {
    pub host: Host,
    pub here: Loopback,
    pub other: Session,
    pub there: Loopback,
    pub now: Duration,
}

impl Pair {
    /// The other machine has not said anything yet.
    pub fn new(setup: HostSetup, joins: JoinSetup) -> Self {
        Self::with([game(Vec::new()), game(Vec::new())], setup, joins)
    }

    /// The same with the games of the host and the other machine.
    pub fn with([ours, theirs]: [Simulation; 2], setup: HostSetup, joins: JoinSetup) -> Self {
        let (here, there) = loopback();
        Self {
            host: Host::new(ours, setup),
            here,
            other: Session::join(theirs, Loopback::LINK, joins),
            there,
            now: Duration::ZERO,
        }
    }

    /// The other machine plays already.
    pub fn playing(setup: HostSetup, joins: JoinSetup) -> Self {
        Self::new(setup, joins).plays()
    }

    /// Goes on until the other machine plays.
    pub fn plays(mut self) -> Self {
        for _ in 0..100 {
            let (_, said) = self.frame();
            if matches!(said[..], [SessionEvent::Offered(_)]) {
                self.other.accept(&mut self.there);
            } else if matches!(said[..], [SessionEvent::Joined(_)]) {
                return self;
            }
        }
        panic!("the other machine does not play");
    }

    /// Lets 20 milliseconds pass, and gives what the host and the other machine said.
    pub fn frame(&mut self) -> (Vec<SessionEvent>, Vec<SessionEvent>) {
        self.now += Duration::from_millis(20);
        let of_host = self.host.poll(self.now, &mut self.here);
        let of_other = self.other.poll(self.now, &mut self.there);
        (of_host, of_other)
    }

    /// Says this to the host as if the other machine did, and gives what the host says to that.
    pub fn tell_host(&mut self, message: &Message) -> Vec<SessionEvent> {
        tell(&mut self.there, message);
        self.host.poll(self.now, &mut self.here)
    }

    /// Says this to the other machine as if the host did, and gives what that one says to it.
    pub fn tell_other(&mut self, message: &Message) -> Vec<SessionEvent> {
        tell(&mut self.here, message);
        self.other.poll(self.now, &mut self.there)
    }
}

pub fn tell(link: &mut Loopback, message: &Message) {
    let bytes = message.to_bytes().unwrap();
    link.send(Loopback::LINK, Channel::Ordered, bytes);
}

/// Moves a reference or places one, or asks for what cannot be done.
fn a_command(rng: &mut Rng, references: &[FormId]) -> Command {
    let mut number = || {
        let steps = u16::try_from(rng.below(1 << 13)).unwrap();
        f32::from(steps) - 4096.0
    };
    let to = [number(), number(), number()];
    let made = (0..4).map(|number| FormId::run_time(LocalId::new(number).unwrap()));
    let any: Vec<FormId> = references.iter().copied().chain(made).collect();
    let picked = any[rng.below(u32::try_from(any.len()).unwrap()) as usize];
    match rng.below(8) {
        0 => placed_at(id(0, 1 + rng.below(3)), to),
        1 => moved(id(0, 0x99), to),
        _ => moved(picked, to),
    }
}
