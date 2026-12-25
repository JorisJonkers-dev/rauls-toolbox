// SPDX-License-Identifier: GPL-3.0-only

//! The job of `raul doctor`: the Doctor, over the job of `nvmod-api`. This module turns names into folders with the
//! [`Env`] and hands the checks their request; the checks of the files are not here. What it adds for an Instance is the
//! free space of its disk and what the commands can do on it.

mod commands;

use std::path::PathBuf;
use std::str::FromStr;
use std::sync::Arc;

use nvbase_jobs::{CancelToken, Failure, Outcome, ProgressSink};
use nvmod_api::doctor::{CheckRequest, Finding, Severity, Target};
use nvmod_api::uniform::DoctorOutcome;
use raul_core::checks::{LOW_STORAGE_BYTES, is_low_on_space};
use raul_job::{Entry, Job, JobSpec, SpecError, Verdict};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

pub use self::commands::{CommandReady, CommandState};
use crate::env::{Env, KnownInstance};
use crate::family::Family;
use crate::instance::WITH_PATHS;
use crate::packages::size;

/// The severity at or above which a finding counts as a problem.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum FailOn {
    /// Every finding counts, information too.
    Info,
    /// A warning or an error counts.
    Warning,
    /// Only an error counts.
    #[default]
    Error,
}

impl FailOn {
    pub(crate) fn severity(self) -> Severity {
        let word = match self {
            Self::Info => "info",
            Self::Warning => "warning",
            Self::Error => "error",
        };
        Severity::from_str(word).unwrap_or(Severity::Error)
    }
}

/// What `doctor` is asked.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct DoctorRequest {
    /// The name of the Instance to check. Without it, the current Instance.
    pub instance: Option<String>,
    /// The name of the Profile to check. Without it, the active Profile of the Instance, or the only one it has; in a
    /// Mod Organizer 2 folder, the one that is selected there.
    pub profile: Option<String>,
    /// The severity at or above which a finding counts as a problem and the exit code says so.
    pub fail_on: FailOn,
    /// A copy of the game to check by itself, instead of an Instance.
    pub base: Option<PathBuf>,
    /// The folder of a Mod Organizer 2 instance to check, instead of an Instance: what is wrong in it, before it is
    /// imported. It is only read.
    pub mo2: Option<PathBuf>,
    /// The folder of the copy of the game that the Mod Organizer 2 instance is for. Without it, the one that the
    /// instance names.
    pub game: Option<PathBuf>,
    /// A masterlist file to compare the Load order with. Without it, only the plugin headers are checked.
    pub masterlist: Option<PathBuf>,
}

/// The request of `nvmod-api` that `request` means in `env`.
///
/// # Errors
///
/// An invalid request when a base copy or a Mod Organizer 2 folder is given with something that does not go with it; a
/// refusal when the Instance is not known (see [`Env::resolve_instance`]), or when the folder for Mod Organizer 2 is an
/// Instance of Raul.
pub fn check_request(env: &Env, request: &DoctorRequest) -> Result<CheckRequest, Failure> {
    if request.game.is_some() && request.mo2.is_none() {
        return Err(Failure::invalid(
            "--game says which copy a Mod Organizer 2 folder is for, so it goes with --mo2",
        ));
    }
    let target = if let Some(mo2) = &request.mo2 {
        if request.instance.is_some() || request.base.is_some() || request.masterlist.is_some() {
            return Err(Failure::invalid(
                "a Mod Organizer 2 folder is checked by itself: --mo2 goes with --profile and --game only",
            ));
        }
        if nvmod_instance::NvmodInstance::is_instance(mo2) {
            return Err(Failure::refused(format!(
                "{} is an Instance of Raul and not of Mod Organizer 2; name it with --instance",
                mo2.display()
            )));
        }
        Target::Instance {
            folder: mo2.clone(),
            profile: request.profile.clone(),
            game: request.game.clone(),
            masterlist: None,
            catalog: None,
        }
    } else if let Some(base) = &request.base {
        if request.instance.is_some() || request.profile.is_some() {
            return Err(Failure::invalid(
                "a base copy is checked by itself: give --base, or --instance and --profile, not both",
            ));
        }
        Target::Base {
            folder: base.clone(),
        }
    } else {
        Target::Instance {
            folder: env
                .resolve_instance(request.instance.as_deref())?
                .folder
                .clone(),
            profile: request.profile.clone(),
            game: None,
            masterlist: request.masterlist.clone(),
            catalog: None,
        }
    };
    Ok(CheckRequest {
        target,
        fail_on: request.fail_on.severity(),
    })
}

