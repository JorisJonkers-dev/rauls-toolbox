// SPDX-License-Identifier: GPL-3.0-only

//! The seam between a session and the link to the other machines.
//!
//! A session sends and reads [`Message`]s, and a [`Transport`] carries their bytes on one of three [`Channel`]s. This
//! crate has no socket: a link over a real network is an adapter that implements [`Transport`]. [`loopback`] joins two
//! sides in one process.
//!
//! The bytes of another machine are those of a stranger. [`Message::read`] never panics, reserves no memory on their
//! word and refuses whatever is over the [`limits`].

#![forbid(unsafe_code)]

mod bytes;
pub mod limits;
mod link;
mod loopback;
mod message;
mod played;

pub use bytes::{Malformed, TooLarge};
pub use link::{Channel, Incoming, LinkId, LinkStats, Transport};
pub use loopback::{Loopback, loopback};
pub use message::{
    Arrived, Batch, Commands, Copied, Hashes, Hello, Message, ModPin, Numbered, Ordered, Piece,
    Refusal, RepairRequest, Rules, ShardName, Unreadable, Wanted, WhyOver,
};
pub use played::{PlayedGame, PluginPin, PluginUnread};
