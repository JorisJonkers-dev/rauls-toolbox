// SPDX-License-Identifier: GPL-3.0-only

//! The protocol between a launcher and an engine program.
//!
//! An engine is a program. A launcher drives it with a small set of verbs and versioned
//! documents. This crate is the single definition of that protocol. The contract only grows.

#![forbid(unsafe_code)]

pub mod describe;
pub mod digest;
pub mod document;
pub mod events;
pub mod game;
pub mod invoke;
pub mod plan;
pub mod protocol;
