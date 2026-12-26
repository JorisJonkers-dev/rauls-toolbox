// SPDX-License-Identifier: GPL-3.0-only
//! Lists that build on other lists. Made-up lists only.

use std::collections::BTreeMap;

use raul_modlist::layer::Layer;
use raul_modlist::library::Library;
use raul_modlist::stack::{Stack, resolve};
use raul_modlist::{BUNDLED_IDS, Error, Game, ModList, Target, bundled_layer};
use raul_testkit::{covers, ids};

/// The start of a list that builds on no other one.
fn head(id: &str) -> String {
    format!(
        "schema = \"raul-modlist/1\"\nid = \"{id}\"\nname = \"The {id}\"\ntarget = \"vanilla\"\nplugins = \"loot\"\n"
    )
}

/// The start of a list that builds on `below`.
fn on(id: &str, below: &[&str]) -> String {
    format!(
        "schema = \"raul-modlist/1\"\nid = \"{id}\"\nname = \"The {id}\"\nbased_on = {below:?}\n"
    )
}

/// A Mod with the file `file`, and more fields.
fn a_mod(id: &str, file: u64, more: &str) -> String {
    format!(
        "[[mods]]\nid = \"{id}\"\nname = \"{}\"\n{more}\nsource = {{ type = \"nexus\", game = \"newvegas\", mod = 7, file = {file} }}\n",
        id.to_uppercase()
    )
}

/// A list on no other one with these Mods.
fn plain(id: &str, mods: &[&str]) -> String {
    let mods = mods.iter().map(|name| a_mod(name, 1, ""));
    head(id) + &mods.collect::<String>()
}

/// The last of `texts` on top of the others.
fn tried(texts: &[&str]) -> Result<Stack, Error> {
    let mut lists = BTreeMap::new();
    for text in texts {
        let layer = Layer::parse(text)?;
        lists.insert(layer.id.clone(), layer);
    }
    resolve(&Layer::parse(texts[texts.len() - 1])?, &lists)
}

fn stack(texts: &[&str]) -> Stack {
    tried(texts).unwrap()
}

fn names(stack: &Stack) -> Vec<&str> {
    stack.list.mods.iter().map(|one| one.id.as_str()).collect()
}

/// The number of the file of the Mod `id`.
fn file(stack: &Stack, id: &str) -> u64 {
    let entry = stack.list.mods.iter().find(|one| one.id == id).unwrap();
    match entry.source {
        raul_modlist::Source::Nexus {
            file: Some(file), ..
        } => file,
        ref other => panic!("{other:?}"),
    }
}

#[test]
fn a_list_holds_what_it_adds_changes_and_takes_out_and_the_rest_comes_from_below() {
    covers(&[ids::mods::modlist::LAYERS]);
    let own = on("own", &["base"])
        + "[[removes]]\nmod = \"b\"\nwhy = \"it is too dark\"\n\
           [[overrides]]\nmod = \"a\"\nversion = \"2\"\n"
        + &a_mod("d", 1, "")
        + &a_mod("e", 1, "");
    let whole = stack(&[&plain("base", &["a", "b", "c"]), &own]);
    assert_eq!(names(&whole), ["a", "c", "d", "e"]);
    assert_eq!(
        (whole.list.id.as_str(), whole.list.name.as_str()),
        ("own", "The own")
    );
    assert_eq!(whole.list.mods[0].version.as_deref(), Some("2"));
    assert_eq!(whole.notes, [""; 0]);
    assert!(whole.is_layered());

    assert_eq!(whole.from_below("c"), Some("base"));
    assert_eq!(whole.from_below("d"), None);
    assert_eq!(whole.from["a"].brought_by(), "base");
    assert_eq!(whole.from["a"].changed_by(), ["own"]);
    assert_eq!(whole.from["c"].changed_by(), [""; 0]);

    let [base, own] = &whole.layers[..] else {
        panic!("{:?}", whole.layers);
    };
    assert_eq!((base.id.as_str(), base.adds), ("base", 3));
    assert_eq!((own.adds, own.moves), (2, 0));
    assert_eq!(own.changes, ["a"]);
    assert_eq!(own.removes[0].name, "B");
    assert_eq!(own.removes[0].why, "it is too dark");
}

