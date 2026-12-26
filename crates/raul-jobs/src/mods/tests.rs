// SPDX-License-Identifier: GPL-3.0-only

//! The jobs of `raul mods` on a made-up Instance.

use nvbase_jobs::Outcome;
use raul_job::Face;
use serde_json::{Value, json};

use crate::instance::UNDO;
use crate::instance::tests::World;

/// The made-up machine of these tests, which do not wait for the disk.
fn made_up() -> World {
    nvbase_files::skip_flushes();
    World::new()
}

/// The active plugins of the Profile, in the Load order.
fn active_plugins(world: &World) -> Vec<String> {
    let done = world.ok(&["plugins", "list"], json!({}));
    done.value["plugins"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|row| row["active"] == true)
        .map(|row| row["name"].as_str().unwrap().to_owned())
        .collect()
}

/// The Mod list as `+Name` and `-Name`, the highest priority first.
fn list(world: &World) -> Vec<String> {
    let done = world.ok(&["mods", "list"], json!({}));
    done.value["mods"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| {
            let mark = match row["state"].as_str().unwrap() {
                "enabled" => '+',
                "disabled" => '-',
                _ => '*',
            };
            format!("{mark}{}", row["name"].as_str().unwrap())
        })
        .collect()
}

/// The Mod that the file of the tree comes from.
fn provider(world: &World, file: &str) -> Option<String> {
    let done = world.ok(&["mods", "tree"], json!({}));
    done.value["files"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["path"] == file)
        .map(|row| row["provider"].as_str().unwrap().to_owned())
}

#[test]
fn list_shows_the_mods_in_the_order_of_their_priority() {
    let world = made_up();
    let done = world.ok(&["mods", "list"], json!({}));
    assert_eq!(
        done.text,
        "the Mod list of the Profile `Default`: 3 entries, the highest priority first\n   \
         1 + Alpha\n   2 + Beta\n   3 - Gamma"
    );
    assert_eq!(
        done.value["mods"][2],
        json!({"position": 3, "name": "Gamma", "state": "disabled", "kind": "mod", "installed": true,
               "group": null, "categories": [], "version": null, "note": null, "generated": false})
    );
    let none = world.ok(&["mods", "list"], json!({"category": 7}));
    assert_eq!(none.value["mods"], json!([]));
    let why = world.refused(&["mods", "list"], json!({"profile": "Nope"}));
    assert_eq!(why, "the Instance has no profile `Nope`");
}

#[test]
fn disable_and_enable_show_which_plugins_go_and_come_back() {
    let world = made_up();
    let plan = world.plan(&["mods", "disable"], json!({"mods": ["Beta"]}));
    assert_eq!(
        plan.changes,
        [
            "disable `Beta` in the Profile `Default`",
            "no longer active, because no enabled Mod has them: Beta.esp"
        ]
    );
    assert_eq!(
        list(&world),
        ["+Alpha", "+Beta", "-Gamma"],
        "a plan changes nothing"
    );
    let Outcome::Completed(done) = world.apply(&["mods", "disable"], plan) else {
        panic!("not applied");
    };
    assert!(
        done.text.ends_with(&format!("undo with `{UNDO}`")),
        "{}",
        done.text
    );
    assert_eq!(list(&world), ["+Alpha", "-Beta", "-Gamma"]);
    assert_eq!(active_plugins(&world), ["FalloutNV.esm", "Alpha.esp"]);
    let again = world.ok(&["mods", "disable"], json!({"mods": ["Beta"]}));
    assert_eq!(again.text, "nothing to change");
    let done = world.ok(&["mods", "enable"], json!({"mods": ["Gamma", "Beta"]}));
    assert_eq!(
        done.value["changes"],
        json!([
            "enable `Gamma`, `Beta` in the Profile `Default`",
            "active again, where they were: Beta.esp"
        ])
    );
    assert_eq!(list(&world), ["+Alpha", "+Beta", "+Gamma"]);
    assert_eq!(
        active_plugins(&world),
        ["FalloutNV.esm", "Beta.esp", "Alpha.esp"]
    );
    let why = world.refused(&["mods", "enable"], json!({"mods": ["Nope"]}));
    assert!(why.contains("Nope"), "{why}");
}

