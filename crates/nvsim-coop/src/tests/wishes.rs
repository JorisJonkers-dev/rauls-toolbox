// SPDX-License-Identifier: GPL-3.0-only

//! What a player does in one tick is done by the host in one tick.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::time::Duration;

use nvdata_resolve::FormId;
use nvsim_actors::commands::steer;
use nvsim_actors::stores::players::{PLAYERS, body_of};
use nvsim_actors::{ActorCommand, CharacterId, Walk};
use nvsim_core::{Answer, PeerId, Tick};
use nvsim_dialogue::DialogueCommand;
use nvsim_dialogue::commands::{start, stop};
use nvsim_dialogue::stores::talks::{TALKS, rests};
use nvsim_game::{Command, Simulation};
use nvsim_net::{Channel, Incoming, LinkId, LinkStats, Loopback, Transport, WhyOver};
use nvsim_testkit::village::SMITH;

use super::ordering::answers;
use super::village::{bodies, game, hosts};
use crate::testing::{Pair, Table, at, id, played, tick};
use crate::{HOST, JoinSetup, Outcome, SessionEvent};

const GUEST: PeerId = PeerId(1);
/// A tick of the simulation, and nothing less.
const TICK: Duration = Duration::from_nanos(16_666_667);

/// The way to the host. A message takes so many ticks, and what is on its way comes out only in every so many of them, all
/// at once.
#[derive(Debug, Clone, Copy)]
struct Way {
    late: u64,
    every: u64,
    /// How many ticks the clock of the guest is ahead of the host's. Batches are closed so much earlier.
    ahead: u32,
}

impl Way {
    const fn of(late: u64, every: u64) -> Self {
        let ahead = 0;
        Self { late, every, ahead }
    }
}

/// What arrives at the host over a [`Way`].
struct Through<'a> {
    link: &'a mut Loopback,
    flying: &'a mut VecDeque<(u64, Incoming)>,
    now: u64,
    way: Way,
}

impl Transport for Through<'_> {
    fn send(&mut self, to: LinkId, channel: Channel, bytes: Vec<u8>) {
        self.link.send(to, channel, bytes);
    }

    fn poll(&mut self) -> Vec<Incoming> {
        let arrives = (self.now + self.way.late).next_multiple_of(self.way.every);
        let sent = self.link.poll().into_iter().map(|what| (arrives, what));
        self.flying.extend(sent);
        let here = self.flying.partition_point(|(at, _)| *at <= self.now);
        self.flying.drain(..here).map(|(_, what)| what).collect()
    }

    fn stats(&self, link: LinkId) -> LinkStats {
        LinkStats {
            round_trip: TICK * 2 * self.way.ahead,
            ..self.link.stats(link)
        }
    }

    fn close(&mut self, link: LinkId) {
        self.link.close(link);
    }
}

fn wish(wish: steer::Command) -> Command {
    ActorCommand::from(wish).into()
}

/// Stands for half a second. Then it runs, and turns and changes its side in every tick.
fn zigzag(number: u16) -> steer::Command {
    let share = if number < 30 { 0 } else { 255 };
    steer::Command {
        walk: Walk {
            direction: if number.is_multiple_of(2) { 0 } else { 64 },
            share,
        },
        around: number.wrapping_mul(601),
        up: 0,
        jump: number == 90,
    }
}

fn ahead() -> steer::Command {
    steer::Command {
        walk: Walk {
            direction: 0,
            share: 255,
        },
        around: 0,
        up: 0,
        jump: false,
    }
}

fn body(simulation: &Simulation, player: PeerId) -> FormId {
    let players = simulation.sim().world().stores().get(PLAYERS);
    body_of(players, player).unwrap()
}

fn is_at_rest(simulation: &Simulation) -> bool {
    rests(simulation.sim().world().stores().get(TALKS))
}

/// A host and a guest who has a body, and everything that they said.
struct Two {
    pair: Pair,
    flying: VecDeque<(u64, Incoming)>,
    way: Way,
    frames: u64,
    of_host: Vec<SessionEvent>,
    of_guest: Vec<SessionEvent>,
    /// Where the host has the body of the guest after each tick.
    places: BTreeMap<Tick, [f32; 3]>,
}

