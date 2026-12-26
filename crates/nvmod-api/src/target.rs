// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: nvmod-rs/nvmod-api
//! Choosing what an Instance runs on: the vanilla engine with xNVSE's DLLs, nv-rs with them built in, or nvengine. The
//! Doctor reads the choice, and `raul play` starts it.

use crate::{CancelToken, ErrorKind, Event, JobError, Outcome, Progress};
pub use nvmod_core::Target;
use nvmod_instance::InstanceError;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

const GET: &str = "target.get";
const SET: &str = "target.set";

/// What [`get`] needs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GetRequest {
    /// The Instance folder.
    pub instance: PathBuf,
}

/// What [`set`] needs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SetRequest {
    /// The Instance folder.
    pub instance: PathBuf,
    /// What the Instance should run on.
    pub target: Target,
}

/// The result of [`set`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SetOutput {
    /// The Instance folder.
    pub instance: PathBuf,
    /// What the Instance now runs on.
    pub target: Target,
}

/// What the Instance at `request.instance` runs on. Reads only.
///
/// # Errors
/// [`ErrorKind::Refused`] when the folder is not an Instance or its file is newer than this nvmod reads.
pub fn get(
    request: &GetRequest,
    progress: &mut dyn Progress,
    cancel: &CancelToken,
) -> Result<Outcome<Target>, JobError> {
    let _scope = cancel.scope();
    if cancel.is_cancelled() {
        return Ok(Outcome::Cancelled);
    }
    progress.report(&Event::step("get-target", "target.get.reading"));
    crate::open(&request.instance, false, GET).map(|i| Outcome::Done(i.config.target))
}

/// Set what the Instance at `request.instance` runs on and write `nvmod-instance.json` (to a temporary file, then
/// a rename).
///
/// # Errors
/// [`ErrorKind::Refused`] when the folder is not an Instance, its file is newer than this nvmod reads, or nv-rs does not run
/// its game, before anything was written; [`ErrorKind::Failed`] when writing failed and the old file is still in place.
pub fn set(
    request: &SetRequest,
    progress: &mut dyn Progress,
    cancel: &CancelToken,
) -> Result<Outcome<SetOutput>, JobError> {
    let _scope = cancel.scope();
    if cancel.is_cancelled() {
        return Ok(Outcome::Cancelled);
    }
    let mut instance = crate::open(&request.instance, true, SET)?;
    if request.target == Target::NvRs {
        nvmod_plan::nv_rs_runs(instance.config.game)
            .map_err(|why| JobError::new(ErrorKind::Refused, SET, why))?;
    }
    if cancel.is_cancelled() {
        return Ok(Outcome::Cancelled);
    }
    progress.report(&Event::step("set-target", "target.set.setting"));
    if cancel.is_cancelled() {
        return Ok(Outcome::Cancelled);
    }
    match instance.set_target(request.target) {
        Ok(()) => Ok(Outcome::Done(SetOutput {
            instance: instance.root,
            target: request.target,
        })),
        Err(InstanceError::Io(why)) => Err(JobError::new(ErrorKind::Failed, SET, why)),
        Err(InstanceError::Refused(why) | InstanceError::Invalid(why)) => {
            Err(JobError::new(ErrorKind::Refused, SET, why))
        }
    }
}
