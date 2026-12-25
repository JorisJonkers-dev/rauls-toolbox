// SPDX-License-Identifier: GPL-3.0-only

//! New Instances through `raul instance init`, and one job that is made up.

#[cfg(test)]
use std::path::PathBuf;

use nvbase_jobs::{FailureKind, NoProgress};
use raul_job::Done;
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::json;

use super::*;
use crate::config_file::{FILE_NAME, env_from, parse};
use crate::instance::names_instance;
use crate::instance::tests::World;

const INIT: &[&str] = &["instance", "init"];

/// A machine on which Raul never ran: a copy of the game, and no settings file yet.
pub(crate) fn never_seen() -> World {
    let mut world = World::empty();
    world.env.settings_file = Some(world.root().join("config").join(FILE_NAME));
    read_again(&mut world);
    world
}

/// Reads the settings, as each start of a program does.
pub(crate) fn read_again(world: &mut World) {
    let settings = parse(&settings(world)).unwrap();
    let now = env_from(&settings, None, None, None);
    world.env.instances = now.instances;
    world.env.current_instance = now.current_instance;
}

/// The text of the settings file, empty when there is none.
pub(crate) fn settings(world: &World) -> String {
    let file = world.env.settings_file.as_ref().unwrap();
    std::fs::read_to_string(file).unwrap_or_default()
}

/// The names in the settings, and the current one.
pub(crate) fn listed(world: &World) -> (Vec<String>, Option<String>) {
    let settings = parse(&settings(world)).unwrap();
    let names = settings.instances.into_keys().collect();
    (names, settings.current_instance)
}

fn new(world: &World, name: &str, folder: &Path) -> Value {
    json!({"instance": name, "folder": folder, "game": world.game()})
}

fn named(name: &str) -> (Vec<String>, Option<String>) {
    (vec![name.to_owned()], Some(name.to_owned()))
}

#[test]
fn a_new_instance_goes_into_the_settings_when_it_is_made_and_the_plan_says_so() {
    let mut world = never_seen();
    let folder = world.root().join("instances").join("fnv");
    let plan = world.plan(INIT, new(&world, "fnv", &folder));
    let file = world.root().join("config").join(FILE_NAME);
    assert_eq!(
        plan.changes[0],
        format!(
            "add the Instance `fnv` in {} to the settings ({}), as the current one",
            folder.display(),
            file.display()
        )
    );
    assert!(plan.changes[1].starts_with("make the Instance `fnv` in "));
    assert_eq!(plan.changes.len(), 2);
    let Outcome::Completed(done) = world.apply(INIT, plan) else {
        panic!("not applied");
    };
    assert_eq!(done.value["name"], "fnv");
    assert!(folder.join("mods").is_dir());
    assert_eq!(listed(&world), named("fnv"));
    // The next command knows it by its name, and without one.
    read_again(&mut world);
    assert_eq!(world.env.resolve_instance(None).unwrap().folder, folder);
    world.ok(&["profile", "create"], json!({"instance": "fnv"}));
    // Another one joins it.
    let second = world.root().join("instances").join("second");
    world.ok(INIT, new(&world, "second", &second));
    let (names, current) = listed(&world);
    assert_eq!(names, ["fnv", "second"]);
    assert_eq!(current.as_deref(), Some("second"));
}

#[test]
fn an_import_makes_a_new_instance_in_a_folder_too() {
    let imported = World::new();
    let world = never_seen();
    let request = json!({
        "instance": "fnv", "folder": world.root().join("fnv"), "mo2": imported.root().join("mo2"), "game": world.game()
    });
    let import = &["instance", "import-mo2"];
    let plan = world.plan(import, request.clone());
    assert!(plan.changes[0].starts_with("add the Instance `fnv` in "));
    assert!(plan.changes[1].starts_with("import the Profile `Default` "));
    world.ok(import, request);
    assert_eq!(listed(&world), named("fnv"));
    assert!(world.root().join("fnv").join("mods").join("Alpha").is_dir());
}

