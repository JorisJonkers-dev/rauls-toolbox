// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: nvmod-rs/nvmod-api
//! Making an empty profile in an Instance: the three list files of MO2's format, with the base copy's masters as
//! the only plugins.

use crate::{CancelToken, ErrorKind, Event, JobError, Outcome, Progress};
use nvmod_instance::InstanceError;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

const CREATE: &str = "profile.create";

/// The name of the profile a request without one makes, as the command line defaults to.
pub const DEFAULT_NAME: &str = "Default";

/// What [`create`] needs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CreateRequest {
    /// The Instance folder.
    pub instance: PathBuf,
    /// The profile's name; [`DEFAULT_NAME`] when `None`.
    #[serde(default)]
    pub name: Option<String>,
}

/// The profile that was made.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CreateOutput {
    /// The Instance folder.
    pub instance: PathBuf,
    /// The name of the profile that was made.
    pub profile: String,
}

/// Make the empty profile `request.name` in the Instance at `request.instance`.
///
/// The profile's `modlist.txt` holds only the comment header, and its `plugins.txt` and `loadorder.txt` hold the
/// masters of the base copy that the game loads: `FalloutNV.esm`, then the DLC and pack masters its `Data` folder
/// holds, in the game's order, all active. So `install`, `sort`, LOD planning and the Doctor have a profile to work
/// on that matches what the game runs.
///
/// # Errors
/// [`ErrorKind::Refused`] when the folder is not an Instance, the name is not usable or the Instance already has
/// that profile, before anything was written; [`ErrorKind::Failed`] when writing failed and the folder was removed
/// again.
pub fn create(
    request: &CreateRequest,
    progress: &mut dyn Progress,
    cancel: &CancelToken,
) -> Result<Outcome<CreateOutput>, JobError> {
    let _scope = cancel.scope();
    if cancel.is_cancelled() {
        return Ok(Outcome::Cancelled);
    }
    let instance = crate::open(&request.instance, true, CREATE)?;
    if cancel.is_cancelled() {
        return Ok(Outcome::Cancelled);
    }
    let name = request.name.as_deref().unwrap_or(DEFAULT_NAME);
    progress.report(&Event::step("create-profile", "profile.create.creating"));
    if cancel.is_cancelled() {
        return Ok(Outcome::Cancelled);
    }
    match instance.create_profile(name) {
        Ok(()) => Ok(Outcome::Done(CreateOutput {
            instance: instance.root,
            profile: name.to_owned(),
        })),
        Err(InstanceError::Refused(why) | InstanceError::Invalid(why)) => {
            Err(JobError::new(ErrorKind::Refused, CREATE, why))
        }
        Err(InstanceError::Io(why)) => Err(JobError::new(ErrorKind::Failed, CREATE, why)),
    }
}

/// Say what [`create`] would make for `request`, and write nothing: the Profile that would be made, by its name.
///
/// The refusals are those of [`create`]: a folder that is not an Instance, a name that is not usable, and a Profile
/// that exists. [`create`] checks them again.
///
/// # Errors
/// [`ErrorKind::Refused`] when the Profile cannot be made.
pub fn plan(
    request: &CreateRequest,
    progress: &mut dyn Progress,
    cancel: &CancelToken,
) -> Result<Outcome<CreateOutput>, JobError> {
    let _scope = cancel.scope();
    if cancel.is_cancelled() {
        return Ok(Outcome::Cancelled);
    }
    progress.report(&Event::step("check-profile", "profile.plan.checking"));
    let instance = crate::open(&request.instance, false, CREATE)?;
    let name = request.name.as_deref().unwrap_or(DEFAULT_NAME);
    let refused = |why: String| Err(JobError::new(ErrorKind::Refused, CREATE, why));
    if name.is_empty() || name == "." || name == ".." || name.contains(['/', '\\']) {
        return refused(format!("`{name}` is not a usable profile name"));
    }
    if instance.profile_dir(name).exists() {
        return refused(format!("the Instance already has a profile `{name}`"));
    }
    Ok(Outcome::Done(CreateOutput {
        instance: instance.root,
        profile: name.to_owned(),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::NoProgress;
    use nvdata_testkit::TempDir;
    use nvmod_testkit::{BaseBuilder, snapshot};

    type Job = fn(
        &CreateRequest,
        &mut dyn Progress,
        &CancelToken,
    ) -> Result<Outcome<CreateOutput>, JobError>;

    fn instance(temp: &TempDir) -> PathBuf {
        let base = temp.path().join("base");
        BaseBuilder::steam().write(&base);
        let root = temp.path().join("fnv");
        nvmod_instance::NvmodInstance::create(&root, &base).unwrap();
        root
    }

    #[test]
    fn the_plan_refuses_what_create_refuses_in_the_same_words_and_writes_nothing() {
        let temp = TempDir::new("profile-plan");
        let root = instance(&temp);
        let request = |name: &str| CreateRequest {
            instance: root.clone(),
            name: Some(name.to_owned()),
        };
        let run =
            |job: Job, request: &CreateRequest| job(request, &mut NoProgress, &CancelToken::new());
        assert!(run(create, &request("Taken")).is_ok());
        let before = snapshot(temp.path());
        for name in ["Taken", "", "..", "a/b", "a\\b"] {
            let planned = run(plan, &request(name)).unwrap_err();
            assert_eq!(planned.kind, ErrorKind::Refused, "{name}");
            assert_eq!(Err(planned), run(create, &request(name)), "{name}");
        }
        let nowhere = CreateRequest {
            instance: temp.path().join("nothing"),
            name: None,
        };
        assert_eq!(run(plan, &nowhere), run(create, &nowhere));
        assert_eq!(snapshot(temp.path()), before);
    }

    #[test]
    fn the_plan_of_a_free_name_names_the_profile_and_makes_no_folder() {
        let temp = TempDir::new("profile-plan-ok");
        let root = instance(&temp);
        let request = CreateRequest {
            instance: root.clone(),
            name: None,
        };
        let Ok(Outcome::Done(planned)) = plan(&request, &mut NoProgress, &CancelToken::new())
        else {
            panic!("no plan");
        };
        assert_eq!(planned.profile, DEFAULT_NAME);
        assert!(!root.join("profiles").join(DEFAULT_NAME).exists());
        let token = CancelToken::new();
        token.cancel();
        assert_eq!(
            plan(&request, &mut NoProgress, &token),
            Ok(Outcome::Cancelled)
        );
    }
}
