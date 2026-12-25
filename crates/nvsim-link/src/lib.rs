// SPDX-License-Identifier: GPL-3.0-only

//! A link between the machines of a session over a real network.
//!
//! [`UdpTransport`] is a [`Transport`](nvsim_net::Transport) over QUIC: UDP packets, encrypted with TLS 1.3. A host
//! opens it, makes a [`Code`] and gives that to friends. The code says where the host is and how to recognise it, and
//! holds the word that lets a guest in. Whoever does not know the word gets no answer.
//!
//! This is the only crate of the simulation that opens a socket and reads the clock.

#![forbid(unsafe_code)]

mod code;
mod ended;
mod keys;
mod limits;
mod line;
mod links;
#[cfg(test)]
mod tests;
mod udp;
mod wire;

pub use code::{BadCode, Code, NoCode};
pub use ended::Ended;
pub use udp::{Invite, UdpTransport};
