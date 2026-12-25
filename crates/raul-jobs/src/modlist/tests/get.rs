// SPDX-License-Identifier: GPL-3.0-only

//! The archives of a list, from the net and from the downloads folder of a person. No test asks a server, opens a
//! browser or waits.

#[cfg(test)]
use std::sync::{Arc, Mutex};

use nvbase_digest::Sha256;
use nvbase_fetch::{FetchError, Step};
use nvbase_jobs::{CancelToken, Event, Failure, Outcome, ProgressSink};
use nvplay_install::{Places, Platform};
use raul_job::Verdict;

use super::nexus::{KEY, key_in_a_header};
use super::*;
use crate::{Program, Programs};

/// The start of a zip file, and a little more.
const ZIP: &[u8] = b"PK\x03\x04roads";
const SIGNS: &[u8] = b"PK\x03\x04signs along the roads";
const FETCH: [&str; 2] = ["modlist", "fetch"];
const WATCH: [&str; 2] = ["modlist", "watch"];

/// One Mod from an address, one from Nexus Mods that the list names in full, one that it does not, and one by hand.
fn sources() -> String {
    let sha256 = Sha256::of(ZIP).to_hex();
    format!(
        r#"
[[mods]]
id = "roads"
name = "Roads"
source = {{ type = "url", url = "https://example.invalid/files/Roads.zip", sha256 = "{sha256}" }}

[[mods]]
id = "signs"
name = "Signs"
source = {{ type = "nexus", game = "newvegas", mod = 7, file = 70, file_name = "Signs-7-1.zip", size = {size} }}

[[mods]]
id = "fog"
name = "Fog"
version = "2.0"
source = {{ type = "nexus", game = "newvegas", mod = 8 }}

[[mods]]
id = "disc"
name = "Disc"
how = "take the second file"
source = {{ type = "manual", url = "https://example.invalid/disc", file_name = "Disc.zip" }}
"#,
        size = SIGNS.len()
    )
}

fn answer(value: &Value) -> Step {
    Step::file(value.to_string())
}

pub(super) fn account(premium: bool) -> Step {
    answer(&json!({"user_id": 1, "name": "Nobody", "is_premium": premium}))
}

pub(super) fn link() -> Step {
    answer(&json!([{"name": "", "short_name": "", "URI": "https://files.example.invalid/signed"}]))
}

pub(super) fn files_of_fog(name: &str) -> Step {
    answer(
        &json!({"files": [{"file_id": 80, "name": "Fog", "file_name": name, "version": "2.0",
        "category_name": "MAIN", "size_kb": 1, "uploaded_timestamp": 5}]}),
    )
}

/// Opens nothing, and keeps what it was asked to start.
#[derive(Debug, Default)]
struct Browser(Mutex<Vec<Program>>);

impl Programs for Browser {
    fn run(
        &self,
        program: &Program,
        _: &mut dyn FnMut(&str),
        _: &CancelToken,
    ) -> Outcome<i32, Failure> {
        self.0.lock().unwrap().push(program.clone());
        Outcome::Completed(0)
    }
}

impl World {
    /// A person whose home is in the folder of the world, with a browser.
    fn at_home(&mut self, platform: Platform) -> Arc<Browser> {
        let home = self.root().join("home");
        std::fs::create_dir_all(home.join("Downloads")).unwrap();
        let browser = Arc::new(Browser::default());
        self.env.programs = Some(browser.clone());
        self.env.places = Some(Places {
            platform,
            home,
            program_files_x86: None,
            program_data: None,
            extra: Vec::new(),
        });
        browser
    }

    /// The names of the files in the downloads folder of the Instance.
    fn downloaded(&self) -> Vec<String> {
        let folder = self.folder().join("downloads");
        let mut names: Vec<String> = std::fs::read_dir(folder)
            .into_iter()
            .flatten()
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .collect();
        names.sort();
        names
    }

    /// Something that a browser saved in the downloads folder of the person.
    fn saved(&self, name: &str, bytes: &[u8]) {
        std::fs::write(self.root().join("home/Downloads").join(name), bytes).unwrap();
    }
}

fn why_by_hand(done: &raul_job::Done, id: &str) -> String {
    let by_hand = done.value["by_hand"].as_array().unwrap();
    let need = by_hand.iter().find(|need| need["id"] == id);
    need.map_or_else(String::new, |need| need["why"].as_str().unwrap().to_owned())
}

