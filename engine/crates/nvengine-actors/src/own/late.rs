// SPDX-License-Identifier: GPL-3.0-only

//! The own body of a guest whose host is far away. The host, the link and the simulation are made up, and time is a number
//! that the test counts, so nothing here waits.

use std::collections::VecDeque;
use std::ops::Range;

use nvsim_actors::Velocity;
use nvsim_core::{CommandSource, EventSeq};

use super::*;
use crate::predict::made::{
    EAST, FLAT, RUN, STAND, Simulated, TICK, TO_THE_BORDER, TO_THE_SLOPE, TO_THE_STEPS,
    TO_THE_WALL, World, stands,
};

const BODY: FormId = FormId::MAX;
/// How many parts a tick has in the clocks here: a millisecond is 60 of them.
const TICK_OF_A_CLOCK: u32 = 1000;

/// When something that is sent at one millisecond arrives.
#[derive(Debug, Clone, Copy)]
enum Link {
    /// There is none: this machine has the simulation.
    Alone,
    /// So many milliseconds there and back again.
    Late(u32),
    /// The same, and what is on its way comes out only every so many milliseconds, all at once.
    InClumps(u32, u32),
}

impl Link {
    fn arrives(self, sent: u32) -> u32 {
        match self {
            Self::Alone => sent,
            Self::Late(both) => sent + both / 2,
            Self::InClumps(both, every) => (sent + both / 2).next_multiple_of(every),
        }
    }
}

/// One play of a guest.
#[derive(Debug, Clone)]
struct Play {
    link: Link,
    /// How long each frame takes, over and over again, in milliseconds.
    frames: &'static [u32],
    start: [f32; 3],
    /// What the player wants in each tick, counted from 1.
    wants: fn(u32) -> Wish,
    /// How many wishes the host does in one tick. That of `nvsim-coop` does one, and the others wait.
    at_once: usize,
    /// From and to when the machine of the host stands still, and that of the guest, in milliseconds.
    host_stops: Range<u32>,
    guest_stops: Range<u32>,
    /// In which ticks of the simulation the world rests.
    rests: Range<u64>,
    /// How long it takes, in milliseconds. After that nobody asks for anything, and all is answered.
    lasts: u32,
}

impl Play {
    fn new(link: Link, start: [f32; 3], wants: fn(u32) -> Wish) -> Self {
        Self {
            link,
            frames: &[7],
            start,
            wants,
            at_once: usize::MAX,
            host_stops: 0..0,
            guest_stops: 0..0,
            rests: 0..0,
            lasts: 3500,
        }
    }
}

/// A picture.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Picture {
    /// When it was, in milliseconds.
    at: u32,
    /// The number of the last wish before it.
    wish: u32,
    /// Where the feet are for the eyes.
    feet: Vec3,
    /// Where the simulation of this machine has the body then, between its last two ticks.
    simulated: Vec3,
}

struct Played {
    pictures: Vec<Picture>,
    /// The player at the end, when everything was answered, and what the simulation says.
    own: OwnBody,
    row: PersonRow,
    /// How often solids were asked for beside the simulation.
    asked: u32,
}

fn delta(tick: u64, rows: Vec<(FormId, PersonRow)>, full: bool) -> ProjectionDelta<PersonRow> {
    let (added, changed) = if full { (rows, vec![]) } else { (vec![], rows) };
    ProjectionDelta {
        tick: Tick(tick),
        events: EventSeq(0),
        full,
        added,
        changed,
        removed: Vec::new(),
    }
}

/// How much of the next tick went by.
struct Clock(u32);

impl Clock {
    /// So many milliseconds went by. Gives how many ticks are due.
    fn due(&mut self, went: u32) -> u32 {
        let parts = self.0 + went * 60;
        let ticks = parts / TICK_OF_A_CLOCK;
        // As the clock of the simulation: what is too much is gone.
        self.0 = if ticks > 5 {
            0
        } else {
            parts % TICK_OF_A_CLOCK
        };
        ticks.min(5)
    }

    fn fraction(&self) -> f32 {
        f32::from(u16::try_from(self.0).unwrap()) / 1000.0
    }
}

