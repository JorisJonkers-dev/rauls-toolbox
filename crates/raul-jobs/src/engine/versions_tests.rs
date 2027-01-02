// SPDX-License-Identifier: GPL-3.0-only

//! The versions of nv-rs on a made-up machine, from a release page that answers from a list. No program is started.

#[cfg(test)]
use std::path::{Path, PathBuf};
use std::sync::Arc;

use nvbase_digest::Sha256;
use nvbase_fetch::{FetchError, ScriptedFetcher, Step};
use nvbase_jobs::{CancelToken, Failure, FailureKind, NoProgress, Outcome};
use nvmod_testkit::{TarBuilder, ZipBuilder};
use raul_core::engine::{self, Channel, Describe, Pointer, Probe, Product};
use raul_core::instance_lock::stop::Holding;
use raul_job::{Done, Job, Plan};
use serde_json::{Value, json};

use super::tests::{Always, MadeUp};
use super::versions::Releases;
use crate::instance::tests::World;
use crate::seams::{Held, InstanceLocks};

const CHANNEL: &str = "channel";
const UPDATE: &str = "update";
const ROLLBACK: &str = "rollback";
const REMOVE: &str = "remove";
const STATUS: &str = "status";

/// What a made-up version says when it checks an Instance.
struct Checks(Result<(), String>);

impl Probe for Checks {
    fn describe(&self, _: &Path) -> Result<Describe, String> {
        let said = json!({
            "contract": "raul-engine", "contract_majors": [1], "capabilities": ["describe", "check", "play"],
            "engine": {"name": "nv-rs", "version": "0.28.0", "kind": "dev"},
        });
        Ok(serde_json::from_value(said).unwrap())
    }

    fn check(&self, _: &Path, instance: &Path) -> Result<(), String> {
        assert!(instance.ends_with("main"), "{}", instance.display());
        self.0.clone()
    }
}

/// A machine with some versions of nv-rs, whose Instance `main` is played with it.
struct Machine {
    world: World,
    releases: Releases,
}

impl Machine {
    /// 0.27.0 runs, 0.26.0 is the one before it, and 0.25.0 is there too.
    fn new(answers: impl IntoIterator<Item = Step>) -> Self {
        let mut world = World::new();
        world.env.data = Some(world.root().join("data"));
        world.env.fetcher = Some(Arc::new(ScriptedFetcher::new(answers)));
        world.ok(&["engine", "use"], json!({"engine": "nv-rs"}));
        let machine = Self {
            world,
            releases: Releases {
                development: false,
                system: "linux",
                tested: &["0.27.0"],
                probe: Arc::new(Checks(Ok(()))),
                product: Product::NvRs,
            },
        };
        for version in ["0.25.0", "0.26.0", "0.27.0"] {
            let folder = machine.store().join(version);
            std::fs::create_dir_all(&folder).unwrap();
            std::fs::write(folder.join(Product::NvRs.program()), "made up").unwrap();
        }
        machine.point(Channel::Rolling, Some("0.27.0"), Some("0.26.0"));
        machine
    }

    fn store(&self) -> PathBuf {
        engine::store(&self.world.root().join("data"), Product::NvRs)
    }

    fn point(&self, channel: Channel, active: Option<&str>, previous: Option<&str>) {
        let pointer = Pointer {
            channel,
            active: active.map(str::to_owned),
            previous: previous.map(str::to_owned),
        };
        engine::write_pointer(&self.store(), &pointer).unwrap();
    }

    fn state(&self) -> (Option<String>, Option<String>, Vec<String>) {
        let status = engine::status(&self.store()).unwrap();
        (status.active, status.previous, status.installed)
    }

    fn job(&self, name: &str) -> Arc<dyn Job> {
        let family = super::jobs(&self.world.env, &self.releases).unwrap();
        let registry = crate::build(vec![family]).unwrap();
        Arc::clone(registry.by_path(&["engine", name]).unwrap())
    }

    fn plan(&self, name: &str, request: Value) -> Result<Plan, Failure> {
        ended(
            self.job(name)
                .plan(request, &mut NoProgress, &CancelToken::new()),
        )
    }

    fn apply(&self, name: &str, plan: Plan) -> Result<Done, Failure> {
        ended(
            self.job(name)
                .apply(plan, &mut NoProgress, &CancelToken::new()),
        )
    }

    fn go(&self, name: &str, request: Value) -> Result<Done, Failure> {
        ended(
            self.job(name)
                .run(request, &mut NoProgress, &CancelToken::new()),
        )
    }

