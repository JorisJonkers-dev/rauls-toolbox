// SPDX-License-Identifier: GPL-3.0-only

//! Builders for launch plans, ownership records and synthetic installs, for tests.
//!
//! Every name and value is made up. Tests write into a temporary folder; nothing is committed.

#![forbid(unsafe_code)]

mod install;
mod plan;
mod record;

pub use install::{DEFAULT_VERSION, InstallTree};
pub use plan::PlanBuilder;
pub use record::RecordBuilder;
