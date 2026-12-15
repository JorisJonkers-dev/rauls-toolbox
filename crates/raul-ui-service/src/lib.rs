// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-ui-service
//! The service seam of the Toolbox GUI (ADR-0003, ADR-0007), moved from nvmod-rs with its history.
//!
//! * [`Service`]: what screens and wizards ask of the world. [`CliService`] answers by running the `raul`
//!   command line in this process and reading its `--json` output, [`FakeService`] from a script.
//! * [`jobs`]: runs a command line as a job whose events go into the job table of `raul-ui-model`.
//! * [`direct`]: a Component's typed job called in this process as a job of the same table, under the Instance lock.
//! * [`inproc`]: the same command line run in this process, for tests and for a build with no `raul` beside it.
//! * [`registry`]: the table that ties every GUI action to the command line that does the same, and the checks
//!   that fail when a screen or an action has no equivalent.
//! * [`wiring`]: drives the install, MO2 import and TTW wizards of `raul-ui-model` with a service.
//!
//! No GUI toolkit is used here.

#![allow(clippy::must_use_candidate, clippy::module_name_repetitions)]
#![cfg_attr(test, allow(clippy::assert_is_empty))]
#![forbid(unsafe_code)]

#[cfg(test)]
use raul_testkit as _;

pub mod archives;
#[cfg(feature = "scene")]
pub mod benchmark;
pub mod bus;
pub mod cli_parts;
pub mod collection_install;
pub mod conflicts;
pub mod direct;
pub mod download;
pub mod dto;
pub mod exec;
pub mod failure_log;
pub mod fake;
pub mod fomod_session;
pub mod hold;
pub mod images;
pub mod inproc;
pub mod jobs;
pub mod lifecycle;
pub mod local_zone;
pub mod log_export;
pub mod mod_facts;
pub mod nexus;
pub mod parts;
#[cfg(feature = "scene")]
pub mod pictures;
pub mod profile_backing;
pub mod registry;
pub mod service;
#[cfg(feature = "scene")]
pub mod stability;
pub mod watch;
pub mod wiring;

pub use bus::{Bus, Change, Subscription, Topic, Topics};
pub use conflicts::{
    ConflictsReport, ConflictsRequest, PluginsReport, PluginsRequest, TreeReport, TreeRequest,
};
pub use direct::{DirectJob, Reply, run_direct};
pub use exec::{CancelHandle, Exec, Output};
pub use fake::{FakeService, ScriptedExec};
pub use hold::Hold;
pub use inproc::InProcessExec;
pub use jobs::{JobSpec, cancel_job};
pub use lifecycle::{CategoryEntry, LifecycleReport, LifecycleRequest, LifecycleStep, Where};
pub use service::{
    CliService, DoctorRequest, ImportRequest, InstallRequest, InstallResult, ModsRequest,
    NO_PROFILE_EFFECT, NO_PROFILE_WHAT, ProfileRequest, RollbackRequest, RuntimeTarget, Service,
    ServiceError, SetupMode, SetupRequest, SortRequest, TargetRequest, ToolsRequest, TtwRequest,
    UpdateRelease, UpdateReport, VerifyRequest,
};