    fn refused_as_invalid(&self, name: &str, request: Value) -> String {
        let failure = self.go(name, request).unwrap_err();
        assert_eq!(failure.kind, FailureKind::Invalid, "{failure}");
        failure.summary
    }

    /// Why the job is refused, with nothing changed.
    fn refused(&self, name: &str, request: Value) -> String {
        let before = self.state();
        let failure = self.go(name, request).unwrap_err();
        assert_eq!(failure.kind, FailureKind::Refused, "{failure}");
        assert_eq!(self.state(), before);
        failure.summary
    }
}

fn ended<T>(outcome: Outcome<T, Failure>) -> Result<T, Failure> {
    match outcome {
        Outcome::Completed(done) => Ok(done),
        Outcome::Failed(failure) => Err(failure),
        Outcome::Cancelled => panic!("nobody cancelled"),
    }
}

fn archive() -> Vec<u8> {
    ZipBuilder::new()
        .file(Product::NvRs.program(), b"made up")
        .bytes()
}

/// The list of releases: a development build of 0.28.0, and 0.27.0 and 0.25.0 for players.
fn list() -> Step {
    let release = |version: &str, name: &str| {
        let asset = |name: &str| json!({"name": name, "browser_download_url": format!("https://example.invalid/{version}/{name}")});
        json!({
            "tag_name": format!("v{version}"),
            "assets": [asset(name), asset("SHA256SUMS"), asset("release-manifest.json")],
        })
    };
    let all = json!([
        release("0.28.0", "nv-rs-linux-dev.zip"),
        release("0.27.0", "nv-rs-linux.zip"),
        release("0.25.0", "nv-rs-linux.zip"),
    ]);
    Step::file(all.to_string())
}

fn sums(of: &[u8]) -> Step {
    Step::file(format!("{}  nv-rs-linux-dev.zip\n", Sha256::of(of)))
}

#[test]
fn the_channel_is_set_after_a_plan_and_nothing_else_changes() {
    let machine = Machine::new([]);
    let plan = machine.plan(CHANNEL, json!({"channel": "stable"})).unwrap();
    assert_eq!(
        plan.changes,
        ["take the stable channel instead of the rolling one for updates of nv-rs"]
    );
    let before = machine.state();
    let done = machine.apply(CHANNEL, plan.clone()).unwrap();
    assert_eq!(done.text, "an update of nv-rs takes the stable channel");
    assert_eq!(machine.state(), before);
    let versions = machine.go(STATUS, json!({})).unwrap();
    assert_eq!(versions.value["nv_rs"]["channel"], "stable");
    // The same plan again is out of date, and the same request has nothing to change.
    let late = machine.apply(CHANNEL, plan).unwrap_err();
    assert!(late.summary.starts_with("the plan is out of date"));
    let again = machine.plan(CHANNEL, json!({"channel": "stable"})).unwrap();
    assert_eq!(again.changes, <[&str; 0]>::default());
    let wrong = machine.go(CHANNEL, json!({"channel": "beta"})).unwrap_err();
    assert_eq!(wrong.kind, FailureKind::Invalid);
}

#[test]
fn an_update_shows_the_version_and_whom_it_is_for_and_then_downloads_it() {
    let machine = Machine::new([list(), list(), sums(&archive()), Step::file(archive())]);
    let plan = machine.plan(UPDATE, json!({})).unwrap();
    assert_eq!(
        plan.changes,
        [
            "download nv-rs 0.28.0, a development build, check it against its checksum, and let it check the Instance \
             `main`",
            "run nv-rs 0.28.0 in the place of 0.27.0, which is kept to roll back to",
            "these Instances are played with it from the next start: `main`",
        ]
    );
    assert_eq!(machine.state().0.as_deref(), Some("0.27.0"));
    let done = machine.apply(UPDATE, plan.clone()).unwrap();
    assert_eq!(done.value["downloaded"], true);
    assert_eq!(done.value["players"], json!(["main"]));
    assert!(
        done.text
            .ends_with("roll back to 0.27.0 with `raul engine rollback`"),
        "{}",
        done.text
    );
    let (active, previous, installed) = machine.state();
    assert_eq!(active.as_deref(), Some("0.28.0"));
    assert_eq!(previous.as_deref(), Some("0.27.0"));
    assert_eq!(installed, ["0.28.0", "0.27.0", "0.26.0", "0.25.0"]);
    let late = machine.apply(UPDATE, plan).unwrap_err();
    assert!(late.summary.starts_with("the plan is out of date"));
}

