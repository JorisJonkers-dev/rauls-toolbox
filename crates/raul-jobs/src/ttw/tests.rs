// SPDX-License-Identifier: GPL-3.0-only

use std::sync::Arc;

use nvbase_jobs::FailureKind;
use nvmod_testkit::BaseBuilder;
use nvplay_testkit::InstallTree;
use raul_job::{Done, ExitCode, Job, Plan, Shell, Verdict};
use serde_json::{Value, json};
use ttwright_testkit::{Fixture, Manifest, mpi_package, write};

use super::*;
use crate::env::KnownInstance;
use crate::on_instance::tests::World;

/// A synthetic package and a Fallout 3 copy of ttwright's fixture, a synthetic New Vegas, and an Instance on it.
struct Machine {
    made: Fixture,
    env: Env,
}

/// The package of ttwright's fixture without its checks of the free space and of the game copy.
fn manifest() -> Manifest {
    let mut manifest = Fixture::manifest();
    manifest.set("Checks", json!([]));
    manifest
}

/// A download that did not finish.
fn half_a_package() -> Vec<u8> {
    let mut package = mpi_package(&manifest().build(), &[]);
    package.truncate(package.len() / 2);
    package
}

impl Machine {
    fn new(label: &str, manifest: &Manifest) -> Self {
        let made = Fixture::with_manifest(label, manifest);
        let (base, folder) = (made.dir.join("New Vegas"), made.dir.join("instance"));
        BaseBuilder::steam().write(&base);
        let request = nvmod_api::init::CreateRequest {
            instance: folder.clone(),
            base,
        };
        nvmod_api::init::create(&request, &mut nvmod_api::NoProgress, &CancelToken::new()).unwrap();
        let env = Env {
            instances: vec![KnownInstance {
                name: "main".to_owned(),
                folder,
            }],
            ..crate::on_instance::tests::env(&Arc::new(World::default()), "main")
        };
        Self { made, env }
    }

    fn folder(&self) -> PathBuf {
        self.made.dir.join("instance")
    }

    fn place(&self) -> verify::Place {
        verify::Place::of(&self.env.instances[0], None)
    }

    /// A download that holds `package`, a `.mpi`.
    fn download(&self, package: &[u8]) -> PathBuf {
        let download = self.made.dir.join("Synthetic download.zip");
        nvmod_testkit::ZipBuilder::new()
            .file("Synthetic.mpi", package)
            .write(&download);
        download
    }

    fn install(&self) -> Arc<dyn Job> {
        install::install(&self.env).unwrap()
    }

    fn request(&self) -> Value {
        json!({"package": self.made.mpi, "fallout3": self.made.fallout3})
    }
}

fn run(job: &dyn Job, request: Value) -> Outcome<Done, Failure> {
    job.run(request, &mut NoProgress, &CancelToken::new())
}

fn done(outcome: Outcome<Done, Failure>) -> Done {
    match outcome {
        Outcome::Completed(done) => done,
        other => panic!("did not complete: {other:?}"),
    }
}

fn failure(outcome: Outcome<impl std::fmt::Debug, Failure>) -> Failure {
    match outcome {
        Outcome::Failed(failure) => failure,
        other => panic!("did not fail: {other:?}"),
    }
}

fn plan(job: &dyn Job, request: Value) -> Outcome<Plan, Failure> {
    job.plan(request, &mut NoProgress, &CancelToken::new())
}

#[test]
fn every_help_text_is_plain_and_a_path_is_never_taken_from_a_tool() {
    let family = family(&Env::default()).unwrap();
    let mut commands: Vec<String> = family.jobs.iter().map(|job| job.spec().command()).collect();
    commands.sort();
    assert_eq!(
        commands,
        ["ttw extract", "ttw inspect", "ttw install", "ttw verify"]
    );
    for job in &family.jobs {
        let spec = job.spec();
        assert!(
            !spec.help.contains(['\\', '\n']) && !spec.help.contains("  "),
            "{}",
            spec.help
        );
        for param in spec.params_for(raul_job::Face::Mcp) {
            let path = param.kind == raul_job::ParamKind::Path;
            assert!(
                !path || !spec.faces.contains(raul_job::Face::Mcp),
                "{}",
                param.name
            );
        }
    }
}

