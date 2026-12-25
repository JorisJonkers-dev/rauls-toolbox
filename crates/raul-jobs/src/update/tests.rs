// SPDX-License-Identifier: GPL-3.0-only

//! Updates of a made-up copy of raul, one file in a temporary folder, from a release page that answers from a list. No
//! test touches the program that runs it.

#[cfg(test)]
use std::sync::Mutex;

use nvbase_fetch::{FetchError, ScriptedFetcher, Step};
use nvbase_jobs::{CancelToken, FailureKind, NoProgress};
use raul_core::selfupdate::layout::Os;
use raul_core::selfupdate::verify::{REPO, SUMS};
use raul_job::{Done, Face, Plan};
use serde_json::{Value, json};

use super::*;
use crate::instance::tests::World;

const OLD: &str = "made-up program 1";
const NEW: &str = "made-up program 2";
const IMAGE: &str = "raul-2.0.0-linux-x64.AppImage";

/// A machine with a copy of version 1.0.0, and what its new version answers when it is asked to check itself.
struct Copy {
    world: World,
    install: Install,
    asked: Arc<Mutex<Vec<String>>>,
}

impl Copy {
    fn new(answers: impl IntoIterator<Item = Step>, works: Result<(), String>) -> Self {
        let mut world = World::empty();
        let file = world.root().join("raul.AppImage");
        std::fs::write(&file, OLD).unwrap();
        world.env.fetcher = Some(Arc::new(ScriptedFetcher::new(answers)));
        world.env.settings_file = Some(world.root().join("config.toml"));
        let asked = Arc::new(Mutex::new(Vec::new()));
        let seen = Arc::clone(&asked);
        let install = Install {
            running: Running {
                exe: world.root().join("mounted/raul"),
                appimage: Some(file),
                os: Os::Linux,
                version: "1.0.0".to_owned(),
                development: false,
            },
            check: Arc::new(move |_program, version| {
                seen.lock().unwrap().push(version.to_owned());
                works.clone()
            }),
        };
        Self {
            world,
            install,
            asked,
        }
    }

    fn job(&self, name: &str) -> Arc<dyn Job> {
        let registry = crate::build(vec![jobs(&self.world.env, &self.install).unwrap()]).unwrap();
        Arc::clone(registry.by_path(&["update", name]).unwrap())
    }

    fn plan(&self, name: &str, request: Value) -> Result<Plan, Failure> {
        match self
            .job(name)
            .plan(request, &mut NoProgress, &CancelToken::new())
        {
            Outcome::Completed(plan) => Ok(plan),
            Outcome::Failed(failure) => Err(failure),
            Outcome::Cancelled => panic!("nobody cancelled"),
        }
    }

    fn apply(&self, name: &str, plan: Plan) -> Result<Done, Failure> {
        match self
            .job(name)
            .apply(plan, &mut NoProgress, &CancelToken::new())
        {
            Outcome::Completed(done) => Ok(done),
            Outcome::Failed(failure) => Err(failure),
            Outcome::Cancelled => panic!("nobody cancelled"),
        }
    }

    fn go(&self, name: &str, request: Value) -> Result<Done, Failure> {
        self.apply(name, self.plan(name, request)?)
    }

    fn read(&self, name: &str) -> Result<Done, Failure> {
        match self
            .job(name)
            .run(json!({}), &mut NoProgress, &CancelToken::new())
        {
            Outcome::Completed(done) => Ok(done),
            Outcome::Failed(failure) => Err(failure),
            Outcome::Cancelled => panic!("nobody cancelled"),
        }
    }

    fn program(&self) -> String {
        std::fs::read_to_string(self.world.root().join("raul.AppImage")).unwrap()
    }

    fn status(&self) -> Value {
        self.read("status").unwrap().value
    }
}

/// The list of releases, with one that is newer than 1.0.0.
fn list() -> Step {
    let body = "### Window\n- A \u{1b}[31mnew page\n";
    let releases = json!([
        {"tag_name": "v2.0.0", "html_url": "https://example.invalid/2", "published_at": "2026-12-01T10:00:00Z", "body": body},
        {"tag_name": "v1.0.0", "html_url": "https://example.invalid/1", "body": ""},
    ]);
    Step::file(releases.to_string())
}