/// A finding at or above `fail_on` is a problem (exit 1).
fn doctor_verdict(found: bool) -> Verdict {
    if found {
        Verdict::Problem
    } else {
        Verdict::Clean
    }
}

/// What the Doctor says of a folder, and of what can be done with an Instance.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct Checked {
    /// The report.
    #[serde(flatten)]
    pub doctor: DoctorOutcome,
    /// What the commands that need more than the lists can do on the Instance. Empty for a folder that is none.
    pub commands: Vec<CommandReady>,
}

impl Checked {
    fn text(&self) -> String {
        let mut text = self.doctor.text.clone();
        if !self.commands.is_empty() {
            text.push_str("commands on this Instance:\n");
            for command in &self.commands {
                text.push_str(&command.line());
                text.push('\n');
            }
        }
        text
    }
}

/// The finding about the disk that `instance` is on, when it is almost full. An answer that is not known is none.
fn disk(env: &Env, instance: &KnownInstance) -> Option<Finding> {
    let free = env
        .free_space
        .and_then(|free_space| free_space(&instance.folder))
        .filter(|free| is_low_on_space(*free))?;
    Some(Finding {
        code: "disk.low-space",
        severity: Severity::Warning,
        subject: instance.name.clone(),
        message: format!(
            "{} is free on the disk of the Instance. An install or a LOD run may fill it; make room up to {} or more",
            size(free),
            size(LOW_STORAGE_BYTES)
        ),
    })
}

/// Checks what `request` means.
fn checked(
    env: &Env,
    request: &DoctorRequest,
    progress: &mut dyn ProgressSink,
    cancel: &CancelToken,
) -> Outcome<Checked, Failure> {
    let check = match check_request(env, request) {
        Ok(check) => check,
        Err(failure) => return Outcome::Failed(failure),
    };
    let instance = if request.base.is_none() && request.mo2.is_none() {
        env.resolve_instance(request.instance.as_deref()).ok()
    } else {
        None
    };
    let more = instance.and_then(|instance| disk(env, instance));
    let more = more.into_iter().collect();
    let doctor = match nvmod_api::uniform::doctor_with(&check, more, progress, cancel) {
        Outcome::Completed(doctor) => doctor,
        Outcome::Cancelled => return Outcome::Cancelled,
        Outcome::Failed(failure) => return Outcome::Failed(failure),
    };
    let profile = request.profile.as_deref();
    let commands = match instance.filter(|_| doctor.target == "instance") {
        Some(instance) => commands::commands(env, instance, profile, progress, cancel),
        None => Some(Vec::new()),
    };
    commands.map_or(Outcome::Cancelled, |commands| {
        Outcome::Completed(Checked { doctor, commands })
    })
}

const DOCTOR_HELP: &str = "Checks an Instance, or a copy of the game, for what is wrong, and lists each finding with \
its severity, an id such as loadorder.missing-master and a sentence that says what to do. The Instance is named with \
--instance, or is the current one; --profile names the Profile. For an Instance it also says whether `raul play`, \
`raul sort` and `raul lod generate` can do their work on it. With --mo2 it looks at a folder of Mod Organizer 2, for what to put \
right there before `raul instance import-mo2` brings it over. It reads only: it never changes anything and never \
starts anything. The exit code is 0 when no finding is at or above --fail-on (default error), 1 when one is, 2 when \
the folder cannot be checked.";