#[test]
fn a_folder_that_cannot_be_the_one_of_a_new_instance_is_refused_before_anything_is_written() {
    let mut world = never_seen();
    let root = world.root();
    let made = root.join("instances").join("made");
    world.ok(INIT, new(&world, "made", &made));
    read_again(&mut world);
    std::fs::create_dir(root.join("full")).unwrap();
    std::fs::write(root.join("full").join("notes.txt"), "mine").unwrap();
    for (name, folder, why) in [
        ("made", root.join("x"), "already an Instance `made`"),
        ("new", made.clone(), "already the Instance `made`"),
        ("new", made.join("mods"), "inside the Instance `made`"),
        ("new", root.join("instances"), "`made` is inside"),
        ("new", root.join("game").join("new"), "inside the base copy"),
        ("new", root.join("full"), "already exists"),
        (" new", root.join("x"), "cannot be the name"),
    ] {
        let said = world.refused(INIT, new(&world, name, &folder));
        assert!(said.contains(why), "{said}");
    }
    assert_eq!(listed(&world), named("made"));
}

#[test]
fn a_name_that_the_settings_do_not_know_is_refused_with_the_way_to_a_new_instance() {
    let mut world = never_seen();
    let said = world.refused(INIT, json!({"instance": "fnv", "game": world.game()}));
    assert!(
        said.starts_with("no Instance is called `fnv` (known: none). "),
        "{said}"
    );
    let way = |name: &str| {
        let folder = world.root().join(format!("raul-{name}"));
        format!("--instance \"{name}\" --folder \"{}\"", folder.display())
    };
    assert!(said.ends_with(&way("fnv")), "{said}");
    let said = world.refused(INIT, json!({"game": world.game()}));
    assert!(said.ends_with(&way("main")), "{said}");
    // What it offers is taken.
    let offer =
        json!({"instance": "main", "folder": world.root().join("raul-main"), "game": world.game()});
    assert_eq!(world.plan(INIT, offer).changes.len(), 2);
    let nowhere = json!({"instance": "fnv", "game": world.root().join("none")});
    let said = world.refused(INIT, nowhere);
    assert!(said.ends_with("--folder \"<folder>\""), "{said}");
    // With several and none chosen, the choice is what is missing.
    let known = |name: &str| KnownInstance {
        name: name.to_owned(),
        folder: world.root().join(name),
    };
    world.env.instances = vec![known("one"), known("two")];
    let said = world.refused(INIT, json!({"game": world.game()}));
    assert!(!said.contains("--folder"), "{said}");
    world.env.settings_problem = Some("bad".to_owned());
    world.env.instances = Vec::new();
    let said = world.refused(INIT, json!({"game": world.game()}));
    assert!(said.ends_with("cannot be read: bad"), "{said}");
}

#[test]
fn a_folder_without_a_name_does_not_fit() {
    let world = never_seen();
    let request = json!({"folder": world.root().join("fnv"), "game": world.game()});
    let Outcome::Failed(failure) = world.run(INIT, request) else {
        panic!("it has no name");
    };
    assert_eq!(failure.kind, FailureKind::Invalid);
    assert!(failure.summary.contains("--instance <name>"), "{failure}");
}

#[test]
fn an_instance_that_could_not_be_made_leaves_the_settings_as_they_were() {
    let world = never_seen();
    let file = world.env.settings_file.clone().unwrap();
    // A file is in the way, which only the one who makes the folder finds out.
    std::fs::write(world.root().join("file"), "").unwrap();
    let request = new(&world, "fnv", &world.root().join("file").join("fnv"));
    let fails = |request: &Value| match world.run(INIT, request.clone()) {
        Outcome::Failed(failure) => assert_eq!(failure.kind, FailureKind::Failed, "{failure}"),
        other => panic!("it was made: {other:?}"),
    };
    fails(&request);
    assert!(!file.exists(), "there was none before");
    let mine = "# mine\n[game]\nnewvegas = '/x' # here\n";
    std::fs::write(&file, mine).unwrap();
    fails(&request);
    assert_eq!(settings(&world), mine);
    // A stop before the work leaves them as well.
    let stopped = CancelToken::new();
    stopped.cancel();
    let good = new(&world, "fnv", &world.root().join("fnv"));
    let ended = world.job(INIT).run(good, &mut NoProgress, &stopped);
    assert_eq!(ended, Outcome::Cancelled);
    assert_eq!(settings(&world), mine);
}

