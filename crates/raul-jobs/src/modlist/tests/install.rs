// SPDX-License-Identifier: GPL-3.0-only

//! Installing a list into a made-up Instance: what goes in, what stays out, and what a stop at any point costs.

#[cfg(test)]
use std::collections::BTreeMap;
use std::path::Path;

use nvbase_digest::Sha256;
use nvbase_jobs::{CancelToken, Event, Outcome, ProgressSink};
use nvmod_testkit::{ZipBuilder, snapshot};
use raul_job::{Done, Verdict};

use super::choices::paint;
use super::*;

pub(super) const INSTALL: [&str; 2] = ["modlist", "install"];
/// Without this rule the plugins stay in the order that they went in.
const RULES: &str = "plugins:\n  - name: 'Signs.esp'\n    after: [Roads.esp]\n";

/// The archive of a Mod with a plugin of its name.
pub(super) fn with_plugin(name: &str) -> Vec<u8> {
    ZipBuilder::new()
        .file(&format!("{name}.esp"), &PluginBuilder::new().build())
        .file("textures/shared.txt", name.as_bytes())
        .bytes()
}

/// Two groups, and five Mods in the order in which they go in: `Signs` and `Roads` with a plugin, `Paint` with an
/// installer that the list answers, `Fog`, which the list has switched off, and `Poster`, which nobody answers.
pub(super) fn five() -> String {
    let sha256 = Sha256::of(&with_plugin("Roads")).to_hex();
    format!(
        r#"
[[groups]]
id = "looks"
title = "Looks"
[[groups]]
id = "ways"
title = "Ways"

[[mods]]
id = "signs"
name = "Signs"
group = "ways"
source = {{ type = "manual", file_name = "Signs.zip" }}

[[mods]]
id = "paint"
name = "Paint"
group = "looks"
source = {{ type = "manual", file_name = "Paint.zip" }}
[[mods.fomod.choices]]
step = "Look"
group = "Style"
options = [{{ name = "Red" }}]
[[mods.fomod.choices]]
step = "Extras"
group = "Bits"
options = [{{ name = "Glow" }}]

[[mods]]
id = "fog"
name = "Fog"
group = "looks"
enabled = false
why_off = "does not fit the roads"
source = {{ type = "manual", file_name = "Fog.zip" }}

[[mods]]
id = "roads"
name = "Roads"
group = "ways"
source = {{ type = "url", url = "https://example.invalid/files/Roads.zip", sha256 = "{sha256}" }}

[[mods]]
id = "poster"
name = "Poster"
source = {{ type = "manual", file_name = "Poster.zip" }}

[[picks]]
group = "roads"
mod = "poster"

[[picks]]
group = "roads"
mod = "roads"
"#
    )
}

/// A machine with an empty Profile and the list `made-up` with these Mods.
pub(super) fn empty_profile(mods: &str) -> World {
    let world = no_profile(mods);
    world.ok(&["profile", "create"], json!({}));
    world
}

/// The same with an Instance that has no Profile.
pub(super) fn no_profile(mods: &str) -> World {
    nvbase_files::skip_flushes();
    let mut world = World::empty();
    let master = PluginBuilder::master().build();
    std::fs::write(world.game().join("Data").join("FalloutNV.esm"), master).unwrap();
    world.ok(&["instance", "init"], json!({"game": world.game()}));
    world.env.settings_file = Some(world.root().join("config/config.toml"));
    world.save_list(mods);
    std::fs::write(world.root().join("rules.yaml"), RULES).unwrap();
    world
}

/// The same with the archives of the list, and one Mod of the person in the Profile.
fn all_there() -> World {
    let world = empty_profile(&five());
    for name in ["Signs", "Fog", "Roads"] {
        world.write(&format!("downloads/{name}.zip"), &with_plugin(name));
    }
    for name in ["Paint", "Poster"] {
        world.write(&format!("downloads/{name}.zip"), &paint());
    }
    world.write("downloads/Mine.zip", &with_plugin("Mine"));
    world.ok(
        &["mods", "downloads", "install"],
        json!({"archive": "Mine.zip"}),
    );
    world
}

impl World {
    /// What an install of the list is asked, with these fields and the masterlist of these tests.
    pub(super) fn wants(&self, more: &Value) -> Value {
        let mut request = json!({"list": "made-up", "masterlist": self.root().join("rules.yaml")});
        for (field, value) in more.as_object().unwrap() {
            request[field] = value.clone();
        }
        request
    }

    fn installs(&self, more: &Value) -> Done {
        self.ok(&INSTALL, self.wants(more))
    }