#[test]
fn an_install_says_what_it_will_do_and_then_makes_one_mod_and_leaves_the_games_alone() {
    let machine = Machine::new("jobs-install", &manifest());
    let job = machine.install();
    let Outcome::Completed(planned) = plan(job.as_ref(), machine.request()) else {
        panic!("no plan");
    };
    let text = planned.text();
    assert!(text.contains("Tale of Two Wastelands 3.4.0"), "{text}");
    assert!(text.contains("enabled in no Profile yet"), "{text}");
    assert!(
        !machine.folder().join(".raul/ttw").exists(),
        "a plan writes nothing"
    );
    let mut seen = Vec::new();
    let mut progress = |event: &nvbase_jobs::Event| seen.push(event.label.clone());
    let made = done(job.apply(planned, &mut progress, &CancelToken::new()));
    assert_eq!(made.verdict, Verdict::Clean);
    assert_eq!(made.value["mod_name"], "Tale of Two Wastelands");
    assert_eq!(made.value["version"], "3.4.0");
    assert!(
        machine
            .folder()
            .join("mods/Tale of Two Wastelands")
            .is_dir()
    );
    assert!(
        !machine.folder().join(".raul/ttw").exists(),
        "the work folder is gone"
    );
    for label in [
        "checking the game copies",
        "making the files",
        "adding the Mod",
    ] {
        assert!(seen.iter().any(|event| event == label), "{label}: {seen:?}");
    }
    // A second one is refused: the Mod is there.
    let why = failure(plan(job.as_ref(), machine.request()));
    assert_eq!(why.kind, FailureKind::Refused);
    assert!(why.summary.contains("already has a Mod"), "{}", why.summary);
}

#[test]
fn a_package_of_another_version_or_with_unknown_needs_is_refused_by_the_plan_and_by_inspect() {
    let mut other = Manifest::new("Tale of Two Wastelands", "9.9");
    other.location("Destination", 0, "%DESTINATION%");
    let machine = Machine::new("jobs-version", &other);
    let why = failure(plan(machine.install().as_ref(), machine.request()));
    assert_eq!(why.kind, FailureKind::Refused);
    assert!(why.summary.contains("version 9.9"), "{}", why.summary);

    let inspect = package::inspect().unwrap();
    let looked = done(run(inspect.as_ref(), json!({"package": machine.made.mpi})));
    assert_eq!(looked.verdict, Verdict::Problem);
    assert_eq!(looked.value["version"], "9.9");
    assert!(
        looked.text.contains("does not install this package"),
        "{}",
        looked.text
    );
}

#[test]
fn a_supported_package_is_described_from_its_manifest() {
    let machine = Machine::new("jobs-inspect", &manifest());
    let inspect = package::inspect().unwrap();
    let looked = done(run(inspect.as_ref(), json!({"package": machine.made.mpi})));
    assert_eq!(looked.verdict, Verdict::Clean, "{}", looked.text);
    assert_eq!(looked.value["title"], "Tale of Two Wastelands");
    assert_eq!(looked.value["author"], "synthetic");
    assert_eq!(looked.value["files"], 6);
    assert_eq!(looked.value["games"], json!(["Fallout 3"]));
    assert_eq!(looked.value["problems"], json!([]));
}

