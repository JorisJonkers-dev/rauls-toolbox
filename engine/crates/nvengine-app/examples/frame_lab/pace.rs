// SPDX-License-Identifier: GPL-3.0-only

//! How fast the graphics card ran at a place. See [`CardPace`].

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::JoinHandle;
use std::time::Duration;

use nvengine_app::frames::CardPace;

use crate::table::middle;

/// So often it looks. The driver has to ask the card, so it is not for a thread that draws.
const LOOKS: Duration = Duration::from_millis(50);
/// Two clocks that are farther apart than this share are two different ones.
const APART: f64 = 0.1;

/// Looks at the clock of the card until somebody asks for it.
pub struct Listens {
    is_over: Arc<AtomicBool>,
    looks: JoinHandle<Vec<f64>>,
}

impl Listens {
    /// Begins, when the card says its clock.
    pub fn begins() -> Option<Self> {
        let pace = CardPace::of_this_program()?;
        let is_over = Arc::new(AtomicBool::new(false));
        let until = Arc::clone(&is_over);
        let looks = std::thread::spawn(move || {
            let mut all = Vec::new();
            while !until.load(Ordering::Relaxed) {
                all.extend(pace.now());
                std::thread::sleep(LOOKS);
            }
            all
        });
        Some(Self { is_over, looks })
    }

    /// The clock in the middle of the time, in megahertz.
    pub fn ends(self) -> Option<f64> {
        self.is_over.store(true, Ordering::Relaxed);
        let mut all = self.looks.join().ok()?;
        (!all.is_empty()).then(|| middle(&mut all))
    }
}

/// Whether the times of the card at one clock say nothing about those at the other.
pub fn is_another(one: f64, other: f64) -> bool {
    (one - other).abs() > APART * one.min(other)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tenth_between_two_clocks_is_too_much() {
        assert!(!is_another(1550.0, 1480.0));
        assert!(is_another(1550.0, 2000.0));
        assert!(is_another(2000.0, 1550.0));
    }
}
