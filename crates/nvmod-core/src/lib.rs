// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: nvmod-rs/nvmod-core
//! Shared types of nvmod: how serious a finding is, what a finding looks like, the Instance and Profile data model with its schema, the plain form of a Windows
//! path, and what the mod manager has to know of each game ([`games`]).
#![forbid(unsafe_code)]

mod finding;
pub mod games;
mod index;
mod model;
mod paths;
mod words;

pub use finding::{Finding, ParseSeverityError, Severity};
pub use games::Game;
pub use index::normalize_path;
pub use model::{
    Executable, INSTANCE_SCHEMA_VERSION, Instance, LoadError, LoadedInstance,
    PROFILE_SCHEMA_VERSION, Profile, ProfileMod, ProfilePick, Storefront, Target, instance_schema,
    load_instance, load_profile, profile_schema,
};
pub use paths::plain_path;
pub use words::plural;