/// Plays it on the machine of the guest. `numbered` says whether a wish gets a number, as it does as soon as it becomes a
/// command.
fn play(play: &Play, numbered: bool) -> Played {
    let Play {
        link, wants, lasts, ..
    } = *play;
    let world = World::new();
    let mut row = stands(play.start);
    row.player = Some(FIRST);
    let mut simulated = Simulated::new(row);
    let mut own = OwnBody::default();
    own.follow(FIRST, &delta(0, vec![(BODY, row)], true), None, TICK);

    let mut to_host: VecDeque<(u32, u64, Wish)> = VecDeque::new();
    let mut to_guest: VecDeque<(u32, Vec<(u64, Wish)>)> = VecDeque::new();
    let mut clock = Clock(0);
    let (mut now, mut wished, mut tick) = (0_u32, 0_u32, 0_u64);
    let mut host_ticks = 0_u32;
    let mut pictures = Vec::new();
    let mut asked = 0;
    for frame in play.frames.iter().cycle() {
        if now > lasts + 2500 {
            break;
        }
        let before = now;
        now += frame;
        if play.guest_stops.contains(&now) {
            now = play.guest_stops.end;
        }
        let due = clock.due(now - before);
        if now <= lasts {
            for _ in 0..due {
                wished += 1;
                let wish = wants(wished);
                to_host.push_back((link.arrives(now), wished.into(), wish));
                if numbered {
                    own.ask(wished.into(), wish);
                }
            }
        }
        // The host closes a batch for each of its ticks.
        let mut take = |until: u32| {
            let next = || to_host.pop_front_if(|(at, ..)| *at <= until);
            let batch = std::iter::from_fn(next).map(|(_, number, wish)| (number, wish));
            batch.take(play.at_once).collect()
        };
        if let Link::Alone = link {
            for _ in 0..due {
                let batch = to_host.pop_front().map(|(_, number, wish)| (number, wish));
                to_guest.push_back((now, batch.into_iter().collect()));
            }
        } else {
            loop {
                let at = (host_ticks + 1) * TICK_OF_A_CLOCK / 60;
                if at > now {
                    break;
                }
                host_ticks += 1;
                if !play.host_stops.contains(&at) {
                    // It is for the next tick but one, so that it is there in time.
                    to_guest.push_back((link.arrives(at + 17), take(at)));
                }
            }
        }
        // The guest makes no more than 8 ticks in a frame.
        for _ in 0..8 {
            let Some((_, batch)) = to_guest.pop_front_if(|(at, _)| *at <= now) else {
                break;
            };
            tick += 1;
            simulated.rests = play.rests.contains(&tick);
            let wants: Vec<_> = batch.iter().map(|(_, wish)| *wish).collect();
            let before = simulated.row;
            let row = simulated.tick(&world, &wants);
            // The same row again says that nobody moved, so the eyes rest.
            assert!(row != before || row.velocity == Velocity::default());
            let rows = (row != before).then_some((BODY, row));
            let answered = batch.last().map(|(number, _)| *number).filter(|_| numbered);
            own.follow(
                FIRST,
                &delta(tick, rows.into_iter().collect(), false),
                answered,
                TICK,
            );
        }
        let of_the_simulation = world.asked.get();
        let rests = simulated.rests;
        own.go_ahead(|_| (!rests).then(|| world.mover()), TICK);
        asked += world.asked.get() - of_the_simulation;
        let (feet, _) = own.shown(clock.fraction(), TICK).unwrap();
        let went = Vec3::from(simulated.row.velocity.xyz()) * TICK;
        let simulated = Vec3::from(simulated.row.position.xyz());
        pictures.push(Picture {
            at: now,
            wish: wished,
            feet,
            simulated: simulated - went * (1.0 - clock.fraction()),
        });
    }
    Played {
        pictures,
        own,
        row: simulated.row,
        asked,
    }
}

const LINKS: [Link; 7] = [
    Link::Late(0),
    Link::Late(50),
    Link::Late(150),
    Link::Late(300),
    Link::InClumps(50, 60),
    Link::InClumps(150, 100),
    Link::InClumps(300, 60),
];
const STARTS: [[f32; 3]; 5] = [FLAT, TO_THE_WALL, TO_THE_STEPS, TO_THE_SLOPE, TO_THE_BORDER];
const FRAMES: [&[u32]; 4] = [&[7], &[22], &[16, 17, 17], &[4, 31, 9]];

/// Stands for half a second, runs for two and stands again.
fn runs(number: u32) -> Wish {
    if RUNS.contains(&number) { RUN } else { STAND }
}