#[test]
fn reorder_changes_which_mod_wins_a_file_that_two_have() {
    let world = made_up();
    assert_eq!(
        provider(&world, "textures/shared.txt").as_deref(),
        Some("Alpha")
    );
    let before = world.ok(&["mods", "conflicts"], json!({}));
    assert_eq!(before.value["contested"], 1);
    assert!(
        before
            .text
            .ends_with("  textures/shared.txt: Alpha over Beta"),
        "{}",
        before.text
    );
    let done = world.ok(&["mods", "reorder"], json!({"name": "Beta", "top": true}));
    assert_eq!(
        done.value["changes"],
        json!(["change the place of `Beta` in the Mod list of the Profile `Default`"])
    );
    assert_eq!(list(&world), ["+Beta", "+Alpha", "-Gamma"]);
    assert_eq!(
        provider(&world, "textures/shared.txt").as_deref(),
        Some("Beta")
    );
    world.ok(&["mods", "reorder"], json!({"name": "Beta", "position": 3}));
    assert_eq!(list(&world), ["+Alpha", "-Gamma", "+Beta"]);
}

#[test]
fn a_place_is_asked_for_once_and_an_unknown_mod_is_refused() {
    let world = made_up();
    assert_eq!(
        world.refused(&["mods", "reorder"], json!({"name": "Beta"})),
        "say where it goes: top, bottom, before, after or position"
    );
    assert_eq!(
        world.refused(
            &["mods", "reorder"],
            json!({"name": "Beta", "top": true, "before": "Alpha"})
        ),
        "give one place only: top, bottom, before, after or position"
    );
    assert_eq!(
        world.refused(
            &["mods", "create"],
            json!({"name": "New", "bottom": true, "position": 1})
        ),
        "give one place only: top, bottom, before, after or position"
    );
    let why = world.refused(&["mods", "reorder"], json!({"name": "Nope", "top": true}));
    assert!(why.contains("Nope"), "{why}");
}

#[test]
fn a_plan_to_disable_is_out_of_date_when_the_mod_list_changed_since() {
    let world = made_up();
    let plan = world.plan(&["mods", "disable"], json!({"mods": ["Beta"]}));
    world.ok(&["mods", "enable"], json!({"mods": ["Gamma"]}));
    assert!(world.out_of_date(&["mods", "disable"], plan));
    assert_eq!(list(&world), ["+Alpha", "+Beta", "+Gamma"]);
}

#[test]
fn a_mod_is_made_renamed_annotated_and_copied() {
    let world = made_up();
    let done = world.ok(&["mods", "create"], json!({"name": "Made", "bottom": true}));
    assert_eq!(
        done.text,
        format!("done: make the empty Mod `Made`\nundo with `{UNDO}`")
    );
    assert_eq!(list(&world).last().map(String::as_str), Some("+Made"));
    let done = world.ok(&["mods", "rename"], json!({"name": "Made", "to": "Named"}));
    assert_eq!(
        done.value["changes"],
        json!(["rename the Mod `Made` to `Named`"])
    );
    assert!(world.folder().join("mods/Named").is_dir());
    let done = world.ok(
        &["mods", "note"],
        json!({"name": "Named", "text": "a made-up note"}),
    );
    assert_eq!(
        done.value["changes"],
        json!(["write the note of the Mod `Named`"])
    );
    let row = world.ok(&["mods", "list"], json!({})).value["mods"][3].clone();
    assert_eq!(row["note"], "a made-up note");
    let done = world.ok(&["mods", "note"], json!({"name": "Named"}));
    assert_eq!(
        done.value["changes"],
        json!(["clear the note of the Mod `Named`"])
    );
    let done = world.ok(
        &["mods", "clone"],
        json!({"name": "Alpha", "to": "Alpha two"}),
    );
    assert_eq!(
        done.value["changes"],
        json!(["copy the Mod `Alpha` to `Alpha two`"])
    );
    assert_eq!(
        world.text("mods/Alpha two/textures/shared.txt"),
        "from alpha"
    );
    let backup = world.ok(&["mods", "clone"], json!({"name": "Alpha"}));
    assert_eq!(
        backup.value["changes"],
        json!([
            "copy the Mod `Alpha` to `Alpha backup`",
            "its name makes it a backup, so it is not in the Mod list"
        ])
    );
    assert!(
        !list(&world)
            .iter()
            .any(|entry| entry.ends_with("Alpha backup"))
    );
    for (verb, request) in [
        ("create", json!({"name": "Named"})),
        ("rename", json!({"name": "Nope", "to": "X"})),
        ("rename", json!({"name": "Named", "to": "Alpha"})),
        ("clone", json!({"name": "Alpha", "to": "Named"})),
        ("note", json!({"name": "Nope", "text": "x"})),
    ] {
        world.refused(&["mods", verb], request);
    }
}

