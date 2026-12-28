// SPDX-License-Identifier: GPL-3.0-only

//! How fast the graphics card ran at a place, and how full it was. See [`CardPace`] and [`SeenMemory`].

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::JoinHandle;
use std::time::Duration;

use nvengine_app::frames::{CardPace, SeenMemory};

use crate::table::middle;

/// So often it looks. The driver has to ask the card, so it is not for a thread that draws.
const LOOKS: Duration = Duration::from_millis(50);
/// Two clocks that are farther apart than this share are two different ones.
const APART: f64 = 0.1;

/// What the card said meanwhile.
#[derive(Debug, Clone, Copy, Default)]
pub struct Heard {
    /// Its clock in the middle of the time, in megahertz.
    pub clock: Option<f64>,
    /// The most that was taken of the memory that the processor sees, in bytes.
    pub seen: Option<u64>,
}

/// Looks at the clock of the card, and at the memory that the processor sees, until somebody asks for it.
pub struct Listens {
    is_over: Arc<AtomicBool>,
    looks: JoinHandle<Heard>,
}

impl Listens {
    /// Begins, when the card says one of them.
    pub fn begins() -> Option<Self> {
        let pace = CardPace::of_this_program();
        let memory = SeenMemory::of_this_program();
        if pace.is_none() && memory.is_none() {
            return None;
        }
        let is_over = Arc::new(AtomicBool::new(false));
        let until = Arc::clone(&is_over);
        let looks = std::thread::spawn(move || {
            let (mut clocks, mut seen) = (Vec::new(), None);
            while !until.load(Ordering::Relaxed) {
                clocks.extend(pace.as_ref().and_then(CardPace::now));
                seen = seen.max(memory.as_ref().and_then(SeenMemory::taken));
                std::thread::sleep(LOOKS);
            }
            let clock = (!clocks.is_empty()).then(|| middle(&mut clocks));
            Heard { clock, seen }
        });
        Some(Self { is_over, looks })
    }

    /// What it heard.
    pub fn ends(self) -> Heard {
        self.is_over.store(true, Ordering::Relaxed);
        self.looks.join().unwrap_or_default()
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
