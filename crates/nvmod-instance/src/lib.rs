// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: nvmod-rs/nvmod-instance
//! The nvmod Instance on disk: which storefront a base copy of the game came from, and the skeleton folder an
//! Instance lives in. The base copy is only ever read here; an Instance is a separate folder (docs/DECISIONS.md).
//! The Instance and Profile types themselves are owned by `nvmod-core`.
#![forbid(unsafe_code)]

pub mod cancel;
mod catalog_overlay;
mod instance;
mod launch;
pub mod links;
mod masters;
pub mod picks;
mod profile_name;
pub mod restore_note;
mod storefront;

pub use catalog_overlay::{CatalogOverlayDir, config_dir};
pub use instance::{
    INSTANCE_FILE, InstanceError, KIND_MIGRATE, NotStaged, NvmodInstance, PROFILE_FILE,
};
pub use launch::{DEFAULT_PROTON, GAME_EXE, LaunchEntry, LaunchPlan, NVSE_LOADER, launch_plan};
pub use masters::{BASE_MASTERS, base_masters_present};
pub use nvmod_core::Storefront;
pub use profile_name::check_profile_name;
pub use storefront::{detect_storefront, find_ci};
