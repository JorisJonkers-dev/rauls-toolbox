// SPDX-License-Identifier: GPL-3.0-only

//! The jobs of `raul doctor` and `raul verify`: the Doctor and the verification of an install, over the jobs of
//! `nvmod-api`. This module turns names into folders with the [`Env`] and hands the checks their request; the checks
//! are not here.

use std::path::PathBuf;
use std::str::FromStr;
use std::sync::Arc;

use nvbase_jobs::{CancelToken, Failure, Outcome, ProgressSink};
use nvmod_api::doctor::{CheckRequest, Severity, Target};
use nvmod_api::uniform::{DoctorOutcome, VerifyOutcome};
use nvmod_api::verify::VerifyRequest;
use raul_job::{Entry, Face, Faces, Job, JobSpec, SpecError, Verdict};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::env::Env;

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
    fn severity(self) -> Severity {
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
    /// The name of the Profile to check. Without it, the current Profile, or the active or only Profile of the
    /// Instance.
    pub profile: Option<String>,
    /// The severity at or above which a finding counts as a problem and the exit code says so.
    pub fail_on: FailOn,
    /// A copy of the game to check by itself, instead of an Instance.
    pub base: Option<PathBuf>,
    /// A masterlist file to compare the Load order with. Without it, only the plugin headers are checked.
    pub masterlist: Option<PathBuf>,
}

/// What `verify` is asked.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct VerifyRequestIn {
    /// The name of the Instance to verify. Without it, the current Instance.
    pub instance: Option<String>,
    /// The name of the Profile to verify. Without it, the current Profile, or the active or only Profile of the
    /// Instance.
    pub profile: Option<String>,
    /// The severity at or above which a finding of the Doctor fails the verification.
    pub fail_on: FailOn,
    /// A masterlist file to compare the Load order with. Without it, only the plugin headers are checked.
    pub masterlist: Option<PathBuf>,
}