    /// The lines of a list of the Profile without the comments.
    fn lines(&self, list: &str) -> Vec<String> {
        let text = self.text(&format!("profiles/Default/{list}"));
        let lines = text.lines().filter(|line| !line.starts_with('#'));
        lines.map(str::to_owned).collect()
    }

    fn signs_come_after_roads(&self) -> bool {
        let order = self.lines("loadorder.txt");
        let at = |plugin: &str| order.iter().position(|line| line == plugin).unwrap();
        at("Signs.esp") > at("Roads.esp")
    }

    /// The Mod list, the plugins and the files of the Mods. The folder of this world is taken out of the texts.
    pub(super) fn laid(&self) -> BTreeMap<String, String> {
        let root = self.root().display().to_string();
        let folders = [
            ("mods", self.folder().join("mods")),
            ("profiles", self.folder().join("profiles")),
        ];
        let files = folders.iter().flat_map(|(name, folder)| {
            let files = snapshot(folder).into_iter();
            files.map(move |(file, bytes)| (format!("{name}/{file}"), bytes))
        });
        files
            .map(|(file, bytes)| {
                let text = String::from_utf8_lossy(&bytes);
                let text = text
                    .replace(&root.replace('\\', "\\\\"), "")
                    .replace(&root, "");
                (file, text)
            })
            .collect()
    }

    /// The newest entry of the journal of the Instance.
    fn newest_change(&self) -> String {
        let journal = self.folder().join(".nvmod").join("journal");
        let entries = std::fs::read_dir(journal).unwrap();
        let mut names: Vec<String> = entries
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .collect();
        names.sort();
        names.pop().unwrap()
    }

    /// Makes the newest change look as if the program ended before its end.
    fn cut_off(&self) {
        let file = format!(".nvmod/journal/{}/journal.json", self.newest_change());
        let text = self.text(&file);
        assert!(text.contains("\"complete\""), "{text}");
        self.write(
            &file,
            text.replace("\"complete\"", "\"in-progress\"").as_bytes(),
        );
    }
}

/// How a run ends early.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Stop {
    /// The program ends at once.
    Killed,
    /// The person pressed Ctrl-C.
    Asked,
}

/// Ends a run at the event `at`, counted from 1, and never at 0. Two events with the same words are one.
pub(super) struct StopAt {
    how: Stop,
    at: usize,
    cancel: CancelToken,
    pub seen: Vec<String>,
}

impl StopAt {
    pub(super) fn new(how: Stop, at: usize) -> Self {
        Self {
            how,
            at,
            cancel: CancelToken::new(),
            seen: Vec::new(),
        }
    }

    /// Runs the job, and says whether it came to its end.
    pub(super) fn run(&mut self, world: &World, path: &[&str], request: Value) -> bool {
        let (job, cancel) = (world.job(path), self.cancel.clone());
        match raul_job::run_guarded(job.as_ref(), request, self, &cancel) {
            Outcome::Completed(_) => true,
            Outcome::Cancelled => {
                assert_eq!(self.how, Stop::Asked);
                let last = self.seen.last().unwrap();
                // Before the first change there is nothing to say.
                let began = |label: &String| {
                    label.starts_with("installing ") || label.starts_with("getting ")
                };
                if self.seen.iter().any(began) {
                    assert!(last.starts_with("stopped; "), "{last}");
                    assert!(last.contains("the same command goes on"), "{last}");
                }
                false
            }
            Outcome::Failed(why) => {
                assert_eq!(self.how, Stop::Killed, "{why:?}");
                assert!(self.seen.len() >= self.at, "{why:?}");
                false
            }
        }
    }
}

impl ProgressSink for StopAt {
    fn report(&mut self, event: &Event) {
        if self.seen.last() == Some(&event.label) {
            return;
        }
        self.seen.push(event.label.clone());
        if self.seen.len() == self.at {
            match self.how {
                Stop::Asked => self.cancel.cancel(),
                // It ends the run as a panic does, and prints nothing.
                Stop::Killed => std::panic::resume_unwind(Box::new("killed")),
            }
        }
    }
}

/// Whether the run only looks at things after an event with these words, and writes nothing until the next one.
fn only_looks(label: &str) -> bool {
    label.starts_with("reading ")
        || label.contains(".reading")
        || ["comparing-plugins", "sorting", "checking"]
            .iter()
            .any(|step| label == format!("loadorder.sort.{step}"))
}