/// `doctor`: the Doctor over an Instance or a base copy.
///
/// # Errors
///
/// Fails when the spec is malformed, which a test of this crate rules out.
pub fn doctor(env: Env) -> Result<Arc<dyn Job>, SpecError> {
    let spec = JobSpec::of::<DoctorRequest, Checked>(
        &["doctor"],
        "Check an Instance or a copy of the game for what is wrong.",
        DOCTOR_HELP,
        "doctor",
    )
    .path_param("base")
    .path_param("masterlist")
    .path_param("mo2")
    .path_param("game")
    .param_faces("base", WITH_PATHS)
    .param_faces("masterlist", WITH_PATHS)
    .param_faces("mo2", WITH_PATHS)
    .param_faces("game", WITH_PATHS)
    .report(true)
    .finish()?;
    Ok(Arc::new(Entry::new(
        spec,
        move |request: DoctorRequest, progress: &mut dyn ProgressSink, cancel: &CancelToken| {
            checked(&env, &request, progress, cancel)
        },
        Checked::text,
        |done: &Checked| doctor_verdict(done.doctor.found),
    )))
}

/// The jobs of this family.
pub(crate) fn family(env: &Env) -> Result<Family, SpecError> {
    Ok(Family::new().job(doctor(env.clone())?))
}

#[cfg(test)]
pub(crate) mod tests {
    use std::path::Path;

    use nvbase_jobs::NoProgress;
    use nvdata_testkit::PeBuilder;
    use nvmod_testkit::{Mo2Builder, ModSpec, covers, ids, snapshot};
    use raul_job::{ExitCode, Face, Format, render, run_guarded};
    use serde_json::{Value, json};

    use super::*;
    use crate::instance::tests::World;
    use crate::play::tests::with_programs;
    use crate::verify::{VerifyRequestIn, verify, verify_request, verify_verdict};

    /// An [`Env`] that knows `instances`, as `(name, folder)`.
    pub fn env_with(instances: &[(&str, &str)], current: Option<&str>) -> Env {
        Env {
            instances: instances
                .iter()
                .map(|(name, folder)| KnownInstance {
                    name: (*name).to_owned(),
                    folder: PathBuf::from(folder),
                })
                .collect(),
            current_instance: current.map(str::to_owned),
            ..Env::default()
        }
    }

    fn base_copy(folder: &Path) {
        nvmod_testkit::BaseBuilder::steam().write(folder);
    }

    /// Runs a job as the command line does, without `--json`.
    pub fn run(job: &Arc<dyn Job>, request: Value) -> raul_job::Rendered {
        let outcome = run_guarded(job.as_ref(), request, &mut NoProgress, &CancelToken::new());
        render(job.spec(), &outcome, Format::Text)
    }

    #[test]
    fn a_finding_is_a_problem_with_exit_1_and_an_install_not_confirmed_is_unverified_with_exit_3() {
        assert_eq!(doctor_verdict(true), Verdict::Problem);
        assert_eq!(doctor_verdict(false), Verdict::Clean);
        assert_eq!(verify_verdict(true), Verdict::Clean);
        assert_eq!(verify_verdict(false), Verdict::Unverified);
        let code = |verdict| {
            let done = raul_job::Done {
                value: json!({}),
                text: String::new(),
                verdict,
            };
            ExitCode::of_outcome(&Outcome::Completed(done)).code()
        };
        assert_eq!([code(Verdict::Problem), code(Verdict::Unverified)], [1, 3]);
    }

    #[test]
    fn the_help_texts_are_plain_sentences_without_stray_line_continuations() {
        for job in [
            doctor(Env::default()).unwrap(),
            verify(Env::default()).unwrap(),
        ] {
            assert!(!job.spec().help.contains('\\'), "{}", job.spec().help);
            assert!(!job.spec().help.contains("  "), "{}", job.spec().help);
        }
    }

