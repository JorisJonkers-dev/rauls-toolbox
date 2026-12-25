// SPDX-License-Identifier: GPL-3.0-only

//! Machines of one test, each with a socket that is made up.
//!
//! The clock and the network are the test's. A packet is there as soon as it was sent, and stays on its way until the other
//! socket has read it. [`Net::settle`] goes on until there is none. So a test does the same on every system, and minutes
//! pass in no time. Real sockets are in the tests of `wire.rs` and in `tests/link.rs`.

use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, VecDeque};
use std::io;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::rc::Rc;
use std::time::{Duration, Instant};

use nvdata_testkit::rng::Rng;
use nvsim_net::{Channel, Incoming, LinkId, LinkStats, Transport};

use crate::code::Code;
use crate::keys::Word;
use crate::links::{self, Links};
use crate::wire::Wire;

pub const HOME: IpAddr = IpAddr::V4(Ipv4Addr::LOCALHOST);
pub const HOST: LinkId = links::HOST;

/// Where a packet comes from, and what is in it.
type Packet = (SocketAddr, Vec<u8>);

/// The network of one test, and its clock.
#[derive(Clone)]
pub struct Net(Rc<Inside>);

struct Inside {
    started: Instant,
    now: Cell<Instant>,
    /// The packets that are on their way to each socket at which somebody reads, with where they come from.
    flying: RefCell<BTreeMap<SocketAddr, VecDeque<Packet>>>,
    /// The port of the next socket.
    port: Cell<u16>,
}

/// Somebody at a socket who does what is due.
pub trait Turn {
    fn turn(&mut self);
}

impl Net {
    pub fn new() -> Self {
        let started = Instant::now();
        Self(Rc::new(Inside {
            started,
            now: Cell::new(started),
            flying: RefCell::default(),
            port: Cell::new(40_000),
        }))
    }

    pub fn now(&self) -> Instant {
        self.0.now.get()
    }

    /// How long the network is there.
    pub fn time(&self) -> Duration {
        self.now() - self.0.started
    }

    /// A socket with a port that no other one had.
    pub fn wire(&self) -> TestWire {
        let port = self.0.port.get();
        self.0.port.set(port + 1);
        let address = (HOME, port).into();
        let mut flying = self.0.flying.borrow_mut();
        flying.insert(address, VecDeque::new());
        TestWire {
            address,
            net: self.clone(),
            mood: RefCell::new(None),
            is_deaf: Cell::new(false),
        }
    }

    /// A machine that others join, and its code.
    pub fn host(&self) -> (Machine, Code) {
        let wire = self.wire();
        let port = wire.address.port();
        let word = Word::random().unwrap();
        let (links, fingerprint) = Links::host(wire, word).unwrap();
        let code = Code::new(port, &[HOME], word, fingerprint).unwrap();
        (self.machine(links), code)
    }

    pub fn guest(&self, code: &Code) -> Machine {
        self.machine(Links::guest(self.wire(), code, self.now()).unwrap())
    }

    /// A guest whose first message has arrived.
    pub fn joined(&self, host: &mut Machine, code: &Code) -> Machine {
        let mut guest = self.guest(code);
        guest.say(HOST, Channel::Ordered, b"hello");
        self.settle(&mut [host, &mut guest]);
        assert_eq!(host.heard(Channel::Ordered), [b"hello"]);
        guest
    }

    pub fn machine(&self, links: Links<TestWire>) -> Machine {
        Machine {
            links,
            net: self.clone(),
            arrived: Vec::new(),
        }
    }

    /// Lets everybody do what is due, and then read and answer until no packet is on its way.
    pub fn settle(&self, all: &mut [&mut dyn Turn]) {
        for one in all.iter_mut() {
            one.turn();
        }
        self.arrive(all);
    }

    /// Lets everybody read and answer while a packet is on its way.
    pub fn arrive(&self, all: &mut [&mut dyn Turn]) {
        while self.0.flying.borrow().values().any(|to| !to.is_empty()) {
            for one in all.iter_mut() {
                one.turn();
            }
        }
    }