#[test]
fn hide_takes_a_file_out_of_the_tree_and_unhide_brings_it_back() {
    let world = made_up();
    let request = json!({"name": "Alpha", "file": "textures/shared.txt"});
    let plan = world.plan(&["mods", "hide"], request.clone());
    assert_eq!(
        plan.changes,
        ["hide the file `textures/shared.txt` of the Mod `Alpha`"]
    );
    let Outcome::Completed(_) = world.apply(&["mods", "hide"], plan) else {
        panic!("not applied");
    };
    assert_eq!(
        provider(&world, "textures/shared.txt").as_deref(),
        Some("Beta")
    );
    let done = world.ok(&["mods", "unhide"], request);
    assert_eq!(
        done.value["changes"],
        json!(["show the file `textures/shared.txt` of the Mod `Alpha` again"])
    );
    assert_eq!(
        provider(&world, "textures/shared.txt").as_deref(),
        Some("Alpha")
    );
    world.refused(
        &["mods", "hide"],
        json!({"name": "Alpha", "file": "nothing.txt"}),
    );
    world.refused(
        &["mods", "unhide"],
        json!({"name": "Alpha", "file": "textures/alpha.txt"}),
    );
    // A file outside the Mod is no file of the Mod, however the path is written.
    world.write("mods/Beta/outside.txt", b"outside");
    for file in [
        "../Beta/outside.txt",
        "textures/../../Beta/outside.txt",
        "/etc/hostname",
    ] {
        let why = world.refused(&["mods", "hide"], json!({"name": "Alpha", "file": file}));
        assert!(why.contains("is not a path inside the Mod"), "{why}");
    }
}

#[test]
fn remove_moves_a_mod_to_the_trash_with_its_plugins() {
    let world = made_up();
    let plan = world.plan(&["mods", "remove"], json!({"name": "Alpha"}));
    assert_eq!(
        plan.changes,
        [
            "move the Mod `Alpha` to the trash",
            "its plugins leave the Load order: Alpha.esp"
        ]
    );
    assert!(world.folder().join("mods/Alpha").is_dir());
    let Outcome::Completed(done) = world.apply(&["mods", "remove"], plan) else {
        panic!("not applied");
    };
    assert_eq!(done.value["undo"], true);
    assert!(!world.folder().join("mods/Alpha").exists());
    assert_eq!(list(&world), ["+Beta", "-Gamma"]);
    assert_eq!(active_plugins(&world), ["FalloutNV.esm", "Beta.esp"]);
    let why = world.refused(&["mods", "remove"], json!({"name": "Alpha"}));
    assert_eq!(
        why,
        "`Alpha` is neither in modlist.txt nor a folder under mods/"
    );
}

#[test]
fn the_list_has_the_version_and_the_note_of_a_mod() {
    let world = World::new();
    world.write(
        "mods/Alpha/meta.ini",
        b"[General]\nversion=1.2\nnotes=above Beta\n",
    );
    world.write(
        "mods/Beta/meta.ini",
        b"[General]\nversion=\ncomments=from a friend\n",
    );
    let done = world.ok(&["mods", "list"], json!({}));
    assert_eq!(
        done.text.lines().skip(1).collect::<Vec<_>>(),
        [
            "   1 + Alpha 1.2  note: above Beta",
            "   2 + Beta  note: from a friend",
            "   3 - Gamma"
        ]
    );
    assert_eq!(done.value["mods"][0]["version"], "1.2");
}

