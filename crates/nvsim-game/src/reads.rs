// SPDX-License-Identifier: GPL-3.0-only

//! [`Reads`]: the state, in a tick and between two ticks.

use nvsim_core::{Change, Forms, SimWorld, Store, StoreKey, Stores, Tick, WorldState};

use crate::{Command, Event};

/// Whoever can read the state. A system reads it in a tick, and whoever holds the simulation between two ticks. A question
/// that both ask is one function over this.
pub trait Reads {
    /// A store. In a tick the system has to state it.
    fn store<T: 'static>(&self, key: StoreKey<T>) -> &Store<T>;
    /// Every form there is.
    fn forms(&self) -> Forms<'_>;
    /// The tick that is being made, or the last one that was.
    fn now(&self) -> Tick;
}

/// The state of a game that does not run yet, at the end of this tick.
#[derive(Clone, Copy)]
pub struct Still<'a> {
    pub stores: &'a Stores,
    pub tick: Tick,
}

impl Reads for Still<'_> {
    fn store<T: 'static>(&self, key: StoreKey<T>) -> &Store<T> {
        self.stores.get(key)
    }

    fn forms(&self) -> Forms<'_> {
        self.stores.forms()
    }

    fn now(&self) -> Tick {
        self.tick
    }
}

impl Reads for Change<'_, Event> {
    fn store<T: 'static>(&self, key: StoreKey<T>) -> &Store<T> {
        self.read(key)
    }

    fn forms(&self) -> Forms<'_> {
        self.forms()
    }

    fn now(&self) -> Tick {
        self.tick()
    }
}

impl Reads for WorldState<Event> {
    fn store<T: 'static>(&self, key: StoreKey<T>) -> &Store<T> {
        self.stores().get(key)
    }

    fn forms(&self) -> Forms<'_> {
        self.stores().forms()
    }

    fn now(&self) -> Tick {
        self.tick()
    }
}

impl Reads for SimWorld<Command, Event> {
    fn store<T: 'static>(&self, key: StoreKey<T>) -> &Store<T> {
        self.state().store(key)
    }

    fn forms(&self) -> Forms<'_> {
        Reads::forms(self.state())
    }

    fn now(&self) -> Tick {
        self.state().now()
    }
}
