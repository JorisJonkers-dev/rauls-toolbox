// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: nvmod-rs/nvmod-api
//! Making an Instance skeleton for a Steam or GOG base copy. The base copy is only read.

use crate::{CancelToken, ErrorKind, Event, JobError, Outcome, Progress};
use nvmod_core::Game;
use nvmod_core::games::is_new_vegas;
use nvmod_instance::{InstanceError, NvmodInstance, detect_storefront, game_of};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

const INIT: &str = "init.create";

/// What [`create`] needs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CreateRequest {
    /// Where the Instance goes.
    pub instance: PathBuf,
    /// The base copy of the game, which is only read.
    pub base: PathBuf,
}

/// The Instance that was made.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CreateOutput {
    /// The Instance folder.
    pub instance: PathBuf,
    /// The game that the Instance is for; absent in JSON for New Vegas.
    #[serde(skip_serializing_if = "is_new_vegas")]
    pub game: Game,
    /// The storefront the base copy came from.
    pub storefront: String,
    /// The base copy the Instance was made for.
    pub base: PathBuf,
}

/// Make an Instance at `request.instance` for the base copy at `request.base`.
///
/// # Errors
/// [`ErrorKind::Refused`] when the folders do not allow it, before anything was written; [`ErrorKind::Failed`] when
/// a step failed.
pub fn create(
    request: &CreateRequest,
    progress: &mut dyn Progress,
    cancel: &CancelToken,
) -> Result<Outcome<CreateOutput>, JobError> {
    let _scope = cancel.scope();
    if cancel.is_cancelled() {
        return Ok(Outcome::Cancelled);
    }
    progress.report(&Event::step("create-instance", "init.create.creating"));
    match NvmodInstance::create(&request.instance, &request.base) {
        Ok(instance) => Ok(Outcome::Done(CreateOutput {
            instance: instance.root.clone(),
            game: instance.config.game,
            storefront: instance.config.storefront.to_string(),
            base: instance.config.base.clone(),
        })),
        Err(InstanceError::Refused(why)) => Err(JobError::new(ErrorKind::Refused, INIT, why)),
        Err(why) => Err(JobError::new(ErrorKind::Failed, INIT, why.to_string())),
    }
}

/// What [`create`] would make, found without writing anything.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PlanOutput {
    /// Where the Instance would go.
    pub instance: PathBuf,
    /// The game that the Instance would be for; absent in JSON for New Vegas.
    #[serde(skip_serializing_if = "is_new_vegas")]
    pub game: Game,
    /// The storefront the base copy came from.
    pub storefront: String,
    /// The base copy the Instance would be made for.
    pub base: PathBuf,
}

/// Say what [`create`] would make for `request`, and write nothing.
///
/// The refusals are those of [`create`] that can be seen without writing: a base copy that is not a folder or is not
/// a Steam or GOG copy, and an Instance folder that exists. [`create`] checks all of them again, and that the
/// Instance does not lie inside the base copy.
///
/// # Errors
/// [`ErrorKind::Refused`] when the folders do not allow it.
pub fn plan(
    request: &CreateRequest,
    progress: &mut dyn Progress,
    cancel: &CancelToken,
) -> Result<Outcome<PlanOutput>, JobError> {
    let _scope = cancel.scope();
    if cancel.is_cancelled() {
        return Ok(Outcome::Cancelled);
    }
    progress.report(&Event::step("check-folders", "init.plan.checking"));
    let refused = |why: String| Err(JobError::new(ErrorKind::Refused, INIT, why));
    if !request.base.is_dir() {
        return refused(format!("{} is not a folder", request.base.display()));
    }
    let storefront = detect_storefront(&request.base);
    if let Some(reason) = storefront.refusal() {
        return refused(reason.to_owned());
    }
    if resolved(&request.instance).starts_with(resolved(&request.base)) {
        return refused(
            "the Instance would lie inside the base copy; choose another folder".to_owned(),
        );
    }
    if request.instance.exists() {
        return refused(format!(
            "{} already exists; nvmod does not overwrite it",
            request.instance.display()
        ));
    }
    Ok(Outcome::Done(PlanOutput {
        instance: request.instance.clone(),
        game: game_of(&request.base),
        storefront: storefront.to_string(),
        base: request.base.clone(),
    }))
}