#[test]
fn a_removal_says_how_many_saved_versions_still_list_the_mod() {
    let world = World::new();
    world.ok(&["profile", "versions", "save"], json!({"name": "Before"}));
    let plan = world.plan(&["mods", "remove"], json!({"name": "alpha"}));
    assert_eq!(
        plan.changes.last().map(String::as_str),
        Some("saved versions of the Profile `Default` that need it: 1")
    );
    assert!(matches!(
        world.apply(&["mods", "remove"], plan),
        Outcome::Completed(_)
    ));
}

#[test]
fn a_plan_to_remove_is_out_of_date_when_the_mod_was_renamed_since() {
    let world = made_up();
    let plan = world.plan(&["mods", "remove"], json!({"name": "Gamma"}));
    world.ok(&["mods", "rename"], json!({"name": "Gamma", "to": "Delta"}));
    let Outcome::Failed(failure) = world.apply(&["mods", "remove"], plan) else {
        panic!("applied");
    };
    assert!(failure.summary.contains("Gamma"), "{}", failure.summary);
    assert!(world.folder().join("mods/Delta").is_dir());
}

#[test]
fn unlisted_finds_a_folder_the_profile_does_not_list_and_adopt_lists_it() {
    let world = made_up();
    let none = world.ok(&["mods", "unlisted"], json!({}));
    assert_eq!(none.text, "the Profile `Default` lists every installed Mod");
    world.write("mods/Stray/textures/stray.txt", b"made up");
    let found = world.ok(&["mods", "unlisted"], json!({}));
    assert_eq!(
        found.value["mods"],
        json!([{"name": "Stray", "plugins": [], "listed_in": []}])
    );
    assert_eq!(
        found.text,
        "1 installed Mod(s) that the Profile `Default` does not list; `raul mods adopt` lists one\n  Stray"
    );
    let plan = world.plan(
        &["mods", "adopt"],
        json!({"name": "Stray", "enabled": true, "top": true}),
    );
    assert_eq!(
        plan.changes,
        ["list the Mod `Stray` in the Profile `Default`"]
    );
    let Outcome::Completed(_) = world.apply(&["mods", "adopt"], plan) else {
        panic!("not applied");
    };
    assert_eq!(list(&world), ["+Stray", "+Alpha", "+Beta", "-Gamma"]);
    world.refused(&["mods", "adopt"], json!({"name": "Stray"}));
    world.refused(&["mods", "adopt"], json!({"name": "Nope"}));
}

#[test]
fn category_set_changes_the_category_and_nothing_else_and_one_undo_takes_it_back() {
    let world = made_up();
    let set = ["mods", "category", "set"];
    let why = world.refused(&set, json!({"name": "Alpha", "categories": ["Roads"]}));
    assert!(why.contains("knows no category"), "{why}");
    world.write("categories.dat", b"4|Roads||0\r\n9|Rocks||0\r\n");
    world.write("mods/Alpha/meta.ini", b"[General]\r\nversion=1.0\r\n");
    let why = world.refused(&set, json!({"name": "Alpha", "categories": ["Trees"]}));
    assert!(why.ends_with("has Roads (4), Rocks (9)"), "{why}");
    let before = (list(&world), active_plugins(&world));
    let plan = world.plan(&set, json!({"name": "Alpha", "categories": ["9", "roads"]}));
    assert_eq!(
        plan.changes,
        ["set the categories of the Mod `Alpha` to Rocks (9), Roads (4)"]
    );
    let Outcome::Completed(done) = world.apply(&set, plan) else {
        panic!("not applied");
    };
    assert!(
        done.text.ends_with(&format!("undo with `{UNDO}`")),
        "{}",
        done.text
    );
    assert_eq!(before, (list(&world), active_plugins(&world)));
    let meta = world.text("mods/Alpha/meta.ini");
    assert!(
        meta.contains("version=1.0\n") && meta.contains("category=\"9,4,\""),
        "{meta}"
    );
    let of_roads = world.ok(&["mods", "list"], json!({"category": 4}));
    assert_eq!(of_roads.value["mods"][0]["name"], "Alpha");
    // `mods.lifecycle.list_priority` and `mods.lifecycle.categories`.
    assert!(
        of_roads
            .text
            .ends_with("\n   1 + Alpha 1.0  [Rocks, Roads]"),
        "{}",
        of_roads.text
    );
    let again = world.ok(&set, json!({"name": "Alpha", "categories": ["9", "4"]}));
    assert_eq!(again.text, "nothing to change");
    world.ok(&["instance", "undo"], json!({}));
    assert_eq!(
        world.text("mods/Alpha/meta.ini"),
        "[General]\nversion=1.0\n"
    );

    world.ok(&set, json!({"name": "Alpha", "categories": ["4"]}));
    let cleared = world.ok(&set, json!({"name": "Alpha"}));
    assert!(
        cleared
            .text
            .starts_with("done: clear the categories of the Mod `Alpha`")
    );
    assert!(!world.text("mods/Alpha/meta.ini").contains("category"));
}

