// SPDX-License-Identifier: GPL-3.0-only
//! The Doctor and the verification in the uniform shape of `nvbase-jobs`: what the adapters add to the jobs they wrap.
//! The checks themselves are tested in `doctor.rs` and `jobs.rs`; these tests look at progress, cancel, failures,
//! counts and text, on the same kind of synthetic fixtures.

use nvbase_jobs::{CancelToken, Event, FailureKind, NoProgress, Outcome};
use nvdata_testkit::plugin_builder::PluginBuilder;
use nvdata_testkit::{PeBuilder, TempDir, write_file};
use nvmod_api::doctor::{CheckRequest, Severity, Target};
use nvmod_api::uniform::{self, DoctorOutcome, VerifyOutcome};
use nvmod_api::verify::VerifyRequest;
use nvmod_instance::NvmodInstance;
use nvmod_testkit::{BaseBuilder, Mo2Builder, ModSpec, snapshot};

fn completed<T, E: std::fmt::Debug>(outcome: Outcome<T, E>) -> T {
    match outcome {
        Outcome::Completed(done) => done,
        other => panic!("did not complete: {:?}", other.map(|_| ())),
    }
}

fn base_request(dir: &TempDir, fail_on: Severity) -> CheckRequest {
    CheckRequest {
        target: Target::Base {
            folder: dir.path().to_path_buf(),
        },
        fail_on,
    }
}

/// An nvmod Instance with a Default profile, staged. No Mods.
fn instance() -> (TempDir, TempDir) {
    let base = TempDir::new("uniform-base");
    BaseBuilder::steam().write(base.path());
    write_file(base.path(), "nvse_1_4.dll", &PeBuilder::dll().build());
    write_file(
        base.path(),
        "Data/FalloutNV.esm",
        &PluginBuilder::master().build(),
    );
    let inst = TempDir::new("uniform-inst");
    let root = inst.path().join("fnv");
    let created = NvmodInstance::create(&root, base.path()).expect("create the Instance");
    created
        .create_profile("Default")
        .expect("create the profile");
    nvmod_deploy::stage(&created, "Default", nvmod_deploy::Options::default()).expect("stage");
    (base, inst)
}

#[test]
fn a_base_copy_is_reported_with_its_target_counts_and_the_text_of_nvmod() {
    let dir = TempDir::new("uniform-steam");
    BaseBuilder::steam().write(dir.path());
    let done: DoctorOutcome = completed(uniform::doctor(
        &base_request(&dir, Severity::Error),
        &mut NoProgress,
        &CancelToken::new(),
    ));
    assert_eq!(done.target, "base");
    assert_eq!(done.fail_on, "error");
    assert!(!done.found);
    let total = done.summary.info + done.summary.warnings + done.summary.errors;
    assert_eq!(total, done.summary.findings.len() as u64);
    assert_eq!(done.summary.worst.is_some(), total > 0);
    assert!(
        done.text.starts_with("nvmod doctor: base copy"),
        "{}",
        done.text
    );
    assert_eq!(done.report["schema_version"], 1);
    let json = serde_json::to_value(&done).unwrap();
    assert!(
        json.get("text").is_none(),
        "the text is not part of the JSON"
    );
}

