// SPDX-License-Identifier: GPL-3.0-only

//! Getting the archives of a list and installing them in one run. No test asks a server.

#[cfg(test)]
use nvbase_fetch::{FetchError, Step};
use nvbase_jobs::{CancelToken, Event, Outcome, ProgressSink};
use nvmod_testkit::snapshot;
use raul_job::Verdict;

use super::choices::paint;
use super::get::{account, files_of_fog, link};
use super::install::{
    INSTALL, Stop, empty_profile, five, no_profile, stopped_at_each_point, with_plugin,
};
use super::nexus::{KEY, key_in_a_header};
use super::*;

const FILL: [&str; 2] = ["modlist", "fill"];

/// What a person has already: every archive but the one that the list has an address for.
fn without_roads() -> World {
    let world = empty_profile(&five());
    for name in ["Signs", "Fog"] {
        world.write(&format!("downloads/{name}.zip"), &with_plugin(name));
    }
    world.write("downloads/Paint.zip", &paint());
    world
}

#[test]
fn what_is_missing_is_got_and_then_all_of_it_goes_in() {
    let mut world = without_roads();
    let asked = world.online([Step::file(with_plugin("Roads"))]);
    let plan = world.plan(&FILL, world.wants(&json!({})));
    assert_eq!(asked.asked().len(), 0, "a plan asks nobody");
    let starts = [
        "download 1 file(s) from the addresses in the list",
        "then install what is there, in the order of the list",
        "install 3 Mod(s) into the Profile `Default`, in the order of the list: Signs, Paint, Fog",
    ];
    for (line, start) in plan.changes.iter().zip(starts) {
        assert!(line.starts_with(start), "{plan:?}");
    }
    let Outcome::Completed(done) = world.apply(&FILL, plan) else {
        panic!("not applied");
    };
    assert_eq!(done.verdict, Verdict::Clean, "{}", done.text);
    assert_eq!(done.value["fetched"]["got"][0]["file"], "Roads.zip");
    assert_eq!(
        done.value["installed"]["went_in"].as_array().unwrap().len(),
        4
    );
    assert!(
        done.text.contains("raul modlist watch made-up"),
        "{}",
        done.text
    );

    // The same as when the two commands ran one after the other.
    let mut other = without_roads();
    other.online([Step::file(with_plugin("Roads"))]);
    other.ok(&["modlist", "fetch"], json!({"list": "made-up"}));
    other.ok(&INSTALL, other.wants(&json!({})));
    assert_eq!(world.laid(), other.laid());

    let again = world.plan(&FILL, world.wants(&json!({})));
    assert_eq!(again.changes, [""; 0], "the rest is for the person");
    world.write("downloads/Poster.zip", &with_plugin("Poster"));
    let done = world.ok(&FILL, world.wants(&json!({})));
    assert_eq!(done.value["installed"]["went_in"][0]["id"], "poster");
}

#[test]
fn a_fill_makes_the_profile_when_something_came_and_its_plan_says_so() {
    let mut world = no_profile(&five());
    world.online([Step::file(with_plugin("Roads"))]);
    let plan = world.plan(&FILL, world.wants(&json!({})));
    assert_eq!(plan.changes[0], "make the Profile `Made up` for the list");
    let Outcome::Completed(done) = world.apply(&FILL, plan) else {
        panic!("not applied");
    };
    assert_eq!(done.value["installed"]["profile"], "Made up");
    let list = world.text("profiles/Made up/modlist.txt");
    assert!(list.contains("+Roads"), "{list}");
}

/// The same, and a server that gives the file as often as it is asked: again when it did not come whole.
fn with_a_server() -> World {
    let mut world = without_roads();
    world.online([(); 2].map(|()| Step::file(with_plugin("Roads"))));
    world
}

/// Each point up to the one where the first Mod goes in, and the last one. What is between them is the install, and its
/// own tests stop it there.
fn until_the_first_mod(labels: &[String]) -> Vec<usize> {
    let install = labels
        .iter()
        .position(|label| label.starts_with("installing "));
    let get = labels
        .iter()
        .position(|label| label.starts_with("getting "));
    let (get, install) = (get.unwrap(), install.unwrap());
    [0].into_iter()
        .chain(get..=install)
        .chain([labels.len() - 1])
        .collect()
}

#[test]
fn a_run_that_was_killed_at_any_point_goes_on_and_ends_as_one_that_nobody_stopped() {
    stopped_at_each_point(
        Stop::Killed,
        &FILL,
        with_a_server,
        until_the_first_mod,
        |_, _| true,
    );
}

#[test]
fn a_run_that_was_asked_to_stop_at_any_point_ends_the_same_way() {
    stopped_at_each_point(
        Stop::Asked,
        &FILL,
        with_a_server,
        until_the_first_mod,
        |world, label| {
            if label.starts_with("getting ") {
                let part = world.folder().join("downloads").join("Roads.zip.raul-part");
                assert!(!part.exists(), "a stop takes the part away");
            }
            true
        },
    );
}

