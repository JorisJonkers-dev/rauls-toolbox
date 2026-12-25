// SPDX-License-Identifier: GPL-3.0-only

//! The questions of an installer, asked one by one at a terminal. The questions are those of `nvmod_api::fomod::ask`,
//! and each answer goes into the request as if it was given with `--choose`: whatever comes after the questions cannot
//! tell the two apart. At the end the answers can be kept in a file for `--answers`.

use std::path::Path;
use std::sync::Arc;

use nvbase_jobs::{CancelToken, Failure, FailureKind, NoProgress, Outcome, ProgressSink};
use nvmod_api::JobError;
use nvmod_api::fomod::{self, NextRequest, Talk};
use nvmod_install::saved::keep_answers;
use raul_job::{Done, Job, JobSpec, Person, Plan};
use serde::de::DeserializeOwned;
use serde_json::Value;

use super::requests::{Answers, choice};
use crate::env::Env;
use crate::nvmod::carry;
use crate::on_instance::NamesInstance;

/// How a refusal begins when an installer asks something that nothing answers.
pub(super) const ASKS_FIRST: &str = "the installer of this Mod asks something first";

/// A job that installs, around the one with the two phases.
struct Asks<R> {
    job: Arc<dyn Job>,
    env: Env,
    /// The archive and the answers of a request, in the folder of its Instance.
    installer: fn(&Path, &R) -> Result<NextRequest, JobError>,
    /// Whether a request wants to be asked although it can be planned as it is.
    wants: fn(&R) -> bool,
}

/// `job`, which asks the person at a terminal what the installer of the Mod leaves open.
pub(super) fn asking<R>(
    env: &Env,
    job: Arc<dyn Job>,
    installer: fn(&Path, &R) -> Result<NextRequest, JobError>,
    wants: fn(&R) -> bool,
) -> Arc<dyn Job>
where
    R: NamesInstance + DeserializeOwned + 'static,
{
    Arc::new(Asks {
        job,
        env: env.clone(),
        installer,
        wants,
    })
}

/// The person as the installer of the mod manager talks to one.
struct Terminal<'a>(&'a mut dyn Person);

impl Talk for Terminal<'_> {
    fn say(&mut self, line: &str) {
        self.0.tell(line);
    }

    fn read(&mut self, prompt: &str) -> Option<String> {
        self.0.answer(prompt)
    }
}

impl<R: NamesInstance + DeserializeOwned> Asks<R> {
    /// The answers that a person gives, in the request. None when there is nothing to ask.
    fn answered(
        &self,
        request: &Value,
        refused: Option<&Failure>,
        person: &mut dyn Person,
        cancel: &CancelToken,
    ) -> Result<Outcome<Option<Value>, Failure>, Failure> {
        let asked: R = serde_json::from_value(request.clone())
            .map_err(|error| Failure::invalid(format!("the request does not fit: {error}")))?;
        let open = match refused {
            Some(why) => why.kind == FailureKind::Refused && why.summary.starts_with(ASKS_FIRST),
            None => (self.wants)(&asked),
        };
        if !open {
            return Ok(Outcome::Completed(None));
        }
        let instance = self.env.resolve_instance(asked.instance())?;
        let next = (self.installer)(&instance.folder, &asked)
            .map_err(|why| nvmod_api::uniform::failure_of(&why))?;
        person.tell("The installer of this Mod asks something. Type the numbers of your choice, or nothing for what is ticked.");
        let ended = carry(
            &mut NoProgress,
            cancel,
            |_, cancel| fomod::ask(&next, &mut Terminal(person), cancel),
            |asked| asked,
        );
        Ok(ended.map(|asked| {
            if asked.answered.is_empty() {
                return None;
            }
            offer(&asked.plan.answers, person);
            let mut request = request.clone();
            let mut chosen = match request.get("choose") {
                Some(Value::Array(given)) => given.clone(),
                _ => Vec::new(),
            };
            for (question, options) in &asked.answered {
                chosen.extend(choice(question, options).into_iter().map(Value::String));
            }
            request["choose"] = Value::Array(chosen);
            Some(request)
        }))
    }
}

/// Offers to keep the answers in a file, until one is written or the person wants none.
fn offer(answers: &Answers, person: &mut dyn Person) {
    let question =
        "Keep the answers in a file, for --answers? Type its name, or nothing for no file: ";
    while let Some(line) = person.answer(question) {
        let name = line.trim();
        if name.is_empty() {
            return;
        }
        match keep_answers(Path::new(name), answers) {
            Ok(()) => {
                person.tell(&format!("wrote the answers to {name}"));
                return;
            }
            Err(why) => person.tell(&format!("{name} cannot be written: {why}")),
        }
    }
}

impl<R: NamesInstance + DeserializeOwned + 'static> Job for Asks<R> {
    fn spec(&self) -> &JobSpec {
        self.job.spec()
    }

    fn plans(&self) -> bool {
        self.job.plans()
    }

    fn plan(
        &self,
        request: Value,
        progress: &mut dyn ProgressSink,
        cancel: &CancelToken,
    ) -> Outcome<Plan, Failure> {
        self.job.plan(request, progress, cancel)
    }

    fn preview(
        &self,
        request: Value,
        progress: &mut dyn ProgressSink,
        cancel: &CancelToken,
    ) -> Outcome<Plan, Failure> {
        self.job.preview(request, progress, cancel)
    }

    fn ask(
        &self,
        request: &Value,
        refused: Option<&Failure>,
        person: &mut dyn Person,
        cancel: &CancelToken,
    ) -> Outcome<Option<Value>, Failure> {
        self.answered(request, refused, person, cancel)
            .unwrap_or_else(Outcome::Failed)
    }

    fn apply(
        &self,
        plan: Plan,
        progress: &mut dyn ProgressSink,
        cancel: &CancelToken,
    ) -> Outcome<Done, Failure> {
        self.job.apply(plan, progress, cancel)
    }

    fn run(
        &self,
        request: Value,
        progress: &mut dyn ProgressSink,
        cancel: &CancelToken,
    ) -> Outcome<Done, Failure> {
        self.job.run(request, progress, cancel)
    }
}
