// SPDX-License-Identifier: GPL-3.0-only

//! What the engine program does.
//!
//! A launcher drives it with the [`verbs`] of `nvplay-contract`. `check` and `play` ask first whether the player owns the
//! game. It does not start a game yet.

#![forbid(unsafe_code)]

mod ownership;
pub mod verbs;
