// SPDX-License-Identifier: GPL-3.0-only

//! What to send with a question or a bug: `raul report`. `bundle` puts what others need to help into one zip, and `bug`
//! says how to report a bug. Nothing is sent and nothing is opened: the person decides where the file goes.
//!
//! The items are what other commands print with `--json`, so they hold what those commands show and no more. What is
//! taken out of them is decided in `raul_core::bundle`.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use nvbase_jobs::{CancelToken, Failure, Outcome, ProgressSink};
use raul_core::bundle::{Cleaner, Item, Kind, homes, logs, names_in, target, write};
use raul_job::{ChangingEntry, Entry, Face, Faces, Job, JobSpec, Planned, SpecError};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::env::Env;
use crate::family::Family;
use crate::instance::clean;

const PAGE: &str = "bug-report";

/// The name of the bundle when the request names none.
const FILE: &str = "raul-report.zip";

/// The form for a bug in the repository of the project.
const FORM: &str = "https://github.com/JorisJonkers-dev/rauls-toolbox/issues/new?template=bug.yml";

/// What `report bundle` is asked.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct BundleRequest {
    /// The name of the Instance the report is about. Without it, the current Instance, when there is one.
    pub instance: Option<String>,
    /// The name of the Profile. Without it, the active Profile of the Instance, or the only one it has.
    pub profile: Option<String>,
    /// Write a stable word in the place of every Mod and plugin name.
    pub hide_names: bool,
    /// The file to write. Without it, `raul-report.zip` in the current folder.
    pub out: Option<PathBuf>,
}

/// One file of the bundle.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct BundleItem {
    /// Its name in the zip.
    pub name: String,
    /// What it is.
    pub what: String,
    /// Its size in bytes, before it is packed.
    pub bytes: u64,
}

/// A bundle: what goes in and where it goes. It is the plan and also the outcome.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Bundle {
    /// The zip.
    pub file: String,
    /// Whether the names of Mods and plugins are replaced.
    pub hide_names: bool,
    /// The files in it.
    pub items: Vec<BundleItem>,
}

impl Bundle {
    fn lines(&self) -> Vec<String> {
        let width = self.items.iter().map(|item| item.name.len()).max();
        let width = width.unwrap_or_default();
        self.items
            .iter()
            .map(|item| {
                format!(
                    "{:<width$}  {:>8} bytes  {}",
                    item.name, item.bytes, item.what
                )
            })
            .collect()
    }

    fn text(&self) -> String {
        format!(
            "wrote {}\n  {}\nnothing was sent. Look through the file before you give it to anybody; `raul report bug` \
             says where it goes",
            self.file,
            self.lines().join("\n  ")
        )
    }
}

/// What `report bug` is asked: nothing.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct BugRequest {}

/// How to report a bug.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct BugReport {
    /// What to do, one step each.
    pub steps: Vec<String>,
    /// The address of the form.
    pub address: String,
    /// The version of this program, which the form asks for.
    pub version: String,
    /// The system, which the form asks for.
    pub system: String,
}

impl BugReport {
    fn new() -> Self {
        let steps = [
            "write down what you did, what happened and what you expected",
            "run `raul report bundle` for a file with the versions, the lists of an Instance and the last logs; with \
             --hide-names it has no names of Mods",
            "look through that file, and leave out what you do not want to share",
            "open the address below in a browser and fill in the form; add the file there if you want to",
            "never add game files, saves, files of a Mod or pictures of the game",
        ];
        Self {
            steps: steps.map(str::to_owned).to_vec(),
            address: FORM.to_owned(),
            version: raul_core::build_info::label(),
            system: format!("{} {}", std::env::consts::OS, std::env::consts::ARCH),
        }
    }

    fn text(&self) -> String {
        let steps = self.steps.iter().enumerate();
        let steps: Vec<String> = steps
            .map(|(at, step)| format!("{}. {step}", at + 1))
            .collect();
        format!(
            "{}\n\n{}\n\nversion {}, system {}",
            steps.join("\n"),
            self.address,
            self.version,
            self.system
        )
    }
}

/// The commands whose outcomes go in, with the item each becomes.
struct Sources {
    config: Arc<dyn Job>,
    mods: Arc<dyn Job>,
    plugins: Arc<dyn Job>,
    doctor: Arc<dyn Job>,
}

impl Sources {
    fn new(env: &Env) -> Result<Self, SpecError> {
        let find = |family: Family, path: &[&str]| {
            family
                .jobs
                .into_iter()
                .find(|job| job.spec().path == path)
                .ok_or_else(|| SpecError(format!("report bundle: no command {}", path.join(" "))))
        };
        Ok(Self {
            config: find(crate::settings::family(env)?, &["config", "list"])?,
            mods: find(crate::mods::family(env)?, &["mods", "list"])?,
            plugins: find(crate::plugins::family(env)?, &["plugins", "list"])?,
            doctor: find(crate::doctor::family(env)?, &["doctor"])?,
        })
    }
}