#[test]
fn the_text_of_the_conflicts_has_the_archives_with_their_files_and_who_wins() {
    let world = made_up();
    let archive = |file: &str| {
        nvdata_testkit::lod_bsa::BsaBuilder::new()
            .file(file, b"made up")
            .build()
    };
    world.write("mods/Alpha/Alpha.bsa", &archive("textures\\packed.txt"));
    world.write("mods/Beta/Beta.bsa", &archive("textures\\packed.txt"));
    world.write("mods/Beta/Beta - Broken.bsa", b"no archive");
    let without = world.ok(&["mods", "conflicts"], json!({}));
    assert!(!without.text.contains("archive"), "{}", without.text);
    let found = world.ok(&["mods", "conflicts"], json!({"archives": true}));
    for line in [
        "3 archive(s) are loaded, and 1 file(s) in them come from more than one source (",
        "  Alpha.bsa of Alpha: 1 file(s), loaded by plugin Alpha.esp",
        "  Beta - Broken.bsa of Beta: its files are not in this list: ",
        "  textures/packed.txt: Beta (Beta.bsa) over Alpha (Alpha.bsa)",
        "do not turn on bInvalidateOlderFiles",
        "To make a Mod's file win",
    ] {
        assert!(found.text.contains(line), "{line}\n{}", found.text);
    }

    // No loose file is in two Mods now, and the archives are shown all the same; another Mod's archives are not.
    world.ok(
        &["mods", "hide"],
        json!({"name": "Beta", "file": "textures/shared.txt"}),
    );
    let one = world.ok(
        &["mods", "conflicts"],
        json!({"only": "Alpha", "archives": true}),
    );
    assert!(
        one.text.starts_with("no loose file of the Mod `Alpha` "),
        "{}",
        one.text
    );
    assert!(
        one.text
            .contains("1 archive(s) of the Mod `Alpha` are loaded, and 1 file(s)"),
        "{}",
        one.text
    );
    assert!(!one.text.contains("Broken"), "{}", one.text);
    let listed = one.value["report"]["archives"]["archives"]
        .as_array()
        .unwrap();
    assert_eq!(listed.len(), 1, "the document says the same as the text");
}

#[test]
fn the_text_of_the_conflicts_says_which_archive_wins_through_its_override_file() {
    let world = made_up();
    let archive = |file: &str| {
        nvdata_testkit::lod_bsa::BsaBuilder::new()
            .file(file, b"made up")
            .build()
    };
    world.write("mods/Alpha/Alpha.bsa", &archive("textures\\packed.txt"));
    world.write("mods/Beta/Beta.bsa", &archive("textures\\packed.txt"));
    let conflicts = |request| world.ok(&["mods", "conflicts"], request);
    let usual = conflicts(json!({"archives": true}));
    let line = "  textures/packed.txt: Beta (Beta.bsa) over Alpha (Alpha.bsa)";
    assert!(usual.text.contains(line), "{}", usual.text);

    world.write("mods/Alpha/Alpha.override", b"");
    let turned = conflicts(json!({"archives": true}));
    let line = "  textures/packed.txt: Alpha (Alpha.bsa) wins through its .override file over Beta (Beta.bsa)";
    assert!(turned.text.contains(line), "{}", turned.text);
    let rows = &turned.value["report"]["archives"];
    assert_eq!(rows["conflicts"][0]["rule"], "override-file");
    let needs =
        "the original game reads .override files only with the script extender plugin JIP LN";
    let named = "lose what they win here through theirs: Alpha.bsa of Alpha (1 file(s))";
    for words in [needs, named] {
        assert!(turned.text.contains(words), "{words}\n{}", turned.text);
    }

    // The engine of this project reads the file by itself.
    world.ok(&["engine", "use"], json!({"engine": "nvengine"}));
    let ours = conflicts(json!({"archives": true}));
    assert!(ours.text.contains(line), "{}", ours.text);
    assert!(!ours.text.contains(needs), "{}", ours.text);
    world.ok(&["engine", "use"], json!({"engine": "original"}));

    // With the plugin nothing is left to say.
    world.write("mods/Beta/nvse/plugins/jip_nvse.dll", b"made up");
    let read = conflicts(json!({"archives": true}));
    assert!(read.text.contains(line), "{}", read.text);
    assert!(!read.text.contains(needs), "{}", read.text);
}

