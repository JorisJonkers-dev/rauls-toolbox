// SPDX-License-Identifier: GPL-3.0-only

//! How a spinner moves. It knows no clock: whoever draws says how long the last picture was on the screen, and what comes out is
//! what the shader has to know.
//!
//! A picture that was late moves a spinner on by [`LATEST`] at most. While a place is loaded single pictures can take long, and
//! after such a one the wheel goes on from where it was seen last. It never jumps to where it would have been.

use std::f32::consts::{PI, TAU};
use std::time::Duration;

use nvengine_ui::screens::loading::spinner::Spinner;

mod ball;

use ball::Ball;

/// The longest step that a spinner makes from one picture to the next, however long the last one was seen.
pub const LATEST: Duration = Duration::from_millis(50);
/// The steps in which everything is worked out, so it is the same at 30 pictures in a second and at 240.
const STEP: f32 = 1.0 / 240.0;
/// How long a picture is open to the light, as a part of the time until the next one. What turns fast is blurred by that.
const OPEN: f32 = 0.6;
/// How long a spinner takes to come to its end when everything is loaded.
const ENDS: f32 = 0.32;

/// What the shader has to know, by the names in the heads of the drawings.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Pose {
    /// How far it is turned, how far it turns while a picture is open, how much is loaded, and how far its light is on its way.
    pub state: [f32; 4],
    pub more: [[f32; 4]; 2],
}

/// A spinner that moves.
#[derive(Debug, Clone)]
pub struct Motion {
    spinner: Spinner,
    /// For how long it moves already, in seconds.
    time: f32,
    /// How far it is turned, in radians. It stays below a whole turn, so it is as exact after an hour.
    turn: f32,
    /// How fast it turns, from 0 to 1.
    speed: f32,
    /// How far its light is on its way, from 0 to 1 and again.
    light: f32,
    /// How much of the place is loaded. What a player sees follows it softly.
    share: f32,
    /// Since when everything is loaded, in seconds.
    ends: Option<f32>,
    ball: Ball,
    reels: Reels,
    /// What of a step was left over.
    left: f32,
    /// How long the last picture was seen.
    last: f32,
}

impl Motion {
    /// A spinner that begins now. `chance` is any number: the ball falls elsewhere with another one.
    pub fn new(spinner: Spinner, chance: u64) -> Self {
        Self {
            spinner,
            time: 0.0,
            turn: 0.0,
            speed: 1.0,
            light: 0.0,
            share: 0.0,
            ends: None,
            ball: Ball::new(chance),
            reels: Reels::new(chance),
            left: 0.0,
            last: 0.0,
        }
    }

    /// Goes on after a picture that was seen for so long. `share` is how much is loaded, from 0 to 1. With `still` only its light
    /// changes.
    pub fn step(&mut self, seen: Duration, share: f32, still: bool) {
        let seen = seen.min(LATEST).as_secs_f32();
        self.last = seen;
        self.left += seen;
        if share >= 1.0 && self.ends.is_none() {
            self.ends = Some(0.0);
        } else if share < 1.0 {
            // The same screen is used for the next place.
            self.ends = None;
        }
        while self.left >= STEP {
            self.left -= STEP;
            self.light = (self.light + STEP / 5.2).fract();
            // It follows within a third of a second.
            self.share += (share.clamp(0.0, 1.0) - self.share) * (9.0 * STEP);
            if still {
                self.ball.stay();
                self.reels.stay();
                continue;
            }
            self.moves();
        }
        if still {
            self.last = 0.0;
        }
    }

    fn moves(&mut self) {
        self.time += STEP;
        let wanted = if let Some(ends) = &mut self.ends {
            *ends += STEP;
            // A wheel is heavy, and turns on slowly when the ball lies.
            0.22
        } else {
            1.0
        };
        self.speed += (wanted - self.speed) * (6.0 * STEP);
        let fast = self.speed * fast(self.spinner);
        self.turn = (self.turn + fast * STEP).rem_euclid(TAU);
        match self.spinner {
            Spinner::Wheel => self.ball.step(STEP, self.turn, fast, self.ends.is_some()),
            Spinner::Reels => self.reels.step(STEP, self.ends.is_some()),
            _ => {}
        }
    }