impl Two {
    fn new(way: Way) -> Self {
        let joins = JoinSetup::new(CharacterId(71), played(game().keys().order()));
        let mut two = Self {
            pair: Pair::with([game(), game()], hosts(), joins).plays(),
            flying: VecDeque::new(),
            way,
            frames: 0,
            of_host: Vec::new(),
            of_guest: Vec::new(),
            places: BTreeMap::new(),
        };
        two.pair
            .host
            .send(&bodies().joins(HOST, CharacterId(70)))
            .unwrap();
        for _ in 0..10 {
            two.pair.frame();
        }
        two
    }

    /// Lets a tick pass on both machines.
    fn tick(&mut self) {
        let Pair {
            host,
            here,
            other,
            there,
            now,
        } = &mut self.pair;
        *now += TICK;
        self.frames += 1;
        self.of_guest
            .extend(other.poll(*now + TICK * self.way.ahead, there));
        let mut link = Through {
            link: here,
            flying: &mut self.flying,
            now: self.frames,
            way: self.way,
        };
        self.of_host.extend(host.poll(*now, &mut link));
        let simulation = host.simulation();
        let place = at(simulation, body(simulation, GUEST)).unwrap();
        self.places.insert(tick(simulation), place);
    }

    fn guest_wants(&mut self, wants: steer::Command) -> u64 {
        self.pair.other.send(&wish(wants)).unwrap()
    }
}

/// In which tick a command was applied, when it was.
fn applied(outcome: &Outcome) -> Option<Tick> {
    match outcome {
        Outcome::Answer(Answer::Applied { tick, .. }) => Some(*tick),
        Outcome::Answer(Answer::Dropped) => None,
        other => panic!("{other:?}"),
    }
}

/// Where the body of the guest is on the host after each wish of a [`zigzag`].
fn goes(way: Way) -> Vec<[f32; 3]> {
    const WISHES: u16 = 270;
    let mut two = Two::new(way);
    for number in 1..=WISHES {
        two.guest_wants(zigzag(number));
        two.tick();
    }
    for _ in 0..40 {
        two.tick();
    }
    let answers = answers(&two.of_guest);
    assert_eq!(answers.len(), usize::from(WISHES));
    let ticks = answers.values().map(|outcome| applied(outcome).unwrap());
    let ticks: Vec<_> = ticks.collect();
    // One after the other, except while the body stands and the link shows what it needs.
    let gaps = ticks.windows(2).map(|two| two[1].0 - two[0].0);
    let gaps: Vec<_> = gaps.collect();
    assert_eq!(gaps[29..], [1; 240], "{way:?}");
    if way.every == 1 {
        assert_eq!(gaps, [1; 269]);
        assert_eq!(
            ticks[0].0,
            two.places.first_key_value().unwrap().0.0 + way.late + 1
        );
    }
    ticks.iter().map(|tick| two.places[tick]).collect()
}

#[test]
fn a_body_goes_the_same_way_when_its_messages_come_in_clumps() {
    let steady = goes(Way::of(0, 1));
    // It goes, and jumps on the way.
    let [x, y, _] = steady[29];
    assert!(steady.iter().any(|at| (at[0] - x).hypot(at[1] - y) > 100.0));
    for way in [(3, 1), (0, 3), (1, 3), (2, 3), (7, 5)] {
        let (late, every) = way;
        assert_eq!(goes(Way::of(late, every)), steady, "{way:?}");
    }
}