#[test]
fn a_version_that_is_here_or_runs_already_is_not_downloaded() {
    let machine = Machine::new([list(), list(), list()]);
    let running = machine.go(UPDATE, json!({"to": "v0.27.0"})).unwrap();
    assert_eq!(
        running.text,
        "nv-rs 0.27.0 is the one that runs already; nothing changed"
    );
    let done = machine.go(UPDATE, json!({"to": "0.25.0"})).unwrap();
    assert_eq!(done.value["downloaded"], false);
    assert_eq!(machine.state().0.as_deref(), Some("0.25.0"));
}

#[test]
fn a_download_that_is_not_what_its_release_says_installs_nothing() {
    let machine = Machine::new([list(), list(), sums(b"other"), Step::file(archive())]);
    let before = machine.state();
    let failure = machine.go(UPDATE, json!({})).unwrap_err();
    assert_eq!(failure.kind, FailureKind::Corrupt);
    assert!(
        failure.summary.contains("does not match its checksum"),
        "{failure}"
    );
    assert_eq!(machine.state(), before);
    // The version that fails its check of the Instance does not run either.
    let mut machine = Machine::new([list(), list(), sums(&archive()), Step::file(archive())]);
    machine.releases.probe = Arc::new(Checks(Err("made up".to_owned())));
    let failure = machine.go(UPDATE, json!({})).unwrap_err();
    assert_eq!(failure.kind, FailureKind::Failed);
    assert!(failure.summary.contains("still runs: made up"), "{failure}");
    assert_eq!(machine.state(), before);
}

#[test]
fn an_update_is_refused_when_nothing_is_offered_and_in_a_build_from_a_checkout() {
    let mut machine = Machine::new([list(), list()]);
    let why = machine.refused(UPDATE, json!({"to": "0.1.0"}));
    assert!(why.contains("0.1.0 is not published"), "{why}");
    machine.point(Channel::Stable, Some("0.27.0"), None);
    let why = machine.refused(UPDATE, json!({"to": "0.28.0"}));
    assert!(why.contains("0.28.0 is not tested"), "{why}");
    machine.releases.development = true;
    let why = machine.refused(UPDATE, json!({}));
    assert!(why.starts_with("this raul was built from a checkout"));
    let offline = Machine::new([Step::Fails(FetchError::Refused(404))]);
    let failure = offline.go(UPDATE, json!({})).unwrap_err();
    assert_eq!(failure.kind, FailureKind::Failed);
}

#[test]
fn rollback_rolls_back_and_forth_and_says_whom_it_is_for() {
    let machine = Machine::new([]);
    let plan = machine.plan(ROLLBACK, json!({})).unwrap();
    assert_eq!(
        plan.changes,
        [
            "run nv-rs 0.26.0 in the place of 0.27.0, which is kept to roll back to",
            "these Instances are played with it from the next start: `main`",
        ]
    );
    let done = machine.apply(ROLLBACK, plan.clone()).unwrap();
    assert!(
        done.text
            .starts_with("nv-rs 0.26.0 is the one that runs now\n")
    );
    let (active, previous, _) = machine.state();
    assert_eq!(active.as_deref(), Some("0.26.0"));
    assert_eq!(previous.as_deref(), Some("0.27.0"));
    let late = machine.apply(ROLLBACK, plan).unwrap_err();
    assert!(late.summary.starts_with("the plan is out of date"));
    // Without an earlier version, or with one that somebody deleted, there is nothing to roll back to.
    std::fs::remove_dir_all(machine.store().join("0.27.0")).unwrap();
    let why = machine.refused(ROLLBACK, json!({}));
    assert!(why.contains("0.27.0"), "{why}");
    machine.point(Channel::Stable, Some("0.26.0"), None);
    let why = machine.refused(ROLLBACK, json!({}));
    assert!(why.contains("no earlier engine"), "{why}");
}