#[test]
fn what_keeps_the_install_from_coming_is_known_before_the_first_download() {
    let list = r#"
[[mods]]
id = "ttw"
name = "Tale of Two Wastelands"
source = { type = "tool", tool = "made-up" }
"#;
    let with_ttw = five().replacen("[[mods]]", &format!("{list}\n[[mods]]"), 1);
    let mut world = empty_profile(&with_ttw);
    let asked = world.online([]);
    let why = world.refused(&FILL, world.wants(&json!({})));
    assert!(why.contains("raul ttw install"), "{why}");
    assert_eq!(asked.asked().len(), 0);

    // A question of an archive that is there, and an answer that has to come from the person.
    let mut world = without_roads();
    world.write("downloads/Poster.zip", &paint());
    std::fs::remove_file(world.folder().join("downloads").join("Paint.zip")).unwrap();
    let asked = world.online([]);
    let plan = world.plan(&FILL, world.wants(&json!({"ask": true})));
    let says = |start: &str, name: &str| {
        let mut lines = plan.changes.iter();
        lines.any(|line| line.starts_with(start) && line.contains(name))
    };
    assert!(
        says("`Poster` stays out as long as", "Look/Style"),
        "{plan:?}"
    );
    assert!(
        says("these are got and then stay out until", ": Paint"),
        "{plan:?}"
    );
    assert_eq!(asked.asked().len(), 0);
}

#[test]
fn an_archive_for_a_folder_that_the_profile_does_not_list_is_not_got() {
    let mut world = without_roads();
    world.write("mods/Roads/mine.txt", b"mine");
    let asked = world.online([]);
    let done = world.ok(&FILL, world.wants(&json!({})));
    assert_eq!(asked.asked().len(), 0);
    assert_eq!(done.value["installed"]["left"][0]["id"], "roads");
    assert_eq!(world.text("mods/Roads/mine.txt"), "mine");
}

#[test]
fn a_file_that_does_not_come_is_a_problem_and_the_rest_goes_in() {
    let mut world = without_roads();
    world.online([Step::Fails(FetchError::Offline("no route".into()))]);
    let done = world.ok(&FILL, world.wants(&json!({})));
    assert_eq!(done.verdict, Verdict::Problem);
    assert!(done.text.contains("no route"), "{}", done.text);
    assert_eq!(
        done.value["installed"]["went_in"].as_array().unwrap().len(),
        3
    );
    // Another file than the one of the list is neither kept nor installed.
    world.online([Step::file(with_plugin("Other"))]);
    let done = world.ok(&FILL, world.wants(&json!({})));
    assert_eq!(done.verdict, Verdict::Problem);
    assert!(!world.folder().join("mods").join("Roads").exists());
    // The one that comes last goes to the same place as if it had come first.
    world.online([Step::file(with_plugin("Roads"))]);
    world.ok(&FILL, world.wants(&json!({})));
    let mut whole = without_roads();
    whole.online([Step::file(with_plugin("Roads"))]);
    whole.ok(&FILL, whole.wants(&json!({})));
    assert_eq!(
        world.text("profiles/Default/modlist.txt"),
        whole.text("profiles/Default/modlist.txt")
    );
}

/// Keeps what a run says while it runs.
struct Heard(Vec<String>);

impl ProgressSink for Heard {
    fn report(&mut self, event: &Event) {
        self.0.push(event.label.clone());
    }
}

#[test]
fn files_of_nexus_go_in_with_the_key_of_the_person_which_is_seen_nowhere() {
    let list = format!(
        r#"
[[mods]]
id = "signs"
name = "Signs"
source = {{ type = "nexus", game = "newvegas", mod = 7, file = 70, file_name = "Signs-7-1.zip", size = {size} }}

[[mods]]
id = "fog"
name = "Fog"
version = "2.0"
source = {{ type = "nexus", game = "newvegas", mod = 8 }}
"#,
        size = with_plugin("Signs").len()
    );
    let mut world = empty_profile(&list);
    // Two servers whose answer repeats the key.
    let mut said = String::new();
    for answers in [
        vec![],
        vec![
            account(true),
            files_of_fog("Night-8-2-0-1600000000.zip"),
            link(),
        ],
    ] {
        let repeats = Step::Fails(FetchError::Offline(format!("no route for {KEY}")));
        world.online(answers.into_iter().chain([repeats]));
        let mut heard = Heard(Vec::new());
        let job = world.job(&FILL);
        let request = world.wants(&json!({}));
        let ran = raul_job::run_guarded(job.as_ref(), request, &mut heard, &CancelToken::new());
        said = format!("{said}{ran:?}{:?}", heard.0);
    }
    assert!(said.contains("no route for"), "{said}");

    let asked = world.online([
        account(true),
        files_of_fog("Night-8-2-0-1600000000.zip"),
        link(),
        Step::file(with_plugin("Signs")),
        link(),
        Step::file(with_plugin("Fog")),
    ]);
    let plan = world.plan(&FILL, world.wants(&json!({})));
    let done = world.ok(&FILL, world.wants(&json!({})));
    assert_eq!(done.verdict, Verdict::Clean, "{}", done.text);
    let went_in = &done.value["installed"]["went_in"];
    assert_eq!(
        (&went_in[0]["id"], &went_in[1]["id"]),
        (&json!("signs"), &json!("fog"))
    );
    assert_eq!(went_in[1]["archive"], "Night-8-2-0-1600000000.zip");
    assert!(asked.asked().iter().any(key_in_a_header));

    let said = format!("{said}{plan:?}{done:?}{:?}", world.job(&FILL).spec());
    assert!(!said.contains(KEY), "{said}");
    for (file, bytes) in snapshot(&world.root()) {
        assert!(!String::from_utf8_lossy(&bytes).contains(KEY), "{file}");
    }
}