/// The points at which a run that says these words is stopped. Of the points with the same words these are the first and
/// the last. A point is left out when the run wrote nothing since the one before it: a stop there leaves the same files.
fn worth_a_stop(labels: &[String]) -> Vec<usize> {
    let first = |at: usize| !labels[..at].contains(&labels[at]);
    let last = |at: usize| !labels[at + 1..].contains(&labels[at]);
    let wrote = |at: usize| {
        at == 0 || !only_looks(&labels[at - 1]) || labels[at].starts_with("installing ")
    };
    (0..labels.len())
        .filter(|at| (first(*at) || last(*at)) && wrote(*at))
        .collect()
}

/// Runs `path` in worlds that `ready` makes and stops it at the points that `points` picks, then runs it again to its
/// end, and compares with a run that nobody stopped. `spoil` gets a world after the stop, and the words of the point. It
/// says whether there is something to see there; the rest is left out when there is not. Each run writes to the disk many
/// times, which takes long on Windows, so a stop that shows nothing new costs too much.
pub(super) fn stopped_at_each_point(
    how: Stop,
    path: &[&str],
    ready: fn() -> World,
    points: fn(&[String]) -> Vec<usize>,
    spoil: fn(&World, &str) -> bool,
) {
    let whole = ready();
    let mut never = StopAt::new(how, 0);
    assert!(never.run(&whole, path, whole.wants(&json!({}))));
    let (whole, labels) = (whole.laid(), never.seen);
    let points = points(&labels);
    let stopped_at = |at: usize| {
        let (world, label) = (ready(), &labels[at]);
        let mut stop = StopAt::new(how, at + 1);
        if !stop.run(&world, path, world.wants(&json!({}))) {
            assert_eq!(&stop.seen[at], label);
            if !spoil(&world, label) {
                return 0;
            }
            let done = world.ok(path, world.wants(&json!({})));
            assert_eq!(done.verdict, Verdict::Clean, "{}", done.text);
        }
        // A stop that came too late to be heard leaves the whole of it, too.
        assert_eq!(world.laid(), whole, "stopped at {label}");
        let again = world.plan(path, world.wants(&json!({})));
        assert_eq!(again.changes, [""; 0], "stopped at {label}");
        1
    };
    // A run waits for the disk most of the time, so several go side by side.
    let compared: usize = std::thread::scope(|scope| {
        let some = points.chunks(points.len().div_ceil(8));
        let threads: Vec<_> = some
            .map(|some| scope.spawn(|| some.iter().copied().map(stopped_at).sum::<usize>()))
            .collect();
        threads.into_iter().map(|one| one.join().unwrap()).sum()
    });
    assert!(compared > 3, "{compared} of {points:?}: {labels:?}");
}

#[test]
fn a_run_that_is_killed_at_any_point_and_run_again_ends_as_one_that_nobody_stopped() {
    stopped_at_each_point(Stop::Killed, &INSTALL, all_there, worth_a_stop, |_, _| true);
}

#[test]
fn a_run_that_is_asked_to_stop_at_any_point_ends_the_same_way_and_says_that_it_goes_on() {
    stopped_at_each_point(Stop::Asked, &INSTALL, all_there, worth_a_stop, |_, _| true);
}

/// Makes the change that the run was at look cut off, when there is one. One that is written down as done cannot be that.
fn cut_off_inside(world: &World, label: &str) -> bool {
    if label.starts_with("installing ") {
        return false;
    }
    let state: Value = match world.text(".raul/modlist-state.json").as_str() {
        "" => return false,
        text => serde_json::from_str(text).unwrap(),
    };
    let unfinished = &state["lists"]["made-up@Default"]["unfinished"];
    let change = world.text(&format!(
        ".nvmod/journal/{}/journal.json",
        world.newest_change()
    ));
    let of_the_run = match unfinished["doing"]["name"].as_str() {
        Some(name) => change.contains(name),
        None => !change.contains("\"install\""),
    };
    if of_the_run {
        world.cut_off();
    }
    of_the_run
}

#[test]
fn a_change_that_was_cut_off_inside_is_put_back_and_done_again() {
    stopped_at_each_point(
        Stop::Killed,
        &INSTALL,
        all_there,
        worth_a_stop,
        cut_off_inside,
    );
}