/// `path` made absolute, with the part that exists followed through symbolic links, as [`create`] compares folders.
fn resolved(path: &Path) -> PathBuf {
    let absolute = std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf());
    let mut missing = Vec::new();
    let mut head = absolute.as_path();
    loop {
        if let Ok(real) = head.canonicalize() {
            let real = nvmod_core::plain_path(&real);
            return missing
                .iter()
                .rev()
                .fold(real, |so_far, name| so_far.join(name));
        }
        match (head.parent(), head.file_name()) {
            (Some(parent), Some(name)) => {
                missing.push(name.to_owned());
                head = parent;
            }
            _ => return absolute,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::NoProgress;
    use nvdata_testkit::TempDir;
    use nvmod_testkit::{BaseBuilder, snapshot};

    fn both(request: &CreateRequest) -> (Option<String>, Option<String>) {
        let why = |error: JobError| {
            assert_eq!(error.kind, ErrorKind::Refused);
            error.summary
        };
        let planned = plan(request, &mut NoProgress, &CancelToken::new());
        let made = create(request, &mut NoProgress, &CancelToken::new());
        (planned.err().map(why), made.err().map(why))
    }

    #[test]
    fn the_plan_refuses_what_create_refuses_in_the_same_words_and_writes_nothing() {
        let temp = TempDir::new("init-plan");
        let (steam, epic) = (temp.path().join("steam"), temp.path().join("epic"));
        BaseBuilder::steam().write(&steam);
        BaseBuilder::epic().write(&epic);
        let taken = temp.path().join("taken");
        std::fs::create_dir(&taken).unwrap();
        let before = snapshot(temp.path());
        for (base, instance) in [
            (temp.path().join("missing"), temp.path().join("a")),
            (epic, temp.path().join("b")),
            (steam.clone(), taken),
            (steam.clone(), steam.join("inside").join("fnv")),
        ] {
            let (planned, made) = both(&CreateRequest { instance, base });
            assert!(planned.is_some(), "the plan refuses");
            assert_eq!(planned, made);
        }
        assert_eq!(snapshot(temp.path()), before);
    }

    #[test]
    fn the_plan_of_a_good_request_names_the_storefront_and_makes_no_folder() {
        let temp = TempDir::new("init-plan-ok");
        let base = temp.path().join("base");
        BaseBuilder::gog().write(&base);
        let request = CreateRequest {
            instance: temp.path().join("fnv"),
            base,
        };
        let Ok(Outcome::Done(planned)) = plan(&request, &mut NoProgress, &CancelToken::new())
        else {
            panic!("no plan");
        };
        assert_eq!(planned.storefront, "GOG");
        assert_eq!(planned.game, Game::NewVegas);
        assert!(!request.instance.exists());
        let token = CancelToken::new();
        token.cancel();
        assert_eq!(
            plan(&request, &mut NoProgress, &token),
            Ok(Outcome::Cancelled)
        );
    }

    #[test]
    fn the_plan_and_the_instance_say_that_the_copy_is_of_fallout_3() {
        let temp = TempDir::new("init-fallout3");
        let base = temp.path().join("base");
        BaseBuilder::steam().of(Game::Fallout3).write(&base);
        let request = CreateRequest {
            instance: temp.path().join("f3"),
            base,
        };
        let token = CancelToken::new();
        let Ok(Outcome::Done(planned)) = plan(&request, &mut NoProgress, &token) else {
            panic!("no plan");
        };
        let Ok(Outcome::Done(made)) = create(&request, &mut NoProgress, &token) else {
            panic!("no Instance");
        };
        assert_eq!((planned.game, made.game), (Game::Fallout3, Game::Fallout3));
        let said = serde_json::to_value(&made).unwrap();
        assert_eq!(said["game"], "fallout3");
    }
}