#[test]
fn fail_on_decides_found_and_the_findings_carry_code_severity_subject_and_message() {
    let game = TempDir::new("uniform-game");
    write_file(
        game.path(),
        "FalloutNV.exe",
        &PeBuilder::exe()
            .versions([1, 4, 0, 525], [1, 4, 0, 525])
            .large_address_aware(true)
            .import("nvse_steam_loader.dll")
            .build(),
    );
    write_file(game.path(), "FalloutNV_backup.exe", b"b");
    write_file(
        game.path(),
        "nvse_1_4.dll",
        &PeBuilder::dll()
            .versions([6, 4, 0, 0], [6, 4, 0, 0])
            .build(),
    );
    let root = TempDir::new("uniform-mo2");
    Mo2Builder::new(game.path())
        .mod_dir(ModSpec::new("JIP LN NVSE Plugin").file(
            "NVSE/Plugins/jip_nvse.dll",
            &PeBuilder::nvse_plugin().nvse_version(1, 3).build(),
        ))
        .mod_dir(ModSpec::new("MAC-TEN").nexus(10, "14.5"))
        .profile(
            "Default",
            &["+JIP LN NVSE Plugin", "+MAC-TEN"],
            &["FalloutNV.esm"],
        )
        .selected("Default")
        .write(root.path());
    let request = |fail_on| CheckRequest {
        target: Target::Instance {
            folder: root.path().to_path_buf(),
            profile: None,
            game: Some(game.path().to_path_buf()),
            masterlist: None,
            catalog: None,
        },
        fail_on,
    };
    let at_error = completed(uniform::doctor(
        &request(Severity::Error),
        &mut NoProgress,
        &CancelToken::new(),
    ));
    assert_eq!(at_error.target, "mod-organizer-2");
    assert!(!at_error.found);
    assert_eq!(at_error.summary.worst.as_deref(), Some("warning"));
    let at_warning = completed(uniform::doctor(
        &request(Severity::Warning),
        &mut NoProgress,
        &CancelToken::new(),
    ));
    assert!(at_warning.found);
    assert_eq!(at_warning.fail_on, "warning");
    let finding = at_warning
        .summary
        .findings
        .iter()
        .find(|finding| finding.code == "meta.modid-mismatch")
        .expect("the mismatch is a finding");
    assert_eq!(finding.severity, "warning");
    assert!(!finding.subject.is_empty() && !finding.message.is_empty());
    assert!(at_warning.summary.warnings >= 1);
}

#[test]
fn an_nvmod_instance_is_reported_as_an_instance_and_progress_is_forwarded_with_the_label_keys() {
    let (_base, inst) = instance();
    let request = CheckRequest {
        target: Target::Instance {
            folder: inst.path().join("fnv"),
            profile: None,
            game: None,
            masterlist: None,
            catalog: None,
        },
        fail_on: Severity::Error,
    };
    let mut labels = Vec::new();
    let mut sink = |event: &Event| labels.push(event.label.clone());
    let done = completed(uniform::doctor(&request, &mut sink, &CancelToken::new()));
    assert_eq!(done.target, "instance");
    assert_eq!(
        labels,
        [
            "doctor.check.opening",
            "doctor.check.reading-catalog",
            "doctor.check.checking"
        ]
    );
}

#[test]
fn a_refusal_of_the_doctor_is_a_refused_failure_with_the_same_words() {
    let dir = TempDir::new("uniform-epic");
    BaseBuilder::epic().write(dir.path());
    let outcome = uniform::doctor(
        &base_request(&dir, Severity::Error),
        &mut NoProgress,
        &CancelToken::new(),
    );
    let Outcome::Failed(failure) = outcome else {
        panic!("not a failure");
    };
    assert_eq!(failure.kind, FailureKind::Refused);
    assert_ne!(failure.summary, "");
    let gone = TempDir::new("uniform-gone").path().join("missing");
    let outcome = uniform::doctor(
        &CheckRequest {
            target: Target::Base { folder: gone },
            fail_on: Severity::Error,
        },
        &mut NoProgress,
        &CancelToken::new(),
    );
    assert!(matches!(outcome, Outcome::Failed(f) if f.kind == FailureKind::Refused));
}

#[test]
fn a_cancel_of_the_callers_token_is_a_cancel_of_the_job() {
    let dir = TempDir::new("uniform-cancel");
    BaseBuilder::steam().write(dir.path());
    let token = CancelToken::new();
    token.cancel();
    let outcome = uniform::doctor(
        &base_request(&dir, Severity::Error),
        &mut NoProgress,
        &token,
    );
    assert!(matches!(outcome, Outcome::Cancelled));
}

