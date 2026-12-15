// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-ui-service
//! The Load order sort as a direct job on a synthetic Instance: the proposal and the applied order are the documents
//! `raul sort --json` prints, the service answers from nvmod's job with no command line, and an apply holds the
//! Instance lock and takes the snapshot the command line takes. No game data is used.

#![cfg(unix)]

use raul_testkit::{covers, ids};

mod common;

use common::{Instance, s};
use nvdata_testkit::write_file;
use raul_core::instance_lock::InstanceGuard;
use raul_ui_model::error::ExitClass;
use raul_ui_model::job::JobId;
use raul_ui_service::exec::{Exec, Output};
use raul_ui_service::registry::Action;
use raul_ui_service::{
    CancelHandle, CliService, InProcessExec, JobSpec, RollbackRequest, Service, ServiceError,
    SortRequest, direct, run_direct,
};

/// A runner that must never be asked for anything: the sort calls nvmod's job in process.
struct Never;

impl Exec for Never {
    fn run(&self, args: &[String]) -> Result<Output, String> {
        panic!("a converted action must not run the command line: {args:?}");
    }
}

fn service() -> CliService<Never> {
    CliService::new(Never)
}

const MASTERLIST: &str =
    "globals:\n  - {type: say, content: 'Masterlist for tests'}\nplugins: []\n";

/// An Instance with its Staging tree built and a masterlist file.
fn staged() -> (Instance, String) {
    let inst = Instance::new();
    let masterlist = inst.work.path().join("masterlist.yaml");
    std::fs::write(&masterlist, MASTERLIST).unwrap();
    let args: Vec<String> = [
        "stage",
        "--instance",
        &s(&inst.root()),
        "--profile",
        "Default",
    ]
    .iter()
    .map(|w| (*w).to_owned())
    .collect();
    let out = InProcessExec::new().run(&args).unwrap();
    assert_eq!(out.code, Some(0), "{}", out.stderr);
    (inst, s(&masterlist))
}

fn direct_output(id: &str, rest: &[&str]) -> Output {
    let rest: Vec<String> = rest.iter().map(|w| (*w).to_owned()).collect();
    let job = direct::for_command(id, &rest).expect("the command is converted");
    let spec = JobSpec::new(JobId(1), Action::Sort, Vec::new());
    run_direct(&spec, job, &mut |_| {}, &CancelHandle::new())
}

fn cli_output(args: &[&str]) -> Output {
    let args: Vec<String> = args.iter().map(|w| (*w).to_owned()).collect();
    InProcessExec::new().run(&args).unwrap()
}

#[test]
fn a_sort_preview_prints_what_the_command_line_prints() {
    let (inst, masterlist) = staged();
    let root = s(&inst.root());
    let direct = direct_output(
        "sort-preview",
        &["--instance", &root, "--masterlist", &masterlist],
    );
    let cli = cli_output(&[
        "sort",
        "--instance",
        &root,
        "--masterlist",
        &masterlist,
        "--json",
    ]);
    assert_eq!(direct.code, Some(0), "{direct:?}");
    assert_eq!(cli.code, Some(0), "{cli:?}");
    let a: serde_json::Value = serde_json::from_str(&direct.stdout).unwrap();
    let b: serde_json::Value = serde_json::from_str(&cli.stdout).unwrap();
    assert_eq!(a, b);
    assert!(a["applied"].is_null(), "a preview writes nothing");
}

#[test]
fn an_apply_writes_the_order_and_prints_what_the_command_line_prints() {
    let (direct_inst, direct_list) = staged();
    let (cli_inst, cli_list) = staged();
    let direct = direct_output(
        "sort-apply",
        &[
            "--instance",
            &s(&direct_inst.root()),
            "--masterlist",
            &direct_list,
            "--apply",
        ],
    );
    let cli = cli_output(&[
        "sort",
        "--instance",
        &s(&cli_inst.root()),
        "--masterlist",
        &cli_list,
        "--apply",
        "--json",
    ]);
    assert_eq!(direct.code, Some(0), "{direct:?}");
    assert_eq!(cli.code, Some(0), "{cli:?}");
    let mut a: serde_json::Value = serde_json::from_str(&direct.stdout).unwrap();
    let mut b: serde_json::Value = serde_json::from_str(&cli.stdout).unwrap();
    // The journal is named after the Instance it is in.
    a["applied"]["journal"] = serde_json::Value::Null;
    b["applied"]["journal"] = serde_json::Value::Null;
    assert_eq!(a, b);
}