/// What `job` says to `request`. A failure goes in as it is: that a list cannot be read is what a report is for.
fn said(
    job: &dyn Job,
    request: Value,
    progress: &mut dyn ProgressSink,
    cancel: &CancelToken,
) -> Result<Value, Outcome<(), Failure>> {
    match job.run(request, progress, cancel) {
        Outcome::Completed(done) => Ok(done.value),
        Outcome::Failed(failure) => Ok(json!({
            "error": {"kind": failure.kind.word(), "summary": failure.summary}
        })),
        Outcome::Cancelled => Err(Outcome::Cancelled),
    }
}

/// The names in the list `field` of an outcome.
fn names<'a>(
    outcome: &'a Value,
    field: &str,
    kind: Kind,
) -> impl Iterator<Item = (Kind, String)> + use<'a> {
    outcome[field]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|entry| entry["name"].as_str())
        .map(move |name| (kind, name.to_owned()))
}

/// The items of the bundle that `request` means.
fn items(
    env: &Env,
    sources: &Sources,
    request: &BundleRequest,
    progress: &mut dyn ProgressSink,
    cancel: &CancelToken,
) -> Result<Vec<Item>, Outcome<(), Failure>> {
    let versions = json!({
        "raul": raul_core::build_info::label(),
        "system": std::env::consts::OS,
        "processor": std::env::consts::ARCH,
    });
    let mut found = vec![
        (
            "versions.json",
            "the version of Raul, the system and the processor",
            versions,
        ),
        (
            "config.json",
            "the settings of Raul and the folders of the Instances",
            said(sources.config.as_ref(), json!({}), progress, cancel)?,
        ),
    ];
    // A report must be possible without an Instance; one that is named and not there is a mistake to say.
    let instance = match env.resolve_instance(request.instance.as_deref()) {
        Ok(instance) => Some(instance),
        Err(failure) if request.instance.is_some() || request.profile.is_some() => {
            return Err(Outcome::Failed(failure));
        }
        Err(_) => None,
    };
    if let Some(instance) = instance {
        let asked = json!({"instance": instance.name, "profile": request.profile});
        for (name, what, job) in [
            ("mods.json", "the Mods of the Profile", &sources.mods),
            (
                "plugins.json",
                "the plugins in Load order",
                &sources.plugins,
            ),
            ("doctor.json", "what the Doctor found", &sources.doctor),
        ] {
            let value = said(job.as_ref(), asked.clone(), progress, cancel)?;
            found.push((name, what, value));
        }
    }
    // A key that cannot be read cannot be known in the texts either; its usual places are masked all the same.
    let key = env.nexus_keys.as_ref().and_then(|keys| keys.find().ok()?);
    let mut cleaner = Cleaner::new(&homes(), key.map(|(key, _)| key));
    if request.hide_names {
        let listed = found.iter().flat_map(|(_, _, value)| {
            names(value, "mods", Kind::Mod).chain(names(value, "plugins", Kind::Plugin))
        });
        // The logs may be of any Instance.
        let known = env
            .instances
            .iter()
            .flat_map(|instance| names_in(&instance.folder));
        let all: Vec<_> = listed.chain(known).collect();
        cleaner = cleaner.hiding(all);
    }
    let mut items: Vec<Item> = found
        .iter()
        .map(|(name, what, value)| Item {
            name: (*name).to_owned(),
            what: (*what).to_owned(),
            text: cleaner.json(value),
        })
        .collect();
    let folder = env.logs.as_deref();
    for (name, text) in folder.map_or_else(Vec::new, logs) {
        if cancel.is_cancelled() {
            return Err(Outcome::Cancelled);
        }
        items.push(Item {
            name: format!("logs/{name}"),
            what: "a run log, the end of a long one".to_owned(),
            text: cleaner.log(&text),
        });
    }
    Ok(items)
}

/// The bundle that `request` means, and its items.
fn work_out(
    env: &Env,
    sources: &Sources,
    request: &BundleRequest,
    progress: &mut dyn ProgressSink,
    cancel: &CancelToken,
) -> Result<(Bundle, Vec<Item>), Outcome<(), Failure>> {
    let out = request.out.as_deref().unwrap_or(Path::new(FILE));
    let file = target(out).map_err(|why| Outcome::Failed(Failure::refused(why)))?;
    let items = items(env, sources, request, progress, cancel)?;
    let bundle = Bundle {
        file: file.display().to_string(),
        hide_names: request.hide_names,
        items: items
            .iter()
            .map(|item| BundleItem {
                name: item.name.clone(),
                what: item.what.clone(),
                bytes: item.text.len() as u64,
            })
            .collect(),
    };
    Ok((bundle, items))
}

