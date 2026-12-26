// SPDX-License-Identifier: GPL-3.0-only

//! Lists that come in from a file and from a made-up Mod Organizer 2 instance.

use nvmod_testkit::{Mo2Builder, ModSpec, snapshot};
use raul_modlist::{BUNDLED_IDS, bundled};

use super::*;

const IMPORT: &[&str] = &["modlist", "import"];
const SHOW: &[&str] = &["modlist", "show"];

/// A Mod whose `meta.ini` has these lines below `[General]`.
fn with_meta(name: &str, meta: &str) -> ModSpec {
    ModSpec::new(name).file("meta.ini", format!("[General]\r\n{meta}").as_bytes())
}

/// Six Mods in two groups, one of them without a folder, and an add-on of the game. The first line wins, as Mod Organizer 2
/// writes it.
fn organizer(world: &World) -> PathBuf {
    let folder = world.root().join("organizer");
    let lamps = "gameName=FalloutNV\r\nmodid=70\r\nversion=1.2.0.0\r\ninstallationFile=\"Lamps, new-70-1-2-1700000000.7z\"\r\n\
                 repository=Nexus\r\n\r\n[installedFiles]\r\n1\\modid=70\r\n1\\fileid=701\r\nsize=1\r\n";
    let paint = "gameName=Fallout3\r\nmodid=80\r\nversion=2.0\r\ninstallationFile=Paint.zip\r\n";
    let elsewhere = "gameName=FalloutNV\r\nmodid=90\r\nrepository=Elsewhere\r\n";
    Mo2Builder::new(&world.game())
        .game_name("New Vegas")
        .mod_dir(with_meta("Lamps", lamps))
        .mod_dir(with_meta("Paint", paint))
        .mod_dir(with_meta("Signs", elsewhere))
        .mod_dir(ModSpec::new("My own"))
        .mod_dir(ModSpec::new("Looks_separator"))
        .profile(
            "Evening",
            &[
                "+Lamps",
                "-Paint",
                "+Signs",
                "+Looks_separator",
                "+My own",
                "+Gone",
                "*DLC: Far",
            ],
            &[],
        )
        .selected("Evening")
        .write(&folder);
    let overwrite = folder.join("overwrite");
    std::fs::create_dir(&overwrite).unwrap();
    std::fs::write(overwrite.join("made.txt"), b"x").unwrap();
    folder
}