#[test]
fn a_mod_goes_behind_the_one_that_the_list_names_and_what_follows_goes_behind_it() {
    covers(&[ids::mods::modlist::LAYERS]);
    let own = on("own", &["base"])
        + &a_mod("x", 1, "after = \"a\"")
        + &a_mod("y", 1, "")
        + &a_mod("z", 1, "after = \"\"")
        + "[[overrides]]\nmod = \"c\"\nafter = \"\"\n";
    let whole = stack(&[&plain("base", &["a", "b", "c"]), &own]);
    assert_eq!(names(&whole), ["z", "c", "a", "x", "y", "b"]);
    // Another place is no other word about the Mod.
    assert_eq!(whole.layers[1].moves, 1);
    assert_eq!(whole.from["c"].changed_by(), [""; 0]);
}

#[test]
fn a_mod_of_the_list_takes_the_place_of_the_one_with_its_id_or_its_folder() {
    let own = on("own", &["base"])
        + &a_mod("a", 5, "")
        + &a_mod("other", 6, "").replace("\"OTHER\"", "\"b\"")
        + &a_mod("d", 1, "");
    let whole = stack(&[&plain("base", &["a", "b", "c"]), &own]);
    assert_eq!(names(&whole), ["a", "other", "c", "d"]);
    assert_eq!((file(&whole, "a"), file(&whole, "other")), (5, 6));
    assert_eq!(whole.from["other"].brought_by(), "base");
    assert_eq!(whole.notes.len(), 1);
    assert!(
        whole.notes[0].contains("same folder name"),
        "{:?}",
        whole.notes
    );
}

#[test]
fn an_override_changes_the_fields_that_it_names_and_all_answers_of_an_installer_at_once() {
    covers(&[ids::mods::modlist::LAYERS]);
    let choice = |group: &str, option: &str| {
        format!(
            "[[mods.fomod.choices]]\nstep = \"Look\"\ngroup = \"{group}\"\noptions = [{{ name = \"{option}\" }}]\n"
        )
    };
    let base = head("base")
        + &a_mod(
            "a",
            1,
            "enabled = false\nwhy_off = \"old\"\nhow = \"by hand\"",
        )
        + &choice("Colour", "Red")
        + &choice("Size", "Big");
    let own = on("own", &["base"])
        + "[[overrides]]\nmod = \"a\"\nenabled = true\n"
        + &choice("Colour", "Blue").replace("mods.fomod", "overrides.fomod");
    let whole = stack(&[&base, &own]);
    let entry = &whole.list.mods[0];
    assert!(entry.enabled && entry.why_off.is_none());
    assert_eq!(entry.how.as_deref(), Some("by hand"));
    let answers = entry.fomod.as_ref().unwrap().answers();
    assert_eq!(answers.len(), 1);
    assert_eq!(answers["Look/Colour"], ["Blue"]);
}

#[test]
fn of_two_lists_below_the_later_one_goes_behind_and_wins() {
    covers(&[ids::mods::modlist::LAYERS]);
    let base = plain("base", &["a", "b"]);
    let one = on("one", &["base"]) + &a_mod("one-a", 1, "after = \"a\"") + &a_mod("one-end", 1, "");
    let one = one.replace("id = \"one-end\"", "id = \"one-end\"\nafter = \"b\"");
    let two = on("two", &["base"]) + &a_mod("two-a", 1, "after = \"a\"") + &a_mod("two-b", 1, "");
    let own = on("own", &["one", "two"]);
    let whole = stack(&[&base, &one, &two, &own]);
    assert_eq!(
        names(&whole),
        ["a", "one-a", "two-a", "two-b", "b", "one-end"]
    );
    // The list that both build on is there once.
    let layers: Vec<&str> = whole.layers.iter().map(|one| one.id.as_str()).collect();
    assert_eq!(layers, ["base", "one", "two", "own"]);
}