/// Kills the install of the list when `name` is in, before that is written down, and takes a file of the Mod away.
fn half(name: &str) -> World {
    let (other, world) = (all_there(), all_there());
    let mut never = StopAt::new(Stop::Killed, 0);
    assert!(never.run(&other, &INSTALL, other.wants(&json!({}))));
    let mut labels = never.seen.iter();
    let place = |label: Option<usize>| label.unwrap() + 1;
    let at = place(labels.position(|label| label == &format!("installing {name}")));
    let at = at + place(labels.position(|label| label == "downloads.install.updating-meta"));
    let mut stop = StopAt::new(Stop::Killed, at);
    assert!(!stop.run(&world, &INSTALL, world.wants(&json!({}))));
    world.cut_off();
    std::fs::remove_file(
        world
            .folder()
            .join("mods")
            .join(name)
            .join(format!("{name}.esp")),
    )
    .unwrap();
    world
}

#[test]
fn a_mod_that_is_half_there_is_taken_out_first_and_the_plan_says_so() {
    let whole = all_there();
    whole.installs(&json!({}));
    let world = half("Fog");
    let plan = world.plan(&INSTALL, world.wants(&json!({})));
    assert_eq!(
        plan.changes[0],
        "take the Mod `Fog` out again, whose install was cut off before its end"
    );
    assert_eq!(
        plan.changes[1],
        "install 2 Mod(s) into the Profile `Default`, in the order of the list: Fog, Roads"
    );
    let Outcome::Completed(done) = world.apply(&INSTALL, plan) else {
        panic!("not applied");
    };
    assert!(done.text.starts_with("first: take the Mod `Fog` out again"));
    assert_eq!(world.laid(), whole.laid());
}

#[test]
fn a_mod_that_is_half_there_is_installed_again_when_another_change_came_after_it() {
    let whole = all_there();
    whole.installs(&json!({}));
    let world = half("Fog");
    for word in ["disable", "enable"] {
        world.ok(&["mods", word], json!({"mods": ["Mine"]}));
    }
    let plan = world.plan(&INSTALL, world.wants(&json!({})));
    let again = "install the Mod `Fog` again; the files that it has now go to the trash";
    assert!(plan.changes.iter().any(|line| line == again), "{plan:?}");
    let Outcome::Completed(done) = world.apply(&INSTALL, plan) else {
        panic!("not applied");
    };
    assert!(done.text.contains("Fog (switched off, as the list says)"));
    assert_eq!(world.laid(), whole.laid());
}

#[test]
fn a_list_goes_in_after_a_plan_that_says_all_of_it() {
    let world = all_there();
    let mine = world.text("mods/Mine/textures/shared.txt");
    let plan = world.plan(&INSTALL, world.wants(&json!({})));
    assert_eq!(
        plan.changes,
        [
            "install 4 Mod(s) into the Profile `Default`, in the order of the list: Signs, Paint, Fog, Roads",
            "leave 1 of them switched off, as the list says: Fog",
            "answer the installers of 1 of them as `raul modlist choices made-up` shows: Paint",
            "put what is new into the groups of the list",
            "sort the Load order by the rules of the masterlist",
            "let the Mods that the list picks win these groups of files: roads",
            "`Poster` stays out as long as nobody answers its installer: the installer asks `Look/Style`, which the \
             collection does not answer. `raul modlist choices made-up --mod poster` shows the questions and keeps your \
             answers",
        ]
    );
    let Outcome::Completed(done) = world.apply(&INSTALL, plan.clone()) else {
        panic!("not applied");
    };
    assert_eq!(done.verdict, Verdict::Clean, "{}", done.text);
    assert_eq!(
        done.text,
        "4 Mod(s) went into the Profile `Default`:\n  Signs\n  Paint\n  Fog (switched off, as the list says)\n  Roads\n\
         1 Mod(s) wait for your answers; `raul modlist choices made-up --mod <id>` shows the questions and keeps the \
         answers, and this command then goes on:\n\
         \x20 Poster: the installer asks `Look/Style`, which the collection does not answer\n\
         the groups of the list: 2 made, 4 Mod(s) put into one\nthe Load order is sorted\n\
         the Mods that the list picks win these groups of files: roads; `raul picks clear` takes a pick back\n\
         these picks of the list do nothing yet, because the Mod is not switched on in the Profile or the Instance has \
         no such group: roads: Poster\n\
         each Mod is a change of its own; `raul instance undo` takes back the last one"
    );
    assert_eq!(
        world.lines("modlist.txt"),
        [
            "-Fog",
            "+Paint",
            "-Looks_separator",
            "+Roads",
            "+Signs",
            "-Ways_separator",
            "+Mine"
        ]
    );
    // The rule of the masterlist puts the signs after the roads.
    assert!(world.signs_come_after_roads());
    assert_eq!(world.text("mods/Paint/style.txt"), "red.txt");
    assert_eq!(world.text("mods/Paint/glow.txt"), "glow.txt");
    assert_eq!(world.text("mods/Mine/textures/shared.txt"), mine);
    let meta = world.text("downloads/Roads.zip.meta");
    assert!(meta.contains("installed=true"), "{meta}");

    assert!(world.out_of_date(&INSTALL, plan));
    let before = world.laid();
    let done = world.installs(&json!({}));
    assert!(
        done.text
            .starts_with("4 Mod(s) of the list were in the Profile `Default` already"),
        "{}",
        done.text
    );
    assert_eq!(world.laid(), before);
}

