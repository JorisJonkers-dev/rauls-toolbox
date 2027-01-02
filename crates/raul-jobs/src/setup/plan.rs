// SPDX-License-Identifier: GPL-3.0-only

//! What `raul setup` would do. It only reads, and every refusal that can be known now comes now: the run may take hours.

use std::fmt::Write;
use std::path::{Path, PathBuf};

use nvbase_jobs::{CancelToken, Event, Failure, Outcome, ProgressSink};
use nvmod_api::import_mo2::{self, ImportRequest, PlanOutput};
use nvmod_api::init::{self, CreateRequest};
use nvmod_api::install::{self, RollbackRequest};
use nvmod_api::uniform::failure_of;
use nvmod_instance::game_of;
use raul_core::setup::trial::{self, Before, Stopped, Tried};
use raul_core::setup::{self, Request, Step, start};
use raul_core::sort_rules;
use raul_drivers::ttw::package::inspect;
use raul_drivers::ttw::{Checked, MOD_NAME};
use raul_job::Planned;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use ttwright_api::{GameKind, missing_game_files};

use super::{Asked, command};
use crate::env::KnownInstance;
use crate::instance::{ImportMo2Request, contradicts, import_lines, init_line, json};
use crate::nvmod::carry;
use crate::packages::install::asked;
use crate::sort::source::{Source, fail};
use crate::ttw::install::{self as ttw, looked};
use crate::ttw::verify::{Place, unfinished};

/// What a plan of a setup keeps: everything that it was made from. When one of these is another by the time of the yes,
/// the plan is out of date.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub(super) struct SetupPlan {
    /// The setup to run, or to go on with. Its masterlist is empty when it is the one that Raul pins. None when the
    /// Instance is removed.
    pub request: Option<Request>,
    /// The Profile that the steps work on. Empty when the Instance is removed.
    pub profile: String,
    /// The steps that are done.
    pub finished: Vec<String>,
    /// The size of the package of Tale of Two Wastelands, when its step is still to come.
    package_bytes: Option<u64>,
    /// The Mods that are still to come: the size of each archive, and what its install would do.
    mods: Vec<(Option<u64>, Value)>,
    /// What an import brings over.
    import: Value,
}

/// Why there is no plan.
enum Stop {
    Cancelled,
    Failed(Failure),
}

impl From<Failure> for Stop {
    fn from(failure: Failure) -> Self {
        Self::Failed(failure)
    }
}

fn refused(why: impl Into<String>) -> Stop {
    Stop::Failed(Failure::refused(why))
}

fn completed<T>(outcome: Outcome<T, Failure>) -> Result<T, Stop> {
    match outcome {
        Outcome::Completed(done) => Ok(done),
        Outcome::Cancelled => Err(Stop::Cancelled),
        Outcome::Failed(failure) => Err(Stop::Failed(failure)),
    }
}

/// The plan of what `asked` says.
pub(super) fn plan(
    source: &Source,
    instance: &KnownInstance,
    asked: Asked,
    progress: &mut dyn ProgressSink,
    cancel: &CancelToken,
) -> Outcome<Planned<SetupPlan>, Failure> {
    let planned = match asked {
        Asked::New(request) => new(source, instance, &request, progress, cancel),
        Asked::Resume => resumed(source, instance, progress, cancel),
        Asked::Restart => removal(instance).map_err(Stop::Failed),
    };
    match planned {
        Ok(planned) => Outcome::Completed(planned),
        Err(Stop::Cancelled) => Outcome::Cancelled,
        Err(Stop::Failed(failure)) => Outcome::Failed(failure),
    }
}

fn removal(instance: &KnownInstance) -> Result<Planned<SetupPlan>, Failure> {
    let journal = start::removable(&instance.folder).map_err(Failure::refused)?;
    let finished = journal.finished().to_vec();
    Ok(Planned {
        changes: vec![format!(
            "remove the Instance `{}` in {} and everything in it: {} of the {} of its setup {} done",
            instance.name,
            instance.folder.display(),
            finished.len(),
            crate::instance::plural(journal.list().len(), "step"),
            if finished.len() == 1 { "was" } else { "were" }
        )],
        data: SetupPlan {
            request: None,
            profile: String::new(),
            finished,
            package_bytes: None,
            mods: Vec::new(),
            import: Value::Null,
        },
    })
}

