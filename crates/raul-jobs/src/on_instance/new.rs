// SPDX-License-Identifier: GPL-3.0-only

//! Jobs that make an Instance. Such a request names one that the settings know and that is not made yet, or a new one with
//! the folder where it goes. The new one goes into the settings right before the job makes it, so that no Instance is ever
//! there that the settings do not know, and out of them again when the job leaves nothing behind. A plan has a line for
//! it, and what the settings refuse is refused there.

use std::path::Path;
use std::sync::Arc;

use nvbase_jobs::{CancelToken, Event, Failure, Outcome, ProgressSink};
use raul_core::setup::start;
use raul_core::space::storage_of;
use raul_job::{Job, JobSpec, Planned, SpecError, Verdict};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

use super::{NamesInstance, PARAM, Which, job};
use crate::config_file::{NewInstance, whole};
use crate::env::{Env, KnownInstance};
use crate::game::{NAME, offered};

/// The parameter that says where a new Instance goes.
const FOLDER: &str = "folder";

/// A request for an Instance that is not made yet.
pub(crate) trait MakesInstance: NamesInstance {
    /// The folder of a new Instance. Without it, the settings know the Instance.
    fn folder(&self) -> Option<&Path>;

    /// The copy of the game that the Instance is for.
    fn game(&self) -> Option<&Path>;

    /// Whether this begins an Instance, and does not go on with one.
    fn begins(&self) -> bool {
        true
    }
}

/// The Instance that `request` is about, which is not in the settings when the request has a folder for it.
fn meant<R: MakesInstance>(env: &Env, request: &R) -> Result<KnownInstance, Failure> {
    match (request.instance(), request.folder()) {
        (name, None) => env.resolve_instance(name).cloned().map_err(|failure| {
            let is_new = name.is_some() || env.instances.is_empty();
            if is_new && env.settings_problem.is_none() && request.begins() {
                with_the_way(env, request, failure)
            } else {
                failure
            }
        }),
        (None, Some(_)) => Err(Failure::invalid(
            "--folder is for a new Instance, which needs a name; add --instance <name>",
        )),
        (Some(name), Some(folder)) => Ok(KnownInstance {
            name: name.to_owned(),
            folder: whole(folder)?,
        }),
    }
}

/// `failure`, which says that the settings do not know the Instance, with how to make a new one: in the folder that
/// `raul game space` offers for the same copy of the game.
fn with_the_way<R: MakesInstance>(env: &Env, request: &R, mut failure: Failure) -> Failure {
    let game = request.game();
    let offer = game.map(|game| offered(env, request.instance(), game, storage_of));
    let (name, folder) = match offer {
        Some(Ok(offer)) => (offer.name, offer.folder.display().to_string()),
        _ => (
            request.instance().unwrap_or(NAME).to_owned(),
            "<folder>".to_owned(),
        ),
    };
    failure.summary = format!(
        "{}. A new one needs a name and a folder, such as --instance \"{name}\" --folder \"{folder}\"",
        failure.summary
    );
    failure
}

/// [`meant`] for a request in JSON, which gets the name and the whole folder, so that a plan says both.
fn named<R: MakesInstance + DeserializeOwned>(
    env: &Env,
    request: &mut Value,
) -> Result<KnownInstance, Failure> {
    let Ok(read) = serde_json::from_value::<R>(request.clone()) else {
        // The job says what is wrong with it.
        return super::named(env, request);
    };
    let instance = meant(env, &read)?;
    if let Value::Object(fields) = request {
        fields.insert(PARAM.to_owned(), Value::String(instance.name.clone()));
        if read.folder().is_some()
            && let Ok(folder) = serde_json::to_value(&instance.folder)
        {
            fields.insert(FOLDER.to_owned(), folder);
        }
    }
    Ok(instance)
}

/// What the settings get for `request`. None when they know the Instance.
fn listing<R: MakesInstance>(
    env: &Env,
    instance: &KnownInstance,
    request: &R,
) -> Result<Option<NewInstance>, Failure> {
    request
        .folder()
        .map(|_| NewInstance::plan(env, &instance.name, &instance.folder))
        .transpose()
}

/// Takes the Instance out of the settings again, after a job that left nothing of it. When that cannot be done, the player
/// hears it: a start of the job with only the name still works then.
fn taken_back<O>(
    listed: &NewInstance,
    instance: &KnownInstance,
    outcome: Outcome<O, Failure>,
    progress: &mut dyn ProgressSink,
) -> Outcome<O, Failure> {
    let Err(why) = listed.undo() else {
        return outcome;
    };
    let still = format!(
        "the settings still name the Instance `{}`, which is not made: {}",
        instance.name, why.summary
    );
    match outcome {
        Outcome::Failed(mut failure) => {
            failure.summary = format!("{}\n{still}", failure.summary);
            Outcome::Failed(failure)
        }
        other => {
            progress.report(&Event::new(still, 0, 0));
            other
        }
    }
}

/// [`super::on_instance`] for a job that makes the Instance. `stays` says after a run that did not complete whether it
/// left an Instance that is to be kept: then it stays in the settings.
pub(crate) fn on_new_instance<R, P, O>(
    env: &Env,
    spec: JobSpec,
    stays: fn(&Env, &KnownInstance) -> bool,
    plan: impl Fn(
        &KnownInstance,
        &R,
        &mut dyn ProgressSink,
        &CancelToken,
    ) -> Outcome<Planned<P>, Failure>
    + Send
    + Sync
    + 'static,
    apply: impl Fn(&KnownInstance, R, P, &mut dyn ProgressSink, &CancelToken) -> Outcome<O, Failure>
    + Send
    + Sync
    + 'static,
    text: fn(&O) -> String,
    verdict: fn(&O) -> Verdict,
) -> Result<Arc<dyn Job>, SpecError>
where
    R: MakesInstance + DeserializeOwned + 'static,
    P: Serialize + DeserializeOwned + 'static,
    O: Serialize + 'static,
{
    let (planning, applying) = (env.clone(), env.clone());
    job(
        env,
        spec,
        &Which {
            of_json: named::<R>,
            of: meant::<R>,
            beside: |_, _| false,
        },
        move |instance, request: &R, progress, cancel| {
            let listed = match listing(&planning, instance, request) {
                Ok(listed) => listed,
                Err(failure) => return Outcome::Failed(failure),
            };
            plan(instance, request, progress, cancel).map(|mut planned| {
                let line = listed.as_ref().and_then(NewInstance::line);
                planned.changes.splice(0..0, line.map(str::to_owned));
                planned
            })
        },
        move |instance, request: R, data, progress, cancel| {
            let listed = match listing(&applying, instance, &request) {
                Ok(listed) => listed,
                Err(failure) => return Outcome::Failed(failure),
            };
            if cancel.is_cancelled() {
                return Outcome::Cancelled;
            }
            if let Some(Err(failure)) = listed.as_ref().map(NewInstance::write) {
                return Outcome::Failed(failure);
            }
            let outcome = apply(instance, request, data, progress, cancel);
            match (&outcome, listed) {
                (Outcome::Completed(_), _) | (_, None) => outcome,
                (_, Some(_)) if stays(&applying, instance) => outcome,
                (_, Some(listed)) => taken_back(&listed, instance, outcome, progress),
            }
        },
        text,
        verdict,
    )
}

/// `stays` of a job that makes the Instance in one step, and removes it itself when that fails: what is there then is of
/// another program.
pub(crate) fn is_there(_: &Env, instance: &KnownInstance) -> bool {
    start::is_made(&instance.folder)
}

#[cfg(test)]
pub(crate) mod tests;