#[test]
fn remove_deletes_only_a_version_that_nobody_needs_and_says_what_is_played() {
    let machine = Machine::new([]);
    let why = machine.refused(REMOVE, json!({"release": "0.27.0"}));
    assert!(
        why.contains("the one that runs, and these Instances are played with it: `main`"),
        "{why}"
    );
    let why = machine.refused(REMOVE, json!({"release": "0.26.0"}));
    assert!(
        why.contains("`raul engine rollback` rolls back to"),
        "{why}"
    );
    for gone in ["0.1.0", "../../instances", ".."] {
        let why = machine.refused(REMOVE, json!({"release": gone}));
        assert!(why.contains("is not on this machine"), "{why}");
    }
    let plan = machine.plan(REMOVE, json!({"release": "v0.25.0"})).unwrap();
    assert_eq!(
        plan.changes,
        [
            "delete nv-rs 0.25.0 from this machine",
            "leave nv-rs 0.27.0, with which these Instances are played: `main`",
        ]
    );
    assert!(machine.store().join("0.25.0").is_dir());
    let done = machine.apply(REMOVE, plan.clone()).unwrap();
    assert_eq!(done.value["installed"], json!(["0.27.0", "0.26.0"]));
    let mut left: Vec<_> = std::fs::read_dir(machine.store())
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    left.sort();
    assert_eq!(left, ["0.26.0", "0.27.0", engine::POINTER_FILE]);
    let late = machine.apply(REMOVE, plan).unwrap_err();
    assert!(late.summary.starts_with("the plan is out of date"));
}

#[test]
fn no_engine_changes_while_any_instance_is_in_use() {
    let machine = Machine::new([list(), list()]);
    let update = machine.plan(UPDATE, json!({})).unwrap();
    let env = &machine.world.env;
    // The second one is another Instance than the one that an update checks.
    let second = env.lock(&env.instances[1].folder, "play").unwrap();
    for (name, request) in [
        (UPDATE, json!({})),
        (ROLLBACK, json!({})),
        (REMOVE, json!({"release": "0.25.0"})),
    ] {
        let why = machine.refused(name, request);
        assert!(why.contains("works on the Instance `second`"), "{why}");
    }
    let late = machine.apply(UPDATE, update).unwrap_err();
    assert!(late.summary.contains("`second`"), "{late}");
    // The channel changes no program.
    machine.go(CHANNEL, json!({"channel": "stable"})).unwrap();
    drop(second);
    machine.go(ROLLBACK, json!({})).unwrap();
}

/// Locks that nobody holds and that nobody may take.
#[derive(Debug)]
struct OnlyAsked;

impl InstanceLocks for OnlyAsked {
    fn lock(&self, _: &Path, command: &str) -> Result<Box<dyn Held>, Failure> {
        panic!("a plan takes no lock, and `{command}` did")
    }

    fn holding(&self, _: &Path) -> Result<Option<Holding>, Failure> {
        Ok(None)
    }
}

#[test]
fn a_plan_for_the_versions_takes_no_lock() {
    let mut machine = Machine::new([list()]);
    machine.world.env.locks = Some(Arc::new(OnlyAsked));
    for (name, request) in [
        (UPDATE, json!({})),
        (ROLLBACK, json!({})),
        (REMOVE, json!({"release": "0.25.0"})),
    ] {
        machine.plan(name, request).unwrap();
    }
}

#[test]
fn status_shows_the_versions_and_with_check_what_an_update_downloads() {
    let notes = json!({"release_notes": ["A \u{1b}[31mmade-up change"]});
    let mut machine = Machine::new([
        list(),
        Step::file(notes.to_string()),
        list(),
        Step::Fails(FetchError::Refused(404)),
    ]);
    let shown = machine.go(STATUS, json!({})).unwrap();
    let line = "\nversions of nv-rs on this machine: 0.27.0 (runs), 0.26.0 (kept to roll back to), 0.25.0; an update \
                takes the rolling channel\n";
    assert!(shown.text.contains(line), "{}", shown.text);
    assert_eq!(shown.value["nv_rs"]["offered"], Value::Null);
    let checked = machine.go(STATUS, json!({"check": true})).unwrap();
    let line = "\nthe channel offers nv-rs 0.28.0, a development build; `raul engine update` downloads it\n    \
                - A [31mmade-up change\n";
    assert!(checked.text.contains(line), "{}", checked.text);
    machine.point(Channel::Stable, None, None);
    machine.releases.tested = &[];
    let checked = machine.go(STATUS, json!({"check": true})).unwrap();
    let note = checked.value["nv_rs_note"].as_str().unwrap();
    assert!(note.starts_with("no engine is offered on the stable channel"));
    // A build from a checkout asks nobody.
    machine.releases.development = true;
    let checked = machine.go(STATUS, json!({"check": true})).unwrap();
    assert!(checked.text.contains("built from a checkout"));
    machine.releases.development = false;
    let failure = machine.go(STATUS, json!({"check": true})).unwrap_err();
    assert_eq!(failure.kind, FailureKind::Failed);
}