const RUNS: Range<u32> = 30..150;

/// The same, with two jumps on the way and a turn from one side to the other.
fn jumps(number: u32) -> Wish {
    let turn = u16::try_from(number.min(150) * 40).unwrap();
    Wish {
        jump: number == 50 || number == 110,
        look: Look::new(EAST - 2500 + turn, 0).unwrap(),
        ..runs(number)
    }
}

/// How fast the picture goes from each one to the next, in units per second, with the number of the wish before it.
fn speeds(pictures: &[Picture]) -> Vec<(u32, Vec3)> {
    let pairs = pictures.windows(2);
    let speed = |pair: &[Picture]| {
        let seconds = f32::from(u16::try_from(pair[1].at - pair[0].at).unwrap()) / 1000.0;
        (pair[0].wish, (pair[1].feet - pair[0].feet) / seconds)
    };
    pairs.map(speed).collect()
}

/// Every play here, with its name.
fn plays(links: &[Link]) -> Vec<Play> {
    let mut plays = Vec::new();
    for link in links {
        for start in STARTS {
            for frames in FRAMES {
                for wants in [runs, jumps] {
                    plays.push(Play {
                        frames,
                        ..Play::new(*link, start, wants)
                    });
                }
            }
        }
    }
    plays
}

#[test]
fn whoever_is_alone_sees_what_the_simulation_says_and_nobody_works_anything_out() {
    for alone in plays(&[Link::Alone]) {
        let with_numbers = play(&alone, true);
        // Without a number a wish is not waited for, and the picture follows the rows and nothing else.
        assert_eq!(with_numbers.pictures, play(&alone, false).pictures);
        assert_eq!(with_numbers.asked, 0);
        if alone.start == FLAT && !(alone.wants)(50).jump {
            // Here the eyes have nothing to be soft about, except for the rounding of a place.
            for picture in with_numbers.pictures {
                let off = picture.feet.distance(picture.simulated);
                assert!(off < 0.01, "{alone:?}: {picture:?}");
            }
        }
    }
}

/// The same play for somebody who has no host.
fn alone(late: &Play) -> Played {
    let alone = Play {
        frames: late.frames,
        ..Play::new(Link::Alone, late.start, late.wants)
    };
    play(&alone, true)
}

/// A guest whose messages take always the same time sees what somebody alone sees, on every way, in every frame.
#[test]
fn a_host_that_is_far_away_changes_no_picture() {
    for late in plays(&[
        Link::Late(0),
        Link::Late(50),
        Link::Late(150),
        Link::Late(300),
    ]) {
        // With frames of other lengths the host can have two wishes for a tick. Then a jump, a turn or a step of a stair is a
        // tick earlier in the simulation too, and with the last frames even the end of the run.
        let is_even =
            late.frames != FRAMES[3] && late.start != TO_THE_STEPS && !(late.wants)(50).jump;
        if late.frames != FRAMES[0] && !is_even {
            continue;
        }
        let (alone, guest) = (alone(&late), play(&late, true));
        let pairs = alone.pictures.iter().zip(&guest.pictures);
        for (alone, guest) in pairs.take_while(|(alone, _)| alone.at <= late.lasts) {
            // With these two no message comes just when a batch is closed.
            let is_steady = matches!(late.link, Link::Late(50 | 150));
            let most = if is_steady { 0.0 } else { 0.2 };
            let far = alone.feet.distance(guest.feet);
            assert!(far <= most, "{late:?}: {alone:?} {guest:?}");
        }
        // It was worked out here, once for each wish. Those of one frame ask for the solids together.
        let wishes = guest.pictures.last().unwrap().wish + 1;
        assert!((wishes / 2..=wishes).contains(&guest.asked), "{late:?}");
    }
}

