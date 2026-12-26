// SPDX-License-Identifier: GPL-3.0-only

//! The script function catalogue as data, and the decoder of compiled script bytecode.
//!
//! A script function is one row: its name, its parameters, what it returns, what its body needs, whether it
//! reads or writes, where it comes from, and the evidence for the row. Rows live in `catalogue/<group>.toml`,
//! one file per function group. The build embeds every file of that folder; nobody keeps a list.
//!
//! A row may be all that exists of a function. Its opcode is optional, because the pages that document a
//! function rarely state it, and so is its body: the code that runs lives in the crate of its domain and is
//! bound to the row by `nvsim-script`. A row says `built` when it has one. [`overview`] writes the page that
//! lists every row with that word.
//!
//! [`names`] is the list of every documented function, also of those that have no row yet. [`pairing`] counts which
//! functions the scripts of mods call, and finds the numbers of their names.
//!
//! The decoder (`decode`, `ir`, `table`, `unit`, `decompile`, `resolve`) reads bytes only and names no form id
//! type: units are generic over it.

#![forbid(unsafe_code)]

mod catalogue;
pub mod decode;
pub mod decompile;
pub mod ir;
pub mod names;
mod overview;
pub mod pairing;
pub mod resolve;
mod row;
pub mod surface;
pub mod table;
pub mod unit;

pub use catalogue::{Catalogue, Place, Problem};
pub use names::{Names, every_function};
pub use overview::{Counts, counts, overview};
pub use row::{
    BlockEvent, Capability, Effect, Encoding, FormKind, Function, Group, On, Origin, Param,
    ParseError, Rest, Source, Trailer, ValueType, parse_group,
};

include!(concat!(env!("OUT_DIR"), "/groups.rs"));
include!(concat!(env!("OUT_DIR"), "/names.rs"));

/// The families of functions, in the order in which they are built.
const FAMILIES: &str = include_str!("../families.toml");

/// The first opcode of the range this project reserves for synthetic example rows.
///
/// The range is this project's own convention. It says nothing about the game's opcodes.
pub const SYNTHETIC_OPCODES_FROM: u32 = 0xFF00;