#[test]
fn a_damaged_package_fails_a_check_and_something_else_is_a_refusal() {
    let machine = Machine::new("jobs-damaged", &manifest());
    write(&machine.made.mpi, &half_a_package());
    let inspect = package::inspect().unwrap();
    let extract = package::extract().unwrap();
    let into = machine.made.dir.join("unpacked");
    let package = &machine.made.mpi;
    for damaged in [
        failure(plan(machine.install().as_ref(), machine.request())),
        failure(run(inspect.as_ref(), json!({"package": package}))),
        failure(run(
            extract.as_ref(),
            json!({"package": package, "into": into}),
        )),
    ] {
        assert_eq!(damaged.kind, FailureKind::Corrupt, "{}", damaged.summary);
        assert!(
            damaged.summary.contains("download the package again"),
            "{}",
            damaged.summary
        );
    }
    assert!(!into.exists());
    let code = ExitCode::of_outcome(&run(inspect.as_ref(), json!({"package": package})));
    assert_eq!(code.code(), 3);

    let note = machine.made.dir.join("note.txt");
    write(&note, b"text");
    let why = failure(run(inspect.as_ref(), json!({"package": note})));
    assert_eq!(why.kind, FailureKind::Refused);
}

#[test]
fn extract_makes_a_new_folder_and_refuses_one_that_is_there() {
    let machine = Machine::new("jobs-extract", &manifest());
    let extract = package::extract().unwrap();
    let into = machine.made.dir.join("unpacked");
    let request = json!({"package": machine.made.mpi, "into": into});
    let made = done(run(extract.as_ref(), request.clone()));
    assert_eq!(made.value["folder"], json!(into));
    assert!(into.join("new.txt").is_file());
    assert_eq!(
        failure(run(extract.as_ref(), request)).kind,
        FailureKind::Refused
    );
    // What was unpacked can be looked into like the package.
    let inspect = package::inspect().unwrap();
    let looked = done(run(inspect.as_ref(), json!({"package": into})));
    assert_eq!(looked.value["version"], "3.4.0");
}

#[test]
fn an_install_that_stops_is_found_by_verify_and_the_next_plan_says_what_becomes_of_it() {
    let machine = Machine::new("jobs-stopped", &manifest());
    // What an install leaves that failed after three files.
    let made = machine.folder().join(".raul/ttw/out");
    write(&made.join("loose.txt"), b"synthetic");
    let journal = ttwright_api::Journal::open(&made, "package", "inputs", false).unwrap();
    for asset in 0..3 {
        journal.record_asset(asset);
    }
    // A program that was killed says no reason, and its install is found all the same.
    journal.flush().unwrap();
    let killed = verify::unfinished(&machine.place()).unwrap();
    assert_eq!((killed.files, killed.reason.len()), (3, 0));
    journal
        .record_stop(ErrorCode::AssetFailed, "the disk is full")
        .unwrap();

    let verify = verify::verify(machine.env.clone()).unwrap();
    let found = done(run(
        verify.as_ref(),
        json!({"fallout3": machine.made.fallout3}),
    ));
    assert_eq!(found.verdict, Verdict::Unverified);
    assert_eq!(found.value["unfinished"]["instance"], "main");
    assert_eq!(found.value["unfinished"]["files"], 3);
    assert_eq!(
        found.value["unfinished"]["reason"],
        json!(["the disk is full"])
    );
    assert!(
        found.text.contains("raul ttw install --resume"),
        "{}",
        found.text
    );

    let lines = |resume: bool| {
        let mut request = machine.request();
        request["resume"] = json!(resume);
        match plan(machine.install().as_ref(), request) {
            Outcome::Completed(plan) => plan.changes,
            other => panic!("no plan: {other:?}"),
        }
    };
    assert!(lines(true)[0].starts_with("go on with the install that stopped"));
    assert!(lines(false)[0].starts_with("remove what an install that stopped has made"));
}

