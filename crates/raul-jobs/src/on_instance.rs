// SPDX-License-Identifier: GPL-3.0-only

//! Jobs that change an Instance. The change runs under the lock of the Instance. A plan only reads and takes no lock, so
//! that a question of the window is never in the way of a command that starts meanwhile. It is refused while somebody else
//! holds the Instance, before anybody agrees to it; a preview, which nobody applies, is not, so that a running game does
//! not stop someone who looks.
//!
//! A plan without a lock may have read half of a change that another command was making. The apply notices it: it makes the
//! plan again under the lock, and refuses one that is not what the job would plan now. Before a change of the lists of a
//! Profile the `backup` module here makes a backup of them.

mod backup;
pub(crate) mod new;

use std::sync::Arc;

use nvbase_jobs::{CancelToken, Failure, Outcome, ProgressSink};
use raul_job::{ChangingEntry, Done, Job, JobSpec, Plan, Planned, SpecError, Verdict};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::env::{Env, KnownInstance};
use crate::seams::Held;

pub(crate) use new::{MakesInstance, is_there, on_new_instance};

/// The parameter that names the Instance.
const PARAM: &str = "instance";

/// A request with an optional parameter `instance`, the name of the Instance. Without it the current one is meant.
pub trait NamesInstance {
    /// The name.
    fn instance(&self) -> Option<&str>;
}

/// A job on an Instance, around the entry with the two phases.
struct OnInstance {
    env: Env,
    entry: Box<dyn Job>,
    of_json: fn(&Env, &mut Value) -> Result<KnownInstance, Failure>,
    beside: Beside,
}

/// Whether the command that holds the Instance now leaves this request alone, so that both can go on.
pub(crate) type Beside = fn(&KnownInstance, &Value) -> bool;

/// How a job finds the Instance that a request of type `R` is about.
struct Which<R> {
    /// In the request as JSON, where it also writes the name of the Instance.
    of_json: fn(&Env, &mut Value) -> Result<KnownInstance, Failure>,
    /// In the request itself.
    of: fn(&Env, &R) -> Result<KnownInstance, Failure>,
    beside: Beside,
}

/// Writes the name of the Instance that `request` means into it. The plan then says which Instance it is for, also when
/// another one is the current one by the time it is applied.
fn named(env: &Env, request: &mut Value) -> Result<KnownInstance, Failure> {
    let instance = env.resolve_instance(request.get(PARAM).and_then(Value::as_str))?;
    if let Value::Object(fields) = request {
        fields.insert(PARAM.to_owned(), Value::String(instance.name.clone()));
    }
    Ok(instance.clone())
}

impl OnInstance {
    /// `request` with the name of its Instance, and that Instance.
    fn named(&self, mut request: Value) -> Result<(Value, KnownInstance), Failure> {
        let instance = (self.of_json)(&self.env, &mut request)?;
        Ok((request, instance))
    }

    /// The same, with the lock of that Instance.
    fn lock(&self, request: Value) -> Result<(Value, Box<dyn Held>), Failure> {
        let (request, instance) = self.named(request)?;
        if (self.beside)(&instance, &request) {
            return Ok((request, Box::new(())));
        }
        let held = self
            .env
            .lock(&instance.folder, &self.entry.spec().command())?;
        Ok((request, held))
    }

    /// The Instance of a request that [`OnInstance::lock`] has named it in.
    fn instance(&self, request: &Value) -> Result<KnownInstance, Failure> {
        self.named(request.clone()).map(|(_, instance)| instance)
    }

    /// The plan: that of the job, and the backup that comes before it. It changes nothing.
    fn planned(
        &self,
        request: Value,
        progress: &mut dyn ProgressSink,
        cancel: &CancelToken,
    ) -> Outcome<Plan, Failure> {
        match self.entry.plan(request, progress, cancel) {
            Outcome::Completed(plan) => Outcome::from_result(
                self.instance(&plan.request)
                    .and_then(|instance| backup::said(&self.env, self.spec(), &instance, plan)),
            ),
            other => other,
        }
    }