    /// What is seen now.
    pub fn pose(&self) -> Pose {
        let open = OPEN * self.last;
        let fast = self.speed * fast(self.spinner);
        let (more, turn) = match self.spinner {
            Spinner::Wheel => ([self.ball.seen(open), [0.0; 4]], self.turn),
            Spinner::Radiation => ([self.atom(open), [0.0; 4]], self.turn),
            Spinner::Reels => (self.reels.seen(open), self.turn),
            Spinner::Dial => ([dialled(self.time, self.ends, open), [0.0; 4]], self.turn),
            Spinner::Film => ([self.count(), [0.0; 4]], self.turn),
            Spinner::Geiger => ([self.needle(open), [0.0; 4]], self.turn),
            Spinner::Valve => ([self.warmth(), [0.0; 4]], self.turn),
            Spinner::Tape | Spinner::Record => ([[0.0; 4]; 2], self.turn),
        };
        Pose {
            state: [turn, fast * open, self.share, self.light],
            more,
        }
    }

    /// How far the electrons are, how fast, and how strong the light behind the sign is.
    fn atom(&self, open: f32) -> [f32; 4] {
        const AROUND: f32 = 2.9;
        let breath = 0.5 + 0.5 * (TAU * self.light * 2.0).sin();
        // It turns for hours without a number that is too large to be exact.
        let at = self.time * AROUND;
        [at, AROUND * open, 0.72 + 0.38 * breath, 0.0]
    }

    /// Which number is shown, how much of its second is over, and how the picture shakes in the gate.
    fn count(&self) -> [f32; 4] {
        // An old film has 24 pictures in a second, and all of it moves in those steps.
        let picture = (self.time * 24.0).floor();
        let second = picture / 24.0;
        let number = 8.0 - (second.floor() % 7.0);
        let is_over = self.ends.is_some_and(|ends| ends >= ENDS);
        let gone = if is_over { 1.0 } else { second.fract() };
        [number, gone, chance(picture) - 0.5, picture % 512.0]
    }

    /// Where the needle is, from 0 to 1, how fast, and how bright the lamp of the clicks.
    fn needle(&self, open: f32) -> [f32; 4] {
        let at = |time: f32| {
            let slow = 0.10 * (time * 1.7).sin() + 0.06 * (time * 4.3 + 1.0).sin();
            let fast =
                0.030 * (time * 23.0).sin() * (time * 7.1).sin() + 0.022 * (time * 41.0).sin();
            0.24 + 0.52 * self.share + (slow + fast) * (0.4 + 0.6 * self.speed)
        };
        let click = chance((self.time * 14.0).floor());
        let lamp = if click > 0.55 {
            1.0 - (self.time * 14.0).fract()
        } else {
            0.0
        };
        let now = at(self.time);
        [now.clamp(0.02, 0.98), now - at(self.time - open), lamp, 0.0]
    }

    /// How hot the wire is, and how bright the glass, from 0 to 1.
    fn warmth(&self) -> [f32; 4] {
        let warm = 1.0 - (-1.6 * self.time).exp();
        let hum = 0.94 + 0.06 * (TAU * self.light * 3.0).sin();
        let share = 0.35 + 0.65 * self.share;
        [warm * hum, warm * share * hum, 0.0, 0.0]
    }
}

/// How fast a spinner turns while something is loaded, in radians for a second.
const fn fast(spinner: Spinner) -> f32 {
    match spinner {
        Spinner::Wheel => 1.45,
        Spinner::Radiation => 0.62,
        Spinner::Tape => 2.1,
        // It turns 33 times and a third in a minute.
        Spinner::Record => TAU * 100.0 / 180.0,
        Spinner::Reels | Spinner::Dial | Spinner::Film | Spinner::Geiger | Spinner::Valve => 0.0,
    }
}

/// A number from 0 to 1 that seems to be by chance, always the same one for a whole number.
fn chance(of: f32) -> f32 {
    ((of * 12.9898).sin() * 43_758.547).rem_euclid(1.0)
}

