// SPDX-License-Identifier: GPL-3.0-only

//! What `raul setup --restart` removes, and what it does not.

#[cfg(test)]
use super::*;

#[test]
fn a_restart_removes_what_the_run_made_and_the_next_setup_starts_again() {
    for steps in 1..8 {
        let world = machine();
        let request = two_mods(&world);
        // The folder that the Instances are in may stay.
        fs::create_dir(world.root().join("instances")).unwrap();
        let before = snapshot(&world.root());
        stopped_after(&world, request.clone(), steps);
        let plan = world.plan(SETUP, restart());
        let was = if steps == 1 { "was" } else { "were" };
        assert_eq!(
            lines(&world, &plan),
            [format!(
                "remove the Instance `main` in <root>/instances/main and everything in it: {steps} of the 8 steps of its \
                 setup {was} done"
            )]
        );
        let Outcome::Completed(done) = world.apply(SETUP, plan) else {
            panic!("not removed");
        };
        assert_eq!(done.value["removed"], true);
        assert!(done.text.starts_with("removed the Instance `main` from "));
        assert_eq!(snapshot(&world.root()), before);
        assert!(!world.folder().exists());
    }
}

#[test]
fn a_restart_of_an_import_leaves_the_files_of_mod_organizer_also_where_they_are_hard_links() {
    let world = machine();
    let request = an_import(&world);
    let mo2 = world.root().join("mo2");
    let before = snapshot(&mo2);
    let file = mo2.join("mods").join("Alpha").join("Alpha.esp");
    assert_eq!(link_count(&file), 1);
    stopped_after(&world, request.clone(), 3);
    assert!(link_count(&file) > 1, "the import links the files");
    world.ok(SETUP, restart());
    assert!(!world.folder().exists());
    assert_eq!(link_count(&file), 1);
    assert_eq!(snapshot(&mo2), before);
    assert_eq!(world.ok(SETUP, request).verdict, Verdict::Clean);
}

#[test]
fn a_restart_refuses_what_it_would_take_from_the_player() {
    // No setup was here at all.
    let world = machine();
    world.write("notes.txt", b"mine");
    let why = world.refused(SETUP, restart());
    assert!(why.contains("holds no unfinished setup"), "{why}");
    // An Instance that no setup made.
    nvbase_files::skip_flushes();
    let world = World::new();
    let why = world.refused(SETUP, restart());
    assert!(why.contains("holds no unfinished setup"), "{why}");

    // One that is finished.
    let world = machine();
    world.ok(SETUP, two_mods(&world));
    let why = world.refused(SETUP, restart());
    assert!(why.contains("is a finished Instance"), "{why}");

    // One with something of the player: a Mod, a changed list, a changed file of a Mod.
    let world = machine();
    stopped_after(&world, two_mods(&world), 5);
    world.write("mods/Mine/Mine.esp", b"mine");
    let why = world.refused(SETUP, restart());
    assert!(why.contains("mods/Mine"), "{why}");
    fs::remove_dir_all(world.folder().join("mods/Mine")).unwrap();
    let list = fs::read(world.folder().join("profiles/Default/modlist.txt")).unwrap();
    world.write(
        "profiles/Default/modlist.txt",
        &[&list[..], b"\r\n"].concat(),
    );
    world.write("mods/One/One.esp", b"another text");
    let why = world.refused(SETUP, restart());
    assert!(
        why.contains("mods/One, profiles/Default/modlist.txt"),
        "{why}"
    );
    // A resume goes on with it, and what the player changed stays.
    world.ok(SETUP, resume());
    assert_eq!(world.text("mods/One/One.esp"), "another text");
}

#[test]
fn a_change_between_two_runs_is_still_known_after_the_second_one() {
    let world = machine();
    stopped_after(&world, two_mods(&world), 3);
    world.write("mods/Mine/Mine.esp", b"mine");
    let (ended, _) = stop_when(&world, resume(), |event| {
        event.label.starts_with("step 6 of ")
    });
    assert_eq!(ended, Outcome::Cancelled);
    assert_eq!(finished(&world).len(), 5);
    let why = world.refused(SETUP, restart());
    assert!(why.contains("mods/Mine."), "{why}");
}

#[test]
fn a_change_after_the_question_is_not_removed() {
    let world = machine();
    stopped_after(&world, two_mods(&world), 3);
    let plan = world.plan(SETUP, restart());
    world.write("mods/Mine/Mine.esp", b"mine");
    let ended = world.apply(SETUP, plan);
    assert!(matches!(ended, Outcome::Failed(_)), "{ended:?}");
    assert_eq!(world.text("mods/Mine/Mine.esp"), "mine");
}

#[test]
fn a_removal_that_was_cut_off_only_goes_on_as_a_removal() {
    let world = machine();
    stopped_after(&world, two_mods(&world), 5);
    let mut journal = Journal::open(&world.folder()).unwrap();
    journal.restart().unwrap();
    fs::remove_dir_all(world.folder().join("mods")).unwrap();
    let why = world.no_plan(SETUP, resume());
    assert!(why.contains("is partly removed"), "{why}");
    world.ok(SETUP, restart());
    assert!(!world.folder().exists());
}