#[test]
fn a_clean_instance_is_verified_with_findings_nv_rs_and_the_launch_plan() {
    let (_base, inst) = instance();
    let request = VerifyRequest {
        instance: inst.path().join("fnv"),
        profile: None,
        masterlist: None,
        catalog: None,
        proton: None,
        fail_on: Severity::Error,
    };
    let before = snapshot(inst.path());
    let mut labels = Vec::new();
    let mut sink = |event: &Event| labels.push(event.label.clone());
    let done: VerifyOutcome = completed(uniform::verify(&request, &mut sink, &CancelToken::new()));
    assert!(done.verified, "{}", done.text);
    assert_eq!(snapshot(inst.path()), before, "it writes nothing");
    assert_eq!(done.fail_on, "error");
    assert!(!done.nv_rs.installed && done.nv_rs.verified);
    assert_eq!(done.launch_plan["path"], "vanilla+xnvse");
    assert_eq!(done.report["schema_version"], 1);
    assert!(
        done.text.ends_with("nvmod verify: verified\n"),
        "{}",
        done.text
    );
    assert!(
        done.text.contains("nv-rs: nv-rs is not installed\n"),
        "{}",
        done.text
    );
    assert_eq!(
        labels.first().map(String::as_str),
        Some("verify.verify.opening")
    );
    assert_eq!(
        labels.last().map(String::as_str),
        Some("verify.verify.planning")
    );
    assert!(serde_json::to_value(&done).unwrap().get("text").is_none());
}

#[test]
fn a_verification_that_fails_is_a_result_that_says_so_and_a_folder_that_is_no_instance_is_refused()
{
    let (_base, inst) = instance();
    // An nv-rs install record that names a checksum no program has: the verification fails, and is still a result.
    write_file(
        inst.path().join("fnv").as_path(),
        "nv-rs/install.json",
        br#"{"sha256":"00"}"#,
    );
    write_file(
        inst.path().join("fnv").as_path(),
        &format!("nv-rs/bin/nv-viewer{}", std::env::consts::EXE_SUFFIX),
        b"program",
    );
    let request = VerifyRequest {
        instance: inst.path().join("fnv"),
        profile: None,
        masterlist: None,
        catalog: None,
        proton: None,
        fail_on: Severity::Error,
    };
    let done = completed(uniform::verify(
        &request,
        &mut NoProgress,
        &CancelToken::new(),
    ));
    assert!(!done.verified);
    assert!(done.nv_rs.installed && !done.nv_rs.verified);
    assert!(
        done.text.ends_with("nvmod verify: verification failed\n"),
        "{}",
        done.text
    );

    // The same program with the checksum that its record names.
    let sha256 = nvbase_digest::Sha256::of(b"program").to_hex();
    let record = serde_json::json!({"sha256": sha256}).to_string();
    write_file(&request.instance, "nv-rs/install.json", record.as_bytes());
    let done = completed(uniform::verify(
        &request,
        &mut NoProgress,
        &CancelToken::new(),
    ));
    assert!(done.verified && done.nv_rs.verified, "{}", done.text);

    let none = TempDir::new("uniform-none");
    let outcome = uniform::verify(
        &VerifyRequest {
            instance: none.path().to_path_buf(),
            ..request
        },
        &mut NoProgress,
        &CancelToken::new(),
    );
    assert!(matches!(outcome, Outcome::Failed(f) if f.kind == FailureKind::Refused));
}

#[test]
fn every_kind_of_error_keeps_its_kind_as_a_failure() {
    use nvmod_api::{ErrorKind, JobError};
    for (kind, expected) in [
        (ErrorKind::Refused, FailureKind::Refused),
        (ErrorKind::Corrupt, FailureKind::Corrupt),
        (ErrorKind::Failed, FailureKind::Failed),
        (ErrorKind::Internal, FailureKind::Internal),
    ] {
        let failure = uniform::failure_of(&JobError::new(kind, "x.y", "words"));
        assert_eq!(
            (failure.kind, failure.summary.as_str()),
            (expected, "words")
        );
    }
}