    #[test]
    fn fail_on_is_a_severity_by_name_and_error_by_default() {
        assert_eq!(FailOn::default(), FailOn::Error);
        let words =
            [FailOn::Info, FailOn::Warning, FailOn::Error].map(|on| on.severity().to_string());
        assert_eq!(words, ["info", "warning", "error"]);
    }

    #[test]
    fn a_doctor_request_names_the_instance_and_the_profile_and_takes_the_current_ones_by_default() {
        let env = env_with(&[("one", "/i/one"), ("two", "/i/two")], Some("two"));
        let named = DoctorRequest {
            instance: Some("one".to_owned()),
            profile: Some("Other".to_owned()),
            fail_on: FailOn::Warning,
            ..DoctorRequest::default()
        };
        let check = check_request(&env, &named).unwrap();
        let Target::Instance {
            folder, profile, ..
        } = check.target
        else {
            panic!("not an Instance");
        };
        assert_eq!(
            (folder, profile.as_deref()),
            (PathBuf::from("/i/one"), Some("Other"))
        );
        assert_eq!(check.fail_on, Severity::Warning);
        let current = check_request(&env, &DoctorRequest::default()).unwrap();
        let Target::Instance {
            folder, profile, ..
        } = current.target
        else {
            panic!("not an Instance");
        };
        assert_eq!(
            (folder, profile.as_deref()),
            (PathBuf::from("/i/two"), None),
            "the Instance knows its active Profile"
        );
        assert_eq!(current.fail_on, Severity::Error);
    }

    #[test]
    fn a_base_copy_is_checked_by_itself_and_not_together_with_an_instance() {
        let env = env_with(&[("one", "/i/one")], None);
        let request = DoctorRequest {
            base: Some(PathBuf::from("/g")),
            ..DoctorRequest::default()
        };
        let check = check_request(&env, &request).unwrap();
        assert!(matches!(check.target, Target::Base { folder } if folder == Path::new("/g")));
        for mixed in [
            DoctorRequest {
                instance: Some("one".to_owned()),
                ..request.clone()
            },
            DoctorRequest {
                profile: Some("P".to_owned()),
                ..request
            },
        ] {
            let failure = check_request(&env, &mixed).unwrap_err();
            assert_eq!(failure.kind, nvbase_jobs::FailureKind::Invalid);
            assert!(failure.summary.contains("not both"), "{failure}");
        }
    }

    #[test]
    fn an_unknown_or_missing_instance_is_a_refusal_for_both_jobs() {
        let env = env_with(&[("one", "/i/one")], None);
        let unknown = DoctorRequest {
            instance: Some("x".to_owned()),
            ..DoctorRequest::default()
        };
        assert!(
            check_request(&env, &unknown)
                .unwrap_err()
                .summary
                .contains("no Instance is called `x`")
        );
        let verify = VerifyRequestIn {
            instance: Some("x".to_owned()),
            ..VerifyRequestIn::default()
        };
        assert!(
            verify_request(&env, &verify)
                .unwrap_err()
                .summary
                .contains("no Instance is called `x`")
        );
        let none = Env::default();
        assert!(check_request(&none, &DoctorRequest::default()).is_err());
        assert!(verify_request(&none, &VerifyRequestIn::default()).is_err());
    }

    #[test]
    fn the_doctor_job_reports_a_clean_base_copy_on_standard_output_with_exit_0() {
        let dir = tempfile::tempdir().unwrap();
        base_copy(dir.path());
        let job = doctor(Env::default()).unwrap();
        let rendered = run(&job, json!({"base": dir.path()}));
        assert_eq!(rendered.code, ExitCode::Ok, "{rendered:?}");
        assert!(
            rendered.stdout.starts_with("nvmod doctor: base copy"),
            "{}",
            rendered.stdout
        );
        assert_eq!(rendered.stderr, "");
    }