/// `mods.modlist.picks_in_list` and `staging.asset_groups.picks_as_rules`.
#[test]
fn a_pick_of_the_list_comes_when_its_mod_does_and_one_of_the_person_stays() {
    let world = all_there();
    let picks = || world.said(&["picks", "list"], json!({}));
    world.installs(&json!({"only": "roads"}));
    assert!(picks().ends_with("roads: Roads"), "{}", picks());
    let answers =
        json!({"list": "made-up", "mod": "poster", "choose": ["Look/Style=Red", "Extras/Bits="]});
    world.ok(&["modlist", "choices"], answers);
    world.installs(&json!({"only": "poster"}));
    assert!(picks().ends_with("roads: Poster, Roads"), "{}", picks());

    // Nothing is due any more, so a pick that was taken away stays away, and the text says so.
    world.installs(&json!({}));
    world.ok(&["picks", "clear"], json!({"group": "roads"}));
    let done = world.installs(&json!({}));
    assert!(picks().contains("has no picks"), "{}", picks());
    assert!(
        done.text.contains("`raul picks set` sets one: roads"),
        "{}",
        done.text
    );

    let own = all_there();
    own.ok(&["picks", "set"], json!({"group": "roads", "name": "Mine"}));
    let plan = own.plan(&INSTALL, own.wants(&json!({})));
    let stays =
        "your own picks stay for these groups of files, where the list picks another Mod: roads";
    assert!(plan.changes.iter().any(|line| line == stays), "{plan:?}");
    let done = own.installs(&json!({}));
    assert_eq!(done.value["picks"]["kept"], json!(["roads"]));
    let after = own.said(&["picks", "list"], json!({}));
    assert!(after.ends_with("roads: Mine"), "{after}");
}

/// `mods.collections.new_profile`.
#[test]
fn an_instance_without_a_profile_gets_one_with_the_name_of_the_list() {
    let world = no_profile(&five());
    let before = snapshot(&world.folder());
    let nothing = world.plan(&INSTALL, world.wants(&json!({})));
    assert_eq!(
        nothing.changes, [""; 0],
        "without an archive there is no use"
    );
    world.installs(&json!({}));
    assert_eq!(snapshot(&world.folder()), before);

    world.write("downloads/Roads.zip", &with_plugin("Roads"));
    let before = snapshot(&world.folder());
    let plan = world.plan(&INSTALL, world.wants(&json!({})));
    assert_eq!(snapshot(&world.folder()), before, "a plan makes nothing");
    assert_eq!(
        plan.changes[..2],
        [
            "make the Profile `Made up` for the list",
            "install 1 Mod(s) into the Profile `Made up`, in the order of the list: Roads"
        ]
    );
    let Outcome::Completed(done) = world.apply(&INSTALL, plan) else {
        panic!("not applied");
    };
    assert!(
        done.text
            .starts_with("first: the Profile `Made up` is made\n"),
        "{}",
        done.text
    );
    let list = world.text("profiles/Made up/modlist.txt");
    assert!(list.contains("+Roads"), "{list}");
    let picks = world.said(&["picks", "list"], json!({}));
    assert!(picks.ends_with("roads: Roads"), "{picks}");
}

#[test]
fn a_list_goes_into_a_new_profile_next_to_others_only_when_it_is_asked_for() {
    let world = empty_profile(&five());
    world.write("downloads/Roads.zip", &with_plugin("Roads"));
    let why = world.no_plan(&INSTALL, world.wants(&json!({"profile": "Testing"})));
    assert!(
        why.contains("Testing"),
        "a name that is not there is a mistake: {why}"
    );
    let before = world.lines("modlist.txt");
    let testing = json!({"new_profile": true, "profile": "Testing"});
    // As if a run stopped right after it had made the Profile: the same command goes on in it.
    world.ok(&["profile", "create"], json!({"name": "Testing"}));
    world.installs(&testing);
    let list = world.text("profiles/Testing/modlist.txt");
    assert!(list.contains("+Roads"), "{list}");
    assert_eq!(world.lines("modlist.txt"), before);
    assert_eq!(world.plan(&INSTALL, world.wants(&testing)).changes, [""; 0]);
    world.write("downloads/Signs.zip", &with_plugin("Signs"));
    let own = world.plan(&INSTALL, world.wants(&json!({"new_profile": true})));
    assert_eq!(own.changes[0], "make the Profile `Made up` for the list");
    let shared = "`Roads` is left as it is: a folder of this name is in the Instance";
    let told = |line: &String| line.starts_with(shared);
    assert!(own.changes.iter().any(told), "{own:?}");
    let done = world.installs(&json!({"new_profile": true}));
    let select =
        "first: the Profile `Made up` is made; `raul profile select` makes it the active one\n";
    assert!(done.text.starts_with(select), "{}", done.text);
}

