// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: nvmod-rs/nvmod-api
//! Making an empty profile in an Instance: the three list files of MO2's format, with the base copy's masters as
//! the only plugins. And placing a profile in the Wine prefix of its Instance, and collecting what the game changed
//! there.

use crate::{CancelToken, ErrorKind, Event, JobError, Outcome, Progress};
use nvmod_instance::{InstanceError, NvmodInstance};
use nvmod_profile::Target;
pub use nvmod_profile::{Action, Report as PrefixReport};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

const CREATE: &str = "profile.create";
const PLACE: &str = "profile.place";
const COLLECT: &str = "profile.collect";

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

/// What [`place`] needs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlaceRequest {
    /// The Instance folder.
    pub instance: PathBuf,
    /// The profile, `None` for the active or the only one.
    pub profile: Option<String>,
    /// Plan only: nothing is written.
    #[serde(default)]
    pub dry_run: bool,
}

/// What [`collect`] needs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CollectRequest {
    /// The Instance folder.
    pub instance: PathBuf,
    /// Plan only: nothing is written.
    #[serde(default)]
    pub dry_run: bool,
}

/// Places a profile in the Wine prefix of its Instance, as a start of the game does: its INIs, its plugin lists and its
/// saves. What the game changed there since the last time is collected first, into the profile that was placed then.
///
/// # Errors
/// [`ErrorKind::Refused`] when the folder is not an Instance, the profile cannot be chosen, the Instance has no prefix,
/// the game runs or a file is in the way, before anything was written; [`ErrorKind::Failed`] when a step failed and what
/// was started has been put back.
pub fn place(
    request: &PlaceRequest,
    progress: &mut dyn Progress,
    cancel: &CancelToken,
) -> Result<Outcome<PrefixReport>, JobError> {
    let _scope = cancel.scope();
    if cancel.is_cancelled() {
        return Ok(Outcome::Cancelled);
    }
    progress.report(&Event::step("place-profile", "profile.place.placing"));
    let instance = crate::open(&request.instance, !request.dry_run, PLACE)?;
    let profile = crate::profile(&instance, request.profile.as_deref(), PLACE)?;
    let prefix = prefix(&instance, PLACE)?;
    nvmod_profile::apply(&instance, &profile, &prefix, request.dry_run)
        .map(Outcome::Done)
        .map_err(|e| prefix_error(e, PLACE))
}

/// Collects what the game or a tool changed in the Wine prefix of an Instance into the profile that is placed there. The
/// report names no profile when none is.
///
/// # Errors
/// As [`place`].
pub fn collect(
    request: &CollectRequest,
    progress: &mut dyn Progress,
    cancel: &CancelToken,
) -> Result<Outcome<PrefixReport>, JobError> {
    let _scope = cancel.scope();
    if cancel.is_cancelled() {
        return Ok(Outcome::Cancelled);
    }
    progress.report(&Event::step(
        "collect-profile",
        "profile.collect.collecting",
    ));
    let instance = crate::open(&request.instance, !request.dry_run, COLLECT)?;
    let prefix = prefix(&instance, COLLECT)?;
    nvmod_profile::finish(&instance, &prefix, request.dry_run)
        .map(Outcome::Done)
        .map_err(|e| prefix_error(e, COLLECT))
}

/// The Wine prefix of the Instance.
fn prefix(instance: &NvmodInstance, job: &'static str) -> Result<Target, JobError> {
    Target::from_prefix(&instance.root.join("compatdata"), instance.config.game).map_err(|_| {
        let why = if cfg!(windows) {
            "there is no Wine prefix on Windows: the game reads the plugin list, the INIs and the saves of your own folders"
        } else {
            "the Instance has no Wine prefix yet; the first start of the game makes it"
        };
        JobError::new(ErrorKind::Refused, job, why)
    })
}

fn prefix_error(e: nvmod_profile::Error, job: &'static str) -> JobError {
    match e {
        nvmod_profile::Error::Refused(why) => JobError::new(ErrorKind::Refused, job, why),
        nvmod_profile::Error::Failed(why) => JobError::new(ErrorKind::Failed, job, why),
    }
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

    #[test]
    fn a_profile_is_placed_in_the_prefix_and_what_the_game_wrote_there_is_collected() {
        let temp = TempDir::new("profile-place");
        let root = instance(&temp);
        nvmod_instance::NvmodInstance::open(&root)
            .unwrap()
            .create_profile(DEFAULT_NAME)
            .unwrap();
        let place_it = |dry_run: bool| {
            let request = PlaceRequest {
                instance: root.clone(),
                profile: None,
                dry_run,
            };
            place(&request, &mut NoProgress, &CancelToken::new())
        };
        let collect_it = |dry_run: bool| {
            let request = CollectRequest {
                instance: root.clone(),
                dry_run,
            };
            collect(&request, &mut NoProgress, &CancelToken::new())
        };
        for refused in [place_it(true), place_it(false), collect_it(false)] {
            let why = refused.unwrap_err();
            assert_eq!(why.kind, ErrorKind::Refused);
            assert!(why.summary.contains("no Wine prefix"), "{}", why.summary);
        }
        let done = |result: Result<Outcome<PrefixReport>, JobError>| match result.unwrap() {
            Outcome::Done(report) => report,
            Outcome::Cancelled => panic!("cancelled"),
        };
        let user = root.join("compatdata/pfx/drive_c/users/steamuser");
        std::fs::create_dir_all(&user).unwrap();
        assert_eq!(
            done(collect_it(false)).profile,
            None,
            "nothing is placed yet"
        );
        let before = snapshot(&root);
        let planned = done(place_it(true));
        assert_eq!(snapshot(&root), before, "a plan writes nothing");
        // A run also names the folders that it makes on the way.
        let mut placing = done(place_it(false)).actions;
        placing.retain(|action| action.action != "mkdir");
        assert_eq!(placing, planned.actions);
        let placed = user.join("AppData/Local/FalloutNV/plugins.txt");
        assert!(placed.is_file());
        assert_eq!(done(place_it(true)).actions.len(), 0, "it is in place");

        std::fs::write(&placed, b"FalloutNV.esm\r\nMade up.esp\r\n").unwrap();
        assert_ne!(done(collect_it(true)).actions.len(), 0);
        assert_eq!(done(collect_it(false)).status, "collected");
        let kept = std::fs::read(root.join("profiles/Default/plugins.txt")).unwrap();
        assert_eq!(kept, b"FalloutNV.esm\r\nMade up.esp\r\n");
    }
}