    #[test]
    fn the_doctor_job_exits_1_and_still_prints_the_report_when_a_finding_counts() {
        let dir = tempfile::tempdir().unwrap();
        base_copy(dir.path());
        let job = doctor(Env::default()).unwrap();
        // The synthetic base copy has findings below error; asking for every finding counts them.
        let rendered = run(&job, json!({"base": dir.path(), "fail_on": "info"}));
        let json = {
            let outcome = run_guarded(
                job.as_ref(),
                json!({"base": dir.path(), "fail_on": "info"}),
                &mut NoProgress,
                &CancelToken::new(),
            );
            render(job.spec(), &outcome, Format::Json)
        };
        let value: Value = serde_json::from_str(&json.stdout).unwrap();
        let found = value["found"].as_bool().unwrap();
        assert_eq!(
            rendered.code,
            if found {
                ExitCode::Problem
            } else {
                ExitCode::Ok
            }
        );
        assert!(
            rendered.stdout.contains("nvmod doctor"),
            "{}",
            rendered.stdout
        );
        if found {
            assert_eq!(rendered.code.code(), 1);
        }
    }

    #[test]
    fn the_specs_are_read_only_and_name_their_pages_and_the_path_parameters_stay_off_the_tool_face()
    {
        for job in [
            doctor(Env::default()).unwrap(),
            verify(Env::default()).unwrap(),
        ] {
            let spec = job.spec();
            assert!(!spec.changes && spec.report, "{}", spec.name);
            assert!(
                spec.faces.contains(Face::Mcp) && spec.faces.contains(Face::Cli),
                "{}",
                spec.name
            );
            for param in spec.params_for(Face::Mcp) {
                assert!(
                    !matches!(param.name.as_str(), "base" | "masterlist" | "mo2" | "game"),
                    "{}: {}",
                    spec.name,
                    param.name
                );
            }
        }
        let names: Vec<String> = doctor(Env::default())
            .unwrap()
            .spec()
            .params_for(Face::Cli)
            .map(|p| p.name.clone())
            .collect();
        assert_eq!(
            names,
            [
                "base",
                "fail_on",
                "game",
                "instance",
                "masterlist",
                "mo2",
                "profile"
            ]
        );
    }

    const DOCTOR: &[&str] = &["doctor"];

    /// `raul doctor`, and that nothing was written.
    fn look(world: &World, request: Value) -> raul_job::Done {
        let before = snapshot(&world.root());
        let done = world.ok(DOCTOR, request);
        assert_eq!(snapshot(&world.root()), before, "the Doctor only reads");
        done
    }

    fn codes(done: &raul_job::Done) -> Vec<String> {
        done.value["summary"]["findings"]
            .as_array()
            .unwrap()
            .iter()
            .map(|one| one["code"].as_str().unwrap().to_owned())
            .collect()
    }

    #[test]
    fn a_disk_that_is_almost_full_is_a_warning_and_one_that_nobody_knows_is_none() {
        let mut world = World::new();
        world.env.free_space = Some(|_| Some(3 << 30));
        let done = look(&world, json!({}));
        assert!(codes(&done).contains(&"disk.low-space".to_owned()));
        let line = "  [warning] main: 3.0 GiB is free on the disk of the Instance.";
        assert!(done.text.contains(line), "{}", done.text);
        let counted = done.value["summary"]["warnings"].as_u64().unwrap();
        assert!(
            done.text.contains(&format!("{counted} warning(s)")),
            "{}",
            done.text
        );
        let errors = done.value["summary"]["errors"].as_u64().unwrap();
        assert_eq!(done.value["found"], json!(errors > 0), "it is no error");
        let done = look(&world, json!({"fail_on": "warning"}));
        assert_eq!(done.verdict, Verdict::Problem);
        for free in [(|_| None) as fn(&Path) -> Option<u64>, |_| Some(40 << 30)] {
            world.env.free_space = Some(free);
            assert!(!codes(&look(&world, json!({}))).contains(&"disk.low-space".to_owned()));
        }
    }