#[test]
fn verify_names_the_missing_files_of_a_copy_and_a_game_that_was_not_found() {
    let machine = Machine::new("jobs-verify", &manifest());
    let verify = verify::verify(machine.env.clone()).unwrap();
    let copy = machine.made.dir.join("copy");
    for file in [
        "Fallout3.esm",
        "fallout - meshes.bsa",
        "Fallout - Textures.bsa",
    ] {
        write(&copy.join("Data").join(file), b"synthetic");
    }
    let found = done(run(verify.as_ref(), json!({"fallout3": copy})));
    assert_eq!(found.verdict, Verdict::Unverified);
    let games = &found.value["games"];
    assert_eq!(
        games[0]["problems"],
        json!(["Data/Fallout - Voices.bsa is missing"])
    );
    // A temporary folder has two names on macOS and Windows: `/var` is a link there, and `RUNNER~1` a short name.
    let real = |folder: &Path| folder.canonicalize().expect("the folder is there");
    assert_eq!(
        real(Path::new(games[1]["folder"].as_str().expect("a folder"))),
        real(&machine.made.dir.join("New Vegas"))
    );

    let nothing = verify::verify(Env::default()).unwrap();
    let found = done(run(nothing.as_ref(), json!({})));
    assert!(
        found.text.contains("no copy of Fallout 3 was found"),
        "{}",
        found.text
    );
    let why = failure(run(nothing.as_ref(), json!({"instance": "x"})));
    assert_eq!(why.kind, FailureKind::Refused);
}

#[test]
fn a_copy_is_only_chosen_when_there_is_one() {
    let dir = tempfile::tempdir().unwrap();
    let copies = ["a", "b"].map(|name| {
        InstallTree::new(dir.path().join(name))
            .executable(Game::Fallout3, [1, 7, 0, 3])
            .write()
            .root
    });
    let known = |folders: &[PathBuf]| Env {
        known_game_folders: folders.to_vec(),
        ..Env::default()
    };
    let choose = |env: &Env| only_copy(env, Game::Fallout3, "--fallout3");
    assert_eq!(choose(&known(&copies[..1])).unwrap(), copies[0]);
    // The settings are asked before the usual places, so another copy in one of those is no reason to refuse.
    let mut both = known(&copies[..1]);
    let other = copies[1].clone();
    both.places = Some(nvplay_install::Places {
        extra: vec![other.clone()],
        ..nvplay_install::Places::new(nvplay_install::Platform::Linux, &dir.path().join("home"))
    });
    assert_eq!(choose(&both).unwrap(), copies[0]);
    both.known_game_folders.clear();
    assert_eq!(choose(&both).unwrap(), other);
    let why = choose(&known(&copies)).unwrap_err().summary;
    assert!(
        why.contains("2 copies of Fallout 3") && why.contains("--fallout3"),
        "{why}"
    );
    assert!(only_copy(&known(&copies), Game::NewVegas, "--new-vegas").is_err());
}

#[test]
fn the_download_is_planned_from_its_list_of_names_and_named_when_someone_looks_into_it() {
    let machine = Machine::new("jobs-download", &manifest());
    let download = machine.download(&mpi_package(&manifest().build(), &[]));
    let mut request = machine.request();
    request["package"] = json!(download);
    let Outcome::Completed(planned) = plan(machine.install().as_ref(), request) else {
        panic!("no plan");
    };
    assert!(
        planned.changes[0].starts_with("unpack `Synthetic.mpi`"),
        "{:?}",
        planned.changes
    );
    let inspect = package::inspect().unwrap();
    let why = failure(run(inspect.as_ref(), json!({"package": download})));
    assert!(why.summary.contains("`Synthetic.mpi`"), "{}", why.summary);
}

#[test]
fn the_mod_goes_into_the_profile_that_the_instance_has_and_a_profile_it_lacks_is_refused() {
    let machine = Machine::new("jobs-profile", &manifest());
    let create = nvmod_api::profile::CreateRequest {
        instance: machine.folder(),
        name: Some("Wasteland".to_owned()),
    };
    nvmod_api::profile::create(&create, &mut nvmod_api::NoProgress, &CancelToken::new()).unwrap();
    let made = done(run(machine.install().as_ref(), machine.request()));
    assert_eq!(made.value["profile"], "Wasteland");
    assert_eq!(made.value["warnings"], json!([]));
    assert!(
        made.text.contains("enabled in the Profile `Wasteland`"),
        "{}",
        made.text
    );

    let other = Machine::new("jobs-no-profile", &manifest());
    let mut request = other.request();
    request["profile"] = json!("Nope");
    let why = failure(plan(other.install().as_ref(), request));
    assert_eq!(why.kind, FailureKind::Refused);
    assert!(why.summary.contains("Nope"), "{}", why.summary);
}

