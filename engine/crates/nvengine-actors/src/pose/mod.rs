// SPDX-License-Identifier: GPL-3.0-only

//! How somebody moves in the picture.
//!
//! [`does`](mod@does) says what they do, from their rows alone. It is a pure function: the simulation decides where a body
//! is and what happens, and nothing here goes back to it.

mod does;
mod run;
#[cfg(test)]
mod tests;

pub use does::{Does, Way};
pub use run::{Moving, PosePlugin};