#[test]
fn what_one_of_two_lists_says_of_a_mod_counts_and_when_both_do_the_later_one() {
    covers(&[ids::mods::modlist::LAYERS]);
    let base = plain("base", &["a", "b", "c", "d"]);
    let newer = |id: &str, file: u64| {
        format!(
            "[[overrides]]\nmod = \"{id}\"\nsource = {{ type = \"nexus\", game = \"newvegas\", mod = 7, file = {file} }}\n"
        )
    };
    let out = |id: &str| format!("[[removes]]\nmod = \"{id}\"\nwhy = \"it does not fit\"\n");
    let one = on("one", &["base"]) + &out("c") + &out("d") + &newer("a", 2) + &newer("b", 2);
    let two = on("two", &["base"]) + &newer("b", 3) + &newer("d", 3);
    for (below, last) in [(["one", "two"], 3), (["two", "one"], 2)] {
        let whole = stack(&[&base, &one, &two, &on("own", &below)]);
        // Nobody but `one` says something of `a` and of `c`, so it does not matter which of them is later.
        assert_eq!(names(&whole), ["a", "b", "d"], "{below:?}");
        assert_eq!((file(&whole, "a"), file(&whole, "d")), (2, 3));
        assert_eq!(file(&whole, "b"), last);
        assert_eq!(whole.notes.len(), 1, "{:?}", whole.notes);
        let says = format!("what `{}` says counts", below[1]);
        assert!(whole.notes[0].contains(&says), "{:?}", whole.notes);
    }
    // Two lists that know nothing of each other and have the same Mod with another file.
    let far = head("far") + &a_mod("b", 9, "") + &a_mod("e", 1, "");
    let whole = stack(&[&base, &far, &on("own", &["base", "far"])]);
    assert_eq!(names(&whole), ["a", "b", "c", "d", "e"]);
    assert_eq!((file(&whole, "b"), whole.notes.len()), (9, 1));
}

#[test]
fn what_is_gone_from_the_lists_below_does_nothing_and_is_named() {
    covers(&[ids::mods::modlist::LAYERS]);
    let own = on("own", &["base"])
        + "picks = [{ group = \"roads\", mod = \"gone-pick\" }, { group = \"roads\", mod = \"a\" }]\n\
           [[removes]]\nmod = \"gone-out\"\nwhy = \"old\"\n\
           [[overrides]]\nmod = \"gone-change\"\nversion = \"2\"\n\
           [[overrides]]\nmod = \"a\"\nafter = \"gone-place\"\n"
        + &a_mod("x", 1, "after = \"gone-other\"\ngroup = \"gone-group\"");
    let whole = stack(&[&plain("base", &["a", "b"]), &own]);
    assert_eq!(names(&whole), ["a", "b", "x"]);
    assert_eq!(whole.list.picks.len(), 1);
    assert_eq!(whole.list.mods[2].group, None);
    let notes = whole.notes.join("\n");
    for gone in ["pick", "out", "change", "place", "other", "group"] {
        assert!(notes.contains(&format!("`gone-{gone}`")), "{gone}: {notes}");
    }
    assert_eq!(whole.notes.len(), 6, "{notes}");
}

#[test]
fn the_picks_of_the_list_are_stronger_and_those_of_a_mod_that_is_out_go_with_it() {
    let pick = |id: &str| format!("{{ group = \"roads\", mod = \"{id}\" }}");
    let base = head("base")
        + &format!("picks = [{}, {}]\n", pick("a"), pick("b"))
        + &a_mod("a", 1, "")
        + &a_mod("b", 1, "")
        + &a_mod("c", 1, "");
    let own = on("own", &["base"])
        + &format!("picks = [{}]\n", pick("c"))
        + "[[removes]]\nmod = \"a\"\nwhy = \"old\"\n";
    let whole = stack(&[&base, &own]);
    let picks: Vec<&str> = whole
        .list
        .picks
        .iter()
        .map(|one| one.mod_id.as_str())
        .collect();
    assert_eq!(picks, ["c", "b"]);
}