#[test]
fn the_service_sorts_and_applies_with_no_command_line_and_the_apply_can_be_undone() {
    covers(&[ids::mods::sort::PREVIEW_APPLY_UNDO]);
    let (inst, masterlist) = staged();
    let mut request = SortRequest {
        instance: s(&inst.root()),
        masterlist,
        ..SortRequest::default()
    };
    let proposal = service().sort(&request).unwrap();
    assert_eq!(proposal.profile, "Default");
    assert!(proposal.applied.is_none());
    assert_eq!(proposal.order[0].name, "FalloutNV.esm");

    request.apply = true;
    let applied = service().sort(&request).unwrap();
    let applied = applied.applied.expect("an apply reports what it did");
    let undone = service().rollback(&RollbackRequest {
        instance: s(&inst.root()),
    });
    if applied.journal.is_some() {
        undone.unwrap();
    } else {
        // The stage already put the plugin file times where this one-plugin order wants them, so the apply wrote
        // nothing and has nothing to undo: the rollback says so and changes nothing.
        let ServiceError::Failed(e) = undone.unwrap_err() else {
            panic!("expected a refusal");
        };
        assert_eq!(e.exit, ExitClass::Refused);
        assert!(e.what.contains("no install to roll back"), "{e:?}");
    }
}

#[test]
fn a_missing_masterlist_is_a_refusal_and_a_held_lock_refuses_an_apply() {
    let (inst, masterlist) = staged();
    let mut request = SortRequest {
        instance: s(&inst.root()),
        masterlist: s(&inst.work.path().join("missing.yaml")),
        ..SortRequest::default()
    };
    let ServiceError::Failed(e) = service().sort(&request).unwrap_err() else {
        panic!("expected a refusal");
    };
    assert_eq!(e.exit, ExitClass::Refused);

    request.masterlist = masterlist;
    request.apply = true;
    let _held = InstanceGuard::acquire(&inst.root(), "test").unwrap();
    let ServiceError::Failed(e) = service().sort(&request).unwrap_err() else {
        panic!("expected a refusal");
    };
    assert_eq!(e.exit, ExitClass::Refused);
    assert!(e.what.contains("the Instance is in use by"), "{e:?}");
}

#[test]
fn a_sort_without_an_instance_or_a_masterlist_source_is_a_usage_error() {
    let none = direct_output("sort-preview", &[]);
    assert_eq!(none.code, Some(5), "{none:?}");
    assert!(
        none.stderr.contains("sort: give --instance"),
        "{}",
        none.stderr
    );
    let (inst, _) = staged();
    let out = direct_output("sort-preview", &["--instance", &s(&inst.root())]);
    assert_eq!(out.code, Some(5), "{out:?}");
    assert!(
        out.stderr.contains("sort: give --instance"),
        "{}",
        out.stderr
    );
}

#[test]
fn an_apply_takes_an_automatic_snapshot_and_a_preview_does_not() {
    covers(&[ids::backup::snapshot::AUTOMATIC]);
    let (inst, masterlist) = staged();
    let mut request = SortRequest {
        instance: s(&inst.root()),
        masterlist,
        ..SortRequest::default()
    };
    service().sort(&request).unwrap();
    assert!(
        !inst.root().join(".nvmod/backups").exists(),
        "a preview takes no snapshot"
    );
    request.apply = true;
    service().sort(&request).unwrap();
    assert!(
        inst.root().join(".nvmod/backups").is_dir(),
        "an apply keeps the snapshot taken before it"
    );
}

#[test]
fn a_keep_order_sort_is_not_converted_and_stays_a_command_line() {
    let rest: Vec<String> = ["--instance", "/i", "--masterlist", "/m", "--keep-order"]
        .iter()
        .map(|w| (*w).to_owned())
        .collect();
    assert!(direct::for_command("sort-apply", &rest).is_none());
}