#[test]
fn a_damaged_package_in_a_download_is_found_after_the_plan_and_nothing_is_installed() {
    let machine = Machine::new("jobs-download-damaged", &manifest());
    let mut request = machine.request();
    request["package"] = json!(machine.download(&half_a_package()));
    let why = failure(run(machine.install().as_ref(), request));
    assert_eq!(why.kind, FailureKind::Corrupt, "{}", why.summary);
    assert!(
        why.summary.contains("download the package again"),
        "{}",
        why.summary
    );
    assert!(
        !machine
            .folder()
            .join("mods/Tale of Two Wastelands")
            .exists()
    );
}

#[test]
fn a_stop_is_a_stop_and_says_that_the_install_can_go_on() {
    let machine = Machine::new("jobs-cancel", &manifest());
    let job = machine.install();
    let Outcome::Completed(planned) = plan(job.as_ref(), machine.request()) else {
        panic!("no plan");
    };
    let cancel = CancelToken::new();
    let mut last = String::new();
    // The person stops it while the files are made.
    let mut progress = |event: &nvbase_jobs::Event| {
        if event.label == "making the files" {
            cancel.cancel();
        }
        last.clone_from(&event.label);
    };
    assert_eq!(
        job.apply(planned, &mut progress, &cancel),
        Outcome::Cancelled
    );
    assert!(last.contains("raul ttw install --resume"), "{last}");
    assert!(
        !machine
            .folder()
            .join("mods/Tale of Two Wastelands")
            .exists()
    );
    let mut request = machine.request();
    request["resume"] = json!(true);
    assert_eq!(done(run(job.as_ref(), request)).verdict, Verdict::Clean);
}

#[test]
fn a_failed_install_keeps_its_warnings_and_says_how_to_go_on_only_when_it_can() {
    let reason = |resumable| install::reason("no".to_owned(), &["odd".to_owned()], resumable);
    assert_eq!(reason(false), "no\nwarning: odd");
    assert_eq!(
        reason(true),
        "no\nwarning: odd\n`raul ttw install --resume` goes on with this install, once the cause is gone"
    );
}

/// A package of `made up` files, one from the game or the folder that `value` names, read as the location `name`.
fn package_from(machine: &Machine, name: &str, value: &str) -> PathBuf {
    let mut asks = Manifest::new("Synthetic pack", "1.0");
    let from = asks.location(name, 0, value);
    let to = asks.location("Destination", 0, "%DESTINATION%");
    asks.asset(0, "", from, to, "textures\\a.dds", None);
    let package = machine.made.dir.join("Pack.mpi");
    write(&package, &mpi_package(&asks.build(), &[]));
    package
}

