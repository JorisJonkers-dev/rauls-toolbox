// SPDX-License-Identifier: GPL-3.0-only

//! How many ticks a real second has.

use std::num::NonZeroU32;

use nvsim_core::{Change, HashState, Start, StateHash, Store, StoreKey, Stores, Tick, TickClock};

use super::clock::{CLOCK, HOME};
use crate::Clock;

/// The rate of the game, as state.
///
/// The rate belongs to the save, and the loop that makes the ticks keeps it. It is here too, because a system asks the
/// state and nothing else: so how long a tick is comes from the same place on every machine.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rate(NonZeroU32);

impl Rate {
    /// The most ticks in a second, the limit that a save has too.
    pub const MOST: u32 = 1000;

    /// This rate. There is none of 0, and none above [`Rate::MOST`].
    #[must_use]
    pub fn new(per_second: u32) -> Option<Self> {
        let rate = NonZeroU32::new(per_second).filter(|rate| rate.get() <= Self::MOST);
        rate.map(Self)
    }

    /// How many ticks a real second has.
    #[must_use]
    pub const fn per_second(self) -> NonZeroU32 {
        self.0
    }

    /// How long a tick is.
    #[must_use]
    pub fn seconds_per_tick(self) -> f32 {
        #[allow(clippy::cast_precision_loss, reason = "a rate is a small number")]
        let rate = self.0.get() as f32;
        1.0 / rate
    }
}

/// The one with which every game starts.
impl Default for Rate {
    fn default() -> Self {
        Self(TickClock::default().per_second())
    }
}

impl HashState for Rate {
    fn hash_state(&self, hash: &mut StateHash) {
        hash.put(&self.0.get());
    }
}

/// The rate. It belongs to no form, so the store has one value, under [`HOME`]. No tick changes it.
pub const RATE: StoreKey<Rate> = StoreKey::new("time.rate");

/// Adds the store of this file. The build calls it.
pub fn register(start: &mut Start<'_>) {
    start.store(RATE, [(HOME, Rate::default())]);
}

/// The rate, as a system or a function in a tick sees it. A system states that it reads [`RATE`].
///
/// # Panics
///
/// Panics like [`clock`](super::clock::clock).
#[must_use]
pub fn rate<E>(change: &Change<'_, E>) -> Rate {
    only(change.read(RATE))
}

/// The rate of a game that is between two ticks.
///
/// # Panics
///
/// Panics like [`rate`].
#[must_use]
pub fn rate_in(stores: &Stores) -> Rate {
    only(stores.get(RATE))
}

fn only(store: &Store<Rate>) -> Rate {
    *store.get(HOME).expect("a game starts with a rate")
}

/// Takes over the rate that the player has chosen for the next load, which is in the section of the loop. Whoever loads a
/// save for him calls it when the section of this domain has been read. A machine that joins a game does not: it goes on
/// at the rate at which the others count now.
///
/// What the clock has left over from a tick counts in ticks. At another rate too much of it can be left; that much, less
/// than a 65,536th of a second of the game, is lost.
pub fn take_rate(stores: &mut Stores, per_second: NonZeroU32) {
    let mut rates = stores.get_mut(RATE).at(Tick(0), &Start::ORIGIN);
    rates.insert(HOME, Rate(per_second));
    let clock = stores.get(CLOCK).get(HOME).copied();
    if let Some(clock) = clock.filter(|clock| clock.rest >= per_second.get()) {
        let rest = per_second.get() - 1;
        let mut clocks = stores.get_mut(CLOCK).at(Tick(0), &Start::ORIGIN);
        clocks.insert(HOME, Clock { rest, ..clock });
    }
}
