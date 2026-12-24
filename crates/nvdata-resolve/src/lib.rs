// SPDX-License-Identifier: GPL-3.0-only

//! The form id types of the engine ([ADR 0049](../../../docs/adr/0049-no-fixed-limit-on-plugins-and-mods.md)).
//!
//! Three id types, and the load order that connects them:
//!
//! - [`RawFormId`]: the 32 bits as a plugin file stores them. Readers only.
//! - [`FormId`]: the 64-bit id of one session. Everything else uses this.
//! - [`FormKey`]: the id that survives a change of load order: plugin name and local id.
//!
//! A [`LoadOrder`] has no fixed size: it holds as many plugins as a [`PluginSlot`] can number.
//! A [`MasterMap`] turns the raw ids of one plugin into [`FormId`]s.
//!
//! A [`RecordTable`] holds every version of every record of a load order and says which one counts. The rules it goes
//! by, and the ones that wait for an observation, are in `src/rules.rs`.
//!
//! This crate does no input or output.

#![forbid(unsafe_code)]

mod error;
mod ids;
mod key;
mod masters;
mod order;
mod record;
mod rules;
mod table;

pub use error::Error;
pub use ids::{FormId, LocalId, PluginSlot, RawFormId};
pub use key::{FormKey, PluginKey};
pub use masters::{MAX_MASTERS, MasterMap};
pub use order::LoadOrder;
pub use record::RecordKind;
pub use table::{RecordTable, RecordVersion};