#[test]
fn a_mod_that_waited_goes_in_when_the_person_answered() {
    let world = all_there();
    let done = world.installs(&json!({"ask": true}));
    let waits = done.value["waiting"].as_array().unwrap();
    assert_eq!(
        (&waits[0]["id"], &waits[1]["id"]),
        (&json!("paint"), &json!("poster"))
    );
    assert!(
        waits[0]["why"]
            .as_str()
            .unwrap()
            .contains("answer for yourself")
    );
    for id in ["paint", "poster"] {
        let mine = json!({"list": "made-up", "mod": id, "choose": ["Look/Style=Blue"]});
        world.ok(&["modlist", "choices"], mine);
    }
    let done = world.installs(&json!({"ask": true}));
    assert_eq!(done.value["waiting"], json!([]), "{}", done.text);
    assert_eq!(world.text("mods/Paint/style.txt"), "blue.txt");
    let state: Value = serde_json::from_str(&world.text(".raul/modlist-state.json")).unwrap();
    let installed = &state["lists"]["made-up@Default"]["installed"];
    assert_eq!(installed["paint"]["choices"], "custom");
    assert_eq!(installed["poster"]["choices"], Value::Null);
    // Below the Mods of the list that come after it.
    let mods = world.lines("modlist.txt");
    let at = |line: &str| mods.iter().position(|other| other == line).unwrap();
    assert!(at("+Paint") > at("-Fog"), "{mods:?}");
}

#[test]
fn an_answer_of_the_list_that_is_gone_waits_for_the_person_and_the_rest_goes_in() {
    let list = five().replace("name = \"Red\"", "name = \"Green\"");
    let world = empty_profile(&list);
    world.write("downloads/Signs.zip", &with_plugin("Signs"));
    world.write("downloads/Paint.zip", &paint());
    let done = world.installs(&json!({}));
    let waits = &done.value["waiting"][0];
    assert_eq!(waits["id"], "paint", "{}", done.text);
    let why = waits["why"].as_str().unwrap();
    assert!(why.contains("no longer offers `Green`"), "{why}");
    assert_eq!(world.lines("modlist.txt"), ["+Signs", "-Ways_separator"]);
}

#[test]
fn an_installer_is_asked_when_its_turn_comes_and_not_only_before_the_first_mod() {
    let asks = String::from_utf8(ASKS_WITH_SIGNS.to_vec()).unwrap();
    let list = r#"
[[mods]]
id = "signs"
name = "Signs"
source = { type = "manual", file_name = "Signs.zip" }

[[mods]]
id = "patch"
name = "Patch"
source = { type = "manual", file_name = "Patch.zip" }
[[mods.fomod.choices]]
step = "Signs"
group = "For"
options = [{ name = "New signs" }]
"#;
    let world = empty_profile(list);
    world.write("downloads/Signs.zip", &with_plugin("Signs"));
    let patch = ZipBuilder::new()
        .file("fomod/ModuleConfig.xml", asks.as_bytes())
        .file("core.txt", b"core")
        .file("new.txt", b"new")
        .file("old.txt", b"old");
    world.write("downloads/Patch.zip", &patch.bytes());
    let done = world.installs(&json!({}));
    assert_eq!(
        done.value["went_in"].as_array().unwrap().len(),
        2,
        "{}",
        done.text
    );
    assert_eq!(world.text("mods/Patch/signs.txt"), "new");
}