    /// Makes the backup that a plan says comes first, and then lets the job change what `plan` says.
    fn change(
        &self,
        plan: Plan,
        first: Option<nvmod_api::backup::automatic::Automatic>,
        progress: &mut dyn ProgressSink,
        cancel: &CancelToken,
    ) -> Outcome<Done, Failure> {
        let Some(first) = first else {
            return self.entry.apply(plan, progress, cancel);
        };
        if cancel.is_cancelled() {
            return Outcome::Cancelled;
        }
        match backup::make(first) {
            Ok(made) => backup::ended(self.entry.apply(plan, progress, cancel), &made),
            Err(failure) => Outcome::Failed(failure),
        }
    }
}

impl Job for OnInstance {
    fn spec(&self) -> &JobSpec {
        self.entry.spec()
    }

    fn plans(&self) -> bool {
        true
    }

    fn plan(
        &self,
        request: Value,
        progress: &mut dyn ProgressSink,
        cancel: &CancelToken,
    ) -> Outcome<Plan, Failure> {
        let (request, instance) = match self.named(request) {
            Ok(named) => named,
            Err(failure) => return Outcome::Failed(failure),
        };
        let is_beside = (self.beside)(&instance, &request);
        let is_free = || {
            if is_beside {
                Ok(())
            } else {
                self.env.is_free(&instance.folder)
            }
        };
        if let Err(in_use) = is_free() {
            return Outcome::Failed(in_use);
        }
        match (self.planned(request, progress, cancel), is_free()) {
            (Outcome::Cancelled, _) => Outcome::Cancelled,
            // Somebody began meanwhile, so what was read may be half of a change, and so may be a reason to refuse.
            (_, Err(in_use)) => Outcome::Failed(in_use),
            (ended, Ok(())) => ended,
        }
    }

    /// Reads whoever holds the Instance, so a running game is no reason to refuse it.
    fn preview(
        &self,
        request: Value,
        progress: &mut dyn ProgressSink,
        cancel: &CancelToken,
    ) -> Outcome<Plan, Failure> {
        match self.named(request) {
            Ok((request, _)) => self.planned(request, progress, cancel),
            Err(failure) => Outcome::Failed(failure),
        }
    }

    fn apply(
        &self,
        plan: Plan,
        progress: &mut dyn ProgressSink,
        cancel: &CancelToken,
    ) -> Outcome<Done, Failure> {
        if plan.job != self.spec().name || !plan.is_intact() {
            // The entry refuses these with its own words, before it does anything.
            return self.entry.apply(plan, progress, cancel);
        }
        let (request, _held) = match self.lock(plan.request.clone()) {
            Ok(locked) => locked,
            Err(failure) => return Outcome::Failed(failure),
        };
        // Whether a backup is due differs with the time, so the plan is compared without it.
        let (plan, first) = match self.instance(&plan.request) {
            Ok(instance) => backup::split(&instance, plan),
            Err(failure) => return Outcome::Failed(failure),
        };
        match self.entry.plan(request, progress, cancel) {
            Outcome::Completed(now) if now == plan => self.change(now, first, progress, cancel),
            Outcome::Completed(_) => Outcome::Failed(Failure::refused(
                "the plan is out of date: something changed since it was made. Nothing was done; make the plan again",
            )),
            Outcome::Cancelled => Outcome::Cancelled,
            Outcome::Failed(failure) => Outcome::Failed(failure),
        }
    }

    fn run(
        &self,
        request: Value,
        progress: &mut dyn ProgressSink,
        cancel: &CancelToken,
    ) -> Outcome<Done, Failure> {
        let (request, _held) = match self.lock(request) {
            Ok(locked) => locked,
            Err(failure) => return Outcome::Failed(failure),
        };
        let plan = match self.planned(request, progress, cancel) {
            Outcome::Completed(plan) => plan,
            Outcome::Cancelled => return Outcome::Cancelled,
            Outcome::Failed(failure) => return Outcome::Failed(failure),
        };
        let (plan, first) = match self.instance(&plan.request) {
            Ok(instance) => backup::split(&instance, plan),
            Err(failure) => return Outcome::Failed(failure),
        };
        self.change(plan, first, progress, cancel)
    }
}