/// The answers of the release page to one download of version 2.0.0, whose checksum list is for `listed`.
fn release(listed: &str) -> [Step; 4] {
    let address = |name: &str| format!("https://github.com/{REPO}/releases/download/v2.0.0/{name}");
    let assets =
        [SUMS, IMAGE].map(|name| json!({"name": name, "browser_download_url": address(name)}));
    let page = json!({"id": 1, "tag_name": "v2.0.0", "assets": assets});
    let temp = tempfile::NamedTempFile::new().unwrap();
    std::fs::write(temp.path(), listed).unwrap();
    let sums = format!("{}  {IMAGE}\n", verify::hash_file(temp.path()).unwrap());
    [
        Step::file(page.to_string()),
        Step::file(sums.clone()),
        Step::file(NEW),
        Step::file(sums),
    ]
}

fn a_download() -> Vec<Step> {
    let mut answers = vec![list()];
    answers.extend(release(NEW));
    answers
}

#[test]
fn a_newer_release_is_shown_with_what_is_new_and_nothing_is_downloaded() {
    let copy = Copy::new([list()], Ok(()));
    let done = copy.read("check").unwrap();
    assert_eq!(done.value["newer"][0]["version"], "2.0.0");
    assert_eq!(done.value["newer"].as_array().unwrap().len(), 1);
    assert!(
        done.text.contains("    - A [31mnew page"),
        "{:?}",
        done.text
    );
    assert_eq!(copy.status()["ready"], Value::Null);
    let offline = Copy::new([Step::Fails(FetchError::Refused(404))], Ok(()));
    assert_eq!(offline.read("check").unwrap_err().kind, FailureKind::Failed);
}

#[test]
fn an_update_is_downloaded_installed_and_taken_back() {
    let copy = Copy::new(a_download(), Ok(()));
    let plan = copy.plan("download", json!({})).unwrap();
    assert!(plan.changes[0].contains("v2.0.0"), "{:?}", plan.changes);
    assert_eq!(
        copy.apply("download", plan).unwrap().value["ready"],
        "2.0.0"
    );
    assert_eq!(copy.program(), OLD, "a download installs nothing");

    let done = copy.go("install", json!({})).unwrap();
    assert_eq!(done.value, json!({"from": "1.0.0", "to": "2.0.0"}));
    assert_eq!(copy.program(), NEW);
    assert_eq!(*copy.asked.lock().unwrap(), ["2.0.0"]);
    let status = copy.status();
    assert_eq!(
        (&status["ready"], &status["previous"]),
        (&Value::Null, &json!("1.0.0"))
    );

    let done = copy.go("rollback", json!({})).unwrap();
    assert_eq!(done.value, json!({"from": "2.0.0", "to": "1.0.0"}));
    assert_eq!(copy.program(), OLD);
    let again = copy.plan("rollback", json!({})).unwrap_err();
    assert_eq!(again.kind, FailureKind::Refused);
}

#[test]
fn a_new_version_that_does_not_work_is_taken_out_at_once() {
    let copy = Copy::new(
        a_download(),
        Err("The new version did not start.".to_owned()),
    );
    copy.go("download", json!({})).unwrap();
    let failure = copy.go("install", json!({})).unwrap_err();
    assert_eq!(failure.kind, FailureKind::Failed);
    assert!(failure.summary.contains("did not start"), "{failure}");
    assert_eq!(copy.program(), OLD);
}

#[test]
fn a_damaged_download_is_not_kept() {
    let mut answers = vec![list()];
    answers.extend(release("something else"));
    let copy = Copy::new(answers, Ok(()));
    let failure = copy.go("download", json!({})).unwrap_err();
    assert_eq!(failure.kind, FailureKind::Corrupt);
    let nothing = copy.plan("install", json!({})).unwrap_err();
    assert_eq!(nothing.kind, FailureKind::Refused);
    let registry = crate::registry(&Env::default()).unwrap();
    let first = registry.first(&nothing, Face::Window).unwrap();
    assert_eq!(first.spec.name, "update_download");
}