#[test]
fn a_folder_gets_the_files_as_they_are_and_no_instance_is_touched() {
    let machine = Machine::new("jobs-folder", &manifest());
    let job = machine.install();
    let into = machine.made.dir.join("plain");
    let mut request = machine.request();
    request["folder"] = json!(into);
    let Outcome::Completed(planned) = plan(job.as_ref(), request.clone()) else {
        panic!("no plan");
    };
    assert!(
        planned.text().contains("no Mod is made") && !planned.text().contains("New Vegas"),
        "{}",
        planned.text()
    );
    assert!(!into.exists(), "a plan writes nothing");
    let made = done(job.apply(planned, &mut NoProgress, &CancelToken::new()));
    assert_eq!(made.value["folder"], json!(into));
    assert_eq!(made.value["mod_name"], Value::Null);
    assert_eq!(made.value["files"], 6);
    assert!(into.join("renamed.txt").is_file());
    assert!(
        !into.join(".raul").exists(),
        "nothing of the work is left in the folder"
    );
    assert!(
        !machine
            .folder()
            .join("mods/Tale of Two Wastelands")
            .exists()
    );
    // The files of a person that are in the way stay.
    let why = failure(plan(job.as_ref(), request.clone()));
    assert_eq!(why.kind, FailureKind::Refused);
    assert!(why.summary.contains("holds other files"), "{}", why.summary);
    // Nothing goes into a game, which is only read.
    let mut within = request.clone();
    within["folder"] = json!(machine.made.fallout3.join("New"));
    let why = failure(plan(job.as_ref(), within));
    assert!(
        why.summary.contains("inside the Fallout 3 folder"),
        "{}",
        why.summary
    );
    let mut within = request.clone();
    within["folder"] = json!(machine.folder().join("mods/New"));
    let why = failure(plan(job.as_ref(), within));
    assert!(
        why.summary.contains("inside the Instance in"),
        "{}",
        why.summary
    );
    request["instance"] = json!("main");
    let why = failure(plan(job.as_ref(), request));
    assert_eq!(why.kind, FailureKind::Invalid);
}

#[test]
fn a_location_that_cannot_be_read_is_refused_before_a_download_is_unpacked() {
    let machine = Machine::new("jobs-location", &manifest());
    let mut request = machine.request();
    request["package"] = json!(machine.download(&mpi_package(
        &manifest().build(),
        &[("new.txt", b"new synthetic file")]
    )));
    request["location"] = json!(["Texture Source"]);
    let why = failure(plan(machine.install().as_ref(), request));
    assert_eq!(why.kind, FailureKind::Invalid);
    assert!(why.summary.contains("NAME=PATH"), "{}", why.summary);
}

#[test]
fn a_folder_takes_the_download_too_and_an_install_that_stopped_there_goes_on() {
    let machine = Machine::new("jobs-folder-stop", &manifest());
    let job = machine.install();
    let into = machine.made.dir.join("plain");
    let mut request = machine.request();
    request["folder"] = json!(into);
    request["package"] = json!(machine.download(&mpi_package(
        &manifest().build(),
        &[
            ("new.txt", b"new synthetic file"),
            (
                "patched.bin.xd3",
                &ttwright_testkit::vcdiff(
                    ttwright_testkit::PATCH_SOURCE,
                    ttwright_testkit::PATCH_TARGET
                )
            ),
        ]
    )));
    // A download says no needs before it is unpacked, so the other game is asked for as well.
    request["new_vegas"] = json!(machine.made.dir.join("New Vegas"));
    let cancel = CancelToken::new();
    let mut progress = |event: &nvbase_jobs::Event| {
        if event.label == "making the files" {
            cancel.cancel();
        }
    };
    assert_eq!(
        job.run(request.clone(), &mut progress, &cancel),
        Outcome::Cancelled
    );
    let verify = verify::verify(machine.env.clone()).unwrap();
    let asked = json!({"fallout3": machine.made.fallout3, "folder": into});
    let found = done(run(verify.as_ref(), asked.clone()));
    assert_eq!(found.value["unfinished"]["folder"], json!(into));
    assert_eq!(found.value["unfinished"]["instance"], Value::Null);
    assert!(
        found
            .text
            .contains("`raul ttw install` with `--folder` and `--resume`"),
        "{}",
        found.text
    );
    // Without `--resume` the files of another package would come between those that are there.
    let why = failure(plan(job.as_ref(), request.clone()));
    assert!(
        why.summary.contains("holds an install that stopped"),
        "{}",
        why.summary
    );
    request["resume"] = json!(true);
    assert_eq!(
        done(run(job.as_ref(), request)).value["title"],
        "Tale of Two Wastelands"
    );
    assert!(!into.join(".raul").exists());
    assert_eq!(
        done(run(verify.as_ref(), asked)).value["unfinished"],
        Value::Null
    );
}

