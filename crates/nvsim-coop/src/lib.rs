// SPDX-License-Identifier: GPL-3.0-only

//! A session of a host and its peers.
//!
//! Every machine runs the whole simulation. The players send their commands to the [`Host`], which puts them into one
//! batch per tick, and every machine makes the tick from that batch.
//!
//! A [`Session`] is one machine of it. It reads no clock and does no input and output: the time and a
//! [`Transport`](nvsim_net::Transport) are handed in, so a host and its peers run in one test. The simulation does not
//! know that there is a session, and the domains do not know that their state is compared.

#![forbid(unsafe_code)]

mod bodies;
mod compare;
mod confirmed;
mod copy;
mod door;
mod event;
mod host;
mod joining;
mod journal;
mod mend;
mod numbers;
mod pace;
mod peer;
mod session;
mod shards;
#[cfg(test)]
mod testing;
#[cfg(test)]
mod tests;
mod waiting;

pub use bodies::Bodies;
pub use event::{Characters, HOST, NotSent, Outcome, SessionEvent};
pub use host::{Host, HostSetup};
pub use joining::{JoinSetup, Joining};
pub use mend::{Repair, Repaired};
pub use numbers::Numbers;
pub use nvsim_actors::CharacterId;
pub use nvsim_net::{PlayedGame, PluginPin, PluginUnread};
pub use peer::Peer;
pub use session::Session;