    /// Lets time pass, a millisecond after the other.
    pub fn pass(&self, time: Duration, all: &mut [&mut dyn Turn]) {
        self.pass_by(time, Duration::from_millis(1), all);
    }

    /// Lets time pass in steps of this length.
    pub fn pass_by(&self, time: Duration, step: Duration, all: &mut [&mut dyn Turn]) {
        let end = self.now() + time;
        while self.now() < end {
            self.advance(step);
            self.settle(all);
        }
    }

    /// Lets time pass while nobody does anything.
    pub fn advance(&self, time: Duration) {
        self.0.now.set(self.now() + time);
    }
}

/// A socket that tells the network what it sends and reads.
pub struct TestWire {
    pub address: SocketAddr,
    net: Net,
    /// With this, half of the calls say that it did not work.
    mood: RefCell<Option<Rng>>,
    is_deaf: Cell<bool>,
}

impl TestWire {
    /// From now on half of the calls fail, as a seed decides.
    pub fn be_moody(&self, seed: u64) {
        self.mood.replace(Some(Rng::new(seed)));
    }

    /// Whether everything that comes is lost.
    pub fn be_deaf(&self, is_deaf: bool) {
        self.is_deaf.set(is_deaf);
    }

    fn says_no(&self) -> bool {
        let mut mood = self.mood.borrow_mut();
        mood.as_mut().is_some_and(|rng| rng.below(2) == 0)
    }
}

impl Wire for TestWire {
    fn send(&self, to: SocketAddr, packet: &[u8]) -> io::Result<()> {
        if self.says_no() {
            return Err(io::ErrorKind::WouldBlock.into());
        }
        if let Some(flying) = self.net.0.flying.borrow_mut().get_mut(&to) {
            flying.push_back((self.address, packet.to_vec()));
        }
        Ok(())
    }

    fn receive(&self, into: &mut [u8]) -> io::Result<(usize, SocketAddr)> {
        if self.says_no() {
            return Err(io::ErrorKind::ConnectionReset.into());
        }
        let mut all = self.net.0.flying.borrow_mut();
        let flying = all.get_mut(&self.address).unwrap();
        if self.is_deaf.get() {
            flying.clear();
        }
        let (from, packet) = flying.pop_front().ok_or(io::ErrorKind::WouldBlock)?;
        let len = packet.len().min(into.len());
        into[..len].copy_from_slice(&packet[..len]);
        Ok((len, from))
    }
}

/// Nobody reads there any more.
impl Drop for TestWire {
    fn drop(&mut self) {
        self.net.0.flying.borrow_mut().remove(&self.address);
    }
}

/// The links of one machine.
pub struct Machine {
    pub links: Links<TestWire>,
    net: Net,
    /// What came while the network settled.
    arrived: Vec<Incoming>,
}

impl Machine {
    pub fn say(&mut self, to: LinkId, channel: Channel, bytes: &[u8]) {
        self.send(to, channel, bytes.to_vec());
    }

    /// The messages of one channel that have arrived.
    pub fn heard(&mut self, wanted: Channel) -> Vec<Vec<u8>> {
        let arrived = self.poll().into_iter();
        let heard = arrived.filter_map(|incoming| match incoming {
            Incoming::Message { channel, bytes, .. } if channel == wanted => Some(bytes),
            _ => None,
        });
        heard.collect()
    }
}

impl Turn for Machine {
    fn turn(&mut self) {
        let arrived = self.links.poll(self.net.now());
        self.arrived.extend(arrived);
    }
}

impl Transport for Machine {
    fn send(&mut self, to: LinkId, channel: Channel, bytes: Vec<u8>) {
        self.links.send(self.net.now(), to, channel, bytes);
    }

    fn poll(&mut self) -> Vec<Incoming> {
        self.turn();
        std::mem::take(&mut self.arrived)
    }

    fn stats(&self, link: LinkId) -> LinkStats {
        self.links.stats(link)
    }

    fn close(&mut self, link: LinkId) {
        self.links.close(self.net.now(), link);
    }
}