/// With a host that does one wish in each tick, clumps are like a link that is a little slower: while the player still
/// stands, as many wishes begin to wait there as it needs. So nothing is put right after that.
#[test]
fn clumps_change_no_picture_when_the_host_does_one_wish_in_each_tick() {
    for late in plays(&[
        Link::InClumps(50, 60),
        Link::InClumps(150, 100),
        Link::InClumps(300, 60),
    ]) {
        let guest = Play {
            at_once: 1,
            ..late.clone()
        };
        let (alone, guest) = (alone(&late), play(&guest, true));
        // Beside the other frames the clumps come at another moment each time. So the link can need one wish more when the
        // player runs already, and that tick of the way is put right once.
        let is_known = [FRAMES[0], FRAMES[2]].contains(&late.frames);
        let most = if is_known { 0.01 } else { 10.0 };
        let pairs = alone.pictures.iter().zip(&guest.pictures);
        for (alone, guest) in pairs.take_while(|(alone, _)| alone.at <= late.lasts) {
            let far = alone.feet.distance(guest.feet);
            assert!(far <= most, "{late:?}: {alone:?} {guest:?}");
        }
    }
}

/// Every play with a host, also with one that stands still for so many milliseconds, and on a machine that does. The run
/// begins with the wish 30, in the middle of the time that is lost.
fn all_with_a_host(stops: u32) -> Vec<Play> {
    let mut plays = plays(&LINKS);
    for (host_stops, guest_stops) in [(450..450 + stops, 0..0), (0..0, 450..450 + stops)] {
        let mut stopped = self::plays(&LINKS);
        stopped.retain(|play| play.frames == FRAMES[1] || play.frames == FRAMES[3]);
        plays.extend(stopped.into_iter().map(|play| Play {
            host_stops: host_stops.clone(),
            guest_stops: guest_stops.clone(),
            ..play
        }));
    }
    plays
}

#[test]
fn the_own_body_goes_in_the_frame_after_the_key() {
    // With more, some of these wishes would wait for longer than half a second.
    for late in all_with_a_host(100) {
        let pictures = play(&late, true).pictures;
        for (wish, axis) in [(RUNS.start, 0), (50, 2)] {
            if axis == 2 && !(late.wants)(wish).jump {
                continue;
            }
            // The first frame that has the wish.
            let first = pictures.iter().position(|picture| picture.wish >= wish);
            let first = first.unwrap();
            let way = pictures[first + 1].feet[axis] - pictures[first - 1].feet[axis];
            assert!(way > 1.0, "{late:?}: {way}");
        }
    }
}

#[test]
fn when_everything_is_answered_the_own_body_is_where_the_simulation_has_it() {
    for late in all_with_a_host(1000) {
        let Played {
            pictures, own, row, ..
        } = play(&late, true);
        let mine = own.body.unwrap();
        assert!(!mine.ahead.waits());
        let is = pictures.last().unwrap().feet;
        assert!(is.x > late.start[0] + 250.0, "{late:?}: it ran");
        let is = <[f32; 3]>::from(is).map(f32::to_bits);
        assert_eq!(is, row.position.xyz().map(f32::to_bits), "{late:?}");
    }
}

/// Also when messages come in clumps: a run is as even as for somebody alone, and somebody who stands does stand, at a wall
/// too.
#[test]
fn nothing_trembles() {
    for late in plays(&LINKS) {
        let jumps = (late.wants)(50).jump;
        if jumps && [TO_THE_SLOPE, TO_THE_STEPS].contains(&late.start) {
            // Whoever comes down on the edge of a step or on a steep place is stopped, also alone, and with a tick less of the
            // run it is another place. The first test with a host has these ways.
            continue;
        }
        let pictures = play(&late, true).pictures;
        let (is, wanted) = (speeds(&pictures), speeds(&alone(&late).pictures));
        let within = |speeds: &[(u32, Vec3)], wishes: Range<u32>| -> Vec<Vec3> {
            let speeds = speeds.iter().filter(|(wish, _)| wishes.contains(wish));
            speeds.map(|(_, speed)| *speed).collect()
        };
        // Until shortly before the key is let go. At the wall the slowest is nothing.
        let runs = 32..146;
        let wanted = within(&wanted, runs.clone())
            .into_iter()
            .map(|speed| speed.x);
        let (least, most) = wanted.fold((f32::MAX, f32::MIN), |(least, most), speed| {
            (least.min(speed), most.max(speed))
        });
        // What the eyes make up for: a tick that the host had without a wish, or all of a clump.
        let off = match late.link {
            Link::Alone | Link::Late(_) => 70.0,
            Link::InClumps(..) => 150.0,
        };
        for speed in within(&is, runs) {
            let is_even = (least - off..most + off).contains(&speed.x);
            assert!(is_even, "{late:?}: {speed}, and not {least} to {most}");
        }
        // The wall is reached with the wish 95, and the last jump ends with the wish 164. The eyes need a third of a second.
        let is_at_a_wall = late.start == TO_THE_WALL && !jumps;
        let stands = if is_at_a_wall { 125 } else { 200 }..210;
        for speed in within(&is, stands) {
            let most = if is_at_a_wall { 0.1 } else { 5.0 };
            assert!(speed.length() < most, "{late:?}: {speed}");
        }
        if late.start == FLAT && jumps {
            let in_the_air = pictures.iter().map(|picture| picture.feet.z > 5.0);
            let in_the_air: Vec<_> = in_the_air.collect();
            let leaves = in_the_air.windows(2).filter(|pair| !pair[0] && pair[1]);
            assert_eq!(leaves.count(), 2, "{late:?}: a jump is one jump");
            let highest = pictures.iter().map(|picture| picture.feet.z);
            let highest = highest.fold(0.0, f32::max);
            assert!((60.0..80.0).contains(&highest), "{late:?}: {highest}");
        }
    }
}