fn ended<T>(ended: Outcome<(), Failure>) -> Outcome<T, Failure> {
    match ended {
        Outcome::Failed(failure) => Outcome::Failed(failure),
        _ => Outcome::Cancelled,
    }
}

/// Whether `now` has the files that `planned` said. Their sizes may differ: a log grows while a question is open.
fn as_planned(planned: &Bundle, now: &Bundle) -> bool {
    planned.file == now.file
        && planned
            .items
            .iter()
            .map(|item| &item.name)
            .eq(now.items.iter().map(|item| &item.name))
}

const BUNDLE_HELP: &str = "Writes one zip with what others need to help you: the versions, the settings of Raul, the \
Mods and plugins of the Profile, what the Doctor found, and the logs of the last five runs, the last megabyte of each. \
The command first shows every file that goes in with its size, and asks; --yes does not ask and --dry-run only shows. \
Nothing is sent. No file of the game or of a Mod goes in. The home folder is written as ~, the name of your account is \
taken out of paths, and so are the Nexus key and what looks like a password. With --hide-names a word stands in for each \
Mod and plugin. A file that is there already is not replaced: exit code 2.";

const BUG_HELP: &str = "Says how to report a bug, step by step, with the address of the form and what the form asks \
for. It opens no browser, writes nothing and sends nothing.";

/// `report bundle`.
fn bundle(env: &Env) -> Result<Arc<dyn Job>, SpecError> {
    let spec = JobSpec::of::<BundleRequest, Bundle>(
        &["report", "bundle"],
        "Put what a bug report needs into one file.",
        BUNDLE_HELP,
        PAGE,
    )
    .path_param("out")
    .faces(Faces::only(Face::Cli).with(Face::Window))
    .changes(true)
    .finish()?;
    let sources = Arc::new(Sources::new(env)?);
    let (for_plan, for_apply) = (env.clone(), env.clone());
    let to_plan = Arc::clone(&sources);
    Ok(Arc::new(ChangingEntry::new(
        spec,
        move |request: &BundleRequest, progress, cancel| match work_out(
            &for_plan, &to_plan, request, progress, cancel,
        ) {
            Ok((bundle, _)) => {
                let mut changes = vec![format!("write {} with", bundle.file)];
                changes.extend(bundle.lines());
                Outcome::Completed(Planned {
                    changes,
                    data: bundle,
                })
            }
            Err(why) => ended(why),
        },
        move |request: BundleRequest, planned: Bundle, progress, cancel| {
            let (now, items) = match work_out(&for_apply, &sources, &request, progress, cancel) {
                Ok(found) => found,
                Err(why) => return ended(why),
            };
            if !as_planned(&planned, &now) {
                return Outcome::Failed(Failure::refused(
                    "the plan is out of date: other files would go in now. Nothing was written; make the plan again",
                ));
            }
            match write(Path::new(&now.file), &items) {
                Ok(()) => Outcome::Completed(now),
                Err(why) => Outcome::Failed(Failure::failed(why)),
            }
        },
        Bundle::text,
        clean,
    )))
}

/// The jobs and the groups of this family.
pub(crate) fn family(env: &Env) -> Result<Family, SpecError> {
    let bug = JobSpec::of::<BugRequest, BugReport>(
        &["report", "bug"],
        "Say how to report a bug.",
        BUG_HELP,
        PAGE,
    )
    .finish()?;
    Ok(Family::new()
        .group(&["report"], "Collect what a bug report needs.")
        .job(bundle(env)?)
        .job(Arc::new(Entry::new(
            bug,
            |_request: BugRequest, _progress, _cancel| {
                Outcome::<_, Failure>::Completed(BugReport::new())
            },
            BugReport::text,
            clean,
        ))))
}

#[cfg(test)]
mod tests {
    use raul_core::nexus::{KeySource, Secret};

    use super::*;
    use crate::instance::tests::World;
    use crate::seams::NexusKeys;

    const KEY: &str = "made-up-key-0123";

    #[derive(Debug)]
    struct Keys;

    impl NexusKeys for Keys {
        fn find(&self) -> Result<Option<(Secret, KeySource)>, Failure> {
            Ok(Secret::new(KEY).ok().map(|key| (key, KeySource::File)))
        }

        fn set(&self, _key: Secret) -> Result<(), Failure> {
            Err(Failure::refused("made up"))
        }