/// How bad a [`Relay`] is.
#[derive(Clone, Copy)]
pub struct Weather {
    /// The shortest time that a packet takes one way.
    pub fastest: Duration,
    /// The longest time that a packet takes one way.
    pub slowest: Duration,
    /// How many of 1000 packets are lost.
    pub lost: u32,
    /// How many of 1000 packets arrive twice.
    pub repeated: u32,
}

impl Weather {
    pub const STORM: Self = Self {
        fastest: Duration::from_millis(15),
        slowest: Duration::from_millis(60),
        lost: 50,
        repeated: 50,
    };

    /// Everything arrives after this time.
    pub const fn delay(time: Duration) -> Self {
        Self {
            fastest: time,
            slowest: time,
            lost: 0,
            repeated: 0,
        }
    }
}

/// A packet that is passed on later: through the socket of which guest, or the front one, and where to.
type Held = (Option<usize>, SocketAddr, Vec<u8>);

/// A machine between a host and its guests that passes their packets on, as a bad network does. A seed decides what it
/// loses, repeats and delays, so packets overtake each other too.
pub struct Relay {
    net: Net,
    rng: Rng,
    pub weather: Weather,
    host: SocketAddr,
    /// Where the guests send to.
    front: TestWire,
    /// One socket towards the host for each guest, with the address of the guest.
    backs: Vec<(SocketAddr, TestWire)>,
    /// What is passed on later, by the time and the order in which it came.
    held: BTreeMap<(Instant, u64), Held>,
    seen: u64,
}

impl Relay {
    /// A relay to the host of this code, and the code that leads through it.
    pub fn new(net: &Net, seed: u64, weather: Weather, code: &Code) -> (Self, Code) {
        let front = net.wire();
        let through = Code {
            port: front.address.port(),
            ..code.clone()
        };
        let relay = Self {
            net: net.clone(),
            rng: Rng::new(seed),
            weather,
            host: (HOME, code.port).into(),
            front,
            backs: Vec::new(),
            held: BTreeMap::new(),
            seen: 0,
        };
        (relay, through)
    }

    fn hold(&mut self, through: Option<usize>, to: SocketAddr, packet: &[u8]) {
        let Weather {
            fastest,
            slowest,
            lost,
            repeated,
        } = self.weather;
        let copies = match self.rng.below(1000) {
            chance if chance < lost => 0,
            chance if chance < lost + repeated => 2,
            _ => 1,
        };
        for _ in 0..copies {
            let spread = u32::try_from(slowest.saturating_sub(fastest).as_micros()).unwrap();
            let delay = fastest + Duration::from_micros(self.rng.below(spread + 1).into());
            self.seen += 1;
            let key = (self.net.now() + delay, self.seen);
            self.held.insert(key, (through, to, packet.to_vec()));
        }
    }
}

impl Relay {
    /// From now on the packets of every guest come from another port, as when a router forgets who they are.
    pub fn forget(&mut self) {
        let net = &self.net;
        self.backs
            .iter_mut()
            .for_each(|(_, wire)| *wire = net.wire());
    }
}

impl Turn for Relay {
    fn turn(&mut self) {
        let mut packet = [0; 2048];
        while let Ok((len, from)) = self.front.receive(&mut packet) {
            let known = self.backs.iter().position(|(guest, _)| *guest == from);
            let back = known.unwrap_or_else(|| {
                self.backs.push((from, self.net.wire()));
                self.backs.len() - 1
            });
            self.hold(Some(back), self.host, &packet[..len]);
        }
        for back in 0..self.backs.len() {
            while let Ok((len, _)) = self.backs[back].1.receive(&mut packet) {
                self.hold(None, self.backs[back].0, &packet[..len]);
            }
        }
        while let Some(first) = self.held.first_entry()
            && first.key().0 <= self.net.now()
        {
            let (through, to, packet) = first.remove();
            let wire = through.map_or(&self.front, |back| &self.backs[back].1);
            let _ = wire.send(to, &packet);
        }
    }
}
