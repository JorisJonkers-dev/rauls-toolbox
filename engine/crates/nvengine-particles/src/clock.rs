// SPDX-License-Identifier: GPL-3.0-only

//! What of a system changes with the time: the numbers of its modifiers, and what is on or off.

use nvdata_nif::motion::{Curve, Movement, Repeat, Value};
use nvdata_nif::particles::{Driven, Drives, System};
use nvdata_nif::surface::{Changes, SurfaceMotion, Timing};

use crate::maths::narrow;

/// The time in the curve of a controller after so many seconds. A fire may burn for days, and seconds of 32 bits would jump by
/// then, so whole rounds go first.
pub fn time(timing: Timing, seconds: f64) -> f32 {
    let round = round(timing).filter(|_| timing.repeat() != Repeat::Stay);
    timing.at(narrow(round.map_or(seconds, |round| seconds % round)))
}

/// How many seconds a controller takes until it begins again. Nothing for one that never ends.
pub fn round(timing: Timing) -> Option<f64> {
    let length = f64::from(timing.stop?) - f64::from(timing.start?);
    let there_and_back = if timing.repeat() == Repeat::BackAndForth {
        2.0
    } else {
        1.0
    };
    let round = length * there_and_back / f64::from(timing.frequency.abs());
    (round.is_finite() && round > 0.0).then_some(round)
}

/// Whether a controller runs by itself. One that a sequence of the file moves has no time of its own.
pub const fn runs(timing: Timing) -> bool {
    timing.is_active() && !timing.is_of_a_sequence()
}

/// A number of a file, which a controller can change.
#[derive(Debug, Clone, PartialEq)]
pub struct Number {
    rest: f32,
    /// It lies apart, because few numbers of a file change.
    driven: Option<Box<(Timing, Movement)>>,
}

impl Number {
    /// One that nothing changes.
    pub const fn fixed(rest: f32) -> Self {
        Self { rest, driven: None }
    }

    /// The number of a modifier with this name.
    pub fn of(system: &System, name: &str, number: Driven, rest: f32) -> Self {
        let mut all = system.controllers.iter();
        let driven = all.find_map(|controller| match &controller.drives {
            Drives::Number {
                modifier,
                number: other,
                movement: Some(movement),
            } if *other == number && modifier == name && runs(controller.timing) => {
                Some(Box::new((controller.timing, movement.clone())))
            }
            _ => None,
        });
        Self { rest, driven }
    }

    /// The alpha of the material of a system, with which that of every particle is multiplied: claim C52 of
    /// `specs/nif/particles.md`, a `[hypothesis]`.
    pub fn alpha(system: &System) -> Self {
        let surface = &system.surface;
        let mut motions = surface.motions.iter();
        let driven = motions.find_map(|one| {
            let runs = one.changes == Changes::Alpha && runs(one.timing);
            let movement = one.movement.as_ref().filter(|_| runs)?;
            Some(Box::new((one.timing, movement.clone())))
        });
        Self {
            rest: surface.material.map_or(1.0, |material| material.alpha),
            driven,
        }
    }

    /// What it is after so many seconds.
    pub fn at(&self, seconds: f64) -> f32 {
        let driven = self.driven.as_ref();
        let driven = driven.and_then(|driven| number(&driven.1, time(driven.0, seconds)));
        driven.unwrap_or(self.rest)
    }

    /// Whether a controller changes it.
    pub const fn is_driven(&self) -> bool {
        self.driven.is_some()
    }

    /// The largest that it is, as far as that is found by looking often.
    pub fn largest(&self) -> f32 {
        const LOOKS: u16 = 256;
        let Some(driven) = &self.driven else {
            return self.rest;
        };
        let round = round(driven.0).unwrap_or(f64::from(LOOKS));
        let looks = (0..=LOOKS).map(|at| self.at(round * f64::from(at) / f64::from(LOOKS)));
        // The end of a round is the beginning of the next one, so it is asked for by itself.
        let end = driven.0.stop.and_then(|stop| number(&driven.1, stop));
        looks.chain(end).fold(self.rest, f32::max)
    }
}

/// What is on or off.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Switched {
    is_off: bool,
    driven: Vec<(Timing, Movement)>,
}

impl Switched {
    /// Whether the modifier with this name does anything.
    pub fn modifier(system: &System, name: &str, is_active: bool) -> Self {
        let all = system.controllers.iter().filter(|one| runs(one.timing));
        let driven = all.filter_map(|controller| match &controller.drives {
            Drives::Active {
                modifier,
                movement: Some(movement),
            } if modifier == name => Some((controller.timing, movement.clone())),
            _ => None,
        });
        Self {
            is_off: !is_active,
            driven: driven.take(1).collect(),
        }
    }

    /// Whether an object is shown. A controller that runs counts in place of the flag: claim C40 of
    /// `specs/nif/particles.md`, a `[hypothesis]`.
    pub fn object(is_hidden: bool, shown: &[SurfaceMotion]) -> Self {
        let runs = shown.iter().filter(|one| runs(one.timing));
        let driven = runs.filter_map(|one| Some((one.timing, one.movement.clone()?)));
        Self {
            is_off: is_hidden,
            driven: driven.collect(),
        }
    }

