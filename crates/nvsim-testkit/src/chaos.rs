// SPDX-License-Identifier: GPL-3.0-only

//! A bad link that a seed decides.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;
use std::time::Duration;

use nvdata_testkit::rng::Rng;
use nvsim_net::{Channel, Incoming, LinkId, LinkStats, Transport};

/// How bad the links of a [`ChaosNet`] are.
#[derive(Debug, Clone, Copy)]
pub struct Weather {
    /// The shortest time that a message takes.
    pub fastest: Duration,
    /// The longest time that a message takes when it is not lost.
    pub slowest: Duration,
    /// How many of 1000 messages are lost. One on [`Channel::Latest`] is gone. Another one is sent again, which takes
    /// time, and on [`Channel::Ordered`] everything after it waits.
    pub lost: u32,
    /// How many of 1000 messages on [`Channel::Latest`] arrive twice.
    pub repeated: u32,
    /// How many bytes of [`Channel::Bulk`] a link carries in a second, at least 1.
    pub bulk_per_second: u32,
}

impl Weather {
    /// Nothing is lost, and everything takes a millisecond.
    pub const FINE: Self = Self {
        fastest: Duration::from_millis(1),
        slowest: Duration::from_millis(1),
        lost: 0,
        repeated: 0,
        bulk_per_second: 100_000_000,
    };

    /// Messages take from 20 to 90 milliseconds and overtake each other, one in ten is lost, and one in ten comes twice.
    pub const STORM: Self = Self {
        fastest: Duration::from_millis(20),
        slowest: Duration::from_millis(90),
        lost: 100,
        repeated: 100,
        bulk_per_second: 1_000_000,
    };
}

/// A made-up network between machines of one test, with a time of its own.
///
/// The same seed and the same calls give the same run: which message is lost, repeated or late follows from the seed, and
/// the time moves only with [`ChaosNet::advance`].
#[derive(Debug, Clone)]
pub struct ChaosNet(Rc<RefCell<Net>>);

/// A machine on a [`ChaosNet`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Machine(u32);

/// One direction of a link.
type Way = (Machine, LinkId);

#[derive(Debug)]
struct Net {
    rng: Rng,
    weather: Weather,
    now: Duration,
    machines: u32,
    links: u32,
    /// Where a link of a machine leads, and which link it is there.
    ways: BTreeMap<Way, Way>,
    /// What is on its way, by where it goes, when it arrives and the order in which it was sent.
    flying: BTreeMap<(Machine, Duration, u64), (LinkId, Incoming)>,
    sent: u64,
    /// When the last message on [`Channel::Ordered`] arrives, by where it goes. The next one is not earlier.
    ordered: BTreeMap<Way, Duration>,
    /// When the last byte of [`Channel::Bulk`] has left, by where it goes.
    bulk: BTreeMap<Way, Duration>,
    /// How many messages a machine still sends before it falls silent.
    left: BTreeMap<Machine, usize>,
}

impl ChaosNet {
    /// A network without a machine.
    #[must_use]
    pub fn new(seed: u64, weather: Weather) -> Self {
        Self(Rc::new(RefCell::new(Net {
            rng: Rng::new(seed),
            weather,
            now: Duration::ZERO,
            machines: 0,
            links: 0,
            ways: BTreeMap::new(),
            flying: BTreeMap::new(),
            sent: 0,
            ordered: BTreeMap::new(),
            bulk: BTreeMap::new(),
            left: BTreeMap::new(),
        })))
    }

    /// Another machine, which has no link yet.
    #[must_use]
    pub fn machine(&self) -> ChaosTransport {
        let mut net = self.0.borrow_mut();
        net.machines += 1;
        ChaosTransport {
            machine: Machine(net.machines),
            net: Rc::clone(&self.0),
        }
    }

    /// Joins two machines. Returns the link that the first one has to the second, and the one that the second has to the
    /// first.
    #[must_use]
    pub fn connect(&self, one: &ChaosTransport, other: &ChaosTransport) -> (LinkId, LinkId) {
        let mut net = self.0.borrow_mut();
        let (there, back) = (LinkId(net.links + 1), LinkId(net.links + 2));
        net.links += 2;
        net.ways.insert((one.machine, there), (other.machine, back));
        net.ways.insert((other.machine, back), (one.machine, there));
        (there, back)
    }

    /// Lets time pass.
    pub fn advance(&self, time: Duration) {
        self.0.borrow_mut().now += time;
    }