/// How far the dial of a telephone is turned, in radians, and how fast. Somebody dials one number after the other: he turns it to
/// the stop and lets it go, and it runs back evenly.
fn dialled(time: f32, ends: Option<f32>, open: f32) -> [f32; 4] {
    const NUMBER: [u8; 7] = [5, 2, 8, 3, 7, 4, 6];
    /// From one hole to the next.
    const HOLE: f32 = PI / 6.0;
    let at = |time: f32| {
        let mut left = time;
        let long = |digit: u8| 0.30 + 0.62 * f32::from(digit) / 6.0;
        let all: f32 = NUMBER.iter().map(|digit| long(*digit) * 1.75 + 0.22).sum();
        left %= all;
        for digit in NUMBER {
            let far = HOLE * (f32::from(digit) + 0.9);
            let (up, down) = (long(digit) * 0.75, long(digit));
            if left < up {
                let way = left / up;
                return far * way * way * (3.0 - 2.0 * way);
            }
            left -= up;
            if left < down {
                return far * (1.0 - left / down);
            }
            left -= down;
            if left < 0.22 {
                return 0.0;
            }
            left -= 0.22;
        }
        0.0
    };
    // When everything is loaded nobody dials any more, and it runs back.
    let back = ends.map_or(1.0, |ends| (1.0 - ends / ENDS).max(0.0));
    let now = at(time) * back;
    [now, now - at(time - open) * back, 0.0, 0.0]
}

/// The reels of a slot machine. They start together and stop one after the other.
#[derive(Debug, Clone)]
struct Reels {
    chance: u64,
    /// How long this game takes already.
    time: f32,
    /// Where each reel started, and where it stops, in pictures.
    from: [f32; 3],
    to: [f32; 3],
    now: [f32; 3],
    fast: [f32; 3],
    ends: Option<[f32; 3]>,
}

impl Reels {
    /// So many pictures are on a reel. The first one is the seven.
    const PICTURES: f32 = 6.0;
    /// When each reel stops.
    const STOPS: [f32; 3] = [1.35, 1.95, 2.55];
    /// How long all of them stay.
    const STAYS: f32 = 0.9;

    fn new(chance: u64) -> Self {
        let mut reels = Self {
            chance,
            time: 0.0,
            from: [2.0, 4.0, 1.0],
            to: [0.0; 3],
            now: [2.0, 4.0, 1.0],
            fast: [0.0; 3],
            ends: None,
        };
        reels.again();
        reels
    }

    /// Any whole number below that one.
    fn any(&mut self, below: u64) -> f32 {
        self.chance = self
            .chance
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        let one = u16::try_from((self.chance >> 33) % below).unwrap_or_default();
        f32::from(one)
    }

    fn again(&mut self) {
        self.time = 0.0;
        self.from = self.now.map(|now| now.rem_euclid(Self::PICTURES));
        for reel in 0..3 {
            // The later one stops, the more pictures go by, so all of them are about as fast.
            self.to[reel] = self.from[reel] + [5.0, 8.0, 11.0][reel] + self.any(6);
        }
        self.now = self.from;
    }

    /// Nothing moves, and three sevens are seen.
    fn stay(&mut self) {
        (self.now, self.fast) = ([0.0; 3], [0.0; 3]);
    }

    fn step(&mut self, step: f32, is_over: bool) {
        let before = self.now;
        self.time += step;
        if is_over {
            // Each one goes on to the next seven.
            let started = self.ends.get_or_insert_with(|| {
                self.time = 0.0;
                self.now
            });
            for (reel, from) in started.iter().enumerate() {
                let seven = (from / Self::PICTURES).ceil() * Self::PICTURES;
                let way = self.time / (ENDS * [0.6, 0.8, 1.0][reel]);
                self.now[reel] = from + (seven - from) * stops(way);
            }
        } else {
            self.ends = None;
            for reel in 0..3 {
                let way = self.time / Self::STOPS[reel];
                self.now[reel] = self.from[reel] + (self.to[reel] - self.from[reel]) * stops(way);
            }
            if self.time > Self::STOPS[2] + Self::STAYS {
                self.again();
                self.fast = [0.0; 3];
                return;
            }
        }
        for reel in 0..3 {
            self.fast[reel] = (self.now[reel] - before[reel]) / step;
        }
    }

    fn seen(&self, open: f32) -> [[f32; 4]; 2] {
        let [one, two, three] = self.now.map(|now| now.rem_euclid(Self::PICTURES));
        let fast = self.fast.map(|fast| fast * open);
        [[one, two, three, 0.0], [fast[0], fast[1], fast[2], 0.0]]
    }
}

/// How far something is that starts fast, goes on evenly, and springs back a little at its end.
fn stops(way: f32) -> f32 {
    const OVER: f32 = 0.9;
    let left = 1.0 - way.clamp(0.0, 1.0);
    // It is a little too far shortly before the end.
    1.0 + (OVER + 1.0) * -left * left * left + OVER * left * left
}

#[cfg(test)]
mod tests;