/// A job that changes an Instance. `plan` and `apply` are the two phases of [`ChangingEntry`], and get the Instance as
/// well. `apply` runs under the lock of the Instance, which `env` takes. `plan` changes nothing and runs without it, but
/// for a run without a pause between the two, which holds it once for both.
///
/// Before `apply`, `plan` runs again under the lock, and the plan is refused when the answer is another one. So the
/// lines and the data of a plan say everything it depends on, such as the order it found, and nothing that differs by
/// itself, such as the time.
///
/// # Errors
///
/// Fails when the spec has no parameter `instance`, or does not say that the job changes something.
pub fn on_instance<R, P, O>(
    env: &Env,
    spec: JobSpec,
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
    R: NamesInstance + DeserializeOwned + 'static,
    P: Serialize + DeserializeOwned + 'static,
    O: Serialize + 'static,
{
    on_instance_beside(env, spec, |_, _| false, plan, apply, text, verdict)
}

/// [`on_instance`] for a job that a certain long command does not keep waiting: while `beside` says that this command
/// holds the Instance, the job runs without the lock.
pub(crate) fn on_instance_beside<R, P, O>(
    env: &Env,
    spec: JobSpec,
    beside: Beside,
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
    R: NamesInstance + DeserializeOwned + 'static,
    P: Serialize + DeserializeOwned + 'static,
    O: Serialize + 'static,
{
    let which = Which {
        of_json: named,
        of: |env, request: &R| env.resolve_instance(request.instance()).cloned(),
        beside,
    };
    job(env, spec, &which, plan, apply, text, verdict)
}

/// A job on the Instance that `which` finds.
fn job<R, P, O>(
    env: &Env,
    spec: JobSpec,
    which: &Which<R>,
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
    R: DeserializeOwned + 'static,
    P: Serialize + DeserializeOwned + 'static,
    O: Serialize + 'static,
{
    let &Which {
        of_json,
        of,
        beside,
    } = which;
    let problem = |text: &str| SpecError(format!("{}: {text}", spec.name));
    if spec.param(PARAM).is_none() {
        return Err(problem("a job on an Instance has a parameter `instance`"));
    }
    if !spec.changes {
        return Err(problem("a job with a plan changes something"));
    }
    let (for_plan, for_apply) = (env.clone(), env.clone());
    let entry = ChangingEntry::new(
        spec,
        move |request: &R, progress, cancel| match of(&for_plan, request) {
            Ok(instance) => plan(&instance, request, progress, cancel),
            Err(failure) => Outcome::Failed(failure),
        },
        move |request: R, data: P, progress, cancel| {
            let instance = match of(&for_apply, &request) {
                Ok(instance) => instance,
                Err(failure) => return Outcome::Failed(failure),
            };
            apply(&instance, request, data, progress, cancel)
        },
        text,
        verdict,
    );
    Ok(Arc::new(OnInstance {
        env: env.clone(),
        entry: Box::new(entry),
        of_json,
        beside,
    }))
}

/// A job that works on an Instance or without one, as its request says.
struct OrPlain {
    on_instance: Arc<dyn Job>,
    plain: Box<dyn Job>,
    is_plain: fn(&Value) -> bool,
}

impl OrPlain {
    fn of(&self, request: &Value) -> &dyn Job {
        if (self.is_plain)(request) {
            self.plain.as_ref()
        } else {
            self.on_instance.as_ref()
        }
    }
}

impl Job for OrPlain {
    fn spec(&self) -> &JobSpec {
        self.on_instance.spec()
    }

    fn plans(&self) -> bool {
        true
    }

    fn plan(
        &self,
        request: Value,
        progress: &mut dyn ProgressSink,
        cancel: &CancelToken,
    ) -> Outcome<Plan, Failure> {
        self.of(&request).plan(request, progress, cancel)
    }

    fn preview(
        &self,
        request: Value,
        progress: &mut dyn ProgressSink,
        cancel: &CancelToken,
    ) -> Outcome<Plan, Failure> {
        self.of(&request).preview(request, progress, cancel)
    }

    fn apply(
        &self,
        plan: Plan,
        progress: &mut dyn ProgressSink,
        cancel: &CancelToken,
    ) -> Outcome<Done, Failure> {
        self.of(&plan.request).apply(plan, progress, cancel)
    }

    fn run(
        &self,
        request: Value,
        progress: &mut dyn ProgressSink,
        cancel: &CancelToken,
    ) -> Outcome<Done, Failure> {
        self.of(&request).run(request, progress, cancel)
    }
}

/// Two entries of one command as one job: `on_instance` holds the lock of its Instance, and `plain` works on folders
/// that no Instance knows. `is_plain` tells which of them a request is for. Both have the same spec.
pub(crate) fn or_plain(
    on_instance: Arc<dyn Job>,
    plain: impl Job + 'static,
    is_plain: fn(&Value) -> bool,
) -> Arc<dyn Job> {
    Arc::new(OrPlain {
        on_instance,
        plain: Box::new(plain),
        is_plain,
    })
}

#[cfg(test)]
pub(crate) mod tests {
    use std::path::{Path, PathBuf};
    use std::sync::Mutex;

    use nvbase_jobs::NoProgress;
    use raul_core::instance_lock::stop::Holding;
    use schemars::JsonSchema;
    use serde::Deserialize;
    use serde_json::json;

    use super::*;
    use crate::instance::tests::held_by;
    use crate::seams::InstanceLocks;

    const IN_USE: &str = "the Instance is in use by another job (process 0); wait for it to end";

    /// Made-up Instances in memory: the lines that each folder holds, and what happened to its lock.
    #[derive(Debug, Default)]
    pub struct World {
        lines: Mutex<Vec<(PathBuf, String)>>,
        held: Mutex<Vec<PathBuf>>,
        taken: Mutex<Vec<String>>,
        /// For each plan that was made, whether the lock was held.
        planned: Mutex<Vec<bool>>,
    }

    #[derive(Debug)]
    struct Locks(Arc<World>);

    struct Guard(Arc<World>, PathBuf);

    impl Drop for Guard {
        fn drop(&mut self) {
            self.0.held.lock().unwrap().retain(|held| *held != self.1);
        }
    }

    impl InstanceLocks for Locks {
        fn holding(&self, folder: &Path) -> Result<Option<Holding>, Failure> {
            let held = self.0.is_held(folder);
            Ok(held.then(|| held_by(0, "test")))
        }

        fn lock(&self, folder: &Path, command: &str) -> Result<Box<dyn Held>, Failure> {
            let mut held = self.0.held.lock().unwrap();
            if held.iter().any(|other| other == folder) {
                return Err(Failure::refused("in use"));
            }
            held.push(folder.to_owned());
            self.0
                .taken
                .lock()
                .unwrap()
                .push(format!("{} {command}", folder.display()));
            Ok(Box::new(Guard(Arc::clone(&self.0), folder.to_owned())))
        }
    }

    #[derive(Debug, Default, Serialize, Deserialize, JsonSchema)]
    #[serde(default, deny_unknown_fields)]
    struct Add {
        /// The Instance.
        instance: Option<String>,
        /// The line to add.
        line: String,
    }

    impl NamesInstance for Add {
        fn instance(&self) -> Option<&str> {
            self.instance.as_deref()
        }
    }

    #[derive(Debug, Serialize, JsonSchema)]
    struct Count {
        /// How many lines there are now.
        lines: usize,
    }

    impl World {
        fn of(&self, folder: &Path) -> usize {
            let lines = self.lines.lock().unwrap();
            lines.iter().filter(|(of, _)| of == folder).count()
        }

        fn is_held(&self, folder: &Path) -> bool {
            self.held.lock().unwrap().iter().any(|held| held == folder)
        }
    }

    pub fn env(world: &Arc<World>, current: &str) -> Env {
        Env {
            instances: ["one", "two"]
                .map(|name| KnownInstance {
                    name: name.to_owned(),
                    folder: PathBuf::from(name),
                })
                .to_vec(),
            current_instance: Some(current.to_owned()),
            locks: Some(Arc::new(Locks(Arc::clone(world)))),
            ..Env::default()
        }
    }

    fn spec() -> JobSpec {
        JobSpec::of::<Add, Count>(&["lines", "add"], "Adds.", "Adds a line.", "page")
            .changes(true)
            .finish()
            .unwrap()
    }

    /// `lines add`: a made-up job that adds a line to an Instance of `world`.
    pub fn add(env: &Env, world: &Arc<World>) -> Arc<dyn Job> {
        let (planning, applying) = (Arc::clone(world), Arc::clone(world));
        on_instance(
            env,
            spec(),
            move |instance, request: &Add, _progress, _cancel| {
                let held = planning.is_held(&instance.folder);
                planning.planned.lock().unwrap().push(held);
                if request.line == "meanwhile" {
                    // Another command begins while this one reads.
                    let mut held = planning.held.lock().unwrap();
                    held.push(instance.folder.clone());
                }
                Outcome::Completed(Planned {
                    changes: vec![format!("add {} to {}", request.line, instance.name)],
                    data: planning.of(&instance.folder),
                })
            },
            move |instance, request: Add, found: usize, _progress, _cancel| {
                assert!(applying.is_held(&instance.folder), "applied under the lock");
                assert_ne!(request.line, "panic", "made up");
                let mut lines = applying.lines.lock().unwrap();
                lines.push((instance.folder.clone(), request.line));
                Outcome::Completed(Count { lines: found + 1 })
            },
            |count| format!("{} lines", count.lines),
            |_| Verdict::Clean,
        )
        .unwrap()
    }

    fn plan(job: &dyn Job, request: Value) -> Plan {
        match job.plan(request, &mut NoProgress, &CancelToken::new()) {
            Outcome::Completed(plan) => plan,
            other => panic!("no plan: {other:?}"),
        }
    }

    fn apply(job: &dyn Job, plan: Plan) -> Outcome<Done, Failure> {
        job.apply(plan, &mut NoProgress, &CancelToken::new())
    }

    fn refused(outcome: Outcome<Done, Failure>) -> String {
        match outcome {
            Outcome::Failed(failure) => failure.summary,
            other => panic!("not refused: {other:?}"),
        }
    }

    #[test]
    fn a_plan_takes_no_lock_and_its_apply_makes_it_again_under_the_lock() {
        let world = Arc::new(World::default());
        let job = add(&env(&world, "one"), &world);
        let made = plan(job.as_ref(), json!({"line": "a"}));
        assert_eq!(made.changes, ["add a to one"]);
        assert!(!world.is_held(Path::new("one")));
        assert_eq!(world.of(Path::new("one")), 0);
        let Outcome::Completed(done) = apply(job.as_ref(), made) else {
            panic!("not applied");
        };
        assert_eq!(done.text, "1 lines");
        assert_eq!(world.of(Path::new("one")), 1);
        assert!(!world.is_held(Path::new("one")));
        assert_eq!(*world.taken.lock().unwrap(), ["one lines add"]);
        assert_eq!(*world.planned.lock().unwrap(), [false, true]);
    }

    #[test]
    fn a_plan_that_somebody_began_to_change_the_instance_under_is_refused() {
        let world = Arc::new(World::default());
        let job = add(&env(&world, "one"), &world);
        let request = json!({"line": "meanwhile"});
        let ended = job.plan(request.clone(), &mut NoProgress, &CancelToken::new());
        assert_eq!(ended, Outcome::Failed(Failure::refused(IN_USE)));
        // Who only looks sees it, and is refused nothing.
        let seen = job.preview(request, &mut NoProgress, &CancelToken::new());
        assert!(matches!(seen, Outcome::Completed(_)), "{seen:?}");
    }

    #[test]
    fn a_run_holds_the_lock_once_for_both_phases() {
        let world = Arc::new(World::default());
        let job = add(&env(&world, "one"), &world);
        let request = json!({"line": "a", "instance": "two"});
        let ran = job.run(request, &mut NoProgress, &CancelToken::new());
        assert!(matches!(ran, Outcome::Completed(_)), "{ran:?}");
        assert_eq!(world.of(Path::new("two")), 1);
        assert_eq!(*world.taken.lock().unwrap(), ["two lines add"]);
        assert_eq!(*world.planned.lock().unwrap(), [true]);
    }

    #[test]
    fn a_plan_is_refused_when_the_instance_changed_since() {
        let world = Arc::new(World::default());
        let job = add(&env(&world, "one"), &world);
        let old = plan(job.as_ref(), json!({"line": "a"}));
        let newer = plan(job.as_ref(), json!({"line": "b"}));
        assert!(matches!(apply(job.as_ref(), newer), Outcome::Completed(_)));
        let why = refused(apply(job.as_ref(), old));
        assert!(why.contains("the plan is out of date"), "{why}");
        assert_eq!(world.of(Path::new("one")), 1, "nothing was done");
        assert!(!world.is_held(Path::new("one")));
    }

    #[test]
    fn a_plan_stays_with_its_instance_when_another_one_becomes_the_current_one() {
        let world = Arc::new(World::default());
        let made = plan(
            add(&env(&world, "one"), &world).as_ref(),
            json!({"line": "a"}),
        );
        assert_eq!(made.request["instance"], "one");
        let later = add(&env(&world, "two"), &world);
        assert!(matches!(apply(later.as_ref(), made), Outcome::Completed(_)));
        assert_eq!(world.of(Path::new("one")), 1);
        assert_eq!(world.of(Path::new("two")), 0);
    }

    #[test]
    fn a_plan_that_was_edited_or_is_for_another_job_is_refused_before_the_lock() {
        let world = Arc::new(World::default());
        let job = add(&env(&world, "one"), &world);
        let made = plan(job.as_ref(), json!({"line": "a"}));
        let mut edited = made.clone();
        edited.request["line"] = json!("b");
        assert!(refused(apply(job.as_ref(), edited)).contains("changed after it was made"));
        let other = Plan::new("x", made.request, made.changes, made.data);
        assert!(refused(apply(job.as_ref(), other)).contains("the plan is for `x`"));
        assert!(world.taken.lock().unwrap().is_empty());
    }

    #[test]
    fn an_instance_in_use_an_unknown_one_and_a_program_without_locks_are_refusals() {
        let world = Arc::new(World::default());
        let known = env(&world, "one");
        let job = add(&known, &world);
        let run = |job: &dyn Job, request| {
            refused(job.run(request, &mut NoProgress, &CancelToken::new()))
        };
        let held = known.lock(Path::new("one"), "play").unwrap();
        assert_eq!(run(job.as_ref(), json!({"line": "a"})), "in use");
        drop(held);
        let why = run(job.as_ref(), json!({"line": "a", "instance": "x"}));
        assert!(why.contains("no Instance is called `x`"), "{why}");
        let without = Env {
            locks: None,
            ..known
        };
        let why = run(add(&without, &world).as_ref(), json!({"line": "a"}));
        assert!(why.contains("cannot lock an Instance"), "{why}");
        assert_eq!(world.of(Path::new("one")), 0);
    }

    /// `mods.lifecycle.running_game_refuses_change`.
    #[test]
    fn a_running_game_refuses_a_change_but_not_a_preview() {
        let world = Arc::new(World::default());
        let known = env(&world, "one");
        let job = add(&known, &world);
        let game = known.lock(Path::new("one"), "play").unwrap();
        let request = json!({"line": "look"});
        let see = |phase| {
            let (progress, cancel) = (&mut NoProgress, CancelToken::new());
            raul_job::run_phase(job.as_ref(), phase, request.clone(), progress, &cancel)
        };
        let Outcome::Completed(seen) = see(raul_job::Phase::Plan) else {
            panic!("no preview");
        };
        assert_eq!(seen.value["changes"], json!(["add look to one"]));
        assert_eq!(refused(see(raul_job::Phase::Run)), "in use");
        assert_eq!(
            job.plan(request.clone(), &mut NoProgress, &CancelToken::new()),
            Outcome::Failed(Failure::refused(IN_USE)),
            "a plan that is meant to be applied is refused before anybody agrees to it"
        );
        let shown: Plan = serde_json::from_value(seen.value).unwrap();
        assert_eq!(refused(apply(job.as_ref(), shown.clone())), "in use");
        drop(game);
        assert!(matches!(apply(job.as_ref(), shown), Outcome::Completed(_)));
    }

    #[test]
    fn a_panic_lets_the_lock_go() {
        let world = Arc::new(World::default());
        let job = add(&env(&world, "one"), &world);
        let ran = raul_job::run_guarded(
            job.as_ref(),
            json!({"line": "panic"}),
            &mut NoProgress,
            &CancelToken::new(),
        );
        assert!(matches!(ran, Outcome::Failed(_)));
        assert!(!world.is_held(Path::new("one")));
    }

    #[test]
    fn a_spec_without_an_instance_or_without_a_change_is_refused() {
        let make = |spec| {
            on_instance(
                &Env::default(),
                spec,
                |_, _: &Add, _, _| Outcome::<Planned<u8>, Failure>::Cancelled,
                |_, _, _, _, _| Outcome::<Count, Failure>::Cancelled,
                |_| String::new(),
                |_| Verdict::Clean,
            )
            .err()
            .unwrap()
            .0
        };
        let mut without = spec();
        without.params.retain(|param| param.name != "instance");
        assert!(make(without).contains("a parameter `instance`"));
        let mut reads = spec();
        reads.changes = false;
        assert!(make(reads).contains("changes something"));
    }
}
