// SPDX-License-Identifier: GPL-3.0-only

//! The jobs of the packages on a made-up Instance.

use std::path::PathBuf;

use nvbase_jobs::{CancelToken, Failure, NoProgress, Outcome};
use nvdata_testkit::plugin_builder::PluginBuilder;
use nvmod_instance::Game;
use nvmod_testkit::ZipBuilder;
use raul_job::{Face, ParamKind};
use serde_json::{Value, json};

use crate::instance::UNDO;
use crate::instance::tests::World;

/// A made-up installer: one step that must have an answer, and one that is only shown for `Red`.
const ASKS: &str = r#"<config><moduleName>Paint</moduleName>
  <requiredInstallFiles><file source="core.txt" destination="core.txt"/></requiredInstallFiles>
  <installSteps order="Explicit">
    <installStep name="Look"><optionalFileGroups order="Explicit">
      <group name="Style" type="SelectExactlyOne"><plugins order="Explicit">
        <plugin name="Red"><description>the red one</description>
          <files><file source="red.txt" destination="style.txt"/></files>
          <conditionFlags><flag name="style">red</flag></conditionFlags>
          <typeDescriptor><type name="Optional"/></typeDescriptor></plugin>
        <plugin name="Blue"><files><file source="blue.txt" destination="style.txt"/></files>
          <conditionFlags><flag name="style">blue</flag></conditionFlags>
          <typeDescriptor><type name="Optional"/></typeDescriptor></plugin>
      </plugins></group>
    </optionalFileGroups></installStep>
    <installStep name="Extras"><visible><dependencies><flagDependency flag="style" value="red"/></dependencies></visible>
      <optionalFileGroups order="Explicit">
        <group name="Bits" type="SelectAny"><plugins order="Explicit">
          <plugin name="Glow"><files><file source="glow.txt" destination="extras/glow.txt"/></files>
            <typeDescriptor><type name="Optional"/></typeDescriptor></plugin>
          <plugin name="Dull"><files><file source="dull.txt" destination="extras/dull.txt"/></files>
            <typeDescriptor><type name="Optional"/></typeDescriptor></plugin>
        </plugins></group>
      </optionalFileGroups></installStep>
  </installSteps></config>"#;

impl World {
    /// A zip with these files, at this place in the folder of the Instance.
    fn zip(&self, place: &str, files: &[(&str, &[u8])]) -> PathBuf {
        let zip = files.iter().fold(ZipBuilder::new(), |zip, (file, bytes)| {
            zip.file(file, bytes)
        });
        self.write(place, &zip.bytes());
        self.folder().join(place)
    }

    /// The archive of a Mod with one plugin and one text.
    fn roads(&self) -> PathBuf {
        self.zip(
            "archives/Roads.zip",
            &[("Roads.esp", b"made up"), ("textures/road.txt", b"road")],
        )
    }

    /// The archive of a Mod whose installer asks.
    fn paint(&self) -> PathBuf {
        self.zip(
            "archives/Paint.zip",
            &[
                ("fomod/ModuleConfig.xml", ASKS.as_bytes()),
                ("core.txt", b"core"),
                ("red.txt", b"red"),
                ("blue.txt", b"blue"),
                ("glow.txt", b"glow"),
                ("dull.txt", b"dull"),
            ],
        )
    }

    /// The entries of the Mod list, the highest priority first.
    fn mods(&self) -> Vec<String> {
        self.ok(&["mods", "list"], json!({})).value["mods"]
            .as_array()
            .unwrap()
            .iter()
            .map(|row| row["name"].as_str().unwrap().to_owned())
            .collect()
    }

    /// Whether the plugin is active.
    fn active(&self, plugin: &str) -> bool {
        self.ok(&["plugins", "list"], json!({})).value["plugins"]
            .as_array()
            .unwrap()
            .iter()
            .any(|row| row["name"] == plugin && row["active"] == true)
    }

    /// What a program writes into the Staging tree of the Profile.
    fn program_writes(&self, file: &str, bytes: &[u8]) {
        self.write(&format!("staging/Default/data/{file}"), bytes);
    }

    /// The files of Overwrite, as the job lists them.
    fn overwrite(&self) -> Vec<String> {
        self.ok(&["mods", "overwrite", "list"], json!({})).value["files"]
            .as_array()
            .unwrap()
            .iter()
            .map(|file| file["path"].as_str().unwrap().to_owned())
            .collect()
    }

