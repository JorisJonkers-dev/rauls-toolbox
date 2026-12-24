// SPDX-License-Identifier: GPL-3.0-only

//! Record layouts as data, and the typed decode and encode of subrecords with them.
//!
//! A layout says what the bytes of a subrecord are: its fields, their types, the names of enum values and flag bits.
//! Layouts are JSON files, one per record type, in `layouts/<game>/`; the build embeds the folder, so nobody keeps a
//! list of record types. Every subrecord states a confidence and where its layout comes from (public definitions of
//! xEdit, a public format document, or a reading of the player's own files), and where two sources disagree both
//! layouts are kept with the lower confidence.
//!
//! - [`schema`]: the model, the loader and the validation.
//! - [`decode`]: bytes to a typed [`Value`], with a coverage statement of how many subrecords a schema explains.
//! - [`encode`]: a [`Value`] back to bytes, byte for byte for what decodes.
//! - [`builtin`]: the shipped layouts ([`Schema::builtin`]).
//! - [`table`]: from the plugin files of a load order to one table with every version of every record.
//!
//! Form ids stay [`nvdata_resolve::RawFormId`] in a decoded value, as the file stores them. Resolving them is the
//! caller's job through a `MasterMap` of `nvdata-resolve`. Text is Windows-1252 through `nvdata-text`.

#![forbid(unsafe_code)]

pub mod builtin;
pub mod decode;
pub mod encode;
#[cfg(test)]
mod fixtures;
pub mod schema;
mod strict;
pub mod table;
pub mod value;

pub use builtin::Game;
pub use schema::{Schema, SchemaError};
pub use value::Value;
