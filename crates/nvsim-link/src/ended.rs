// SPDX-License-Identifier: GPL-3.0-only

//! Why a link is gone.

use std::fmt;

use quinn_proto::ConnectionError;

/// Why the link of a guest to its host is gone. When several addresses failed, this is the one that says most, so it is
/// the last of these that applies.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Ended {
    /// Nobody answered at any address of the code. The host is gone, its router lets nothing in, or the code is an old
    /// one.
    NoAnswer,
    /// The link was there, and then nothing came any more.
    Silent,
    /// What came makes no sense, or the other side takes nothing that is sent.
    Broken,
    /// The other side ended it.
    Closed,
    /// A machine answered, and it is not the one that made the code.
    OtherMachine,
}

impl Ended {
    /// What it means that the library lost a connection.
    pub(crate) fn from(why: &ConnectionError, was_open: bool) -> Self {
        match why {
            ConnectionError::TimedOut if was_open => Self::Silent,
            ConnectionError::TimedOut => Self::NoAnswer,
            // The handshake fails on this side only when the other key is a wrong one.
            ConnectionError::TransportError(_) if !was_open => Self::OtherMachine,
            ConnectionError::ConnectionClosed(_)
            | ConnectionError::ApplicationClosed(_)
            | ConnectionError::Reset => Self::Closed,
            _ => Self::Broken,
        }
    }
}

impl fmt::Display for Ended {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::NoAnswer => "nobody answered at any address of the code",
            Self::Silent => "the other machine does not answer any more",
            Self::Broken => "the other machine does not do what this version of the game expects",
            Self::Closed => "the other machine ended the link",
            Self::OtherMachine => "the machine that answered is not the one that made the code",
        })
    }
}