    /// How long the network is there.
    #[must_use]
    pub fn now(&self) -> Duration {
        self.0.borrow().now
    }

    /// Lets the links be this bad from now on.
    pub fn set_weather(&self, weather: Weather) {
        self.0.borrow_mut().weather = weather;
    }

    /// The machine sends so many messages more and then falls silent, as when somebody pulls the plug. Nobody is told.
    pub fn silence_after(&self, machine: &ChaosTransport, messages: usize) {
        self.0.borrow_mut().left.insert(machine.machine, messages);
    }
}

impl Net {
    fn happens(&mut self, of_1000: u32) -> bool {
        self.rng.below(1000) < of_1000
    }

    fn a_delay(&mut self) -> Duration {
        let Weather {
            fastest, slowest, ..
        } = self.weather;
        let spread =
            u32::try_from(slowest.saturating_sub(fastest).as_micros()).expect("a delay of minutes");
        fastest + Duration::from_micros(self.rng.below(spread + 1).into())
    }

    /// How long a message takes that is sent again until it arrives.
    fn a_sure_delay(&mut self) -> Duration {
        let mut delay = self.a_delay();
        while self.happens(self.weather.lost) {
            delay += self.weather.slowest * 2;
        }
        delay
    }

    fn fly(&mut self, to: Way, arrives: Duration, what: Incoming) {
        self.sent += 1;
        self.flying.insert((to.0, arrives, self.sent), (to.1, what));
    }

    fn send(&mut self, from: Way, channel: Channel, bytes: Vec<u8>) {
        if let Some(left) = self.left.get_mut(&from.0) {
            if *left == 0 {
                return;
            }
            *left -= 1;
        }
        let Some(&to) = self.ways.get(&from) else {
            return;
        };
        let len = bytes.len();
        let message = Incoming::Message {
            from: to.1,
            channel,
            bytes,
        };
        match channel {
            Channel::Ordered => {
                let arrives = self.in_order(to);
                self.fly(to, arrives, message);
            }
            Channel::Latest => {
                if self.happens(self.weather.repeated) {
                    let arrives = self.now + self.a_delay();
                    self.fly(to, arrives, message.clone());
                }
                if !self.happens(self.weather.lost) {
                    let arrives = self.now + self.a_delay();
                    self.fly(to, arrives, message);
                }
            }
            Channel::Bulk => {
                let takes = Duration::from_secs(len as u64) / self.weather.bulk_per_second;
                let now = self.now;
                let leaves = self.bulk.entry(to).or_default();
                *leaves = now.max(*leaves) + takes;
                let arrives = *leaves + self.a_sure_delay();
                self.fly(to, arrives, message);
            }
        }
    }

    /// When a message arrives that is sent now and overtakes none.
    fn in_order(&mut self, to: Way) -> Duration {
        let arrives = self.now + self.a_sure_delay();
        let last = self.ordered.entry(to).or_default();
        *last = arrives.max(*last);
        *last
    }
}

/// The end of one machine on a [`ChaosNet`].
#[derive(Debug)]
pub struct ChaosTransport {
    machine: Machine,
    net: Rc<RefCell<Net>>,
}

impl Transport for ChaosTransport {
    fn send(&mut self, to: LinkId, channel: Channel, bytes: Vec<u8>) {
        let from = (self.machine, to);
        self.net.borrow_mut().send(from, channel, bytes);
    }

    fn poll(&mut self) -> Vec<Incoming> {
        let mut net = self.net.borrow_mut();
        let net = &mut *net;
        let due = (self.machine, Duration::ZERO, 0)..=(self.machine, net.now, u64::MAX);
        let mut arrived = Vec::new();
        for (_, (link, what)) in net.flying.extract_if(due, |_, _| true) {
            let way = (self.machine, link);
            if net.ways.contains_key(&way) {
                if what == Incoming::Gone(link) {
                    net.ways.remove(&way);
                }
                arrived.push(what);
            }
        }
        arrived
    }

    fn stats(&self, link: LinkId) -> LinkStats {
        let net = self.net.borrow();
        let to = net.ways.get(&(self.machine, link));
        let leaves = to.and_then(|to| net.bulk.get(to));
        let waits = leaves.map_or(Duration::ZERO, |leaves| leaves.saturating_sub(net.now));
        let waiting = waits.as_micros() * u128::from(net.weather.bulk_per_second) / 1_000_000;
        LinkStats {
            round_trip: net.weather.fastest + net.weather.slowest,
            bulk_waiting: usize::try_from(waiting).unwrap_or(usize::MAX),
        }
    }