fn new(
    source: &Source,
    instance: &KnownInstance,
    request: &Request,
    progress: &mut dyn ProgressSink,
    cancel: &CancelToken,
) -> Result<Planned<SetupPlan>, Stop> {
    progress.report(&Event::new("checking the copy of the game", 0, 0));
    start::fresh(request).map_err(refused)?;
    let (lines, before, import) = if let Some(mo2) = &request.import_mo2 {
        let wanted = ImportRequest {
            mo2: mo2.clone(),
            instance: request.instance.clone(),
            base: request.base.clone(),
            profile: request.profile.clone(),
            copy_only: request.copy,
        };
        let found = carry(
            progress,
            cancel,
            |progress, cancel| import_mo2::plan(&wanted, progress, cancel),
            |found| found,
        );
        let (folders, found) = match completed(found)? {
            PlanOutput::Ready { folders, plan } => (folders, plan),
            PlanOutput::Disagreements(found) => return Err(failure_of(&contradicts(&found)).into()),
        };
        let shown = ImportMo2Request {
            instance: None,
            folder: None,
            mo2: wanted.mo2,
            game: wanted.base,
            profile: wanted.profile,
            copy: wanted.copy_only,
        };
        (
            import_lines(instance, &shown, &folders, &found),
            Before::of_import(&found),
            json(&(folders, found)),
        )
    } else {
        let wanted = CreateRequest {
            instance: request.instance.clone(),
            base: request.base.clone(),
        };
        let found = carry(
            progress,
            cancel,
            |progress, cancel| init::plan(&wanted, progress, cancel),
            |found| init_line(instance, &found),
        );
        let before = Before {
            profile: request.profile.clone(),
            ..Before::default()
        };
        (vec![completed(found)?], before, Value::Null)
    };
    let steps = Steps {
        source,
        instance,
        request,
        finished: &[],
        before: &before,
    };
    steps.plan(lines, import, progress, cancel)
}

fn resumed(
    source: &Source,
    instance: &KnownInstance,
    progress: &mut dyn ProgressSink,
    cancel: &CancelToken,
) -> Result<Planned<SetupPlan>, Stop> {
    let folder = &instance.folder;
    let journal = start::journal(folder).map_err(refused)?;
    let finished = journal.finished();
    if journal.doc().complete {
        return Err(refused(format!(
            "the setup of the Instance `{}` is finished: there is nothing to go on with",
            instance.name
        )));
    }
    if finished.is_empty() || !start::is_made(folder) {
        return Err(refused(format!(
            "the Instance `{}` is partly removed, so no setup goes on in it; {} removes the rest",
            instance.name,
            command(instance, "restart")
        )));
    }
    let mut request = start::resumable(folder, &journal).map_err(refused)?;
    // The masterlist that Raul pins is asked for again: the store may have been emptied, or Raul pins a newer one.
    if source
        .pin
        .store
        .as_ref()
        .is_some_and(|store| request.masterlist.starts_with(store))
    {
        request.masterlist = PathBuf::new();
    }
    start::inputs(&request, finished).map_err(refused)?;
    journal
        .check_plan(&request)
        .map_err(|error| refused(error.summary))?;
    cut_off(instance, progress, cancel)?;
    let before = Before::of_instance(folder, request.profile.as_deref())
        .map_err(|error| failure_of(&error))?;
    let lines = vec![format!(
        "go on with the setup of the Instance `{}` in {}: {} of {} {} done and {} ({})",
        instance.name,
        folder.display(),
        finished.len(),
        crate::instance::plural(journal.list().len(), "step"),
        if finished.len() == 1 { "is" } else { "are" },
        if finished.len() == 1 {
            "stays as it is"
        } else {
            "stay as they are"
        },
        finished.join(", ")
    )];
    let steps = Steps {
        source,
        instance,
        request: &request,
        finished,
        before: &before,
    };
    steps.plan(lines, Value::Null, progress, cancel)
}

/// Refuses to go on over a change that a crash cut off: the step that made it would find half of its work.
fn cut_off(
    instance: &KnownInstance,
    progress: &mut dyn ProgressSink,
    cancel: &CancelToken,
) -> Result<(), Stop> {
    let request = RollbackRequest {
        instance: instance.folder.clone(),
    };
    // Without a change there is none that was cut off, and one that cannot be read is told by the undo.
    let next = carry(
        progress,
        cancel,
        |progress, cancel| install::next_undo(&request, progress, cancel),
        |next| next,
    );
    match next {
        Outcome::Completed(next) if next.cut_off => Err(refused(format!(
            "a crash cut off the last change to the Instance `{}` ({} {}). Undo it with `raul instance undo --instance \
             {0}`, and go on then",
            instance.name, next.kind, next.r#mod
        ))),
        Outcome::Cancelled => Err(Stop::Cancelled),
        _ => Ok(()),
    }
}