#[test]
fn a_heading_is_added_in_its_place_and_can_be_moved() {
    let group =
        |id: &str, more: &str| format!("[[groups]]\nid = \"{id}\"\ntitle = \"T\"\n{more}\n");
    let base = head("base") + &group("a", "") + &group("b", "") + &group("c", "");
    let own = on("own", &["base"])
        + &group("a", "after = \"b\"")
        + &group("x", "after = \"b\"")
        + &group("y", "")
        + &group("c", "").replace("\"T\"", "\"New\"");
    let whole = stack(&[&base, &own]);
    let groups = whole.list.groups.iter();
    let groups: Vec<(&str, &str)> = groups.map(|g| (g.id.as_str(), g.title.as_str())).collect();
    assert_eq!(
        groups,
        [("b", "T"), ("x", "T"), ("y", "T"), ("a", "T"), ("c", "New")]
    );
}

#[test]
fn the_game_and_what_it_needs_come_from_below() {
    let ttw = plain("ttw", &["a"]).replace("\"vanilla\"", "\"ttw\"\nrequires = [\"fnv\", \"fo3\"]");
    let plain_one = plain("plain", &["b"]);
    let whole = stack(&[&ttw, &plain_one, &on("own", &["plain", "ttw"])]);
    assert_eq!(whole.list.target, Target::Ttw);
    assert_eq!(whole.list.requires, ["fnv", "fo3"]);
    assert_eq!(whole.list.game, Game::Fnv);

    let far = plain("far", &["b"]).replace("target", "game = \"fo3\"\ntarget");
    let why = tried(&[&plain_one, &far, &on("own", &["plain", "far"])]).unwrap_err();
    assert!(
        why.to_string()
            .contains("`plain` and `far` are for different games"),
        "{why}"
    );
    let own = on("own", &["far"]) + "game = \"fnv\"\n";
    let why = tried(&[&far, &own]).unwrap_err();
    assert!(
        why.to_string().contains("is for Fallout: New Vegas"),
        "{why}"
    );
}

#[test]
fn a_circle_and_a_list_that_is_not_there_are_refused_with_the_names() {
    covers(&[ids::mods::modlist::LAYERS_REFUSED]);
    let (a, b, c) = (on("a", &["b"]), on("b", &["c"]), on("c", &["a"]));
    let why = tried(&[&a, &b, &c]).unwrap_err().to_string();
    assert_eq!(
        why,
        "these Mod lists are based on each other in a circle: c -> a -> b -> c"
    );
    let why = tried(&[&a]).unwrap_err().to_string();
    assert!(
        why.starts_with("the Mod list `a` is based on `b`, and there is no list of that name here"),
        "{why}"
    );
    assert_eq!(ModList::parse(&a).unwrap_err().to_string(), why);
}

#[test]
fn the_rules_of_the_layers_are_checked_when_the_file_is_read() {
    covers(&[ids::mods::modlist::LAYERS_REFUSED]);
    let broken = |text: &str| match Layer::parse(text) {
        Err(Error::Invalid(why)) => why.join("\n"),
        other => panic!("{other:?}"),
    };
    let why = broken(
        &(on("own", &["own", "b", "b", "../c"])
            + &a_mod("x", 1, "")
            + "[[removes]]\nmod = \"x\"\nwhy = \" \"\n[[overrides]]\nmod = \"y\"\n"),
    );
    for rule in [
        "is based on itself",
        "names `b` twice",
        "`../c`, which is not the id",
        "Mod id `x` is used twice",
        "`x` is taken out without a reason",
        "override of `y` changes nothing",
    ] {
        assert!(why.contains(rule), "{rule}: {why}");
    }
    let why = broken(&head("own").replace("target = \"vanilla\"\nplugins = \"loot\"\n", ""));
    assert!(
        why.contains("`target`") && why.contains("`plugins = \"loot\"`"),
        "{why}"
    );
    let without = head("own")
        + "[[removes]]\nmod = \"x\"\nwhy = \"old\"\n[[overrides]]\nmod = \"y\"\nversion = \"1\"\n";
    let why = broken(&without);
    assert!(
        why.contains("(`removes`)") && why.contains("(`overrides`)"),
        "{why}"
    );

    let many = (0..=20_000).map(|n| format!("[[removes]]\nmod = \"m{n}\"\nwhy = \"old\"\n"));
    let why = broken(&(on("own", &["base"]) + &many.collect::<String>()));
    assert!(
        why.ends_with("20001 entries, and a Mod list has 20000 at most"),
        "{why}"
    );

    for wrong in [
        "[[overrides]]\nmod = \"a\"\nverson = \"1\"\n",
        "[[overrides]]\nmod = \"a\"\nid = \"b\"\n",
        "[[overrides]]\nversion = \"1\"\n",
        "[[overrides]]\nmod = \"a\"\nafter = 3\n",
        "[[mods]]\nid = \"a\"\nname = \"A\"\naftr = \"b\"\nsource = { type = \"manual\" }\n",
    ] {
        let read = Layer::parse(&(on("own", &["base"]) + wrong));
        assert!(matches!(read, Err(Error::Syntax(_))), "{wrong}: {read:?}");
    }
}