        fn clear(&self) -> Result<bool, Failure> {
            Ok(false)
        }
    }

    /// The made-up Instance, a key, and a log that says too much.
    fn world() -> World {
        let mut world = World::new();
        let logs = world.root().join("logs");
        std::fs::create_dir_all(&logs).unwrap();
        let home = homes().remove(0).display().to_string();
        let line = json!({
            "msg": format!("asked with {KEY}"), "path": format!("{home}/games"), "mod": "Alpha", "token": "abc"
        });
        std::fs::write(
            logs.join("20261225T000000-1.ndjson"),
            format!("{line}\n{{\"cut\": \"{home}/off"),
        )
        .unwrap();
        world.env.logs = Some(logs);
        world.env.nexus_keys = Some(Arc::new(Keys));
        world.env.settings_file = Some(world.root().join("config.toml"));
        world
    }

    fn inside(world: &World, request: &Value) -> (Vec<String>, String) {
        let done = world.ok(&["report", "bundle"], request.clone());
        let names = done.value["items"].as_array().unwrap().iter();
        let names = names
            .map(|item| item["name"].as_str().unwrap().to_owned())
            .collect();
        // The zip is packed, so the text comes from the items it was made of.
        let (_, items) = work_out(
            &world.env,
            &Sources::new(&world.env).unwrap(),
            &BundleRequest {
                out: Some(world.root().join("other.zip")),
                ..serde_json::from_value(request.clone()).unwrap()
            },
            &mut nvbase_jobs::NoProgress,
            &CancelToken::new(),
        )
        .unwrap();
        (names, items.into_iter().map(|item| item.text).collect())
    }

    #[test]
    fn the_plan_lists_every_file_and_the_zip_has_them() {
        let world = world();
        let out = world.root().join("report.zip");
        let request = json!({"out": out});
        let plan = world.plan(&["report", "bundle"], request.clone());
        assert!(plan.changes[0].starts_with("write "), "{:?}", plan.changes);
        assert!(plan.changes[6].starts_with("logs/20261225T000000-1.ndjson"));
        assert!(!out.exists());
        let (names, text) = inside(&world, &request);
        assert_eq!(
            names,
            [
                "versions.json",
                "config.json",
                "mods.json",
                "plugins.json",
                "doctor.json",
                "logs/20261225T000000-1.ndjson"
            ]
        );
        assert!(out.is_file());
        assert!(text.contains("Alpha.esp"));
        let why = world.refused(&["report", "bundle"], request);
        assert!(why.contains("is there already"), "{why}");
    }

    #[test]
    fn no_key_no_home_folder_and_no_hidden_name_is_in_a_bundle() {
        let world = world();
        let out = world.root().join("report.zip");
        let (_, text) = inside(&world, &json!({"out": out, "hide_names": true}));
        for home in homes() {
            assert!(!text.contains(home.to_str().unwrap()), "{text}");
        }
        for gone in [KEY, "\"abc\"", "Alpha", "Beta", "Gamma"] {
            assert!(!text.contains(gone), "{gone}: {text}");
        }
        assert!(text.contains("mod-") && text.contains("plugin-"));
        let packed = std::fs::read(&out).unwrap();
        let has = |word: &str| packed.windows(word.len()).any(|at| at == word.as_bytes());
        assert!(!has(KEY) && !has("Alpha"));
    }

    #[test]
    fn a_list_that_cannot_be_read_goes_in_as_what_went_wrong() {
        let mut world = world();
        std::fs::remove_file(world.folder().join("nvmod-instance.json")).unwrap();
        let out = world.root().join("broken.zip");
        let (names, text) = inside(&world, &json!({"out": out}));
        assert_eq!(names.len(), 6);
        assert!(text.contains("\"error\""), "{text}");
        world.env.instances.clear();
        world.env.current_instance = None;
        let out = world.root().join("none.zip");
        let (names, _) = inside(&world, &json!({"out": out}));
        assert_eq!(names.len(), 3, "a report without an Instance: {names:?}");
        let why = world.refused(&["report", "bundle"], json!({"instance": "nobody"}));
        assert!(why.contains("nobody"), "{why}");
    }

    #[test]
    fn a_bug_is_reported_by_the_person_at_the_address_that_is_shown() {
        let world = World::empty();
        let done = world.ok(&["report", "bug"], json!({}));
        assert!(done.text.contains(FORM), "{}", done.text);
        assert!(done.text.contains("raul report bundle"), "{}", done.text);
        assert_eq!(done.value["address"], FORM);
        let form = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../.github/ISSUE_TEMPLATE")
            .join(FORM.rsplit('=').next().unwrap());
        assert!(form.is_file(), "the form is in the repository");
    }
}