    /// Undoes the last change and returns the line that says which it was, without its time.
    fn undone(&self) -> String {
        let done = self.ok(&["instance", "undo"], json!({}));
        let line = done.value["changes"][0].as_str().unwrap();
        line.split(", made at ").next().unwrap().to_owned()
    }
}

/// `text` as it reads on every system: `/` between folders, and the folder of the world as `<world>`.
fn clean(world: &World, text: &str) -> String {
    let slashes = |text: &str| text.replace('\\', "/");
    slashes(text).replace(&slashes(&world.root().display().to_string()), "<world>")
}

#[test]
fn install_shows_its_plan_installs_and_undo_removes_the_mod_again() {
    let world = World::new();
    let request = json!({"archive": world.roads()});
    let before = nvmod_testkit::snapshot(&world.folder());
    let plan = world.plan(&["mods", "install"], request);
    assert_eq!(nvmod_testkit::snapshot(&world.folder()), before);
    assert_eq!(
        plan.changes,
        [
            "install the Mod `Roads` in the Profile `Default`: 2 file(s)",
            "files: Roads.esp, textures/road.txt",
            "activate, at the end of the Load order: Roads.esp",
        ]
    );
    let Outcome::Completed(done) = world.apply(&["mods", "install"], plan) else {
        panic!("not applied");
    };
    assert!(
        done.text.starts_with("done: install the Mod `Roads`"),
        "{}",
        done.text
    );
    assert!(
        done.text.ends_with(&format!("undo with `{UNDO}`")),
        "{}",
        done.text
    );
    assert_eq!(done.value["profile"], "Default");
    assert_eq!(world.mods(), ["Roads", "Alpha", "Beta", "Gamma"]);
    assert!(world.active("Roads.esp"));
    assert_eq!(world.text("staging/Default/data/textures/road.txt"), "road");

    let plan = world.plan(&["instance", "undo"], json!({}));
    assert!(
        plan.changes[0].starts_with(
            "undo the install of the Mod `Roads` in the Profile `Default`: the Mod is removed"
        ),
        "{:?}",
        plan.changes
    );
    let Outcome::Completed(done) = world.apply(&["instance", "undo"], plan) else {
        panic!("not undone");
    };
    assert_eq!(done.value["undo"], false, "there is no undo of an undo");
    assert_eq!(world.mods(), ["Alpha", "Beta", "Gamma"]);
    assert!(!world.active("Roads.esp"));
}

#[test]
fn a_place_in_the_mod_list_counts_from_1_or_names_the_mod_above() {
    let world = World::new();
    let roads = world.roads();
    world.ok(
        &["mods", "install"],
        json!({"archive": roads, "name": "Second", "position": 2}),
    );
    world.ok(
        &["mods", "install"],
        json!({"archive": roads, "name": "Below", "after": "Beta"}),
    );
    assert_eq!(world.mods(), ["Alpha", "Second", "Beta", "Below", "Gamma"]);
    for bad in [
        json!({"archive": roads, "position": 0}),
        json!({"archive": roads, "position": 1, "after": "Beta"}),
        json!({"archive": roads, "after": "Nope"}),
    ] {
        world.refused(&["mods", "install"], bad);
    }
}

#[test]
fn a_mod_of_the_same_name_is_refused_until_the_player_says_what_to_do() {
    let world = World::new();
    let install = &["mods", "install"];
    world.ok(install, json!({"archive": world.roads()}));
    let newer = world.zip(
        "archives/newer/Roads.zip",
        &[("textures/road.txt", b"new road")],
    );
    let why = world.refused(install, json!({"archive": newer}));
    assert!(why.contains("Roads"), "{why}");

    let plan = world.plan(install, json!({"archive": newer, "on_conflict": "rename"}));
    assert!(
        plan.changes[0].contains("there is a Mod of the other name"),
        "{:?}",
        plan.changes
    );
    let plan = world.plan(install, json!({"archive": newer, "on_conflict": "merge"}));
    assert!(
        plan.changes[0].starts_with("lay the new files over"),
        "{:?}",
        plan.changes
    );

    let done = world.ok(install, json!({"archive": newer, "on_conflict": "replace"}));
    assert!(done.text.contains("go to the trash"), "{}", done.text);
    assert_eq!(world.text("mods/Roads/textures/road.txt"), "new road");
    assert!(!world.folder().join("mods/Roads/Roads.esp").exists());
    world.undone();
    assert_eq!(world.text("mods/Roads/textures/road.txt"), "road");
}

