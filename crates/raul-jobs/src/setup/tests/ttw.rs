// SPDX-License-Identifier: GPL-3.0-only

//! A setup with a made-up package of Tale of Two Wastelands.

#[cfg(test)]
use ttwright_api::{GameKind, missing_game_files};
use ttwright_testkit::Fixture;

use super::*;

/// The package and the copy of Fallout 3 of ttwright's fixture, without its checks of the free space and of the copies.
/// The game of `world` is a whole copy then.
fn package(world: &World, label: &str) -> Fixture {
    let mut manifest = Fixture::manifest();
    manifest.set("Checks", json!([]));
    let made = Fixture::with_manifest(label, &manifest);
    // What tells a copy of the game from another folder, with nothing in it.
    for (kind, folder) in [
        (GameKind::Fallout3, &made.fallout3),
        (GameKind::FalloutNewVegas, &world.game()),
    ] {
        for file in missing_game_files(kind, folder) {
            write_file(folder, file, b"made up");
        }
    }
    made
}

fn wanted(world: &World, made: &Fixture) -> Value {
    with(
        world,
        &json!({"package": made.mpi, "fallout3": made.fallout3}),
    )
}

const MADE: &str = "mods/Tale of Two Wastelands";

#[test]
fn a_package_is_checked_in_the_plan_and_installed_before_the_mods() {
    let world = machine();
    let made = package(&world, "setup-ttw");
    let mut request = wanted(&world, &made);
    request["mod"] = json!([archive(&world, "One")]);
    let shown = lines(&world, &world.plan(SETUP, request.clone()));
    assert!(
        shown.iter().any(|line| line.contains("Fallout 3")),
        "{shown:#?}"
    );
    let games = snapshot(&made.fallout3);
    let done = world.ok(SETUP, request);
    let steps = [
        "init",
        "profile",
        "target",
        "ttw",
        "mod:One.zip",
        "stage",
        "sort",
        "verify",
    ];
    assert_eq!(finished(&world)[..7], steps[..7], "{}", done.text);
    assert!(world.folder().join(MADE).is_dir());
    assert_eq!(snapshot(&made.fallout3), games, "the games are only read");
}

#[test]
fn an_install_of_the_package_that_stops_goes_on_where_it_was() {
    let world = machine();
    let made = package(&world, "setup-ttw-stop");
    let request = wanted(&world, &made);
    let (ended, _) = stop_when(&world, request, |event| {
        event.label.starts_with("step 4 of ") && event.done > 0
    });
    assert_eq!(ended, Outcome::Cancelled);
    assert_eq!(finished(&world), ["init", "profile", "target"]);
    assert!(world.folder().join(".raul/ttw").is_dir());
    let shown = world.plan(SETUP, resume()).changes;
    assert!(
        shown
            .iter()
            .any(|line| line.starts_with("go on with the install that stopped")),
        "{shown:#?}"
    );
    world.ok(SETUP, resume());
    assert!(world.folder().join(MADE).is_dir());
    assert!(!world.folder().join(".raul/ttw").exists());
}

#[test]
fn a_restart_takes_the_half_of_a_package_too() {
    let world = machine();
    let made = package(&world, "setup-ttw-restart");
    let request = wanted(&world, &made);
    let games = snapshot(&made.fallout3);
    stop_when(&world, request, |event| {
        event.label.starts_with("step 4 of ") && event.done > 0
    });
    world.ok(SETUP, restart());
    assert!(!world.folder().exists());
    assert_eq!(snapshot(&made.fallout3), games);
}

#[test]
fn a_package_that_cannot_be_installed_is_refused_in_the_plan() {
    let world = machine();
    let made = package(&world, "setup-ttw-refused");
    let refuse = |name: &str, value: Value| {
        let mut request = wanted(&world, &made);
        request[name] = value;
        world.no_plan(SETUP, request)
    };
    let why = refuse("fallout3", json!(world.game()));
    assert!(why.contains("is no whole copy of Fallout 3"), "{why}");
    let archive_of_the_game = world.game().join("Data").join("Fallout - Meshes.bsa");
    fs::remove_file(&archive_of_the_game).unwrap();
    let why = refuse("mod", json!([]));
    assert!(
        why.contains("is no whole copy of Fallout: New Vegas"),
        "{why}"
    );
    write_file(&world.game(), "Data/Fallout - Meshes.bsa", b"made up");
    refuse("package", json!(world.root().join("rules.yaml")));
    refuse("package", json!(world.root().join("gone.mpi")));
    // The Mod of the package and an archive of its name.
    let why = refuse("mod", json!([archive(&world, "Tale of Two Wastelands")]));
    assert!(
        why.contains("would become the Mod `Tale of Two Wastelands`"),
        "{why}"
    );
}
