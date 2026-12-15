// SPDX-License-Identifier: GPL-3.0-only
//! UTC time as whole seconds, with no time zone database. The clock is a parameter ([`Clock`]), so a test passes a
//! [`FixedClock`], or a [`ManualMonotonic`] where only elapsed time matters ([`Monotonic`]); the civil date
//! arithmetic ([`civil`]) is pure.
#![forbid(unsafe_code)]

pub mod civil;
mod clock;
mod system;

pub use civil::{day_of, format_utc, parse_utc};
pub use clock::{Clock, FixedClock, ManualMonotonic, Monotonic};
pub use system::{EnvClock, SystemClock, SystemMonotonic};