/// The package of Tale of Two Wastelands that will be installed.
struct Package {
    /// Its size.
    bytes: Option<u64>,
    /// What its install says.
    lines: Vec<String>,
}

/// The steps that are still to come.
struct Steps<'a> {
    source: &'a Source,
    instance: &'a KnownInstance,
    request: &'a Request,
    finished: &'a [String],
    before: &'a Before,
}

impl Steps<'_> {
    /// The plan: `lines` say what is made or found first, and the rest follows, a line for each step.
    fn plan(
        &self,
        mut lines: Vec<String>,
        import: Value,
        progress: &mut dyn ProgressSink,
        cancel: &CancelToken,
    ) -> Result<Planned<SetupPlan>, Stop> {
        let request = self.request;
        if let Some(file) = &request.answers {
            install::read_answers(file).map_err(|error| failure_of(&error))?;
        }
        let rules = self.rules()?;
        let package = self.package()?;
        let tried = self.tried(progress, cancel)?;
        let mut mods = tried.iter();
        for planned in setup::plan(request) {
            let step = planned.step;
            if planned.skip.is_some() || self.finished.contains(&step.id()) {
                continue;
            }
            match &step {
                // `lines` has these.
                Step::Init | Step::ImportMo2 => {}
                Step::Profile => lines.push(format!("make the empty Profile `{}`", self.profile())),
                Step::Target => lines.push("play it with the engine `nv-rs`".to_owned()),
                Step::Ttw => lines.extend(package.iter().flat_map(|p| p.lines.clone())),
                Step::Mod(_) => lines.extend(mods.next().map(mod_line)),
                Step::Stage => lines.push(format!(
                    "prepare the mods of the Profile{}, with the add-ons of Raul that go with the mods",
                    if request.copy { " of copies" } else { "" }
                )),
                Step::Sort => lines.push(format!("sort the Load order by {rules}")),
                Step::Stamp => lines.push(
                    "keep the Load order of Mod Organizer 2, and give the plugins the file times that go with it (--sort \
                     sorts them instead)"
                        .to_owned(),
                ),
                Step::Verify => lines.push(format!("check the Instance, also by {rules}")),
            }
        }
        Ok(Planned {
            changes: lines,
            data: SetupPlan {
                request: Some(request.clone()),
                profile: self.profile().to_owned(),
                finished: self.finished.to_vec(),
                package_bytes: package.and_then(|package| package.bytes),
                mods: tried
                    .iter()
                    .map(|one| (one.bytes, json(&one.report)))
                    .collect(),
                import,
            },
        })
    }

    /// The Profile that the steps work on.
    fn profile(&self) -> &str {
        self.before
            .profile
            .as_deref()
            .unwrap_or(nvmod_api::profile::DEFAULT_NAME)
    }

    /// The masterlist in words, once it is known that it can be used. A fetch is of the run.
    fn rules(&self) -> Result<String, Failure> {
        let file = &self.request.masterlist;
        if file.as_os_str().is_empty() {
            let source = self.source.for_game(game_of(&self.request.base));
            let pinned = sort_rules::pinned(&source.pin).map_err(|error| fail(&error))?;
            if pinned.file.is_none() {
                source.fetcher()?;
            }
            return Ok(format!(
                "the LOOT rules that Raul pins, version {}, which are downloaded first when they are not here",
                pinned.version
            ));
        }
        nvmod_api::sort_apply::masterlist_messages(file).map_err(|error| failure_of(&error))?;
        Ok(format!("the LOOT rules in {}", file.display()))
    }

    /// The package of Tale of Two Wastelands, when that step is still to come. These are the checks of its install; there
    /// may be no Instance yet that it could make them on itself.
    fn package(&self) -> Result<Option<Package>, Failure> {
        let Some(wanted) = &self.request.ttw else {
            return Ok(None);
        };
        if self.finished.contains(&Step::Ttw.id()) {
            return Ok(None);
        }
        let Some(file) = &wanted.package else {
            return Err(Failure::refused(
                "the setup names no package of Tale of Two Wastelands",
            ));
        };
        if self
            .before
            .mods
            .iter()
            .any(|name| name.eq_ignore_ascii_case(MOD_NAME))
        {
            return Err(if self.finished.is_empty() {
                Failure::refused(format!(
                    "there is a mod `{MOD_NAME}` already, and Raul does not install over it"
                ))
            } else {
                self.there_already(MOD_NAME)
            });
        }
        for (kind, name, folder) in [
            (GameKind::Fallout3, "Fallout 3", &wanted.fallout3),
            (
                GameKind::FalloutNewVegas,
                "Fallout: New Vegas",
                &self.request.base,
            ),
        ] {
            let missing = missing_game_files(kind, folder);
            if !missing.is_empty() {
                return Err(Failure::refused(format!(
                    "{} is no whole copy of {name}: {} is missing",
                    folder.display(),
                    missing.join(", ")
                )));
            }
        }
        let bytes = start::size(file);
        let checked = Checked {
            profile: Some(self.profile().to_owned()),
            fallout3: Some(wanted.fallout3.clone()),
            newvegas: Some(self.request.base.clone()),
            package: inspect(file).map_err(|why| Failure::refused(why.to_string()))?,
            package_bytes: bytes.unwrap_or_default(),
        };
        let shown = ttw::InstallRequest {
            package: file.clone(),
            resume: wanted.resume,
            ..ttw::InstallRequest::default()
        };
        let stopped = unfinished(&Place::of(self.instance, None));
        Ok(Some(Package {
            bytes,
            lines: ttw::lines(&shown, looked(&shown)?.as_ref(), &checked, stopped.as_ref()),
        }))
    }

    /// The refusal to go on when the Mod of a step that is still to come is there: a crash came between its install and
    /// the journal, or it is somebody else's.
    fn there_already(&self, name: &str) -> Failure {
        Failure::refused(format!(
            "the next steps would install the mod `{name}`, and the Instance `{0}` has one of that name. When the setup was \
             cut off right after that install, `raul instance undo --instance {0}` undoes it; when the mod is yours, \
             give it another name. Then go on with {1}",
            self.instance.name,
            command(self.instance, "resume")
        ))
    }

    /// Tries the Mods that are still to come.
    fn tried(
        &self,
        progress: &mut dyn ProgressSink,
        cancel: &CancelToken,
    ) -> Result<Vec<Tried>, Stop> {
        progress.report(&Event::new("reading what will be installed", 0, 0));
        let ran = trial::run(
            self.request,
            self.finished,
            self.before,
            &mut nvmod_api::NoProgress,
            cancel,
        );
        let name = |archive: &Path| {
            archive.file_name().map_or_else(
                || archive.display().to_string(),
                |name| name.to_string_lossy().into_owned(),
            )
        };
        match ran {
            Ok(nvmod_api::Outcome::Done(tried)) => Ok(tried),
            Ok(nvmod_api::Outcome::Cancelled) => Err(Stop::Cancelled),
            Err(Stopped::Asks(archive, questions)) => {
                let mut lines = vec![format!(
                    "the installer of {} asks something first, and nothing was changed:",
                    name(&archive)
                )];
                lines.extend(asked(&questions));
                lines.push(
                    "answer in a file and name it with --answers <file>: {\"answers\": {\"Step/Group\": [\"Option\"]}}. One \
                     file has the answers for all installers"
                        .to_owned(),
                );
                Err(refused(lines.join("\n")))
            }
            Err(Stopped::Twice(_, mod_name)) if !self.finished.is_empty() => {
                Err(self.there_already(&mod_name).into())
            }
            Err(Stopped::Twice(archive, mod_name)) => Err(refused(format!(
                "{} would become the mod `{mod_name}`, and there is one of that name before it. A mod gets the name of its \
                 archive: give this file another name, or leave it out",
                name(&archive)
            ))),
            Err(Stopped::Refused(archive, error)) => {
                let mut failure = failure_of(&error);
                if let Some(archive) = archive {
                    failure.summary = format!(
                        "{} cannot be installed: {}",
                        name(&archive),
                        failure.summary
                    );
                }
                Err(Stop::Failed(failure))
            }
        }
    }
}

/// What the install of a Mod would do.
fn mod_line(tried: &Tried) -> String {
    let report = &tried.report;
    let mut line = format!(
        "install the mod `{}` from {}: {}",
        report.r#mod,
        tried.archive.display(),
        crate::instance::plural(report.files.len(), "file")
    );
    if !report.plugins.is_empty() {
        let _ = write!(line, ", with {}", report.plugins.join(", "));
    }
    if !report.inferred.is_empty() {
        let _ = write!(
            line,
            "; its installer decides {} by itself",
            crate::instance::plural(report.inferred.len(), "question")
        );
    }
    line
}