#[test]
fn a_package_that_needs_oblivion_takes_its_folder() {
    let machine = Machine::new("jobs-oblivion", &manifest());
    let package = package_from(&machine, "Oblivion Data", "%TES4DATA%");
    let oblivion = machine.made.dir.join("Oblivion");
    write(&oblivion.join("Data/textures/a.dds"), b"synthetic");
    let inspect = package::inspect().unwrap();
    let looked = done(run(inspect.as_ref(), json!({"package": package})));
    assert_eq!(looked.value["games"], json!(["Oblivion"]));
    assert_eq!(looked.verdict, Verdict::Clean, "{}", looked.text);

    let into = machine.made.dir.join("plain");
    let mut request = json!({"package": package, "folder": into});
    let why = failure(plan(machine.install().as_ref(), request.clone()));
    assert_eq!(why.kind, FailureKind::Refused);
    assert!(why.summary.contains("--oblivion"), "{}", why.summary);
    // Neither of the two other games is asked for: the package does not read them.
    request["oblivion"] = json!(oblivion);
    let made = done(run(machine.install().as_ref(), request));
    assert_eq!(made.value["title"], "Synthetic pack");
    assert!(into.join("textures/a.dds").is_file());
}

#[test]
fn a_folder_that_the_package_asks_for_by_name_is_named_on_the_command_line() {
    let machine = Machine::new("jobs-location", &manifest());
    let package = package_from(&machine, "Texture Source", "%TEXTURE_SOURCE%");
    let source = machine.made.dir.join("source");
    write(&source.join("textures/a.dds"), b"synthetic");
    let mut request = json!({"package": package, "folder": machine.made.dir.join("plain")});
    let why = failure(plan(machine.install().as_ref(), request.clone()));
    let option = install::location_option("Texture Source", Shell::here());
    assert!(option.contains("Texture Source=PATH"), "{option}");
    assert!(why.summary.contains(&option), "{}", why.summary);
    request["location"] = json!([format!("Texture Source={}", source.display())]);
    let Outcome::Completed(planned) = plan(machine.install().as_ref(), request.clone()) else {
        panic!("no plan");
    };
    assert!(
        planned.text().contains("`Texture Source` in "),
        "{}",
        planned.text()
    );
    assert_eq!(
        done(run(machine.install().as_ref(), request)).value["files"],
        1
    );
}

#[test]
fn the_name_of_a_location_is_safe_to_paste_into_a_shell() {
    for (name, quoted) in [
        ("A\"; echo pwned; #", "'A\"; echo pwned; #=PATH'"),
        ("$(touch pwned)", "'$(touch pwned)=PATH'"),
        ("O'Brien", "'O'\\''Brien=PATH'"),
    ] {
        let said = install::location_option(name, Shell::Posix);
        assert!(said.ends_with(quoted), "{name:?}: {said}");
    }
    for name in ["Texture\nSource", "Texture\u{7}Source"] {
        let said = install::location_option(name, Shell::here());
        assert!(!said.contains("Texture"), "{said:?}");
    }
}

#[test]
fn another_version_is_installed_only_when_the_person_asks_for_it() {
    let machine = Machine::new("jobs-any-version", &manifest());
    let mut other = Manifest::new("Tale of Two Wastelands", "9.9");
    let from = other.location("FO3 Data", 0, "%FO3DATA%");
    let to = other.location("Destination", 0, "%DESTINATION%");
    other.asset(0, "", from, to, "loose.txt", None);
    write(&machine.made.mpi, &mpi_package(&other.build(), &[]));
    let mut request = machine.request();
    let why = failure(plan(machine.install().as_ref(), request.clone()));
    assert!(why.summary.contains("version 9.9"), "{}", why.summary);
    request["allow_unsupported_version"] = json!(true);
    let made = done(run(machine.install().as_ref(), request));
    assert_eq!(made.value["version"], "9.9");
}