#[test]
fn a_profile_of_mod_organizer_comes_in_as_a_list_with_what_nobody_knows() {
    let world = world_with("");
    let folder = organizer(&world);
    let before = snapshot(&folder);
    let request = json!({"from_mo2": folder});
    let plan = world.plan(IMPORT, request.clone());
    assert_eq!(
        plan.changes[0],
        "save the Profile `Evening` of Mod Organizer 2 as the list `evening` with 5 Mods"
    );
    let done = world.ok(IMPORT, request);
    assert_eq!(
        done.value["unknown"],
        json!([
            "2 Mod(s) have no page at Nexus Mods in Mod Organizer 2, so a person has to find them: My own, Signs",
            "1 Mod(s) are on the list of the Profile and have no folder, so nothing says where they came from: Gone",
            "1 Mod(s) have a page and no exact file: the page can have several: Paint",
            "1 Mod(s) are not managed by Mod Organizer 2, such as the add-ons of the game, and are not in the list: DLC: Far",
            "the overwrite folder has files that belong to no Mod, and they are not in the list",
            "the list has no Load order and not what you answered to the installers: Raul sorts the plugins, and asks the \
             installers again",
        ])
    );
    assert_eq!(snapshot(&folder), before);

    let shown = world.ok(SHOW, json!({"list": "evening"})).value;
    let mods = shown["mods"].as_array().unwrap();
    let names: Vec<&str> = mods
        .iter()
        .map(|one| one["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, ["Gone", "My own", "Signs", "Paint", "Lamps"]);
    assert_eq!(mods[4]["get"]["file_id"], "701");
    assert_eq!(
        mods[4]["get"]["file_name"],
        "Lamps, new-70-1-2-1700000000.7z"
    );
    assert_eq!(mods[4]["group"], "Looks");
    assert_eq!(mods[1]["group"], Value::Null);
    let page = mods[3]["get"]["page"].as_str().unwrap();
    assert!(page.contains("/fallout3/mods/80"), "{page}");
    assert_eq!(mods[3]["enabled"], false);
    assert_eq!(mods[2]["get"]["how"], "manual");
    // The same again says that it takes the place of the first.
    let plan = world.plan(IMPORT, json!({"from_mo2": folder}));
    assert!(
        plan.changes[0].ends_with("5 Mods, in the place of the list that has this name"),
        "{plan:?}"
    );
}

#[test]
fn a_profile_of_mod_organizer_can_come_in_on_top_of_a_list() {
    let own = "[[mods]]\nid = \"night-lamps\"\nname = \"Lamps\"\n\
               source = { type = \"nexus\", game = \"newvegas\", mod = 70, file = 700 }\n\
               [[mods]]\nid = \"rain\"\nname = \"Rain\"\nsource = { type = \"manual\" }\n";
    let world = world_with(own);
    let folder = organizer(&world);
    let request = json!({"from_mo2": folder, "based_on": "made-up", "id": "mine", "name": "Mine"});
    let done = world.ok(IMPORT, request);
    assert_eq!(done.value["takes_out"], json!(["Rain"]));
    assert_eq!(done.value["mods"], 5);
    let shown = world.ok(SHOW, json!({"list": "mine"})).value;
    assert_eq!(shown["name"], "Mine");
    let lamps = &shown["mods"][4];
    assert_eq!(
        (&lamps["id"], &lamps["from"]),
        (&json!("night-lamps"), &json!("made-up"))
    );
    assert_eq!(lamps["get"]["file_id"], "701");

    // What the list below knows is not asked of a person.
    let own = "[[mods]]\nid = \"signs\"\nname = \"signs\"\n\
               source = { type = \"nexus\", game = \"newvegas\", mod = 90, file = 900 }\n";
    let world = world_with(own);
    let folder = organizer(&world);
    let request = json!({"from_mo2": folder, "based_on": "made-up"});
    let done = world.ok(IMPORT, request);
    let no_page = done.value["unknown"][0].as_str().unwrap();
    assert!(
        no_page.starts_with("1 Mod(s) have no page") && no_page.ends_with(": My own"),
        "{no_page}"
    );
}

#[test]
fn a_list_goes_out_and_comes_in_as_it_was() {
    let world = world_with(MODS);
    let sent = world.root().join("sent.toml");
    world.ok(
        &["modlist", "export"],
        json!({"output": sent, "id": "sent"}),
    );
    let done = world.ok(IMPORT, json!({"file": sent}));
    let own = |list: &str| read_list(&world.root().join("config/collections").join(list)).unwrap();
    assert_eq!(own("sent.toml"), read_list(&sent).unwrap());
    assert_eq!(done.value["unknown"], json!([]));

    for id in BUNDLED_IDS {
        let file = world.root().join("carried.toml");
        let whole = bundled(id).unwrap().unwrap();
        std::fs::write(&file, whole.to_toml().unwrap()).unwrap();
        // The name of a list that Raul carries stays with it.
        let why = world.refused(IMPORT, json!({"file": file}));
        assert!(why.ends_with("--id gives it another name"), "{why}");
        world.ok(IMPORT, json!({"file": file, "id": "carried"}));
        let ModList { mods, groups, .. } = own("carried.toml");
        assert_eq!((mods, groups), (whole.mods, whole.groups), "{id}");
    }
}

#[test]
fn what_cannot_come_in_is_refused_and_nothing_is_written() {
    let world = world_with("");
    let folder = organizer(&world);
    let file = world.root().join("list.toml");
    let layer =
        "schema = \"raul-modlist/1\"\nid = \"own\"\nname = \"Own\"\nbased_on = [\"nobody\"]\n";
    std::fs::write(&file, layer).unwrap();
    let other = world.root().join("other");
    Mo2Builder::new(&world.game())
        .game_name("Oblivion")
        .profile("Default", &[], &[])
        .write(&other);
    let away = world.root().join("nowhere");
    for (request, says) in [
        (json!({}), "say what comes in"),
        (
            json!({"file": file, "from_mo2": folder}),
            "say what comes in",
        ),
        (json!({"file": file}), "there is no list of that name here"),
        (
            json!({"file": file, "based_on": "made-up"}),
            "belong to --from-mo2",
        ),
        (json!({"file": away}), "nowhere"),
        (json!({"from_mo2": away}), "not a Mod Organizer 2 instance"),
        (
            json!({"from_mo2": folder, "profile": "Noon"}),
            "no profile `Noon`; it has: Evening",
        ),
        (json!({"from_mo2": folder, "id": "Not An Id"}), "Not An Id"),
        (
            json!({"from_mo2": folder, "based_on": "made-up", "id": "made-up"}),
            "--id gives it another name",
        ),
        (json!({"from_mo2": other}), "is for `Oblivion`"),
    ] {
        let why = world.refused(IMPORT, request);
        assert!(why.contains(says), "{says}: {why}");
    }
}

#[test]
fn a_list_that_comes_in_can_go_to_a_file() {
    let world = world_with("");
    let folder = organizer(&world);
    let file = world.root().join("out.toml");
    let done = world.ok(IMPORT, json!({"from_mo2": folder, "output": file}));
    assert_eq!(done.value["saved"], false);
    assert_eq!(read_list(&file).unwrap().mods.len(), 5);
    let why = world.refused(SHOW, json!({"list": "evening"}));
    assert!(why.contains("evening"), "{why}");
}