#[test]
fn a_file_comes_from_its_address_and_the_page_of_every_other_one_is_named() {
    let mut world = world_with(&sources());
    let asked = world.online([Step::file(ZIP)]);
    world.env.nexus_keys = None;
    let plan = world.plan(&FETCH, json!({"list": "made-up"}));
    assert_eq!(plan.changes.len(), 1);
    assert!(plan.changes[0].starts_with("download 1 file(s) from the addresses in the list"));
    assert_eq!(asked.asked().len(), 0, "a plan asks nobody");

    let done = world.ok(&FETCH, json!({"list": "made-up"}));
    assert_eq!(done.verdict, Verdict::Clean);
    assert_eq!(world.downloaded(), ["Roads.zip"]);
    assert!(why_by_hand(&done, "signs").contains("no API key is saved"));
    let text = &done.text;
    assert!(
        text.contains("Disc: https://example.invalid/disc, the file Disc.zip"),
        "{text}"
    );
    assert!(text.contains("      take the second file"), "{text}");
    assert!(text.contains("raul modlist watch made-up"), "{text}");

    // A list in a file has no name that the next command knows.
    let file = world
        .root()
        .join("config")
        .join("collections")
        .join("made-up.toml");
    let of_file = world.ok(&FETCH, json!({"file": file}));
    let next = format!("raul modlist watch --file \"{}\"", file.display());
    assert!(of_file.text.contains(&next), "{}", of_file.text);

    // What is there is not fetched again.
    let again = world.ok(&FETCH, json!({"list": "made-up"}));
    assert_eq!(again.value["there"], json!(["Roads"]));
    assert_eq!(asked.asked().len(), 1);
}

#[test]
fn a_file_that_is_not_the_one_of_the_list_is_not_kept_and_none_of_the_person_is_replaced() {
    let mut world = world_with(&sources());
    let only = json!({"list": "made-up", "only": "roads"});
    world.online([Step::file(&b"PK\x03\x04other"[..]), Step::file("<html>")]);
    for why in ["The list means another file", "is no archive"] {
        let done = world.ok(&FETCH, only.clone());
        assert_eq!(done.verdict, Verdict::Problem);
        assert!(done.text.contains(why), "{}", done.text);
        assert_eq!(world.downloaded(), [""; 0]);
    }
    world.write("downloads/Roads.zip", b"PK\x03\x04mine");
    let done = world.ok(&FETCH, only);
    assert_eq!(
        world.text("downloads/Roads.zip").as_bytes(),
        b"PK\x03\x04mine"
    );
    assert_eq!(done.value["got"], json!([]), "{}", done.text);
    let why = world.refused(&FETCH, json!({"list": "made-up", "only": "nothing"}));
    assert!(why.contains("has no Mod `nothing`"), "{why}");
}

#[test]
fn a_file_in_the_downloads_folder_that_differs_from_the_list_does_not_count_as_there() {
    let world = world_with(&sources());
    world.write("downloads/Signs-7-1.zip", b"PK\x03\x04 cut off");
    let done = world.ok(&FETCH, json!({"list": "made-up", "only": "signs"}));
    let why = why_by_hand(&done, "signs");
    assert!(
        why.contains("`Signs-7-1.zip` in the downloads folder is another file"),
        "{why}"
    );
    assert_eq!(done.value["there"], json!([]));
}

#[test]
fn an_account_with_premium_gets_the_files_of_nexus_and_the_key_is_seen_nowhere() {
    let mut world = world_with(&sources());
    let asked = world.online([
        Step::file(ZIP),
        account(true),
        files_of_fog("Night-8-2-0-1600000000.zip"),
        link(),
        Step::file(SIGNS),
        link(),
        Step::file(vec![b'P', b'K', 3, 4, 5]),
    ]);
    let plan = world.plan(&FETCH, json!({"list": "made-up"}));
    assert!(plan.changes[1].contains("when your account has Premium: Signs, Fog"));
    let done = world.ok(&FETCH, json!({"list": "made-up"}));
    assert_eq!(done.verdict, Verdict::Clean, "{}", done.text);
    assert_eq!(
        world.downloaded(),
        ["Night-8-2-0-1600000000.zip", "Roads.zip", "Signs-7-1.zip"]
    );
    assert_eq!(done.value["by_hand"].as_array().unwrap().len(), 1);

    // The key goes to Nexus, and never to the servers that have the files.
    let requests = asked.asked();
    let (to_nexus, elsewhere): (Vec<_>, Vec<_>) = requests
        .iter()
        .partition(|request| request.url.host() == "api.nexusmods.com");
    assert!(to_nexus.len() == 4 && to_nexus.into_iter().all(key_in_a_header));
    assert!(elsewhere.len() == 3 && !elsewhere.into_iter().any(key_in_a_header));
    let said = format!("{plan:?}{done:?}{requests:?}");
    assert!(!said.contains(KEY) && !said.contains("signed"));
}

