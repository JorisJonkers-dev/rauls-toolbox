// SPDX-License-Identifier: GPL-3.0-only

//! One machine of a session, whichever role it has.

use std::time::Duration;

use nvsim_game::{Command, Simulation};
use nvsim_net::Transport;

use crate::{Host, NotSent, Peer, SessionEvent};

/// The session as one machine sees it.
///
/// It exists so that the program that draws, listens and plays does not care whether it is the host. It reads no clock
/// and does no input and output: the time and the link are handed in with every [`Session::poll`].
#[derive(Debug)]
pub enum Session {
    /// This machine orders the commands, and its state is right.
    Host(Box<Host>),
    /// This machine follows the host.
    Peer(Box<Peer>),
}

impl Session {
    /// Reads what arrived, makes the ticks that are due, and sends what the others need. Call it once in every frame.
    /// `now` is the time since any moment, as long as it is always the same one.
    pub fn poll(&mut self, now: Duration, link: &mut dyn Transport) -> Vec<SessionEvent> {
        match self {
            Self::Host(host) => host.poll(now, link),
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
            Self::Peer(peer) => peer.send(command),
        }
    }

    /// Ends the session for this machine. For a host that is the end for everybody.
    pub fn leave(&mut self, link: &mut dyn Transport) -> Vec<SessionEvent> {
        match self {
            Self::Host(host) => host.leave(link),
            Self::Peer(peer) => peer.leave(link),
        }
    }

    /// The simulation, to read it.
    #[must_use]
    pub const fn simulation(&self) -> &Simulation {
        match self {
            Self::Host(host) => host.simulation(),
            Self::Peer(peer) => peer.simulation(),
        }
    }
}