#[test]
fn every_tick_gets_the_answers_of_this_player_up_to_it() {
    let me = PeerId(3);
    let applied = |tick| Answer::Applied {
        tick: Tick(tick),
        created: None,
    };
    let answers = [
        (CommandSource::Peer(me), 7, applied(20)),
        (CommandSource::Peer(FIRST), 90, applied(20)),
        (CommandSource::Peer(me), 8, applied(20)),
        // It names no tick, and counts with those before it.
        (CommandSource::Peer(me), 9, Answer::Dropped),
        (CommandSource::Peer(me), 10, applied(22)),
        (CommandSource::Console, 91, applied(22)),
    ];
    let answers = answers.map(|(source, seq, answer)| Answered {
        source,
        seq,
        answer,
    });
    let mine = answers
        .iter()
        .filter(|answered| player_of(&answered.source) == Some(me));
    let mut mine = mine.peekable();
    let of_ticks = [19, 20, 21, 22, 23].map(|tick| answered_by(Tick(tick), &mut mine));
    assert_eq!(of_ticks, [None, Some(9), None, Some(10), None]);
}

#[test]
fn a_body_that_nobody_answers_goes_on_for_half_a_second_and_stands_still() {
    let far = play(&Play::new(Link::Late(1_000_000), FLAT, |_| RUN), true);
    let speeds = speeds(&far.pictures);
    let goes = |ticks: Range<u32>| {
        let speeds = speeds.iter().filter(move |(wish, _)| ticks.contains(wish));
        speeds.map(|(_, speed)| speed.x).fold(0.0, f32::max)
    };
    assert!(goes(2..29) > 340.0);
    assert_eq!(goes(31..200).to_bits(), 0.0_f32.to_bits());
    let end = far.pictures.last().unwrap().feet.x - FLAT[0];
    assert!((end - 30.0 * 350.0 / 60.0).abs() < 0.1, "{end}");
}

#[test]
fn while_the_world_rests_the_body_is_where_the_simulation_has_it() {
    // It runs when the rest begins, and lets go of the key in the middle of it.
    fn lets_go(number: u32) -> Wish {
        if (30..130).contains(&number) {
            RUN
        } else {
            STAND
        }
    }
    for link in LINKS {
        for (wants, goes_on) in [(lets_go as fn(u32) -> Wish, false), (|_| RUN, true)] {
            let late = Play {
                rests: 100..160,
                ..Play::new(link, FLAT, wants)
            };
            let Played { pictures, .. } = play(&late, true);
            let in_ticks = |ticks: Range<u32>| {
                let pictures = pictures.iter();
                pictures.filter(move |picture| ticks.contains(&(picture.at * 60 / 1000)))
            };
            // A clump can bring the ticks of a tenth of a second at once, and the link is slow. The eyes need a third of a
            // second to come back.
            let resting = in_ticks(152..158);
            let mut last = Vec3::ZERO;
            for picture in resting {
                let off = picture.feet.distance(picture.simulated);
                assert!(off < 1.5, "{late:?}: {picture:?}");
                last = picture.simulated;
            }
            let after = in_ticks(200..205).next().unwrap();
            let way = after.feet.x - last.x;
            assert_eq!(way > 50.0, goes_on, "{late:?}: {way}");
            assert!(goes_on || way.abs() < 0.01, "{late:?}: {way}");
        }
    }
}
