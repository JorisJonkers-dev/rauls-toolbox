// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: nvmod-rs/nvmod-core
//! Shared types of nvmod: how serious a finding is, what a finding looks like, the Instance and Profile data model with its schema, and the plain form of a Windows
//! path.
#![forbid(unsafe_code)]

mod finding;
mod index;
mod model;
mod paths;

pub use finding::{Finding, ParseSeverityError, Severity};
pub use index::normalize_path;
pub use model::{
    Executable, INSTANCE_SCHEMA_VERSION, Instance, LoadError, LoadedInstance,
    PROFILE_SCHEMA_VERSION, Profile, ProfileMod, ProfilePick, Storefront, Target, instance_schema,
    load_instance, load_profile, profile_schema,
};
pub use paths::plain_path;
