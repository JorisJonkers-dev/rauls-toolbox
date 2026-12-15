// SPDX-License-Identifier: GPL-3.0-only

//! Who may see what the lab produces.
//!
//! Every value that leaves the lab carries a [`Class`]. A front end states where its output
//! goes with a [`Destination`], and [`Classified::release`] decides. The decision is made
//! here, once, so that no front end can forget it.

use std::fmt;

/// How far a value may travel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Class {
    /// Numbers, verdicts and redacted text. May go anywhere, including a remote model.
    Shareable,
    /// Frames, and anything else derived from game data. May reach a development session on
    /// this machine and nothing further. It is never published.
    LocalOnly,
    /// Recordings, saves and holdout details. Never returned by any front end.
    Private,
}

/// Where a front end sends its output.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Destination {
    /// A developer or an agent session on this machine.
    LocalSession,
    /// Anything that leaves the machine or is published: a remote service, CI, an issue.
    Remote,
}

impl Class {
    /// Decides whether a value of this class may go to `destination`.
    #[must_use]
    pub const fn allows(self, destination: Destination) -> bool {
        matches!(
            (self, destination),
            (Self::Shareable, _) | (Self::LocalOnly, Destination::LocalSession)
        )
    }
}

/// A value together with its [`Class`].
///
/// The value cannot be read without stating a destination, and the type implements neither
/// `Serialize` nor `Display`.
#[derive(Clone, PartialEq, Eq)]
pub struct Classified<T> {
    class: Class,
    value: T,
}

impl<T> fmt::Debug for Classified<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Classified")
            .field("class", &self.class)
            .finish_non_exhaustive()
    }
}

/// A value was not released, because its class does not allow the destination.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Withheld {
    /// The class of the value.
    pub class: Class,
    /// Where it was meant to go.
    pub destination: Destination,
}

impl fmt::Display for Withheld {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let what = match self.class {
            Class::Shareable => "a shareable value",
            Class::LocalOnly => "a value derived from game data",
            Class::Private => "a private value",
        };
        let whither = match self.destination {
            Destination::LocalSession => "a local session",
            Destination::Remote => "a remote destination",
        };
        write!(f, "{what} is not sent to {whither}")
    }
}

impl std::error::Error for Withheld {}

impl<T> Classified<T> {
    /// A value that may go anywhere.
    pub const fn shareable(value: T) -> Self {
        Self {
            class: Class::Shareable,
            value,
        }
    }

    /// A frame or another value derived from game data.
    pub const fn local_only(value: T) -> Self {
        Self {
            class: Class::LocalOnly,
            value,
        }
    }

    /// A value that no front end returns.
    pub const fn private(value: T) -> Self {
        Self {
            class: Class::Private,
            value,
        }
    }

    /// The class of the value.
    pub const fn class(&self) -> Class {
        self.class
    }

    /// Hands out the value for `destination`.
    ///
    /// # Errors
    ///
    /// Returns [`Withheld`] when the class does not allow the destination.
    pub fn release(self, destination: Destination) -> Result<T, Withheld> {
        if self.class.allows(destination) {
            Ok(self.value)
        } else {
            Err(Withheld {
                class: self.class,
                destination,
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A made-up image: a header that no image format uses and a few bytes.
    fn synthetic_frame() -> Vec<u8> {
        b"SYNTHETIC-FRAME\x00\x01\x02\x03".to_vec()
    }

    #[test]
    fn a_frame_reaches_a_local_session_and_nothing_else() {
        let frame = Classified::local_only(synthetic_frame());
        assert_eq!(
            frame.clone().release(Destination::LocalSession),
            Ok(synthetic_frame())
        );
        assert_eq!(
            frame.release(Destination::Remote),
            Err(Withheld {
                class: Class::LocalOnly,
                destination: Destination::Remote
            })
        );
    }

    #[test]
    fn a_private_value_is_never_released() {
        for destination in [Destination::LocalSession, Destination::Remote] {
            assert!(Classified::private(1).release(destination).is_err());
        }
    }

    #[test]
    fn a_shareable_value_goes_anywhere() {
        for destination in [Destination::LocalSession, Destination::Remote] {
            assert_eq!(Classified::shareable(1).release(destination), Ok(1));
        }
    }

    #[test]
    fn debug_output_never_shows_the_value() {
        let text = format!("{:?}", Classified::local_only("made-up secret"));
        assert!(!text.contains("made-up secret"), "{text}");
    }
}
