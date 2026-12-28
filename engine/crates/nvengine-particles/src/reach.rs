// SPDX-License-Identifier: GPL-3.0-only

//! Where the particles of a system can be at all.

use std::sync::Arc;

use crate::look::blown;
use crate::maths::{Vector, add, between, less, narrow, times};
use crate::{Rule, Run, bounds};

/// So many particles are looked at for a box, each so many times in its life.
const LIVES: f32 = 256.0;
const LOOKS: u32 = 8;
/// So many of them at once at most, and the lives of the longest that are looked at one after the other. A system that has few
/// particles at once is looked at for longer.
const AT_ONCE: f32 = 64.0;
const ROUNDS: [f32; 2] = [4.0, 32.0];
/// The box is made so much larger for all the others.
const LARGER: f32 = 1.2;

impl Rule {
    /// The box in which the particles of this system are, whatever their seed and their age is: its smallest and its largest
    /// corner in the space of the model, with their whole size and without wind.
    ///
    /// It comes from looking at some hundred of them, so one can be a little outside of it now and then. It takes about as long as
    /// some first pictures of the system, so whoever shows it asks once. Nothing when no particle was found.
    #[must_use]
    pub fn reach(self: &Arc<Self>) -> Option<[Vector; 2]> {
        #[allow(clippy::cast_precision_loss, reason = "a file has at most 65,535")]
        let most = self.most().max(1) as f32;
        let at_once = most.min(AT_ONCE);
        let rounds = (LIVES / at_once).clamp(ROUNDS[0], ROUNDS[1]);
        #[allow(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "there are 256 looks at most"
        )]
        let looks = rounds as u32 * LOOKS;
        // One that begins anew after a long time can have its births anywhere in that time.
        let until = (self.longest * f64::from(rounds)).max(self.again.unwrap_or(0.0));
        let mut run = Run::new(Arc::clone(self), 0);
        let (mut seen, mut all) = (Vec::new(), None::<[Vector; 2]>);
        for look in 0..looks {
            // Just before it begins anew the most is there.
            let age = until * (f64::from(look) + 0.999) / f64::from(looks);
            run.go(age, at_once / most);
            seen.clear();
            run.particles([0.0; 3], &mut seen);
            let Some(now) = bounds(&seen) else { continue };
            let before = all.unwrap_or(now);
            all = Some([
                std::array::from_fn(|axis| before[0][axis].min(now[0][axis])),
                std::array::from_fn(|axis| before[1][axis].max(now[1][axis])),
            ]);
        }
        let [from, to] = all?;
        let middle = between(from, to, 0.5);
        let half = times(less(to, middle), LARGER);
        Some([less(middle, half), add(middle, half)])
    }

    /// How far this wind carries a particle in its whole life, with the wind as [`Run::particles`] takes it. Particles that do not
    /// leave a box are not carried out of it.
    #[must_use]
    pub fn carried(&self, wind: Vector) -> Vector {
        if self.stays_in.is_some() {
            return [0.0; 3];
        }
        times(wind, blown(self.wind, narrow(self.longest)))
    }
}