    pub fn is_on(&self, seconds: f64) -> bool {
        // Most things have nothing that switches them, and this is asked for every particle.
        if self.driven.is_empty() {
            return !self.is_off;
        }
        let said = self.driven.iter();
        let mut said = said
            .filter_map(|(timing, movement)| switch(movement, time(*timing, seconds)))
            .peekable();
        if said.peek().is_none() {
            return !self.is_off;
        }
        said.all(|on| on)
    }
}

/// The number of a movement at a time of its curve.
pub fn number(movement: &Movement, time: f32) -> Option<f32> {
    match movement.at(time) {
        Value::Number(number) => number.filter(|number| number.is_finite()),
        _ => None,
    }
}

/// Whether a movement says on or off at a time of its curve.
pub fn switch(movement: &Movement, time: f32) -> Option<bool> {
    match movement.at(time) {
        Value::Switch(on) => on,
        _ => None,
    }
}

/// Whether a movement is the same at all times.
pub fn rests(movement: &Movement) -> bool {
    match movement {
        Movement::Number(channel) => channel.curve.as_ref().is_none_or(is_one),
        Movement::Switch(switch) => switch.keys.len() < 2,
        _ => true,
    }
}

const fn is_one<const N: usize>(curve: &Curve<N>) -> bool {
    match curve {
        Curve::Linear(keys) | Curve::Step(keys) => keys.len() < 2,
        Curve::Hermite(keys) => keys.len() < 2,
        Curve::Tbc(keys) => keys.len() < 2,
        Curve::Spline(_) => false,
    }
}

#[cfg(test)]
mod tests {
    use nvdata_nif::motion::{Channel, Key, Switch};
    use nvdata_nif::particles::Controller;

    use super::*;

    fn timing(repeat: u16) -> Timing {
        Timing {
            flags: 1 << 3 | repeat << 1,
            start: Some(0.0),
            stop: Some(4.0),
            ..Timing::default()
        }
    }

    fn rising() -> Movement {
        let key = |time, value| Key {
            time,
            value: [value],
        };
        Movement::Number(Channel {
            rest: None,
            curve: Some(Curve::Linear(vec![key(0.0, 0.0), key(4.0, 8.0)])),
        })
    }

    #[test]
    fn a_driven_number_goes_round_and_is_exact_after_a_year() {
        let system = |controllers| System {
            object: 0,
            kind: nvdata_nif::particles::SystemKind::Plain,
            surface: nvdata_nif::surface::Surface::default(),
            textures: Vec::new(),
            data: None,
            in_world: true,
            modifiers: Vec::new(),
            listed: 0,
            controllers,
        };
        let drives = Drives::Number {
            modifier: "Fire".to_owned(),
            number: Driven::Speed,
            movement: Some(rising()),
        };
        let controller = |timing| Controller {
            timing,
            drives: drives.clone(),
        };
        let year = 365.0 * 86_400.0;
        let of =
            |timing, name| Number::of(&system(vec![controller(timing)]), name, Driven::Speed, 3.0);
        let looped = of(timing(0), "Fire");
        assert_eq!([1.0, 5.0, year + 1.0].map(|at| looped.at(at)), [2.0; 3]);
        assert_eq!(looped.largest(), 8.0);
        let back = of(timing(1), "Fire");
        assert_eq!([1.0, 5.0, 7.0].map(|at| back.at(at)), [2.0, 6.0, 2.0]);
        let once = of(timing(2), "Fire");
        assert_eq!([1.0, 5.0, year].map(|at| once.at(at)), [2.0, 8.0, 8.0]);
        // A controller of another modifier, one that is off, and one that a sequence of the file moves.
        assert_eq!(of(timing(0), "Smoke").at(1.0), 3.0);
        let of_a_sequence = Timing {
            flags: 1 << 3 | 1 << 5,
            ..timing(0)
        };
        let off = Timing {
            flags: 0,
            ..timing(0)
        };
        assert_eq!(
            [off, of_a_sequence].map(|timing| of(timing, "Fire").at(1.0)),
            [3.0; 2]
        );
    }

    #[test]
    fn a_controller_shows_what_the_flag_hides() {
        let blinks = SurfaceMotion {
            changes: nvdata_nif::surface::Changes::Shown,
            timing: timing(0),
            movement: Some(Movement::Switch(Switch {
                rest: None,
                keys: vec![(0.0, true), (2.0, false)],
            })),
            pictures: Vec::new(),
        };
        let shown = Switched::object(true, std::slice::from_ref(&blinks));
        assert_eq!(
            [1.0, 3.0, 5.0].map(|at| shown.is_on(at)),
            [true, false, true]
        );
        assert!(!Switched::object(true, &[]).is_on(1.0));
        assert!(Switched::object(false, &[]).is_on(1.0));
    }
}
