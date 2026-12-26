// SPDX-License-Identifier: GPL-3.0-only

//! The job of `raul verify`: the verification of an install, over the job of `nvmod-api`.

use std::path::PathBuf;
use std::sync::Arc;

use nvbase_jobs::{CancelToken, Failure, Outcome, ProgressSink};
use nvmod_api::uniform::VerifyOutcome;
use nvmod_api::verify::VerifyRequest;
use raul_job::{Entry, Face, Faces, Job, JobSpec, SpecError, Verdict};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::doctor::FailOn;
use crate::env::Env;
use crate::family::Family;

/// What `verify` is asked.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct VerifyRequestIn {
    /// The name of the Instance to verify. Without it, the current Instance.
    pub instance: Option<String>,
    /// The name of the Profile to verify. Without it, the active Profile of the Instance, or the only one it has.
    pub profile: Option<String>,
    /// The severity at or above which a finding of the Doctor fails the verification.
    pub fail_on: FailOn,
    /// A masterlist file to compare the Load order with. Without it, only the plugin headers are checked.
    pub masterlist: Option<PathBuf>,
    /// A catalogue file to check the script extender plugins against, in place of the one that nvmod brings.
    pub catalog: Option<PathBuf>,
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
        profile: request.profile.clone(),
        masterlist: request.masterlist.clone(),
        catalog: request.catalog.clone(),
        proton: None,
        fail_on: request.fail_on.severity(),
    })
}

/// An install that is not confirmed is unverified (exit 3).
pub(crate) fn verify_verdict(verified: bool) -> Verdict {
    if verified {
        Verdict::Clean
    } else {
        Verdict::Unverified
    }
}

const VERIFY_HELP: &str = "Confirms that an Instance is sound: it runs the Doctor on the Instance, checks that the \
installed nv-rs is the file its install record names, and prints the launch plan of the game's own engine, with the \
script extender when the copy has one. The Instance is named with --instance, or is the current one. It reads only. The exit code is 0 when the install is \
confirmed, 3 when it is not (a finding at or above --fail-on, or an nv-rs that differs from its record), 2 when the \
folder cannot be checked.";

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
    .path_param("catalog")
    .param_faces("catalog", Faces::only(Face::Cli))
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

/// The jobs of this family.
pub(crate) fn family(env: &Env) -> Result<Family, SpecError> {
    Ok(Family::new().job(verify(env.clone())?))
}

#[cfg(test)]
mod tests {
    use nvmod_api::doctor::Severity;
    use raul_job::ExitCode;
    use serde_json::json;

    use super::*;
    use crate::doctor::tests::{env_with, run};

    #[test]
    fn a_verify_request_carries_the_folder_the_profile_and_the_severity() {
        let env = env_with(&[("one", "/i/one")], None);
        let request = VerifyRequestIn {
            fail_on: FailOn::Info,
            profile: Some("Main".to_owned()),
            masterlist: Some(PathBuf::from("/m")),
            catalog: Some(PathBuf::from("/c")),
            ..VerifyRequestIn::default()
        };
        let built = verify_request(&env, &request).unwrap();
        assert_eq!(built.instance, PathBuf::from("/i/one"));
        assert_eq!(built.profile.as_deref(), Some("Main"));
        assert_eq!(built.masterlist, Some(PathBuf::from("/m")));
        assert_eq!(built.catalog, Some(PathBuf::from("/c")));
        assert_eq!(built.fail_on, Severity::Info);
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
    fn a_catalogue_that_cannot_be_read_is_refused_by_name_with_exit_2() {
        let base = tempfile::tempdir().unwrap();
        nvmod_testkit::BaseBuilder::steam().write(base.path());
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("one");
        let new = nvmod_api::init::CreateRequest {
            instance: root.clone(),
            base: base.path().to_path_buf(),
        };
        let no_stop = CancelToken::new();
        nvmod_api::init::create(&new, &mut nvmod_api::NoProgress, &no_stop).unwrap();
        let profile = nvmod_api::profile::CreateRequest {
            instance: root.clone(),
            name: Some("Main".to_owned()),
        };
        nvmod_api::profile::create(&profile, &mut nvmod_api::NoProgress, &no_stop).unwrap();
        let job = verify(env_with(&[("one", root.to_str().unwrap())], Some("one"))).unwrap();
        let missing = dir.path().join("no-catalogue.json");
        let broken = dir.path().join("broken.json");
        std::fs::write(&broken, "{ half").unwrap();
        for file in [&missing, &broken] {
            let rendered = run(&job, json!({ "catalog": file }));
            assert_eq!(rendered.code, ExitCode::Refused, "{rendered:?}");
        }
        assert!(
            run(&job, json!({ "catalog": missing }))
                .stderr
                .contains("no-catalogue.json")
        );
        // Without the option the shipped catalogue is read, and the check itself runs.
        assert_ne!(run(&job, json!({})).code, ExitCode::Refused);
    }

    #[test]
    fn only_the_command_line_names_a_catalogue_file() {
        let job = verify(Env::default()).unwrap();
        let offered = |face| {
            job.spec()
                .params_for(face)
                .any(|param| param.name == "catalog")
        };
        assert!(offered(Face::Cli));
        assert!(!offered(Face::Window));
        assert!(!offered(Face::Mcp));
    }
}