#[test]
fn the_text_of_the_conflicts_says_when_the_asset_rules_of_the_player_are_not_used() {
    let world = made_up();
    world.write("asset-rules.toml", b"not [ rules");
    let found = world.ok(&["mods", "conflicts"], json!({}));
    let note = found.text.lines().nth(1).unwrap();
    assert!(
        note.starts_with("note: asset-rules.toml of the Instance is not used"),
        "{note}"
    );
}

#[test]
fn conflicts_and_tree_read_only_and_refuse_a_mod_that_is_not_enabled() {
    let world = made_up();
    let found = world.ok(&["mods", "conflicts"], json!({"only": "Beta"}));
    assert_eq!(found.value["contested"], 1);
    assert_eq!(
        found.value["report"]["conflicts"][0]["winner"]["mod"],
        "Alpha"
    );
    assert!(
        found.text.starts_with(
            "1 loose file(s) of the Mod `Beta` in the Profile `Default` come from more than one source; the first one \
             named wins\n"
        ),
        "{}",
        found.text
    );
    world.refused(&["mods", "conflicts"], json!({"only": "Gamma"}));
    world.ok(&["mods", "disable"], json!({"mods": ["Beta"]}));
    let none = world.ok(&["mods", "conflicts"], json!({}));
    assert_eq!(
        none.text,
        "no loose file of the Profile `Default` comes from more than one source"
    );
    let tree = world.ok(&["mods", "tree"], json!({"under": "textures"}));
    let files: Vec<&Value> = tree.value["files"].as_array().unwrap().iter().collect();
    assert_eq!(files.len(), 2);
    assert_eq!(
        tree.text,
        "2 file(s) the game will see under `textures` for the Profile `Default`\n  textures/alpha.txt  (Alpha)\n  \
         textures/shared.txt  (Alpha)"
    );
    world.refused(&["mods", "tree"], json!({"profile": "Nope"}));
}

