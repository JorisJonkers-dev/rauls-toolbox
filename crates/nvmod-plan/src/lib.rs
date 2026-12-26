// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: nvmod-rs/nvmod-run
//! Running the game and tools through an Instance's staged view: the executables registry, the Instance lock,
//! the launch plan and the seam a launcher plugs into. No program starts except through a [`Launcher`].
#![forbid(unsafe_code)]

mod launch;
mod lock;
mod native;
mod plan;
mod registry;

pub use launch::{LaunchSpec, Launcher, Running};
pub use lock::{
    Holder, InstanceLock, LOCK_FILE, LockError, PROC_DIR_VAR, host_processes, mo2_check,
};
pub use native::{
    Native, app_data, find_viewer, log_dir, log_header, my_games, nv_rs_runs, prepare_run_dir,
    run_dir,
};
pub use plan::{
    ENTRY_GAME, ENTRY_NV_RS, Platform, Request, RunPlan, StagingAction, data_dir, is_secret_name,
    plan, plan_staging, split_arguments, wine_path,
};
pub use registry::{Imported, Patch, RESERVED, add, edit, import_mo2, position, remove};
