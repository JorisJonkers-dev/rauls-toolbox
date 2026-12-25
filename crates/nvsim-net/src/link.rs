// SPDX-License-Identifier: GPL-3.0-only

//! What a session needs of a link.

use std::time::Duration;

/// A link to one other machine, numbered by the [`Transport`]. No number is used twice, so a machine that comes back
/// has another one.
///
/// It is not the number of a player. The host gives a player a [`PeerId`](nvsim_core::PeerId) when it admits them, and
/// before that a machine is only a link.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct LinkId(pub u32);

/// How a message travels.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Channel {
    /// Every message arrives once, in the order in which they were sent.
    Ordered,
    /// Only the newest message counts. One can be lost, arrive twice or arrive after a later one, and none is sent again.
    Latest,
    /// Every message arrives once, in any order, and none holds up the other channels. For what is large.
    Bulk,
}

/// What arrived on a [`Transport`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Incoming {
    /// A message. A link that was not seen before is a machine that wants to join.
    Message {
        /// The link on which it came.
        from: LinkId,
        /// The channel on which it was sent.
        channel: Channel,
        /// Its bytes, which can be anything.
        bytes: Vec<u8>,
    },
    /// The link is gone, and nothing arrives on it any more. It is said once, after everything else of the link.
    Gone(LinkId),
}

/// How a link does.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct LinkStats {
    /// How long a message and its answer take together.
    pub round_trip: Duration,
    /// How many bytes of [`Channel::Bulk`] were taken from the sender and are not on their way yet. A sender of something
    /// large waits while there are many.
    pub bulk_waiting: usize,
}

/// A way to the other machines.
///
/// It exists so that a session does not know what carries its messages: two sides in one process, a link over the
/// internet, or a bad link that a test makes up. An implementation carries bytes and never looks into them. It does not
/// have to hold back a sender, but it says in [`LinkStats`] how much is waiting.
pub trait Transport {
    /// Sends a message. It returns at once. A message on a link that is gone goes nowhere, and [`Incoming::Gone`] says
    /// that.
    fn send(&mut self, to: LinkId, channel: Channel, bytes: Vec<u8>);

    /// Everything that arrived since the last call.
    fn poll(&mut self) -> Vec<Incoming>;

    /// How a link does. A link that is not known does as well as possible.
    fn stats(&self, link: LinkId) -> LinkStats;

    /// Ends a link. What was sent on [`Channel::Ordered`] before still arrives, and then the other side is told that the
    /// link is gone. This side hears nothing of it any more.
    fn close(&mut self, link: LinkId);
}