/// The host begins a conversation while a guest runs, and ends it.
fn talks_and_goes_on(way: Way) {
    let mut two = Two::new(way);
    let speaker = id(0, SMITH);
    let begins = DialogueCommand::from(start::Command {
        speaker,
        player: None,
        topic: None,
    });
    let ends = DialogueCommand::from(stop::Command {
        speaker,
        player: None,
    });
    let mut at_rest = Vec::new();
    let (mut first, mut last) = (None, None);
    for frame in 1..=240 {
        let seq = two.guest_wants(ahead());
        let own = two.pair.host.send(&wish(ahead())).unwrap();
        assert!(own > 0);
        match frame {
            60 => drop(two.pair.host.send(&begins.clone().into()).unwrap()),
            150 => drop(two.pair.host.send(&ends.clone().into()).unwrap()),
            _ => {}
        }
        two.tick();
        // The wish is for the tick that was made now.
        if is_at_rest(two.pair.other.simulation()) {
            at_rest.push(seq);
        }
        let host = two.pair.host.simulation();
        if is_at_rest(host) {
            first.get_or_insert(tick(host));
            last = Some(tick(host));
        }
    }
    for _ in 0..40 {
        two.tick();
    }
    let (first, last) = (first.unwrap(), last.unwrap());
    assert!(last.0 - first.0 > 60, "{first} {last}");
    assert!(at_rest.len() > 60);

    let of_guest = answers(&two.of_guest);
    assert_eq!(of_guest.len(), 240);
    for seq in &at_rest {
        // Only a machine that is ahead has one in a batch that was closed before the host knew of the rest. It moves nobody.
        let done = applied(&of_guest[seq]);
        let is_harmless = way.ahead > 0 && done.is_some_and(|tick| tick.0 < first.0 + 10);
        assert!(done.is_none() || is_harmless, "{seq}: {done:?}");
    }
    // Nobody goes on before the first wish from after the rest is there.
    let after = of_guest.range(at_rest.last().unwrap() + 1..);
    let after: Vec<_> = after.map(|(_, outcome)| applied(outcome)).collect();
    let next = after.iter().flatten().min().unwrap();
    let next = *next;
    assert!((1..15).contains(&(next.0 - last.0)), "{last} {next}");
    if way.every == 1 {
        // All of them are done, also those that were there before the host had made the first tick after the rest.
        assert!(after.iter().all(Option::is_some), "{after:?}");
    }
    let resting = two.places.range(first..next);
    let resting: BTreeSet<_> = resting.map(|(_, place)| place.map(f32::to_bits)).collect();
    assert_eq!(resting.len(), 1);
    assert!(two.places[&next][1] > two.places[&first][1]);
    // And the player at the host has an answer for everything as well.
    assert_eq!(answers(&two.of_host).len(), 242);
}

#[test]
fn what_was_wanted_while_everybody_talked_is_not_done_after_it() {
    talks_and_goes_on(Way::of(6, 3));
    talks_and_goes_on(Way::of(2, 1));
}

#[test]
fn a_machine_that_is_ahead_of_the_host_goes_on_with_its_first_wish_after_a_rest() {
    let ahead = 5;
    talks_and_goes_on(Way {
        ahead,
        ..Way::of(0, 1)
    });
}

/// Everybody sends a wish for each tick by the clock, for so many of them.
fn everybody_runs(table: &mut Table, ticks: u32) {
    let begins = table.net.now();
    for tick in 1..=ticks {
        while table.net.now() < begins + TICK * tick {
            table.step();
        }
        for seat in table.seats.iter_mut().filter(|seat| !seat.gone) {
            seat.session.send(&wish(ahead())).unwrap();
        }
    }
}

#[test]
fn every_wish_has_one_answer_and_no_tick_has_two_of_a_player() {
    let (mut table, first, second) = super::bodies::table();
    table.run(Duration::from_secs(1));
    everybody_runs(&mut table, 360);

    // One leaves with wishes on the way and comes back with the same character.
    let seat = &mut table.seats[second];
    let said = seat.session.leave(&mut seat.link);
    assert_eq!(said.last(), Some(&SessionEvent::Over(WhyOver::Left)));
    seat.said.extend(said);
    seat.gone = true;
    // The host has to hear of it before it gives the character to somebody.
    table.run(Duration::from_secs(1));
    let again = table.add_as(super::bodies::game(), CharacterId(72));
    table.run(Duration::from_secs(1));
    everybody_runs(&mut table, 240);
    table.run(Duration::from_secs(2));

    let mut dropped = Vec::new();
    for seat in [0, first, second, again] {
        let answers = answers(&table.seats[seat].said);
        let highest = *answers.last_key_value().unwrap().0;
        // The host lets three come in and one go, and these commands are nobody's.
        let nobodys = if seat == 0 { 4 } else { 0 };
        assert_eq!(answers.len() as u64 + nobodys, highest, "{seat}");
        assert!(answers.len() > 200, "{seat}");
        let lost = answers.values().filter(|answer| **answer == Outcome::Lost);
        assert_eq!(lost.count() > 0, seat == second, "{seat}");
        let known = answers.values().filter(|answer| **answer != Outcome::Lost);
        let ticks: Vec<_> = known.map(applied).collect();
        dropped.push(ticks.iter().filter(|tick| tick.is_none()).count());
        let ticks: Vec<_> = ticks.into_iter().flatten().collect();
        assert!(ticks.is_sorted_by(|one, next| one < next), "{seat}");
    }
    // The host has no link, and the storm lets the others skip some.
    assert_eq!(dropped[0], 0);
    assert!(dropped[1] > 0, "{dropped:?}");
    let states = table.states();
    assert_eq!(states, [states[0]; 3]);
}