#[test]
fn a_mod_of_the_other_game_is_refused_until_the_player_says_so_from_a_path_and_from_the_downloads()
{
    for (own, main_file, other) in [
        (Game::NewVegas, "Fallout3.esm", "Fallout 3"),
        (Game::Fallout3, "FalloutNV.esm", "Fallout: New Vegas"),
    ] {
        let world = World::of(own);
        let lamps = PluginBuilder::new().requires(main_file).build();
        let path = world.zip("archives/Lamps.zip", &[("Lamps.esp", &lamps)]);
        world.zip("downloads/Rugs.zip", &[("Rugs.esp", &lamps)]);
        for (job, archive, plugin) in [
            (&["mods", "install"][..], json!(path), "Lamps.esp"),
            (
                &["mods", "downloads", "install"][..],
                json!("Rugs.zip"),
                "Rugs.esp",
            ),
        ] {
            let reason = format!("the Mod is of {other} and not of ");
            let needs = format!("`{plugin}` needs `{main_file}`");
            let why = world.no_plan(job, json!({"archive": archive}));
            assert!(why.starts_with(&reason) && why.contains(&needs), "{why}");
            assert!(why.contains("--other-game"), "{why}");
            let request = json!({"archive": archive, "other_game": true});
            let plan = world.plan(job, request.clone());
            let line = plan.changes.iter().find(|line| line.starts_with("note: "));
            assert!(line.unwrap().contains(&needs), "{:?}", plan.changes);
            world.ok(job, request);
            assert!(world.active(plugin));
        }
    }
}

#[test]
fn a_mod_for_both_games_is_installed_with_a_line_that_says_what_it_needs() {
    let world = World::new();
    let both = PluginBuilder::new()
        .requires("FalloutNV.esm")
        .requires("Fallout3.esm")
        .build();
    let archive = world.zip("archives/Lamps.zip", &[("Lamps.esp", &both)]);
    let done = world.ok(&["mods", "install"], json!({"archive": archive}));
    let line = "note: a part of the Mod is of Fallout 3: `Lamps.esp` needs `Fallout3.esm`; the files of Fallout 3 \
                are there when Tale of Two Wastelands is in the Profile";
    assert!(done.text.contains(line), "{}", done.text);
}

#[test]
fn an_installer_that_asks_is_answered_step_by_step_or_nothing_is_installed() {
    let world = World::new();
    let paint = world.paint();
    let why = world.no_plan(&["mods", "install"], json!({"archive": paint}));
    assert_eq!(
        why.lines().take(3).collect::<Vec<_>>(),
        [
            "the installer of this Mod asks something first, and nothing was changed:",
            "  Look/Style (choose one): `Red`, `Blue`",
            "  Extras/Bits (choose 0 to 2): `Glow`, `Dull`",
        ]
    );
    assert!(why.contains("--choose"), "{why}");

    let ask = |request: Value| world.ok(&["mods", "questions"], request);
    let first = ask(json!({"archive": paint}));
    assert_eq!(
        first.text,
        "step 1: Look\n  Look/Style (choose one)\n      Red: the red one\n      Blue\n\
         `*` marks what is chosen, or what the installer suggests\n\
         answer with --choose \"Look/Style=Red\", here for the next step and at `raul mods install`"
    );
    let last = ask(json!({"archive": paint, "choose": ["Look/Style=Red", "Extras/Bits=Glow"]}));
    assert!(
        last.text
            .starts_with("no question is open: the Mod has 3 file(s)"),
        "{}",
        last.text
    );
    assert_eq!(last.value["step"], Value::Null);

    // The result of `questions` is a file of answers.
    world.write("answers.json", last.value.to_string().as_bytes());
    let file = world.folder().join("answers.json");
    world.ok(
        &["mods", "install"],
        json!({"archive": paint, "answers": file}),
    );
    let saved: Value =
        serde_json::from_str(&world.text("mods/Paint/.nvmod/fomod-answers.json")).unwrap();
    assert_eq!(saved["answers"], last.value["answers"]);
    assert_eq!(world.text("mods/Paint/style.txt"), "red");
    assert_eq!(world.text("mods/Paint/extras/glow.txt"), "glow");

    let two =
        json!({"archive": paint, "name": "Other", "choose": ["Look/Style=Red", "Look/Style=Blue"]});
    let why = world.refused(&["mods", "install"], two);
    assert!(why.contains("Look/Style"), "one option only: {why}");
    let unknown = json!({"archive": paint, "name": "Other", "choose": ["Look/Style=Green"]});
    let why = world.refused(&["mods", "install"], unknown);
    assert!(why.contains("Green"), "{why}");
}

