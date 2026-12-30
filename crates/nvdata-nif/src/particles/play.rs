// SPDX-License-Identifier: GPL-3.0-only
//! A sequence of the file that moves its particles.

use super::{Drives, Particles};
use crate::motion::{Movement, Repeat, Sequence, Track};
use crate::surface::{Changes, Timing};

const RATE: &str = "BirthRate";
const RUNS: &str = "EmitterActive";
const SHOWS: &str = "NiVisController";
const CLEARS: &str = "NiAlphaController";

impl Particles {
    /// Lets a sequence of the same file play: what its tracks give takes the place of what the controllers have of their own, with
    /// the times of the sequence (claims C34 and C48).
    ///
    /// Most effects of the games have no births but in a sequence. Which one plays, and when, is the business of whoever moves
    /// the particles.
    pub fn play(&mut self, sequence: &Sequence) {
        let timing = timing(sequence);
        for track in &sequence.tracks {
            let Some(movement) = &track.movement else {
                continue;
            };
            let target = &track.target;
            let mut objects = self.objects.iter_mut().enumerate();
            let Some((number, object)) =
                objects.find(|(_, object)| object.in_model && object.name == target.node)
            else {
                continue;
            };
            if target.controller == SHOWS {
                for shown in &mut object.shown {
                    (shown.timing, shown.movement) = (timing, Some(movement.clone()));
                }
                continue;
            }
            let mut systems = self.systems.iter_mut();
            let Some(system) = systems.find(|system| system.object == number) else {
                continue;
            };
            if target.controller == CLEARS {
                let mut motions = system.surface.motions.iter_mut();
                if let Some(one) = motions.find(|one| one.changes == Changes::Alpha) {
                    (one.timing, one.movement) = (timing, Some(movement.clone()));
                }
                continue;
            }
            for controller in &mut system.controllers {
                if controller.drives.take(track, movement) {
                    controller.timing = timing;
                }
            }
        }
    }
}

/// The time of a controller that runs as a sequence does.
fn timing(sequence: &Sequence) -> Timing {
    let repeat = match sequence.repeat {
        Repeat::Loop => 0,
        Repeat::BackAndForth => 1,
        Repeat::Stay => 2,
    };
    Timing {
        // It is active, and has a time of its own.
        flags: repeat << 1 | 1 << 3,
        frequency: sequence.frequency,
        phase: 0.0,
        start: Some(sequence.start),
        stop: Some(sequence.stop),
    }
}

impl Drives {
    /// Takes the movement of a track that is for this controller. False when it is for another one.
    fn take(&mut self, track: &Track, movement: &Movement) -> bool {
        let target = &track.target;
        if target.controller != self.block() {
            return false;
        }
        let (modifier, place) = match self {
            Self::Births {
                modifier,
                rate,
                runs,
                ..
            } => match &*target.interpolator_id {
                RATE => (modifier, rate),
                RUNS => (modifier, runs),
                _ => return false,
            },
            Self::Active { modifier, movement }
            | Self::Number {
                modifier, movement, ..
            } => (modifier, movement),
            Self::Update | Self::Reset => return false,
        };
        let is_for_it = target.controller_id == *modifier;
        if is_for_it {
            *place = Some(movement.clone());
        }
        is_for_it
    }
}