#[test]
fn without_premium_the_pages_are_named_and_a_refused_key_says_so() {
    let refusals = [
        (account(false), "only to an account with Premium"),
        (
            Step::Fails(FetchError::Refused(401)),
            "raul account nexus-key set",
        ),
    ];
    for (step, why) in refusals {
        let mut world = world_with(&sources());
        world.online([step]);
        let done = world.ok(&FETCH, json!({"list": "made-up", "only": "signs"}));
        assert_eq!(done.verdict, Verdict::Clean);
        assert!(why_by_hand(&done, "signs").contains(why), "{}", done.text);
    }
    let mut world = world_with(&sources());
    world.online([Step::Fails(FetchError::Offline("no route".into()))]);
    let done = world.ok(&FETCH, json!({"list": "made-up", "only": "signs"}));
    assert_eq!(done.verdict, Verdict::Problem);
    assert!(
        done.text.contains("no route") && done.text.contains("goes on"),
        "{}",
        done.text
    );
}

#[test]
fn a_name_from_nexus_never_leads_out_of_the_downloads_folder() {
    let mut world = world_with(&sources());
    world.online([account(true), files_of_fog("../../outside.zip")]);
    let done = world.ok(&FETCH, json!({"list": "made-up", "only": "fog"}));
    assert!(done.text.contains("no name of an archive"), "{}", done.text);
    assert!(!world.root().join("instances/outside.zip").exists());
}

#[test]
fn the_pages_are_opened_in_the_browser_only_when_asked_and_only_so_many() {
    for (platform, program) in [
        (Platform::Linux, "xdg-open"),
        (Platform::MacOs, "open"),
        (Platform::Windows, "rundll32"),
    ] {
        let mut world = world_with(&sources());
        let browser = world.at_home(platform);
        world.online([Step::file(ZIP)]);
        world.env.nexus_keys = None;
        let request = json!({"list": "made-up", "open": true, "limit": 2});
        let plan = world.plan(&FETCH, request.clone());
        assert!(plan.changes[1].contains("in the browser, 2 at most"));
        let done = world.ok(&FETCH, request);
        assert_eq!(done.value["opened"], 2);
        assert!(
            done.text.contains("2 page(s) are open in the browser"),
            "{}",
            done.text
        );
        let opened = browser.0.lock().unwrap();
        assert_eq!(opened.len(), 2);
        assert_eq!(opened[0].file.to_str(), Some(program));
        // In the order of the list.
        let page = |at: usize| opened[at].args.last().unwrap().to_str().unwrap();
        assert!(page(0).starts_with("https://www.nexusmods.com/newvegas/mods/7"));
        assert!(page(1).starts_with("https://www.nexusmods.com/newvegas/mods/8"));
    }
}

#[test]
fn a_stop_ends_the_run_and_the_next_one_goes_on() {
    /// Cancels at the second file.
    struct AtTheSecond<'a>(&'a CancelToken, Vec<String>);
    impl ProgressSink for AtTheSecond<'_> {
        fn report(&mut self, event: &Event) {
            if event.label.contains("Signs") {
                self.0.cancel();
            }
            self.1.push(event.label.clone());
        }
    }
    let mut world = world_with(&sources());
    let script = [
        Step::file(ZIP),
        account(true),
        account(true),
        link(),
        Step::file(SIGNS),
    ];
    let asked = world.online(script);
    let cancel = CancelToken::new();
    let mut progress = AtTheSecond(&cancel, Vec::new());
    let job = world.job(&FETCH);
    let ended = raul_job::run_guarded(
        job.as_ref(),
        json!({"list": "made-up"}),
        &mut progress,
        &cancel,
    );
    assert!(matches!(ended, Outcome::Cancelled), "{ended:?}");
    assert!(
        progress
            .1
            .last()
            .unwrap()
            .contains("stopped; 1 file(s) came and stay")
    );
    assert_eq!(world.downloaded(), ["Roads.zip"]);
    let done = world.ok(&FETCH, json!({"list": "made-up", "only": "signs"}));
    assert_eq!(done.verdict, Verdict::Clean, "{}", done.text);
    assert_eq!(world.downloaded(), ["Roads.zip", "Signs-7-1.zip"]);
    assert_eq!(asked.asked().len(), 5);
}