#[test]
fn two_that_are_made_at_once_never_lose_the_settings_of_each_other() {
    let world = never_seen();
    for round in 0..6 {
        let names = ["a", "b"].map(|name| format!("{name}{round}"));
        let folder = |name: &str| world.root().join("instances").join(name);
        let made: Vec<bool> = std::thread::scope(|scope| {
            let run = |name: &String| {
                let request = new(&world, name, &folder(name));
                let job = world.job(INIT);
                scope.spawn(move || {
                    matches!(
                        job.run(request, &mut NoProgress, &CancelToken::new()),
                        Outcome::Completed(_)
                    )
                })
            };
            let running = [run(&names[0]), run(&names[1])];
            running.map(|one| one.join().unwrap()).to_vec()
        });
        assert!(made.contains(&true), "one of them is made");
        for (name, made) in names.iter().zip(made) {
            assert_eq!(listed(&world).0.contains(name), made, "{name}");
            assert_eq!(folder(name).exists(), made, "{name}");
        }
    }
}

#[derive(Debug, Serialize, Deserialize, JsonSchema)]
struct Make {
    /// The Instance.
    instance: Option<String>,
    /// Its folder.
    folder: Option<PathBuf>,
    /// Whether it is stopped, and does not fail.
    stopped: bool,
}

names_instance!(Make);

impl MakesInstance for Make {
    fn folder(&self) -> Option<&Path> {
        self.folder.as_deref()
    }

    fn game(&self) -> Option<&Path> {
        None
    }
}

#[derive(Debug, Serialize, JsonSchema)]
struct Made {}

/// A job that ends without an Instance after somebody else has changed the settings.
fn disturbed(world: &World) -> Arc<dyn Job> {
    let spec = JobSpec::of::<Make, Made>(&["make"], "Makes.", "Makes one.", "page")
        .changes(true)
        .finish()
        .unwrap();
    let file = world.env.settings_file.clone().unwrap();
    on_new_instance(
        &world.env,
        spec,
        is_there,
        |_, _: &Make, _, _| {
            Outcome::Completed(Planned {
                changes: vec!["make it".to_owned()],
                data: (),
            })
        },
        move |_, request: Make, (), _, _| {
            let text = std::fs::read_to_string(&file).unwrap();
            std::fs::write(&file, format!("{text}# more\n")).unwrap();
            if request.stopped {
                return Outcome::Cancelled;
            }
            Outcome::<Made, _>::Failed(Failure::failed("made up"))
        },
        |_| String::new(),
        |_| Verdict::Clean,
    )
    .unwrap()
}

#[test]
fn a_change_of_the_settings_meanwhile_stays_and_the_player_hears_what_is_left() {
    let world = never_seen();
    let job = disturbed(&world);
    let run = |name: &str, stopped| -> (Outcome<Done, Failure>, Vec<String>) {
        let folder = world.root().join(name);
        let request = json!({"instance": name, "folder": folder, "stopped": stopped});
        let mut said = Vec::new();
        let mut progress = |event: &Event| said.push(event.label.clone());
        let ended = job.run(request, &mut progress, &CancelToken::new());
        (ended, said)
    };
    let (Outcome::Failed(failure), _) = run("one", false) else {
        panic!("it was made");
    };
    let still = "the settings still name the Instance `one`, which is not made: ";
    assert!(failure.summary.starts_with("made up\n"), "{failure}");
    assert!(failure.summary.contains(still), "{failure}");
    let (ended, said) = run("two", true);
    assert_eq!(ended, Outcome::Cancelled);
    assert!(said[0].contains("the Instance `two`"), "{said:?}");
    assert!(settings(&world).contains("# more"));
}