/// Asks something only when the plugin of `Signs` is active.
const ASKS_WITH_SIGNS: &[u8] = br#"<config><moduleName>Patch</moduleName>
  <requiredInstallFiles><file source="core.txt" destination="core.txt"/></requiredInstallFiles>
  <installSteps order="Explicit">
    <installStep name="Signs">
      <visible><dependencies><fileDependency file="Signs.esp" state="Active"/></dependencies></visible>
      <optionalFileGroups order="Explicit">
        <group name="For" type="SelectExactlyOne"><plugins order="Explicit">
          <plugin name="Old signs"><files><file source="old.txt" destination="signs.txt"/></files>
            <typeDescriptor><type name="Optional"/></typeDescriptor></plugin>
          <plugin name="New signs"><files><file source="new.txt" destination="signs.txt"/></files>
            <typeDescriptor><type name="Optional"/></typeDescriptor></plugin>
        </plugins></group>
      </optionalFileGroups></installStep>
  </installSteps></config>"#;

#[test]
fn an_archive_that_is_not_the_one_of_the_list_is_never_installed() {
    /// Puts another file in the place of the archive when its turn comes.
    struct Swaps<'a>(&'a Path);
    impl ProgressSink for Swaps<'_> {
        fn report(&mut self, event: &Event) {
            if event.label == "installing Roads" {
                std::fs::write(self.0, with_plugin("Other")).unwrap();
            }
        }
    }
    let world = all_there();
    let file = world.folder().join("downloads").join("Roads.zip");
    let only = world.wants(&json!({"only": "roads"}));
    let job = world.job(&INSTALL);
    let cancel = CancelToken::new();
    let ran = raul_job::run_guarded(job.as_ref(), only.clone(), &mut Swaps(&file), &cancel);
    let Outcome::Completed(done) = ran else {
        panic!("{ran:?}");
    };
    assert_eq!(done.verdict, Verdict::Problem);
    let why = done.value["failed"][0]["why"].as_str().unwrap();
    assert!(why.starts_with("`Roads.zip` is not the file that the list means: its sha256"));
    assert!(!world.folder().join("mods").join("Roads").exists());

    let done = world.ok(&INSTALL, only);
    assert_eq!(done.verdict, Verdict::Clean);
    let why = done.value["missing"][0]["why"].as_str().unwrap();
    assert!(
        why.starts_with("`Roads.zip` is another file: its sha256"),
        "{why}"
    );
    assert!(!world.folder().join("mods").join("Roads").exists());
}

#[test]
fn a_mod_that_the_person_changed_is_left_alone_until_it_is_asked_for_again() {
    let world = all_there();
    world.installs(&json!({}));
    world.write("mods/Signs/textures/shared.txt", b"mine");
    world.write("mods/Signs/notes.txt", b"mine too");
    world.ok(&["mods", "disable"], json!({"mods": ["Signs"]}));
    let mods = world.lines("modlist.txt");
    let before = world.laid();
    world.installs(&json!({}));
    world.installs(&json!({"only": "signs"}));
    assert_eq!(world.laid(), before);

    let why = world.refused(&INSTALL, world.wants(&json!({"again": true})));
    assert!(why.contains("--only"), "{why}");
    let again = world.wants(&json!({"only": "signs", "again": true}));
    let plan = world.plan(&INSTALL, again.clone());
    assert_eq!(
        plan.changes[0],
        "install the Mod `Signs` again; the files that it has now go to the trash"
    );
    // A stop at any point of this one, too, is made good by the same command.
    for at in 1.. {
        let mut stop = StopAt::new(Stop::Killed, at);
        let ended = stop.run(&world, &INSTALL, again.clone());
        if !ended {
            world.ok(&INSTALL, again.clone());
        }
        assert_eq!(world.text("mods/Signs/textures/shared.txt"), "Signs");
        assert_eq!(world.text("mods/Signs/notes.txt"), "");
        assert_eq!(
            world.lines("modlist.txt"),
            mods,
            "it keeps its place, and stays off"
        );
        if ended {
            break;
        }
    }
    let trash = snapshot(&world.folder().join(".nvmod").join("trash"));
    assert!(trash.values().any(|bytes| bytes == b"mine too"));
}

#[test]
fn a_folder_that_the_profile_does_not_list_is_left_as_it_is() {
    let world = all_there();
    world.write("mods/roads/mine.txt", b"mine");
    let plan = world.plan(&INSTALL, world.wants(&json!({})));
    let note = plan
        .changes
        .iter()
        .find(|line| line.starts_with("`Roads` is left as it is"));
    let note = note.unwrap();
    assert!(note.contains("`raul mods adopt` with its name"), "{note}");
    assert!(
        note.contains("raul modlist install made-up --only roads --again"),
        "{note}"
    );
    let done = world.installs(&json!({}));
    assert_eq!(done.value["left"][0]["id"], "roads");
    assert_eq!(world.text("mods/roads/mine.txt"), "mine");
    let done = world.installs(&json!({"only": "roads", "again": true}));
    assert_eq!(done.verdict, Verdict::Clean, "{}", done.text);
    assert!(
        world
            .lines("modlist.txt")
            .iter()
            .any(|line| line.eq_ignore_ascii_case("+Roads"))
    );
    assert_eq!(world.text("mods/roads/mine.txt"), "");
}