/// `staging.tree.tree_without_a_mod`.
#[test]
fn the_tree_without_a_mod_says_what_another_one_gives_then_and_what_is_gone() {
    let world = made_up();
    let whole = world.ok(&["mods", "tree"], json!({}));
    assert_eq!(whole.value["changes"], json!([]));
    let shown = world.ok(&["mods", "tree"], json!({"without": ["alpha"]}));
    insta::assert_snapshot!(shown.text, @r#"
    without `Alpha` the game would see 4 file(s) for the Profile `Default`; 3 change:
      alpha.esp  (gone, from Alpha)
      textures/alpha.txt  (gone, from Alpha)
      textures/shared.txt  (Beta instead of Alpha)
    "#);
    let files = |done: &raul_job::Done| done.value["files"].as_array().unwrap().len();
    assert!(files(&shown) < files(&whole));
    let under = json!({"without": ["Alpha"], "under": "textures"});
    let under = world.ok(&["mods", "tree"], under);
    let changes = under.value["changes"].as_array().unwrap();
    assert_eq!(changes.len(), 2);
    for change in changes {
        assert!(change["path"].as_str().unwrap().starts_with("textures/"));
    }
    // It is the tree of the Profile once the Mod is disabled.
    world.ok(&["mods", "disable"], json!({"mods": ["Alpha"]}));
    let disabled = world.ok(&["mods", "tree"], json!({}));
    assert_eq!(disabled.value["files"], shown.value["files"]);
    let why = world.refused(&["mods", "tree"], json!({"without": ["Alpha"]}));
    assert!(why.contains("does not enable a Mod `Alpha`"), "{why}");
}

#[test]
fn a_separator_is_added_renamed_moved_with_its_group_and_removed() {
    let world = made_up();
    let done = world.ok(
        &["mods", "separator", "add"],
        json!({"label": "Looks", "after": "Alpha"}),
    );
    assert_eq!(done.value["changes"], json!(["add the separator `Looks`"]));
    world.ok(
        &["mods", "separator", "add"],
        json!({"label": "Rest", "bottom": true}),
    );
    let listed = world.ok(&["mods", "list"], json!({}));
    assert_eq!(listed.value["mods"][1]["kind"], "separator");
    assert!(listed.text.contains("(separator)"), "{}", listed.text);
    let done = world.ok(
        &["mods", "separator", "rename"],
        json!({"label": "Looks", "to": "Scenery"}),
    );
    assert_eq!(
        done.value["changes"],
        json!(["rename the separator `Looks` to `Scenery`"])
    );
    let plan = world.plan(
        &["mods", "separator", "move"],
        json!({"label": "Scenery", "after": "Rest"}),
    );
    assert_eq!(
        plan.changes[0],
        "move the separator `Scenery` with its group"
    );
    assert!(
        plan.changes[1].starts_with("moved with the group: `Alpha`"),
        "{:?}",
        plan.changes
    );
    let why = world.no_plan(
        &["mods", "separator", "move"],
        json!({"label": "Scenery", "position": 3}),
    );
    assert!(why.starts_with("a group moves to --top"), "{why}");
    let before = list(&world);
    let Outcome::Completed(_) = world.apply(&["mods", "separator", "move"], plan) else {
        panic!("not applied");
    };
    assert_eq!(
        before,
        [
            "+Alpha",
            "-Scenery_separator",
            "+Beta",
            "-Gamma",
            "-Rest_separator"
        ]
    );
    assert_eq!(
        list(&world),
        [
            "+Beta",
            "-Gamma",
            "-Rest_separator",
            "+Alpha",
            "-Scenery_separator"
        ],
        "the separator went after `Rest` and took its group along"
    );
    let still = world.ok(
        &["mods", "separator", "move"],
        json!({"label": "Scenery", "after": "Rest"}),
    );
    assert_eq!(still.text, "nothing to change");
    let done = world.ok(
        &["mods", "separator", "remove"],
        json!({"label": "Scenery"}),
    );
    assert_eq!(done.value["changes"][0], "remove the separator `Scenery`");
    for (verb, request) in [
        ("add", json!({"label": "Rest", "top": true})),
        ("add", json!({"label": "New"})),
        ("rename", json!({"label": "Nope", "to": "X"})),
        ("move", json!({"label": "Rest", "position": 1})),
        ("remove", json!({"label": "Nope"})),
    ] {
        world.refused(&["mods", "separator", verb], request);
    }
}

#[test]
fn every_job_that_changes_the_mods_has_a_plan_and_is_offered_to_an_assistant() {
    let world = World::empty();
    let changing: [&[&str]; 14] = [
        &["mods", "enable"],
        &["mods", "disable"],
        &["mods", "reorder"],
        &["mods", "remove"],
        &["mods", "rename"],
        &["mods", "create"],
        &["mods", "clone"],
        &["mods", "hide"],
        &["mods", "unhide"],
        &["mods", "note"],
        &["mods", "adopt"],
        &["mods", "separator", "add"],
        &["mods", "separator", "rename"],
        &["mods", "separator", "remove"],
    ];
    for path in changing
        .into_iter()
        .chain([&["mods", "separator", "move"][..]])
    {
        let job = world.job(path);
        assert!(job.plans() && job.spec().changes, "{path:?}");
        assert!(job.spec().faces.contains(Face::Mcp), "{path:?}");
    }
    for verb in ["list", "unlisted", "conflicts", "tree"] {
        let job = world.job(&["mods", verb]);
        assert!(!job.plans() && !job.spec().changes, "{verb}");
    }
}
