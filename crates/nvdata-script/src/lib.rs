// SPDX-License-Identifier: GPL-3.0-only

//! The script function catalogue as data, and the decoder of compiled script bytecode.
//!
//! A script function is one row: its name, its opcode, its parameters, what it returns, where
//! it comes from, and the evidence for the row. Rows live in `catalogue/<group>.toml`, one
//! file per function group. The build embeds every file of that folder; nobody keeps a list.
//!
//! A row's body, the code that runs, lives in the crate of its domain and is bound to the row by
//! `nvsim-script`. The decoder (`decode`, `ir`, `table`, `unit`, `decompile`, `resolve`) reads bytes only and
//! names no form id type: units are generic over it.
//!
//! The rows shipped today are synthetic examples. The README says how a real row is added.

#![forbid(unsafe_code)]

mod catalogue;
pub mod decode;
pub mod decompile;
pub mod ir;
pub mod resolve;
mod row;
pub mod table;
pub mod unit;

pub use catalogue::{Catalogue, Problem};
pub use row::{
    BlockEvent, Capability, Effect, Encoding, Function, Group, Param, ParseError, Source, Trailer,
    ValueType, parse_group,
};

include!(concat!(env!("OUT_DIR"), "/groups.rs"));

/// The first opcode of the range this project reserves for synthetic example rows.
///
/// The range is this project's own convention. It says nothing about the game's opcodes.
pub const SYNTHETIC_OPCODES_FROM: u32 = 0xFF00;