#[test]
fn a_plan_to_install_is_out_of_date_when_another_download_is_ready() {
    let copy = Copy::new(a_download(), Ok(()));
    copy.go("download", json!({})).unwrap();
    let plan = copy.plan("install", json!({})).unwrap();
    let record = copy.world.root().join(swap::WORK).join("staged.json");
    let text = std::fs::read_to_string(&record).unwrap();
    std::fs::write(&record, text.replace("2.0.0", "2.0.1")).unwrap();
    let failure = copy.apply("install", plan).unwrap_err();
    assert!(
        failure.summary.contains("the plan is out of date"),
        "{failure}"
    );
    assert_eq!(copy.program(), OLD);
}

#[test]
fn an_older_release_needs_a_word_and_a_wrong_one_is_refused_before_anything_is_fetched() {
    let copy = Copy::new([], Ok(()));
    let kind = |request| copy.plan("download", request).unwrap_err().kind;
    assert_eq!(kind(json!({"tag": "v0.9.0"})), FailureKind::Refused);
    assert_eq!(kind(json!({"tag": "1.0.0"})), FailureKind::Refused);
    assert_eq!(kind(json!({"tag": "../v2.0.0"})), FailureKind::Invalid);
    assert_eq!(kind(json!({"allow_older": true})), FailureKind::Invalid);
    let older = json!({"tag": "0.9.0", "allow_older": true});
    let plan = copy.plan("download", older).unwrap();
    assert!(plan.changes[0].contains("v0.9.0"), "{:?}", plan.changes);
}

#[test]
fn a_build_from_a_checkout_is_compared_with_nothing_and_never_updated() {
    // The jobs of this build, on the test program: they would fail on the fetcher that is not there.
    let world = World::empty();
    let checked = world.ok(&["update", "check"], json!({}));
    assert_eq!(checked.value["compared"], false);
    let refused = world.refused(&["update", "download"], json!({}));
    assert!(refused.contains("local development build"), "{refused}");
    for name in ["install", "rollback"] {
        world.refused(&["update", name], json!({}));
    }
}

#[test]
fn the_self_check_has_the_answer_that_an_older_version_reads() {
    let copy = Copy::new([], Ok(()));
    let job = copy.job("self-check");
    let run = |expect: &str| {
        let request = json!({"expect": expect});
        let Outcome::Completed(done) = job.run(request, &mut NoProgress, &CancelToken::new())
        else {
            panic!("the check did not run");
        };
        done
    };
    let good = run("1.0.0");
    let report: selfcheck::Report = serde_json::from_value(good.value).unwrap();
    assert!(report.ok && report.version == "1.0.0", "{report:?}");
    let bad = run("2.0.0");
    assert_eq!(bad.verdict, Verdict::Unverified);
    assert!(
        !serde_json::from_value::<selfcheck::Report>(bad.value)
            .unwrap()
            .ok
    );
}

#[test]
fn the_check_at_start_is_one_line_of_the_settings_of_the_window() {
    let copy = Copy::new([], Ok(()));
    let file = copy.world.root().join("settings.toml");
    std::fs::write(&file, "# mine\nlod_advanced_understood = true\n").unwrap();
    assert_eq!(copy.status()["check_at_start"], false);
    let off = copy.plan("auto", json!({"at_start": "off"})).unwrap();
    assert_eq!(off.changes.len(), 0);
    copy.go("auto", json!({"at_start": "on"})).unwrap();
    assert_eq!(copy.status()["check_at_start"], true);
    let text = std::fs::read_to_string(&file).unwrap();
    assert!(
        text.contains("# mine\nlod_advanced_understood = true\n"),
        "{text}"
    );
    assert!(update::Settings::load(&file).check_for_updates);

    std::fs::write(&file, "check_for_updates = \n").unwrap();
    assert_eq!(copy.status()["check_at_start"], false);
    let refused = copy.plan("auto", json!({"at_start": "on"})).unwrap_err();
    assert_eq!(refused.kind, FailureKind::Refused);
}
