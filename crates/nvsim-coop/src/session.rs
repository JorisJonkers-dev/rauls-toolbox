// SPDX-License-Identifier: GPL-3.0-only

//! One machine of a session, whichever role it has.

use std::time::Duration;

use nvsim_game::{Command, Simulation};
use nvsim_net::{LinkId, Transport};

use crate::{Host, JoinSetup, Joining, NotSent, Peer, SessionEvent};

/// The session as one machine sees it.
///
/// It exists so that the program that draws, listens and plays does not care whether it is the host. It reads no clock
/// and does no input and output: the time and the link are handed in with every [`Session::poll`].
#[derive(Debug)]
pub enum Session {
    /// This machine orders the commands, and its state is right.
    Host(Box<Host>),
    /// This machine asks the host whether it may join.
    Joining(Box<Joining>),
    /// This machine follows the host.
    Peer(Box<Peer>),
}

impl Session {
    /// Asks the machine at the other end of `host` whether this one may join its session.
    ///
    /// [`SessionEvent::Offered`] or [`SessionEvent::Refused`] follows. `simulation` is one that was started with the same
    /// plugins, in any state: that of the host takes its place.
    ///
    /// # Panics
    ///
    /// Panics when [`JoinSetup::played`] has other plugins than the simulation, which is a fault in the program: the host
    /// would let it in with a game that is another one.
    #[must_use]
    pub fn join(simulation: Simulation, host: LinkId, setup: JoinSetup) -> Self {
        Self::Joining(Box::new(Joining::new(simulation, host, setup)))
    }

    /// The player agrees to the rules that the host offered. [`SessionEvent::Joined`] follows when the state of the host
    /// is here and this machine has caught up. Without an offer that waits for an answer nothing happens.
    pub fn accept(&mut self, link: &mut dyn Transport) {
        if let Self::Joining(joining) = self
            && let Some(peer) = joining.accept(link)
        {
            *self = Self::Peer(Box::new(peer));
        }
    }

    /// Reads what arrived, makes the ticks that are due, and sends what the others need. Call it once in every frame.
    /// `now` is the time since any moment, as long as it is always the same one.
    pub fn poll(&mut self, now: Duration, link: &mut dyn Transport) -> Vec<SessionEvent> {
        match self {
            Self::Host(host) => host.poll(now, link),
            Self::Joining(joining) => joining.poll(now, link),
            Self::Peer(peer) => peer.poll(now, link),
        }
    }

    /// Sends a command of the player at this machine and gives its number. A [`SessionEvent::Answered`] with that number
    /// follows.
    ///
    /// # Errors
    ///
    /// Returns [`NotSent`]. The command has no number then, and no answer follows.
    pub fn send(&mut self, command: &Command) -> Result<u64, NotSent> {
        match self {
            Self::Host(host) => host.send(command),
            Self::Joining(_) => Err(NotSent::NotPlaying),
            Self::Peer(peer) => peer.send(command),
        }
    }

    /// Ends the session for this machine. For a host that is the end for everybody.
    pub fn leave(&mut self, link: &mut dyn Transport) -> Vec<SessionEvent> {
        match self {
            Self::Host(host) => host.leave(link),
            Self::Joining(joining) => joining.leave(link),
            Self::Peer(peer) => peer.leave(link),
        }
    }

    /// The simulation, to go on without the session: save it, play alone, or host it.
    ///
    /// That of the host is as it is. That of a player is as it was after the last tick that is
    /// [confirmed](Peer::confirmed), and there is none when no state of the host was here yet.
    #[must_use]
    pub fn into_simulation(self) -> Option<Simulation> {
        match self {
            Self::Host(host) => Some(host.into_simulation()),
            Self::Joining(_) => None,
            Self::Peer(peer) => peer.into_confirmed(),
        }
    }

    /// The simulation, to read it.
    #[must_use]
    pub const fn simulation(&self) -> &Simulation {
        match self {
            Self::Host(host) => host.simulation(),
            Self::Joining(joining) => joining.simulation(),
            Self::Peer(peer) => peer.simulation(),
        }
    }
}