/// A person who types these lines, and what that person read.
struct Types {
    lines: Vec<String>,
    read: String,
}

impl Types {
    fn new(lines: &[&str]) -> Self {
        Self {
            lines: lines.iter().rev().map(|line| (*line).to_owned()).collect(),
            read: String::new(),
        }
    }
}

impl raul_job::Person for Types {
    fn tell(&mut self, text: &str) {
        self.read.push_str(text);
        self.read.push('\n');
    }

    fn answer(&mut self, question: &str) -> Option<String> {
        self.read.push_str(question);
        let line = self.lines.pop();
        self.read.push('\n');
        line
    }
}

/// `mods.fomod.terminal_session`: what a terminal does with a job that asks.
fn ask(world: &World, path: &[&str], request: &Value, person: &mut Types) -> Option<Value> {
    let (job, stop) = (world.job(path), CancelToken::new());
    let first = job.ask(request, None, person, &stop);
    if let Outcome::Completed(Some(answered)) = first {
        return Some(answered);
    }
    let Outcome::Failed(why) = job.plan(request.clone(), &mut NoProgress, &stop) else {
        return None;
    };
    match job.ask(request, Some(&why), person, &stop) {
        Outcome::Completed(answered) => answered,
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_person_at_a_terminal_answers_one_by_one_and_can_repeat_it_from_the_file() {
    let world = World::new();
    let paint = world.paint();
    let install = &["mods", "install"][..];
    let file = world.folder().join("paint.json");
    let mut person = Types::new(&["9", "1", "1 2", file.to_str().unwrap()]);
    let request = json!({"archive": paint});
    let answered = ask(&world, install, &request, &mut person).unwrap();
    let read = person.read.replace(&file.display().to_string(), "<file>");
    insta::assert_snapshot!(read, @r#"
    The installer of this Mod asks something. Type the numbers of your choice, or nothing for what is ticked.
    Step 1: Look
    Group Style (SelectExactlyOne, choose 1 to 1)
      1. [ ] Red [Optional]
           the red one
      2. [ ] Blue [Optional]
    choose> 
      there is no option 9
    Group Style (SelectExactlyOne, choose 1 to 1)
      1. [ ] Red [Optional]
           the red one
      2. [ ] Blue [Optional]
    choose> 
    Step 2: Extras
    Group Bits (SelectAny, choose 0 to 2)
      1. [ ] Glow [Optional]
      2. [ ] Dull [Optional]
    choose> 
    Keep the answers in a file, for --answers? Type its name, or nothing for no file: 
    wrote the answers to <file>
    "#);
    assert_eq!(
        answered["choose"],
        json!(["Extras/Bits=Glow", "Extras/Bits=Dull", "Look/Style=Red"])
    );
    let done = world.ok(install, answered);
    let from_file = json!({"archive": paint, "answers": file, "name": "Again"});
    let again = world.ok(install, from_file);
    assert_eq!(
        done.value["report"]["files"],
        again.value["report"]["files"]
    );
    assert_eq!(world.text("mods/Again/style.txt"), "red");

    // Without a new answer `reconfigure` asks again, with the old choices ticked. An answer that is given is not asked.
    let reconfigure = &["mods", "reconfigure"][..];
    let mut person = Types::new(&["2", "", ""]);
    let answered = ask(&world, reconfigure, &json!({"name": "Paint"}), &mut person).unwrap();
    assert!(person.read.contains("  1. [x] Red"), "{}", person.read);
    world.ok(reconfigure, answered);
    assert_eq!(world.text("mods/Paint/style.txt"), "blue");
    // Red opens a step that Blue did not have, so only that one is asked. Blue opens nothing.
    let given = json!({"name": "Paint", "choose": ["Look/Style=Red"]});
    let mut person = Types::new(&["2", ""]);
    let answered = ask(&world, reconfigure, &given, &mut person).unwrap();
    assert!(!person.read.contains("Group Style"), "{}", person.read);
    assert_eq!(
        answered["choose"],
        json!(["Look/Style=Red", "Extras/Bits=Dull"])
    );
    let given = json!({"name": "Paint", "choose": ["Look/Style=Blue"]});
    let nothing = ask(&world, reconfigure, &given, &mut Types::new(&[]));
    assert_eq!(nothing, None);
}

#[test]
fn nothing_is_asked_when_no_question_is_open_and_an_end_of_the_input_installs_nothing() {
    let world = World::new();
    let paint = world.paint();
    let install = &["mods", "install"][..];
    let mut nobody = Types::new(&[]);
    let settled = json!({"archive": paint, "choose": ["Look/Style=Red", "Extras/Bits="]});
    assert_eq!(ask(&world, install, &settled, &mut nobody), None);
    let gone = json!({"archive": world.folder().join("gone.zip")});
    assert_eq!(ask(&world, install, &gone, &mut nobody), None);
    assert_eq!(nobody.read, "", "another refusal is no question");

    let why = Failure::refused(format!("{}, and more", super::terminal::ASKS_FIRST));
    let open = json!({"archive": paint});
    let ended = world
        .job(install)
        .ask(&open, Some(&why), &mut nobody, &CancelToken::new());
    let Outcome::Failed(why) = ended else {
        panic!("{ended:?}");
    };
    assert!(why.summary.contains("input ended"), "{why}");
    let stopped = CancelToken::new();
    stopped.cancel();
    let why = Failure::refused(super::terminal::ASKS_FIRST);
    let ended = world
        .job(install)
        .ask(&open, Some(&why), &mut nobody, &stopped);
    assert_eq!(ended, Outcome::Cancelled);
}

#[test]
fn an_answer_comes_back_from_choose_whatever_the_names_are() {
    for (question, options) in [
        ("Look/Style", &["Red"][..]),
        ("Look/Style", &[]),
        ("a=b/c", &["d=e", " f "]),
        ("\"q\"/x", &["\"y\""]),
        ("q", &["\"y\""]),
    ] {
        let options: Vec<String> = options.iter().map(|&o| o.to_owned()).collect();
        let written = super::requests::choice(question, &options);
        let read = super::requests::answers(None, &written).unwrap();
        assert_eq!(read.get(question), Some(&options), "{written:?}");
    }
    let plain = super::requests::choice("Look/Style", &["Red".to_owned()]);
    assert_eq!(plain, ["Look/Style=Red"]);
}

#[test]
fn an_installer_writes_nothing_outside_the_folder_of_its_mod() {
    let world = World::new();
    let xml = r#"<config><requiredInstallFiles><file source="x.txt" destination="..\..\escape.txt"/>
        </requiredInstallFiles></config>"#;
    let files = [("fomod/ModuleConfig.xml", xml.as_bytes()), ("x.txt", b"x")];
    let slip = world.zip("archives/Slip.zip", &files);
    let why = world.refused(&["mods", "install"], json!({"archive": slip}));
    assert!(why.contains("escape.txt"), "{why}");
}

#[test]
fn a_folder_and_an_archive_with_a_folder_around_its_files_are_installed() {
    let world = World::new();
    let install = &["mods", "install"];
    let made = world.folder().join("archives").join("Made Mod");
    world.write("archives/Made Mod/textures/made.txt", b"made");
    let before = nvmod_testkit::snapshot(&made);
    world.ok(install, json!({"archive": made}));
    assert_eq!(world.text("mods/Made Mod/textures/made.txt"), "made");
    assert_eq!(nvmod_testkit::snapshot(&made), before);

    let wrapped = world.zip(
        "archives/Wrapped-58277-1-2-1600000000.zip",
        &[
            ("Wrapped v1/Data/textures/a.txt", b"a"),
            ("Wrapped v1/Data/Wrapped.esp", b"made up"),
        ],
    );
    world.ok(install, json!({"archive": wrapped, "name": "Wrapped"}));
    assert_eq!(world.text("mods/Wrapped/textures/a.txt"), "a");
    assert!(world.active("Wrapped.esp"));
    let meta = world.text("mods/Wrapped/meta.ini");
    assert!(meta.contains("modid=58277\n"), "{meta}");
}

#[test]
fn reinstall_keeps_the_answers_and_reconfigure_changes_them() {
    let world = World::new();
    let paint = world.paint();
    world.ok(
        &["mods", "install"],
        json!({"archive": paint, "choose": ["Look/Style=Blue"], "after": "Alpha"}),
    );
    world.write("mods/Paint/style.txt", b"changed by hand");
    let done = world.ok(&["mods", "reinstall"], json!({"name": "Paint"}));
    assert!(
        done.text.starts_with("done: install again the Mod `Paint`"),
        "{}",
        done.text
    );
    assert_eq!(world.text("mods/Paint/style.txt"), "blue");

    let old = world.ok(
        &["mods", "questions"],
        json!({"installed": "Paint", "every_choice": true}),
    );
    assert!(old.text.contains("* Blue"), "{}", old.text);
    let choose = json!({"name": "Paint", "choose": ["Look/Style=Red", "Extras/Bits="]});
    world.ok(&["mods", "reconfigure"], choose);
    assert_eq!(world.text("mods/Paint/style.txt"), "red");
    assert_eq!(
        world.mods(),
        ["Alpha", "Paint", "Beta", "Gamma"],
        "it keeps its place"
    );
    world.undone();
    assert_eq!(world.text("mods/Paint/style.txt"), "blue");

    let why = world.refused(&["mods", "reinstall"], json!({"name": "Nope"}));
    assert!(why.contains("Nope"), "{why}");
}

#[test]
fn a_limit_of_the_request_stops_an_archive_that_is_too_large() {
    let world = World::new();
    let request = json!({"archive": world.roads(), "max_extract_bytes": 4});
    let job = world.job(&["mods", "install"]);
    let outcome = job.plan(
        request,
        &mut nvbase_jobs::NoProgress,
        &nvbase_jobs::CancelToken::new(),
    );
    assert!(matches!(outcome, Outcome::Failed(_)), "{outcome:?}");
    assert_eq!(world.mods(), ["Alpha", "Beta", "Gamma"]);
}

#[test]
fn a_changed_archive_or_a_newer_change_makes_a_plan_out_of_date() {
    let world = World::new();
    let path = &["mods", "install"];
    let plan = world.plan(path, json!({"archive": world.roads()}));
    world.zip(
        "archives/Roads.zip",
        &[("textures/other.txt", b"another archive")],
    );
    assert!(world.out_of_date(path, plan));
    world.ok(&["mods", "disable"], json!({"mods": ["Beta"]}));
    let plan = world.plan(&["instance", "undo"], json!({}));
    world.ok(&["mods", "disable"], json!({"mods": ["Alpha"]}));
    assert!(world.out_of_date(&["instance", "undo"], plan));
}

#[test]
fn a_download_is_listed_installed_hidden_and_forgotten() {
    let world = World::new();
    let empty = world.ok(&["mods", "downloads", "list"], json!({}));
    assert_eq!(
        clean(&world, &empty.text),
        "0 archive(s) in <world>/instances/main/downloads"
    );
    world.zip("downloads/Trees 1.zip", &[("textures/tree.txt", b"tree")]);
    let of_trees = json!({"archive": "Trees 1.zip"});
    let done = world.ok(
        &["mods", "downloads", "install"],
        json!({"archive": "Trees 1.zip", "name": "Trees"}),
    );
    assert!(
        done.text.starts_with("done: install the Mod `Trees`"),
        "{}",
        done.text
    );
    let list = world.ok(&["mods", "downloads", "list"], json!({}));
    assert!(
        list.text.ends_with("  installed     Trees 1.zip -> Trees"),
        "{}",
        list.text
    );
    let shown = world.ok(&["mods", "downloads", "show"], of_trees.clone());
    assert!(
        shown
            .text
            .starts_with("Trees 1.zip\n  state: installed\n  size: "),
        "{}",
        shown.text
    );
    assert_eq!(shown.value["state"], "installed");
    assert_eq!(shown.value["installed_as"], "Trees");

    let hide = &["mods", "downloads", "hide"];
    let done = world.ok(hide, of_trees.clone());
    assert_eq!(
        done.text,
        "done: hide `Trees 1.zip` in the list of downloads"
    );
    assert_eq!(
        world.plan(hide, of_trees.clone()).changes,
        [""; 0],
        "it is hidden"
    );
    world.ok(&["mods", "downloads", "unhide"], of_trees.clone());

    let forget = world.ok(&["mods", "downloads", "forget"], of_trees.clone());
    assert!(forget.text.contains("no Mod changes"), "{}", forget.text);
    assert!(!forget.text.contains(UNDO), "{}", forget.text);
    assert_eq!(world.mods()[0], "Trees");
    world.refused(&["mods", "downloads", "show"], of_trees);
}

#[test]
fn an_archive_that_is_not_there_is_refused_before_anything_is_written() {
    let world = World::new();
    let gone = json!({"archive": world.folder().join("gone.zip")});
    let why = world.refused(&["mods", "install"], gone);
    assert!(why.contains("gone.zip"), "{why}");
}

#[test]
fn undo_goes_back_one_change_at_a_time_and_ends_with_a_refusal() {
    let world = World::new();
    let before = world.text("profiles/Default/modlist.txt");
    world.ok(&["mods", "disable"], json!({"mods": ["Beta"]}));
    world.ok(&["plugins", "disable"], json!({"plugins": ["Alpha.esp"]}));
    assert!(
        world
            .undone()
            .starts_with("undo the last change of the plugins")
    );
    assert!(world.active("Alpha.esp"));
    assert!(
        world
            .undone()
            .starts_with("undo the last change of the Mod list")
    );
    assert_eq!(world.text("profiles/Default/modlist.txt"), before);
    let why = world.refused(&["instance", "undo"], json!({}));
    assert_eq!(why, "there is no change to undo");
}

#[test]
fn the_trash_says_what_it_holds_and_what_is_deleted_cannot_be_undone() {
    let world = World::new();
    world.ok(&["mods", "remove"], json!({"name": "Gamma"}));
    let shown = world.ok(&["instance", "trash"], json!({}));
    assert!(
        shown.value["bytes"].as_u64().unwrap() > 0,
        "{}",
        shown.value
    );
    assert_eq!(shown.value["due"], json!([]));
    assert!(
        shown.text.ends_with("nothing is due to go"),
        "{}",
        shown.text
    );
    let none = world.plan(&["instance", "trash", "clean"], json!({}));
    assert_eq!(none.changes, [""; 0]);

    let now = json!({"keep": 0, "days": 0});
    let due = world.ok(&["instance", "trash"], now.clone());
    assert!(due.text.contains("due to go: "), "{}", due.text);
    let done = world.ok(&["instance", "trash", "clean"], now);
    assert!(
        done.text.contains("can then no longer be undone"),
        "{}",
        done.text
    );
    assert!(!done.text.contains(UNDO), "{}", done.text);
    world.refused(&["instance", "undo"], json!({}));

    world.ok(&["mods", "remove"], json!({"name": "Beta"}));
    world.ok(&["instance", "trash", "empty"], json!({}));
    let shown = world.ok(&["instance", "trash"], json!({}));
    assert_eq!(shown.value["bytes"], 0);
    assert_eq!(
        world
            .plan(&["instance", "trash", "empty"], json!({}))
            .changes,
        [""; 0]
    );
}

#[test]
fn a_sweep_takes_the_files_of_a_program_to_overwrite_and_has_no_undo() {
    let world = World::new();
    world.ok(&["mods", "install"], json!({"archive": world.roads()}));
    let sweep = &["mods", "overwrite", "sweep"];
    assert_eq!(world.plan(sweep, json!({})).changes, [""; 0]);
    world.program_writes("logs/run.log", b"log");
    let done = world.ok(sweep, json!({}));
    assert_eq!(
        done.text.lines().next(),
        Some("done: take 1 file(s) that a program wrote out of the Staging tree: logs/run.log")
    );
    assert!(done.text.contains("a sweep has no undo"), "{}", done.text);
    assert!(!done.text.contains(UNDO), "{}", done.text);
    let list = world.ok(&["mods", "overwrite", "list"], json!({}));
    assert_eq!(
        list.text,
        "Overwrite has 1 file(s)\n  logs/run.log (3 bytes)"
    );
    // An undo passes over the sweep.
    assert!(world.undone().contains("the install of the Mod `Roads`"));
    assert_eq!(world.overwrite(), ["logs/run.log"]);
}

#[test]
fn the_files_of_overwrite_go_to_a_new_mod_to_a_mod_that_is_there_or_to_the_trash() {
    let world = World::new();
    let path = |word: &'static str| ["mods", "overwrite", word];
    for (file, bytes) in [
        ("logs/a.log", &b"a"[..]),
        ("logs/b.log", b"b"),
        ("textures/alpha.txt", b"changed"),
        ("textures/shared.txt", b"whose"),
        ("loose.txt", b"loose"),
    ] {
        world.write(&format!("overwrite/{file}"), bytes);
    }
    let done = world.ok(
        &path("create-mod"),
        json!({"name": "Logs", "patterns": ["logs/**"]}),
    );
    assert!(
        done.text
            .starts_with("done: make the Mod `Logs` out of 2 file(s) of Overwrite"),
        "{}",
        done.text
    );
    assert_eq!(world.mods()[0], "Logs");
    world.ok(&path("move"), json!({"file": "loose.txt", "to": "Beta"}));
    assert_eq!(world.text("mods/Beta/loose.txt"), "loose");
    world.undone();
    assert_eq!(
        world.overwrite(),
        ["loose.txt", "textures/alpha.txt", "textures/shared.txt"]
    );

    let why = world.refused(&path("sync"), json!({}));
    assert!(why.contains("--to"), "two Mods have shared.txt: {why}");
    world.ok(&path("sync"), json!({"to": "Alpha"}));
    assert_eq!(world.text("mods/Alpha/textures/alpha.txt"), "changed");
    assert_eq!(world.overwrite(), ["loose.txt"]);
    assert_eq!(world.plan(&path("sync"), json!({})).changes, [""; 0]);

    let done = world.ok(&path("delete"), json!({"files": ["loose.txt"]}));
    assert!(
        done.text
            .starts_with("done: move 1 file(s) of Overwrite to the trash"),
        "{}",
        done.text
    );
    assert!(
        done.text.ends_with(&format!("undo with `{UNDO}`")),
        "{}",
        done.text
    );
    assert_eq!(
        world.ok(&path("list"), json!({})).text,
        "Overwrite is empty"
    );
}

#[test]
fn the_tool_server_takes_no_path_of_the_machine() {
    let world = World::new();
    let registry = crate::registry(&world.env).unwrap();
    let of_packages = [
        "mod-install",
        "downloads",
        "overwrite-folder",
        "undo-and-trash",
    ];
    let mut jobs = 0;
    for job in registry.jobs() {
        let spec = job.spec();
        if of_packages.contains(&spec.page.as_str()) && spec.faces.contains(Face::Mcp) {
            jobs += 1;
            for param in spec.params_for(Face::Mcp) {
                assert_ne!(param.kind, ParamKind::Path, "{} {}", spec.name, param.name);
            }
        }
    }
    assert!(jobs > 15, "{jobs}");
    let install = world.job(&["mods", "install"]);
    assert!(!install.spec().faces.contains(Face::Mcp), "it needs a path");
}

#[test]
fn a_sweep_with_a_pattern_to_protect_writes_it_only_after_the_yes() {
    let world = World::new();
    world.ok(&["profile", "stage"], json!({}));
    let sweep = &["mods", "overwrite", "sweep"];
    let plan = world.plan(sweep, json!({"protect": "textures/**"}));
    assert!(
        plan.changes[0].contains("`textures/**`"),
        "{:?}",
        plan.changes
    );
    let protected = || world.text("profiles/Default/nvmod-protect.txt");
    assert_eq!(protected(), "");
    assert!(matches!(world.apply(sweep, plan), Outcome::Completed(_)));
    assert_eq!(protected(), "textures/**\n");
}

#[test]
fn a_size_is_in_the_largest_unit_that_fits() {
    for (bytes, text) in [
        (0, "0 bytes"),
        (1023, "1023 bytes"),
        (1536, "1.5 KiB"),
        (5 << 20, "5.0 MiB"),
        ((3 << 30) - 1, "2.9 GiB"),
    ] {
        assert_eq!(super::size(bytes), text);
    }
}