    #[test]
    fn it_says_what_the_commands_can_do_and_why_one_cannot() {
        let (world, _) = with_programs(World::new(), Outcome::Completed(0), None);
        let states = |world: &World| {
            look(world, json!({})).value["commands"]
                .as_array()
                .unwrap()
                .iter()
                .map(|one| (one["state"].clone(), one["says"].clone()))
                .collect::<Vec<_>>()
        };
        let before = states(&world);
        assert_eq!(before.len(), 3);
        // A sort reads the Staging tree, which is not there yet.
        assert_eq!(before[1].0, "refused", "{before:?}");
        let why = "the Profile `Default` has no Staging tree, which the plugins are read from; `raul profile stage` builds it";
        assert_eq!(
            (&before[1], &before[2]),
            (&(json!("refused"), json!(why)), &before[1])
        );
        world.ok(&["profile", "stage"], json!({}));
        let after = states(&world);
        assert_eq!(after[1], (json!("ready"), json!("3 plugin(s)")));
        assert_eq!(after[2].0, "ready", "{after:?}");
        assert_eq!(
            after[0],
            (
                json!("ready"),
                json!("the game with `original` and the Profile `Default`")
            )
        );
        // An engine of its own would have to be started to say it, and the Doctor starts nothing.
        world.ok(&["engine", "use"], json!({"engine": "nvengine"}));
        assert_eq!(states(&world)[0].0, "not-checked");
        let text = look(&world, json!({})).text;
        assert!(
            text.contains("\n  raul sort: ready: 3 plugin(s)\n"),
            "{text}"
        );
    }

    #[test]
    fn a_mod_organizer_2_folder_is_looked_at_before_it_is_imported() {
        covers(&[
            ids::doctor::checks::BAD_PLUGIN_FILES,
            ids::doctor::checks::SHADOWED_DLL,
            ids::doctor::checks::CATALOGUE_RULES,
            ids::doctor::checks::PROFILE_PROBLEMS,
        ]);
        let world = World::empty();
        let plugin = PeBuilder::nvse_plugin().build();
        let with_dll = |name: &str| ModSpec::new(name).file("NVSE/Plugins/twice.dll", &plugin);
        Mo2Builder::new(&world.game())
            .mod_dir(with_dll("One"))
            .mod_dir(with_dll("Two"))
            .mod_dir(ModSpec::new("Bad").file("NVSE/Plugins/bad.dll", b"made up"))
            .mod_dir(ModSpec::new("Tweaks").file("NVSE/Plugins/jip_nvse.dll", &plugin))
            .profile(
                "Default",
                &["+One", "+Two", "+Bad", "+Tweaks", "+Gone"],
                &["FalloutNV.esm"],
            )
            .write(&world.root().join("mo2"));
        let mo2 = world.root().join("mo2");
        let done = look(&world, json!({"mo2": mo2, "game": world.game()}));
        assert_eq!(done.value["target"], "mod-organizer-2");
        assert_eq!(done.verdict, Verdict::Problem);
        assert_eq!(done.value["commands"], json!([]));
        let found = codes(&done);
        for code in [
            "pe.unreadable",
            "plugin.shadowed",
            "profile.mod-folder-missing",
            "plugin.ini-missing",
        ] {
            assert!(found.iter().any(|one| one == code), "{code} in {found:?}");
        }

        let wrong = |request: Value| match world.run(DOCTOR, request) {
            Outcome::Failed(failure) => failure.summary,
            other => panic!("not refused: {other:?}"),
        };
        let why = wrong(json!({"mo2": mo2, "instance": "main"}));
        assert!(why.contains("--mo2 goes with --profile and --game only"));
        assert!(wrong(json!({"game": mo2})).contains("goes with --mo2"));
        let world = World::new();
        let Outcome::Failed(failure) = world.run(DOCTOR, json!({"mo2": world.folder()})) else {
            panic!("an Instance of Raul is none of Mod Organizer 2");
        };
        assert!(
            failure.summary.contains("name it with --instance"),
            "{failure}"
        );
    }
}
