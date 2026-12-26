// SPDX-License-Identifier: GPL-3.0-only

//! The ball of the roulette wheel: it runs along the track against the wheel, falls when it gets slow, jumps over the pockets and
//! lies in one. A little later it is thrown again.
//!
//! All lengths are those of the drawing, in which the wheel is 2 wide from its middle to its rim.

use std::f32::consts::TAU;

/// How far from the middle the ball runs, where the studs are, and where the pockets begin and end.
const TRACK: f32 = 1.70;
const STUDS: f32 = 1.60;
const NUMBERS: f32 = 1.36;
const POCKETS: [f32; 2] = [0.86, 1.04];
/// Where a ball lies in a pocket.
const LIES: f32 = 0.94;
/// The height of the ground of a pocket.
const GROUND: f32 = -0.29;
/// How high the walls between the pockets are.
const WALL: f32 = 0.11;
const POCKET: f32 = TAU / 37.0;
/// How fast it is thrown, and how fast it is when the track holds it no more.
const THROWN: f32 = -7.4;
const FALLS: f32 = -4.1;
const GRAVITY: f32 = 5.2;
/// How long it lies until it is thrown again, and how long a throw takes.
const RESTS: f32 = 1.5;
const THROW: f32 = 0.5;
/// How long it takes at the end, when it has to lie in a pocket soon.
const HURRY: f32 = 0.26;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Does {
    /// It runs along the track.
    Runs,
    /// It rolls down the slope, or jumps on it.
    Falls,
    /// It jumps over the pockets and against their walls.
    Rattles,
    /// It lies in this pocket for so long.
    Lies(i32, f32),
    /// It goes back to the track.
    Thrown(f32),
    /// Everything is loaded, so it goes into this pocket: from which distance and height, how far around, and for how long.
    Hurries(i32, [f32; 3], f32),
}

/// The ball.
#[derive(Debug, Clone)]
pub struct Ball {
    does: Does,
    angle: f32,
    /// How fast it goes around, in radians for a second. The wheel turns the other way.
    fast: f32,
    away: f32,
    /// How fast it goes outward.
    out: f32,
    /// How high its lowest point is, and how fast it goes up.
    high: f32,
    up: f32,
    chance: u64,
}

/// The height of what the ball rolls on. The shader has the same one with its walls.
fn ground(away: f32) -> f32 {
    if away > NUMBERS + 0.02 {
        let x = ((away - NUMBERS) / (1.80 - NUMBERS)).min(1.0);
        -0.16 + 0.275 * (x * x * (1.6 - 0.6 * x))
    } else if away > POCKETS[1] {
        -0.19 + 0.035 * (away - POCKETS[1]) / (NUMBERS - POCKETS[1])
    } else {
        GROUND
    }
}

impl Ball {
    pub fn new(chance: u64) -> Self {
        let mut ball = Self {
            does: Does::Runs,
            angle: 0.0,
            fast: THROWN * 0.86,
            away: TRACK,
            out: 0.0,
            high: ground(TRACK),
            up: 0.0,
            // A small number would give small ones for a while.
            chance: chance.wrapping_add(1).wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1,
        };
        ball.angle = TAU * ball.any();
        ball
    }

    /// Any number from 0 to 1.
    fn any(&mut self) -> f32 {
        self.chance ^= self.chance << 13;
        self.chance ^= self.chance >> 7;
        self.chance ^= self.chance << 17;
        let one = u16::try_from(self.chance >> 48).unwrap_or_default();
        f32::from(one) / f32::from(u16::MAX)
    }

    /// The pocket in which it lies now.
    #[cfg(test)]
    pub fn pocket(&self) -> Option<i32> {
        match self.does {
            Does::Lies(pocket, _) => Some(pocket),
            _ => None,
        }
    }

    /// It lies in the zero of a wheel that stands still.
    pub fn stay(&mut self) {
        self.lie(0, 0.0, 0.0);
    }

    fn lie(&mut self, pocket: i32, turn: f32, wheel: f32) {
        self.does = Does::Lies(pocket, 0.0);
        self.in_pocket(pocket, turn, wheel);
    }

    fn in_pocket(&mut self, pocket: i32, turn: f32, wheel: f32) {
        self.angle = middle(pocket, turn);
        (self.away, self.high, self.fast) = (LIES, GROUND, wheel);
        (self.out, self.up) = (0.0, 0.0);
    }