#[test]
fn a_machine_without_a_place_for_engines_changes_none() {
    let mut machine = Machine::new([]);
    machine.world.env.data = None;
    for (name, request) in [
        (CHANNEL, json!({"channel": "stable"})),
        (UPDATE, json!({})),
        (ROLLBACK, json!({})),
        (REMOVE, json!({"release": "0.25.0"})),
        (STATUS, json!({"check": true})),
    ] {
        let failure = machine.go(name, request).unwrap_err();
        assert_eq!(failure.kind, FailureKind::Refused);
        assert!(failure.summary.contains("no folder where Raul keeps"));
    }
    assert_eq!(
        machine.go(STATUS, json!({})).unwrap().value["nv_rs"],
        Value::Null
    );
}

#[test]
fn a_stopped_update_is_no_failure() {
    let machine = Machine::new([]);
    let cancel = CancelToken::new();
    cancel.cancel();
    let outcome = machine.job(UPDATE).run(json!({}), &mut NoProgress, &cancel);
    assert_eq!(outcome, Outcome::Cancelled);
}

/// The CRC-32 of `data` (IEEE 802.3), as gzip stores it.
fn crc32(data: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFF_u32;
    for &b in data {
        crc ^= u32::from(b);
        for _ in 0..8 {
            crc = if crc & 1 != 0 {
                (crc >> 1) ^ 0xEDB8_8320
            } else {
                crc >> 1
            };
        }
    }
    !crc
}

/// Gzip `data` with stored (uncompressed) deflate blocks; no compression crate is needed.
fn gz(data: &[u8]) -> Vec<u8> {
    let mut out = vec![0x1f, 0x8b, 0x08, 0x00, 0, 0, 0, 0, 0, 0x03];
    let mut chunks = data.chunks(65_535).peekable();
    while let Some(chunk) = chunks.next() {
        let last = chunks.peek().is_none();
        out.push(u8::from(last));
        let len = u16::try_from(chunk.len()).expect("chunks are at most 65535 bytes");
        out.extend_from_slice(&len.to_le_bytes());
        out.extend_from_slice(&(!len).to_le_bytes());
        out.extend_from_slice(chunk);
    }
    out.extend_from_slice(&crc32(data).to_le_bytes());
    let size = u32::try_from(data.len()).expect("test data is small");
    out.extend_from_slice(&size.to_le_bytes());
    out
}

/// The archive of a release of nvengine: one folder, with the program and its texts. On Linux the package is a
/// `.tar.gz` (`.github/scripts/packaging-names.js`).
fn nvengine_archive() -> Vec<u8> {
    let tar = TarBuilder::new()
        .dir("nvengine-1.2.3-linux-x86_64/")
        .file("nvengine-1.2.3-linux-x86_64/nvengine", b"made up")
        .file("nvengine-1.2.3-linux-x86_64/LICENSE.txt", b"licence")
        .bytes();
    gz(&tar)
}

#[test]
fn engine_install_gets_nvengine_and_leaves_nv_rs_as_it_is() {
    let name = "nvengine-1.2.3-linux-x86_64.tar.gz";
    let tag = "nvengine-v1.2.3";
    let repo = "JorisJonkers-dev/rauls-toolbox";
    let list = || {
        let asset = |name: &str| json!({"name": name, "browser_download_url": format!("https://github.com/{repo}/releases/download/{tag}/{name}")});
        let all = json!([
            {"tag_name": "raul-v9.0.0"},
            {"tag_name": tag, "assets": [asset(name), asset("SHA256SUMS-linux")]},
        ]);
        Step::file(all.to_string())
    };
    let sums = Step::file(format!("{}  {name}\n", Sha256::of(&nvengine_archive())));
    let mut machine = Machine::new([list(), list(), sums, Step::file(nvengine_archive())]);
    let engine = Arc::new(MadeUp::new("nvengine"));
    machine.world.env.engines = Some(Arc::new(Always(engine)));
    let before = machine.state();
    let why = machine.refused_as_invalid("install", json!({"engine": "nv-rs"}));
    assert!(why.contains("only nvengine"), "{why}");
    let plan = machine
        .plan("install", json!({"engine": "nvengine"}))
        .unwrap();
    assert_eq!(
        plan.changes,
        ["download nvengine 1.2.3, check it against its checksum, and use it"]
    );
    let done = machine.apply("install", plan).unwrap();
    assert_eq!(done.value["downloaded"], true);
    let data = machine.world.root().join("data");
    let program = engine::nvengine_program(&data);
    assert_eq!(
        program,
        engine::store(&data, Product::NvEngine)
            .join("1.2.3")
            .join("nvengine")
    );
    assert!(program.is_file());
    assert_eq!(machine.state(), before, "nv-rs is not touched");
}