    fn close(&mut self, link: LinkId) {
        let mut net = self.net.borrow_mut();
        let from = (self.machine, link);
        if net.left.get(&self.machine) != Some(&0)
            && let Some(&to) = net.ways.get(&from)
        {
            let arrives = net.in_order(to);
            net.fly(to, arrives, Incoming::Gone(to.1));
        }
        net.ways.remove(&from);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    /// The numbers of the messages that arrive on each channel when 200 are sent on each in a storm.
    fn a_storm(seed: u64) -> BTreeMap<&'static str, Vec<u8>> {
        let net = ChaosNet::new(seed, Weather::STORM);
        let (mut one, mut other) = (net.machine(), net.machine());
        let (there, back) = net.connect(&one, &other);
        let mut arrived: BTreeMap<_, Vec<u8>> = BTreeMap::new();
        for tick in 0..500_u32 {
            if let Ok(number @ 0..200) = u8::try_from(tick) {
                for channel in [Channel::Ordered, Channel::Latest, Channel::Bulk] {
                    one.send(there, channel, vec![number]);
                }
            }
            net.advance(Duration::from_millis(10));
            for incoming in other.poll() {
                let Incoming::Message {
                    from,
                    channel,
                    bytes,
                } = incoming
                else {
                    panic!("{incoming:?}");
                };
                assert_eq!(from, back);
                let name = match channel {
                    Channel::Ordered => "ordered",
                    Channel::Latest => "latest",
                    Channel::Bulk => "bulk",
                };
                arrived.entry(name).or_default().push(bytes[0]);
            }
        }
        arrived
    }

    #[test]
    fn each_channel_keeps_its_promise_in_a_storm() {
        let arrived = a_storm(1);
        let all: Vec<u8> = (0..200).collect();
        assert_eq!(arrived["ordered"], all);
        assert_ne!(arrived["bulk"], all, "one overtakes another");
        let mut bulk = arrived["bulk"].clone();
        bulk.sort_unstable();
        assert_eq!(bulk, all);
        let latest = &arrived["latest"];
        let different: BTreeSet<_> = latest.iter().collect();
        assert!(different.len() < 200, "some are lost");
        assert!(different.len() < latest.len(), "some come twice");
        assert!(!latest.is_sorted(), "one overtakes another");
    }

    #[test]
    fn a_seed_gives_the_same_storm_again() {
        assert_eq!(a_storm(2), a_storm(2));
        assert_ne!(a_storm(2), a_storm(3));
    }

    #[test]
    fn a_closed_link_is_gone_and_a_silent_machine_tells_nobody() {
        let net = ChaosNet::new(1, Weather::FINE);
        let (mut one, mut other) = (net.machine(), net.machine());
        let (there, back) = net.connect(&one, &other);
        net.silence_after(&other, 1);
        for byte in 0..3 {
            other.send(back, Channel::Ordered, vec![byte]);
            one.send(there, Channel::Ordered, vec![byte]);
        }
        one.close(there);
        net.advance(Duration::from_secs(1));
        assert_eq!(one.poll(), [], "its end is closed");
        let arrived = other.poll();
        assert_eq!(arrived.len(), 4);
        assert_eq!(arrived[3], Incoming::Gone(back));

        let (there, back) = net.connect(&one, &other);
        other.close(back);
        net.advance(Duration::from_secs(1));
        assert_eq!(one.poll(), []);
        assert_eq!(one.stats(there).bulk_waiting, 0);
    }

    #[test]
    fn what_is_large_waits_for_its_turn() {
        let weather = Weather {
            bulk_per_second: 1000,
            ..Weather::FINE
        };
        let net = ChaosNet::new(1, weather);
        let (mut one, mut other) = (net.machine(), net.machine());
        let (there, _) = net.connect(&one, &other);
        for _ in 0..3 {
            one.send(there, Channel::Bulk, vec![0; 1000]);
        }
        assert_eq!(one.stats(there).bulk_waiting, 3000);
        net.advance(Duration::from_millis(1500));
        assert_eq!(one.stats(there).bulk_waiting, 1500);
        assert_eq!(other.poll().len(), 1);
    }
}