#[test]
fn what_a_person_downloaded_is_copied_under_the_name_of_the_list() {
    let mut world = world_with(&sources());
    world.at_home(Platform::Linux);
    world.saved("Signs-7-1 (1).zip", SIGNS);
    world.saved("holiday.zip", b"PK\x03\x04 and more than that");
    world.saved("Disc.zip.part", ZIP);
    let plan = world.plan(&WATCH, json!({"list": "made-up", "once": true}));
    assert!(plan.changes[0].starts_with("copy the 4 file(s) that are missing into"));
    assert!(!plan.changes[0].contains("--scan-existing"), "{plan:?}");
    let plan = world.plan(&WATCH, json!({"list": "made-up"}));
    assert!(
        plan.changes[0].contains("--scan-existing takes it too"),
        "{plan:?}"
    );
    let done = world.ok(&WATCH, json!({"list": "made-up", "once": true}));
    assert_eq!(done.verdict, Verdict::Clean, "{}", done.text);
    assert_eq!(world.downloaded(), ["Signs-7-1.zip"]);
    assert!(
        world
            .root()
            .join("home/Downloads/Signs-7-1 (1).zip")
            .is_file()
    );
    assert_eq!(done.value["waiting"].as_array().unwrap().len(), 3);
    assert!(
        done.text.contains("still missing: Roads, Fog, Disc"),
        "{}",
        done.text
    );
}

#[test]
fn a_download_that_differs_from_the_list_is_not_taken() {
    let mut world = world_with(&sources());
    world.at_home(Platform::Linux);
    world.saved("Signs-7-1.zip", b"PK\x03\x04 cut off");
    world.saved("Roads.zip", b"PK\x03\x04wrong");
    let done = world.ok(&WATCH, json!({"list": "made-up", "once": true}));
    assert_eq!(done.verdict, Verdict::Problem);
    assert_eq!(world.downloaded(), [""; 0]);
    let text = &done.text;
    assert!(
        text.contains("Signs: `Signs-7-1.zip` was not taken"),
        "{text}"
    );
    assert!(
        text.contains("Roads: `Roads.zip` was not taken: its sha256 is"),
        "{text}"
    );
}

#[test]
fn a_watch_waits_for_what_comes_and_ends_when_all_is_there() {
    /// Saves the last file when the watch waits, and one that was there before is not taken.
    struct Saves<'a>(&'a World, usize);
    impl ProgressSink for Saves<'_> {
        fn report(&mut self, event: &Event) {
            if event.label.starts_with("waiting") {
                self.1 += 1;
                self.0.saved("Disc.zip", ZIP);
            }
        }
    }
    let mut world = world_with(
        r#"
[[mods]]
id = "disc"
name = "Disc"
source = { type = "manual", file_name = "Disc.zip" }
"#,
    );
    let why = world.refused(&WATCH, json!({"list": "made-up"}));
    assert!(why.contains("--also"), "{why}");
    // The folder that the archives go into is not watched, whatever it is called.
    world.write("downloads/notes.txt", b"");
    let same = world.folder().join("profiles/../downloads");
    let why = world.refused(&WATCH, json!({"list": "made-up", "also": [same]}));
    assert!(why.contains("--also"), "{why}");
    std::fs::remove_file(world.folder().join("downloads/notes.txt")).unwrap();
    world.at_home(Platform::Linux);
    let mut progress = Saves(&world, 0);
    let job = world.job(&WATCH);
    let ended = raul_job::run_guarded(
        job.as_ref(),
        json!({"list": "made-up"}),
        &mut progress,
        &CancelToken::new(),
    );
    let Outcome::Completed(done) = ended else {
        panic!("{ended:?}");
    };
    // The first look sees it, the second one that it has not grown.
    assert_eq!(progress.1, 2);
    assert!(
        done.text.contains("every archive of `made-up`"),
        "{}",
        done.text
    );
    assert_eq!(world.downloaded(), ["Disc.zip"]);
}