    /// Goes on by a step on a wheel that is turned so far and turns so fast.
    pub fn step(&mut self, step: f32, turn: f32, wheel: f32, is_over: bool) {
        if is_over && !matches!(self.does, Does::Lies(..) | Does::Hurries(..)) {
            // The pocket that it meets in that time.
            let relative = self.angle + (self.fast - wheel) * 0.35 * HURRY - turn;
            let pocket = nearest(relative);
            let off = around(self.angle - middle(pocket, turn));
            // It keeps its way: against the wheel.
            let off = if off < 0.0 { off + TAU } else { off };
            let off = if off > 0.75 * TAU { off - TAU } else { off };
            self.does = Does::Hurries(pocket, [self.away, self.high, off], 0.0);
        }
        match self.does {
            Does::Runs => {
                // The air and the wood make it slower, and near the end it no longer keeps to the track.
                self.fast += (0.62 - 0.05 * self.fast) * step;
                self.angle += self.fast * step;
                self.high = ground(self.away);
                if self.fast > FALLS {
                    (self.does, self.out) = (Does::Falls, -0.05);
                }
            }
            Does::Falls => self.falls(step, wheel),
            Does::Rattles => self.rattles(step, turn, wheel),
            Does::Lies(pocket, time) => {
                self.in_pocket(pocket, turn, wheel);
                self.does = Does::Lies(pocket, time + step);
                if time > RESTS && !is_over {
                    self.does = Does::Thrown(0.0);
                }
            }
            Does::Thrown(time) => {
                let time = time + step;
                let way = (time / THROW).min(1.0);
                let soft = way * way * (3.0 - 2.0 * way);
                self.fast = wheel + (THROWN - wheel) * way * way;
                self.angle += self.fast * step;
                self.away = LIES + (TRACK - LIES) * soft;
                self.high = GROUND + (ground(TRACK) - GROUND) * soft + 1.5 * way * (1.0 - way);
                self.does = if way < 1.0 {
                    Does::Thrown(time)
                } else {
                    Does::Runs
                };
            }
            Does::Hurries(pocket, [away, high, off], time) => {
                let time = time + step;
                let way = (time / HURRY).min(1.0);
                let left = (1.0 - way) * (1.0 - way);
                self.away = LIES + (away - LIES) * left;
                // It jumps once more on its way.
                let jump = 0.5 * way * (1.0 - way);
                self.high = GROUND + (high - GROUND).max(0.0) * left + jump;
                let before = self.angle;
                self.angle = middle(pocket, turn) + off * left;
                self.fast = around(self.angle - before) / step;
                self.does = Does::Hurries(pocket, [away, high, off], time);
                if way >= 1.0 {
                    self.lie(pocket, turn, wheel);
                }
            }
        }
        self.angle = self.angle.rem_euclid(TAU);
    }

    /// Takes the ball down the slope, where a stud can throw it up.
    fn falls(&mut self, step: f32, wheel: f32) {
        let before = self.away;
        // It is pulled in by the slope, and its own speed pulls it out.
        self.out += (0.045 * self.fast * self.fast * self.away - 1.75) * step;
        self.away += self.out * step;
        self.angle += self.fast * step;
        self.fast *= 1.0 - 0.35 * step;
        self.flies(step, 0.35);
        if before > STUDS && self.away <= STUDS && self.any() > 0.35 {
            self.up = 0.55 + 0.75 * self.any();
            self.fast *= 0.55 + 0.25 * self.any();
            self.out *= 0.3;
        }
        // On the numbers the wheel takes it along.
        if self.away < NUMBERS {
            self.fast += (wheel - self.fast) * 2.4 * step;
        }
        if self.away < POCKETS[1] {
            self.does = Does::Rattles;
            self.up = self.up.max(0.0) + 0.45 + 0.5 * self.any();
        }
    }

    /// The ball goes up and down, and jumps up again with this part of its speed.
    fn flies(&mut self, step: f32, again: f32) {
        self.up -= GRAVITY * step;
        self.high += self.up * step;
        let ground = ground(self.away);
        if self.high <= ground {
            self.high = ground;
            self.up = if self.up < -0.25 {
                -self.up * again
            } else {
                0.0
            };
        }
    }

    fn rattles(&mut self, step: f32, turn: f32, wheel: f32) {
        self.angle += self.fast * step;
        self.out += ((LIES - self.away) * 26.0 - self.out * 5.0) * step;
        self.away = (self.away + self.out * step).clamp(POCKETS[0], NUMBERS);
        self.flies(step, 0.42);
        let is_low = self.high < GROUND + WALL;
        let relative = self.fast - wheel;
        if !is_low {
            return;
        }
        let part = around(self.angle - turn) / POCKET;
        let off = part - part.round();
        // The ball is half as wide as a pocket, so it meets a wall before its middle is there.
        if off.abs() > 0.24 && off * relative > 0.0 {
            self.fast = wheel - relative * 0.42;
            if relative.abs() > 1.1 {
                // The wall throws it up, so it goes over the next ones.
                self.up = (0.24 + 0.17 * relative.abs()).min(0.95) * (0.7 + 0.5 * self.any());
                self.fast = wheel + relative * 0.60;
                self.out += (self.any() - 0.45) * 0.7;
            }
        }
        self.fast += (wheel - self.fast) * 3.0 * step;
        if (self.fast - wheel).abs() < 0.45 && self.high <= GROUND + 0.004 {
            self.lie(nearest(self.angle - turn), turn, wheel);
        }
    }

    /// What the shader has to know, while a picture is open for so long.
    pub fn seen(&self, open: f32) -> [f32; 4] {
        [self.angle, self.fast * open, self.away, self.high]
    }
}

/// The pocket at this angle of the wheel.
fn nearest(angle: f32) -> i32 {
    #[expect(clippy::cast_possible_truncation, reason = "there are 37 of them")]
    let pocket = (angle.rem_euclid(TAU) / POCKET).round() as i32;
    pocket % 37
}

/// Where the middle of a pocket is on a wheel that is turned so far.
fn middle(pocket: i32, turn: f32) -> f32 {
    let pocket = u8::try_from(pocket).unwrap_or_default();
    (turn + f32::from(pocket) * POCKET).rem_euclid(TAU)
}

/// The same angle from half a turn back to half a turn on.
fn around(angle: f32) -> f32 {
    (angle + TAU / 2.0).rem_euclid(TAU) - TAU / 2.0
}