#[test]
fn a_fetch_from_a_lock_that_pins_no_masterlist_is_refused_before_anything_is_fetched() {
    let (inst, _) = staged();
    let lock = inst.work.path().join("tools.lock.toml");
    write_file(inst.work.path(), "tools.lock.toml", b"schema_version = 1\n");
    let out = direct_output(
        "sort-preview",
        &[
            "--instance",
            &s(&inst.root()),
            "--fetch-masterlist",
            "--lock",
            &s(&lock),
        ],
    );
    assert_eq!(out.code, Some(2), "{out:?}");
    assert!(
        out.stderr.contains("no masterlist source is pinned"),
        "{}",
        out.stderr
    );
}

#[test]
fn a_sort_from_the_stored_masterlist_says_so_with_the_date_it_was_stored() {
    let (inst, masterlist) = staged();
    let sha = raul_runner::sha256_hex(MASTERLIST.as_bytes());
    let lock = inst.work.path().join("tools.lock.toml");
    let text = format!(
        "schema_version = 1\n[[tool]]\nname = \"loot-masterlist-falloutnv\"\nversion = \"v1\"\nkind = \"third-party\"\n\
         [tool.assets.any]\nurl = \"https://example.invalid/masterlist.yaml\"\nsha256 = \"{sha}\"\n"
    );
    write_file(inst.work.path(), "tools.lock.toml", text.as_bytes());
    let store = inst.work.path().join("store");
    let stored = store.join(&sha);
    std::fs::create_dir_all(&stored).unwrap();
    let file = stored.join(format!(
        "loot-masterlist-falloutnv{}",
        std::env::consts::EXE_SUFFIX
    ));
    std::fs::copy(&masterlist, &file).unwrap();
    // Written on 2023-11-14 (UTC).
    let written = std::time::UNIX_EPOCH + std::time::Duration::from_secs(1_700_000_000);
    std::fs::File::options()
        .write(true)
        .open(&file)
        .unwrap()
        .set_modified(written)
        .unwrap();
    let out = direct_output(
        "sort-preview",
        &[
            "--instance",
            &s(&inst.root()),
            "--fetch-masterlist",
            "--lock",
            &s(&lock),
            "--store",
            &s(&store),
        ],
    );
    assert_eq!(out.code, Some(0), "{out:?}");
    let doc: serde_json::Value = serde_json::from_str(&out.stdout).unwrap();
    let warnings = doc["warnings"].as_array().unwrap();
    assert!(
        warnings.iter().any(|w| w.as_str().is_some_and(
            |w| w.contains("stored on 2023-11-14") && w.contains("Nothing was downloaded")
        )),
        "{warnings:?}"
    );
}

#[test]
fn a_sort_whose_fetch_fails_uses_the_older_stored_masterlist_and_says_why() {
    let (inst, masterlist) = staged();
    let old_sha = raul_runner::sha256_hex(MASTERLIST.as_bytes());
    let lock = inst.work.path().join("tools.lock.toml");
    // The lock pins another file, at an address nothing listens on, so the fetch fails.
    let newer = "0".repeat(64);
    let text = format!(
        "schema_version = 1\n[[tool]]\nname = \"loot-masterlist-falloutnv\"\nversion = \"v2\"\nkind = \"third-party\"\n\
         [tool.assets.any]\nurl = \"http://127.0.0.1:1/masterlist.yaml\"\nsha256 = \"{newer}\"\n"
    );
    write_file(inst.work.path(), "tools.lock.toml", text.as_bytes());
    let store = inst.work.path().join("store");
    let stored = store.join(&old_sha);
    std::fs::create_dir_all(&stored).unwrap();
    std::fs::copy(
        &masterlist,
        stored.join(format!(
            "loot-masterlist-falloutnv{}",
            std::env::consts::EXE_SUFFIX
        )),
    )
    .unwrap();
    let out = direct_output(
        "sort-preview",
        &[
            "--instance",
            &s(&inst.root()),
            "--fetch-masterlist",
            "--lock",
            &s(&lock),
            "--store",
            &s(&store),
        ],
    );
    assert_eq!(out.code, Some(0), "{out:?}");
    let doc: serde_json::Value = serde_json::from_str(&out.stdout).unwrap();
    let warnings = doc["warnings"].as_array().unwrap();
    assert!(
        warnings.iter().any(|w| w.as_str().is_some_and(|w| {
            w.contains("could not be fetched") && w.contains("older masterlist")
        })),
        "{warnings:?}"
    );
}