#[test]
fn a_mod_whose_folder_is_gone_goes_in_at_the_place_that_it_had() {
    let world = all_there();
    world.installs(&json!({}));
    let whole = world.laid();
    std::fs::remove_dir_all(world.folder().join("mods").join("Paint")).unwrap();
    let done = world.installs(&json!({}));
    assert_eq!(done.value["went_in"][0]["id"], "paint", "{}", done.text);
    assert_eq!(world.laid(), whole);
}

#[test]
fn a_list_with_tale_of_two_wastelands_is_refused_without_it_and_lists_it_when_it_is_there() {
    let list = r#"
[[mods]]
id = "signs"
name = "Signs"
source = { type = "manual", file_name = "Signs.zip" }

[[mods]]
id = "ttw"
name = "Tale of Two Wastelands"
source = { type = "tool", tool = "made-up" }
"#;
    let world = empty_profile(list);
    world.write("downloads/Signs.zip", &with_plugin("Signs"));
    let why = world.no_plan(&INSTALL, world.wants(&json!({})));
    assert!(why.contains("raul ttw install"), "{why}");
    world.write("mods/Tale of Two Wastelands/made-up.txt", b"made up");
    let plan = world.plan(&INSTALL, world.wants(&json!({})));
    assert!(plan.changes[0].starts_with("list Tale of Two Wastelands in the Profile"));
    world.installs(&json!({}));
    assert_eq!(
        world.lines("modlist.txt"),
        ["+Tale of Two Wastelands", "+Signs"]
    );
}

#[test]
fn a_sort_that_cannot_be_done_leaves_the_mods_and_is_done_by_the_next_run() {
    let world = all_there();
    // This program fetches nothing, so there is no masterlist.
    let done = world.ok(&INSTALL, json!({"list": "made-up"}));
    assert_eq!(done.verdict, Verdict::Problem);
    assert!(
        done.text.contains("the Load order is not sorted: "),
        "{}",
        done.text
    );
    assert!(
        done.text.contains("the same command tries the rest again"),
        "{}",
        done.text
    );
    assert_eq!(done.value["went_in"].as_array().unwrap().len(), 4);
    let plan = world.plan(&INSTALL, world.wants(&json!({})));
    assert!(
        plan.changes[1].starts_with("sort the Load order"),
        "{plan:?}"
    );
    let done = world.installs(&json!({}));
    assert_eq!(
        (done.verdict, &done.value["sorted"]),
        (Verdict::Clean, &json!(true))
    );
    assert!(world.signs_come_after_roads());

    let world = all_there();
    let done = world.ok(&INSTALL, json!({"list": "made-up", "no_sort": true}));
    assert_eq!(done.verdict, Verdict::Clean, "{}", done.text);
    assert!(!done.text.contains("sorted"), "{}", done.text);
}

#[test]
fn what_cannot_be_known_or_read_is_refused_before_the_first_mod() {
    let world = all_there();
    world.write("broken.yaml", b"plugins: [");
    for file in [
        world.root().join("nothing.yaml"),
        world.folder().join("broken.yaml"),
    ] {
        let why = world.no_plan(&INSTALL, world.wants(&json!({"masterlist": file})));
        assert!(
            why.contains("the masterlist ") && why.contains(".yaml cannot be read"),
            "{why}"
        );
    }
    world.write(".raul/modlist-state.json", b"{");
    let why = world.no_plan(&INSTALL, world.wants(&json!({})));
    assert!(why.contains("modlist-state.json"), "{why}");
}

#[test]
fn an_archive_that_cannot_be_read_does_not_keep_the_others_out() {
    let world = all_there();
    world.write("downloads/Signs.zip", b"PK\x03\x04 cut off");
    let plan = world.plan(&INSTALL, world.wants(&json!({})));
    let note =
        |line: &String| line.starts_with("`Signs` stays out, because its archive cannot be read");
    assert!(plan.changes.iter().any(note), "{plan:?}");
    let done = world.installs(&json!({}));
    assert_eq!(done.verdict, Verdict::Problem);
    assert_eq!(done.value["failed"][0]["id"], "signs");
    assert_eq!(done.value["went_in"].as_array().unwrap().len(), 3);
}