/// The request of `nvmod-api` that `request` means in `env`.
///
/// # Errors
///
/// An invalid request when a base copy is given with an Instance or a Profile; a refusal when the Instance is not
/// known (see [`Env::resolve_instance`]).
pub fn check_request(env: &Env, request: &DoctorRequest) -> Result<CheckRequest, Failure> {
    let target = if let Some(base) = &request.base {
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
            profile: env.resolve_profile(request.profile.as_deref()),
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

/// The request of `nvmod-api` that the verification `request` means in `env`.
///
/// # Errors
///
/// A refusal when the Instance is not known (see [`Env::resolve_instance`]).
pub fn verify_request(env: &Env, request: &VerifyRequestIn) -> Result<VerifyRequest, Failure> {
    Ok(VerifyRequest {
        instance: env
            .resolve_instance(request.instance.as_deref())?
            .folder
            .clone(),
        profile: env.resolve_profile(request.profile.as_deref()),
        masterlist: request.masterlist.clone(),
        catalog: None,
        proton: None,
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

/// An install that is not confirmed is unverified (exit 3).
fn verify_verdict(verified: bool) -> Verdict {
    if verified {
        Verdict::Clean
    } else {
        Verdict::Unverified
    }
}

const DOCTOR_HELP: &str = "Checks an Instance, or a copy of the game, for what is wrong, and lists each finding with \
its severity, an id such as loadorder.missing-master and a sentence that says what to do. The Instance is named with \
--instance, or is the current one; --profile names the Profile. It reads only: it never changes anything and never \
starts anything. The exit code is 0 when no finding is at or above --fail-on (default error), 1 when one is, 2 when \
the folder cannot be checked.";

const VERIFY_HELP: &str = "Confirms that an Instance is sound: it runs the Doctor on the Instance, checks that the \
installed nv-rs is the file its install record names, and prints the launch plan of the vanilla plus xNVSE path. The \
Instance is named with --instance, or is the current one. It reads only. The exit code is 0 when the install is \
confirmed, 3 when it is not (a finding at or above --fail-on, or an nv-rs that differs from its record), 2 when the \
folder cannot be checked.";

/// `doctor`: the Doctor over an Instance or a base copy.
///
/// # Errors
///
/// Fails when the spec is malformed, which a test of this crate rules out.
pub fn doctor(env: Env) -> Result<Arc<dyn Job>, SpecError> {
    let spec = JobSpec::of::<DoctorRequest, DoctorOutcome>(
        &["doctor"],
        "Check an Instance or a copy of the game for what is wrong.",
        DOCTOR_HELP,
        "doctor",
    )
    .path_param("base")
    .path_param("masterlist")
    .param_faces("base", Faces::only(Face::Cli).with(Face::Window))
    .param_faces("masterlist", Faces::only(Face::Cli).with(Face::Window))
    .report(true)
    .finish()?;
    Ok(Arc::new(Entry::new(
        spec,
        move |request: DoctorRequest,
              progress: &mut dyn ProgressSink,
              cancel: &CancelToken|
              -> Outcome<DoctorOutcome, Failure> {
            match check_request(&env, &request) {
                Ok(check) => nvmod_api::uniform::doctor(&check, progress, cancel),
                Err(failure) => Outcome::Failed(failure),
            }
        },
        |outcome: &DoctorOutcome| outcome.text.clone(),
        |outcome: &DoctorOutcome| doctor_verdict(outcome.found),
    )))
}

/// `verify`: the verification of an install.
///
/// # Errors
///
/// Fails when the spec is malformed, which a test of this crate rules out.
pub fn verify(env: Env) -> Result<Arc<dyn Job>, SpecError> {
    let spec = JobSpec::of::<VerifyRequestIn, VerifyOutcome>(
        &["verify"],
        "Confirm that an Instance is sound: the Doctor, nv-rs against its record, and the launch plan.",
        VERIFY_HELP,
        "verify-install",
    )
    .path_param("masterlist")
    .param_faces("masterlist", Faces::only(Face::Cli).with(Face::Window))
    .report(true)
    .finish()?;
    Ok(Arc::new(Entry::new(
        spec,
        move |request: VerifyRequestIn,
              progress: &mut dyn ProgressSink,
              cancel: &CancelToken|
              -> Outcome<VerifyOutcome, Failure> {
            match verify_request(&env, &request) {
                Ok(check) => nvmod_api::uniform::verify(&check, progress, cancel),
                Err(failure) => Outcome::Failed(failure),
            }
        },
        |outcome: &VerifyOutcome| outcome.text.clone(),
        |outcome: &VerifyOutcome| verify_verdict(outcome.verified),
    )))
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use nvbase_jobs::NoProgress;
    use raul_job::{ExitCode, Format, render, run_guarded};
    use serde_json::{Value, json};

    use super::*;
    use crate::env::KnownInstance;

    fn env_with(instances: &[(&str, &str)], current: Option<&str>) -> Env {
        Env {
            instances: instances
                .iter()
                .map(|(name, folder)| KnownInstance {
                    name: (*name).to_owned(),
                    folder: PathBuf::from(folder),
                })
                .collect(),
            current_instance: current.map(str::to_owned),
            current_profile: Some("Main".to_owned()),
            ..Env::default()
        }
    }

    fn base_copy(folder: &Path) {
        nvmod_testkit::BaseBuilder::steam().write(folder);
    }

    fn run(job: &Arc<dyn Job>, request: Value) -> raul_job::Rendered {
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
            (PathBuf::from("/i/two"), Some("Main"))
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
    fn a_verify_request_carries_the_folder_the_profile_and_the_severity() {
        let env = env_with(&[("one", "/i/one")], None);
        let request = VerifyRequestIn {
            fail_on: FailOn::Info,
            masterlist: Some(PathBuf::from("/m")),
            ..VerifyRequestIn::default()
        };
        let built = verify_request(&env, &request).unwrap();
        assert_eq!(built.instance, PathBuf::from("/i/one"));
        assert_eq!(built.profile.as_deref(), Some("Main"));
        assert_eq!(built.masterlist, Some(PathBuf::from("/m")));
        assert_eq!(built.fail_on, Severity::Info);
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
    fn a_folder_that_is_not_an_instance_is_refused_by_verify_with_exit_2() {
        let dir = tempfile::tempdir().unwrap();
        let env = env_with(&[("one", dir.path().to_str().unwrap())], Some("one"));
        let job = verify(env).unwrap();
        let rendered = run(&job, json!({}));
        assert_eq!(rendered.code, ExitCode::Refused, "{rendered:?}");
        assert_eq!(rendered.stdout, "");
        assert!(
            rendered.stderr.starts_with("raul verify: refused:"),
            "{}",
            rendered.stderr
        );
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
                    !matches!(param.name.as_str(), "base" | "masterlist"),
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
            ["base", "fail_on", "instance", "masterlist", "profile"]
        );
    }
}