/// The types of a whole list are those of a Raul from before there were layers, and it read a file into them.
#[test]
fn a_raul_from_before_refuses_a_layer_and_names_the_field() {
    let text = on("own", &["base"]) + &a_mod("x", 1, "after = \"a\"");
    let table: toml::Table = text.parse().unwrap();
    let why = table.try_into::<ModList>().unwrap_err().to_string();
    assert!(why.contains("unknown field `based_on`"), "{why}");
}

#[test]
fn a_list_is_written_as_it_was_read() {
    for id in BUNDLED_IDS {
        let layer = bundled_layer(id).unwrap().unwrap();
        let text = layer.to_toml().unwrap();
        assert_eq!(Layer::parse(&text).unwrap(), layer, "{id}");
    }
}

#[test]
fn the_lists_that_raul_carries_build_on_each_other_and_name_nothing_that_is_gone() {
    covers(&[
        ids::mods::modlist::LAYERS,
        ids::mods::modlist::BEAUTIFUL_BUNDLED,
    ]);
    let library = Library::default();
    for id in BUNDLED_IDS {
        let whole = library.stack(id).unwrap();
        assert_eq!(whole.notes, [""; 0], "{id}");
    }
    let whole = library.stack("beautiful").unwrap();
    let layers = whole.layers.iter().map(|one| (one.id.as_str(), one.adds));
    assert_eq!(
        layers.collect::<Vec<_>>(),
        [
            ("essentials", 48),
            ("vanilla-plus", 50),
            ("beautiful-lite", 28),
            ("beautiful", 206)
        ]
    );
    assert_eq!(whole.from_below("jip-ln-nvse-plugin"), Some("essentials"));
}

#[test]
fn a_list_names_the_settings_of_the_picture_and_the_lists_below_fill_in_what_it_does_not_say() {
    covers(&[ids::mods::modlist::GRAPHICS]);
    let below = head("base") + "[graphics]\nstyle = \"enhanced\"\npreset = \"low\"\n";
    let own = on("own", &["base"]) + "[graphics]\npreset = \"ultra\"\n";
    let whole = stack(&[&below, &own]);
    assert_eq!(
        whole.graphics.to_string(),
        "graphics.style = enhanced, graphics.preset = ultra"
    );
    let read = Layer::parse(&own).unwrap();
    assert_eq!(Layer::parse(&read.to_toml().unwrap()).unwrap(), read);
    for (wrong, says) in [
        ("[graphics]\n", "says neither"),
        (
            "[graphics]\nstyle = \"pretty\"\n",
            "unknown variant `pretty`",
        ),
        (
            "[graphics]\nshadows = \"high\"\n",
            "unknown field `shadows`",
        ),
    ] {
        let why = Layer::parse(&(on("own", &["base"]) + wrong))
            .unwrap_err()
            .to_string();
        assert!(why.contains(says), "{why}");
    }
}
