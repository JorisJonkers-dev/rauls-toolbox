// SPDX-License-Identifier: GPL-3.0-only
//! Lists that build on other lists. Made-up lists only.

use std::collections::{BTreeMap, BTreeSet};

use raul_modlist::layer::Layer;
use raul_modlist::library::Library;
use raul_modlist::stack::{Stack, resolve};
use raul_modlist::{BUNDLED_IDS, Error, Game, ModList, Source, Target, bundled_layer};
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
        Source::Nexus {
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
        assert_eq!((file(&whole, "a"), file(&whole, "b")), (2, last));
        // One takes `d` out and the other one has another file of it.
        let (left, says) = if last == 3 {
            (&["a", "b", "d"][..], "what `two` says counts")
        } else {
            (&["a", "b"][..], "that `one` takes it out counts")
        };
        assert_eq!(names(&whole), left);
        assert_eq!(whole.notes.len(), 2, "{:?}", whole.notes);
        let about = whole.notes.iter().find(|note| note.contains("mod `D`"));
        assert!(
            about.is_some_and(|note| note.contains(says)),
            "{:?}",
            whole.notes
        );
    }
    // Two lists that know nothing of each other and have the same Mod with another file.
    let far = head("far") + &a_mod("b", 9, "") + &a_mod("e", 1, "");
    let whole = stack(&[&base, &far, &on("own", &["base", "far"])]);
    assert_eq!(names(&whole), ["a", "b", "c", "d", "e"]);
    assert_eq!((file(&whole, "b"), whole.notes.len()), (9, 1));
}

#[test]
fn a_mod_that_one_of_two_lists_moves_goes_there_and_when_both_do_where_the_later_one_puts_it() {
    covers(&[ids::mods::modlist::LAYERS]);
    let base = plain("base", &["a", "b", "c"]);
    let moved =
        |id: &str, after: &str| format!("[[overrides]]\nmod = \"{id}\"\nafter = \"{after}\"\n");
    let one = on("one", &["base"]);
    let two = on("two", &["base"]) + &moved("a", "c") + &a_mod("x", 1, "");
    for below in [["one", "two"], ["two", "one"]] {
        let whole = stack(&[&base, &one, &two, &on("own", &below)]);
        assert_eq!(names(&whole), ["b", "c", "a", "x"], "{below:?}");
        assert_eq!(whole.notes, [""; 0]);
    }
    // Another word about the Mod and another place for it are two things.
    let one = one + "[[overrides]]\nmod = \"a\"\nversion = \"2\"\n";
    let whole = stack(&[&base, &one, &two, &on("own", &["one", "two"])]);
    assert_eq!(names(&whole), ["b", "c", "a", "x"]);
    assert_eq!(whole.list.mods[2].version.as_deref(), Some("2"));
    assert_eq!(whole.notes, [""; 0]);

    let one = on("one", &["base"]) + &moved("a", "b");
    let whole = stack(&[&base, &one, &two, &on("own", &["one", "two"])]);
    assert_eq!(names(&whole), ["b", "c", "a", "x"]);
    assert_eq!(whole.notes.len(), 1);
    let whole = stack(&[&base, &one, &two, &on("own", &["two", "one"])]);
    assert_eq!(names(&whole), ["b", "a", "c", "x"]);
    assert!(
        whole.notes[0].contains("where `one` puts it counts"),
        "{:?}",
        whole.notes
    );
}

/// A list on `base` with random words about `a` to `f`: another place, another file, out, or a Mod of its own.
fn random_list(id: &str, next: &mut impl FnMut(usize) -> usize) -> String {
    let mut text = on(id, &["base"]);
    for one in 0..next(3) {
        text += &a_mod(&format!("{id}-{one}"), 1, "after = \"b\"");
    }
    for name in ["a", "b", "c", "d", "e", "f"] {
        let other = ["", "a", "c", "e"][next(4)];
        let word = match next(6) {
            0 if other != name => {
                format!("[[overrides]]\nmod = \"{name}\"\nafter = \"{other}\"\n")
            }
            1 => format!("[[overrides]]\nmod = \"{name}\"\nversion = \"{id}\"\n"),
            2 => format!("[[removes]]\nmod = \"{name}\"\nwhy = \"old\"\n"),
            _ => String::new(),
        };
        text.push_str(&word);
    }
    text
}

#[test]
fn an_unchanged_list_beside_another_one_does_not_matter_and_nothing_is_lost_or_there_twice() {
    covers(&[ids::mods::modlist::LAYERS]);
    let mut state = 7_u32;
    let mut next = |below: usize| {
        state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (state >> 16) as usize % below
    };
    let base = plain("base", &["a", "b", "c", "d", "e", "f"]);
    let same = on("same", &["base"]);
    for _ in 0..200 {
        let (one, two) = (random_list("one", &mut next), random_list("two", &mut next));
        let alone = stack(&[&base, &one]);
        for below in [["one", "same"], ["same", "one"]] {
            let whole = stack(&[&base, &one, &same, &on("own", &below)]);
            assert_eq!(whole.list.mods, alone.list.mods, "{below:?}\n{one}");
        }
        let other = stack(&[&base, &two]);
        let whole = stack(&[&base, &one, &two, &on("own", &["one", "two"])]);
        let all = names(&whole);
        let ids: BTreeSet<_> = all.iter().collect();
        assert_eq!(ids.len(), all.len(), "{all:?}\n{one}\n{two}");
        for id in names(&alone).iter().filter(|id| names(&other).contains(id)) {
            assert!(all.contains(id), "{id} is lost: {all:?}\n{one}\n{two}");
        }
        for id in names(&alone).iter().chain(&names(&other)) {
            let is_own = id.contains('-');
            assert!(!is_own || all.contains(id), "{id} is lost: {all:?}");
        }
    }
}

#[test]
fn two_mods_or_headings_of_other_lists_with_one_id_both_stay() {
    covers(&[ids::mods::modlist::LAYERS]);
    let group = |title: &str| format!("[[groups]]\nid = \"group\"\ntitle = \"{title}\"\n");
    let named =
        |id: &str, name: &str| a_mod(id, 1, "group = \"group\"").replace(&id.to_uppercase(), name);
    let evening =
        head("evening") + &group("Лето") + &named("mod", "Лампы") + &named("mod-2", "Краска");
    let night = head("night")
        + "picks = [{ group = \"roads\", mod = \"mod\" }]\n"
        + &group("Зима")
        + &named("mod", "Дождь").replace("mod = 7", "mod = 9");
    let whole = stack(&[&evening, &night, &on("own", &["evening", "night"])]);
    let mods = whole.list.mods.iter();
    let mods: Vec<(&str, &str)> = mods
        .map(|one| (one.id.as_str(), one.name.as_str()))
        .collect();
    assert_eq!(
        mods,
        [("mod", "Лампы"), ("mod-2", "Краска"), ("mod-3", "Дождь")]
    );
    assert!(
        whole.notes[0].contains("`Дождь` has the id `mod-3`"),
        "{:?}",
        whole.notes
    );
    assert_eq!(whole.list.picks[0].mod_id, "mod-3");
    let groups = whole.list.groups.iter();
    let groups: Vec<(&str, &str)> = groups.map(|g| (g.id.as_str(), g.title.as_str())).collect();
    assert_eq!(groups, [("group", "Лето"), ("group-2", "Зима")]);
    assert_eq!(whole.list.mods[2].group.as_deref(), Some("group-2"));
    // With one id and one page it is the same Mod, whatever its folder is called.
    let night = head("night") + &named("mod", "Дождь").replace("group = \"group\"\n", "");
    let whole = stack(&[&evening, &night, &on("own", &["evening", "night"])]);
    assert_eq!(
        (names(&whole), whole.notes.len()),
        (vec!["mod", "mod-2"], 1)
    );
}

/// What the ids say, when a Mod of the later list gets another one: the Mod stays the same in every list above.
#[test]
fn a_mod_is_known_by_the_list_that_brings_it_and_not_by_its_id() {
    covers(&[ids::mods::modlist::LAYERS]);
    let named =
        |id: &str, name: &str, file: u64| a_mod(id, file, "").replace(&id.to_uppercase(), name);
    let shown = |whole: &Stack| {
        let mods = whole.list.mods.iter();
        let mods = mods.map(|one| format!("{} {}", one.name, file(whole, &one.id)));
        mods.collect::<Vec<_>>()
    };
    let version = |id: &str, file: u64| {
        format!(
            "[[overrides]]\nmod = \"{id}\"\nsource = {{ type = \"nexus\", game = \"newvegas\", mod = 7, file = {file} }}\n"
        )
    };
    let evening =
        head("evening") + &named("mod", "X", 1) + &named("mod-2", "A", 1) + &named("mod-3", "B", 1);
    let night = head("night")
        + "picks = [{ group = \"roads\", mod = \"mod-2\" }]\n"
        + &named("mod", "A", 2)
        + &named("mod-2", "B", 2);
    let whole = stack(&[&evening, &night, &on("own", &["evening", "night"])]);
    assert_eq!(shown(&whole), ["X 1", "A 2", "B 2"]);
    let pick = &whole.list.picks[0].mod_id;
    assert_eq!(file(&whole, pick), 2);
    assert!(whole.list.mods[2].id == *pick, "{pick}");

    let z = on("z", &["night"]) + &version("mod-2", 3);
    let whole = stack(&[&evening, &night, &z, &on("own", &["evening", "z"])]);
    assert_eq!(shown(&whole), ["X 1", "A 2", "B 3"]);

    // A third list that changes a Mod of the second one, which has another id by then.
    let e = head("e") + &named("mod", "A", 1) + &named("mod-2", "B", 1);
    let n = head("n") + &named("mod", "B", 2) + &named("mod-2", "E", 2);
    let p = on("p", &["e"]) + &version("mod", 5);
    let whole = stack(&[&e, &n, &p, &on("own", &["n", "e", "p"])]);
    let mut all = shown(&whole);
    all.sort_unstable();
    assert_eq!(all, ["A 5", "B 1", "E 2"]);
}

/// Lists that know nothing of each other and use the same ids for other Mods, and lists on top of them: the names of the
/// folders tell whether every Mod is where it belongs.
#[test]
fn ids_that_clash_at_random_lose_no_mod_and_give_no_word_to_another_one() {
    covers(&[ids::mods::modlist::LAYERS]);
    let mut state = 11_u32;
    let mut next = |below: usize| {
        state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (state >> 16) as usize % below
    };
    for _ in 0..200 {
        // Each of the two has some of six folders, and numbers them as they come.
        let mut texts = Vec::new();
        let mut folders = [Vec::new(), Vec::new()];
        for (list, mine) in ["one", "two"].iter().zip(&mut folders) {
            let mut text = head(list);
            for folder in ["P", "Q", "R", "S", "T", "U"] {
                if next(3) > 0 {
                    let id = format!("mod-{}", mine.len());
                    let page = format!("mod = {}", folder.as_bytes()[0]);
                    let entry = a_mod(&id, 1, "").replace(&id.to_uppercase(), folder);
                    text += &entry.replace("mod = 7", &page);
                    mine.push(folder);
                }
            }
            texts.push(text);
        }
        // `three` is on `two` and says a version of one Mod, and takes another one out.
        let (mut said, mut out) = (None, None);
        let mut three = on("three", &["two"]);
        if folders[1].len() > 1 {
            let at = next(folders[1].len());
            let other = (at + 1) % folders[1].len();
            let word = format!("[[overrides]]\nmod = \"mod-{at}\"\nversion = \"3\"\n");
            let word = word + &format!("[[removes]]\nmod = \"mod-{other}\"\nwhy = \"old\"\n");
            three.push_str(&word);
            (said, out) = (Some(folders[1][at]), Some(folders[1][other]));
        }
        for below in [
            ["one", "two", "three"],
            ["three", "one", "two"],
            ["two", "three", "one"],
        ] {
            let whole = stack(&[&texts[0], &texts[1], &three, &on("own", &below)]);
            let mods = &whole.list.mods;
            let got: BTreeSet<&str> = mods.iter().map(|one| one.name.as_str()).collect();
            assert_eq!(got.len(), mods.len(), "{below:?}: {got:?}");
            let mut wanted: BTreeSet<&str> = folders.iter().flatten().copied().collect();
            // What `three` takes out of `two` stays when `one` brings it as well.
            if let Some(out) = out.filter(|out| !folders[0].contains(out)) {
                wanted.remove(out);
            }
            assert_eq!(got, wanted, "{below:?}: {out:?} is out");
            for one in mods {
                let has_word = one.version.as_deref() == Some("3");
                let is_said = Some(one.name.as_str()) == said;
                let is_alone = !folders[0].contains(&one.name.as_str());
                assert!(has_word || !is_said || !is_alone, "{below:?}: {one:?}");
                assert!(
                    !has_word || Some(one.name.as_str()) == said,
                    "{below:?}: {one:?}"
                );
                let Source::Nexus { mod_id, .. } = one.source else {
                    panic!("{one:?}");
                };
                assert_eq!(mod_id, u64::from(one.name.as_bytes()[0]));
            }
        }
    }
}

#[test]
fn what_a_list_takes_out_stays_out_beside_a_list_that_says_nothing_of_it() {
    covers(&[ids::mods::modlist::LAYERS]);
    let base = plain("base", &["a", "b", "c"]);
    // The Mod `a` takes the folder of `b`.
    let t = on("t", &["base"]) + &a_mod("a", 5, "").replace("\"A\"", "\"B\"");
    let u = on("u", &["base"]);
    for below in [["t", "u"], ["u", "t"]] {
        let whole = stack(&[&base, &t, &u, &on("own", &below)]);
        assert_eq!(names(&whole), ["a", "c"], "{below:?}");
        assert_eq!(file(&whole, "a"), 5);
    }
    // Two lists that take out other Mods with one id, and a pick of one of them.
    let pick = "picks = [{ group = \"roads\", mod = \"mod\" }]\n";
    let named = |name: &str, page: &str| {
        a_mod("mod", 1, "")
            .replace("MOD", name)
            .replace("mod = 7", page)
    };
    let out = "[[removes]]\nmod = \"mod\"\nwhy = \"old\"\n";
    let evening = head("evening") + pick + &named("Lamps", "mod = 7");
    let night = head("night") + &named("Rain", "mod = 9");
    let (no_lamps, no_rain) = (
        on("no-lamps", &["evening"]) + out,
        on("no-rain", &["night"]) + out,
    );
    let lists = [&*evening, &night, &no_lamps, &no_rain];
    let of = |below: &[&str]| {
        let own = on("own", below) + &a_mod("z", 1, "");
        let whole = stack(&[&lists[..], &[&own]].concat());
        let mods = whole.list.mods.iter().map(|one| one.name.clone());
        (mods.collect::<Vec<_>>(), whole.list.picks.len())
    };
    assert_eq!(
        of(&["no-lamps", "night", "evening"]),
        (vec!["Rain".to_owned(), "Z".to_owned()], 0)
    );
    assert_eq!(
        of(&["no-lamps", "no-rain", "evening", "night"]),
        (vec!["Z".to_owned()], 0)
    );
}

#[test]
fn a_move_and_a_remove_of_one_mod_are_two_words_and_the_later_one_counts() {
    covers(&[ids::mods::modlist::LAYERS]);
    let base = plain("base", &["a", "b", "c"]);
    let rm = on("rm", &["base"]) + "[[removes]]\nmod = \"a\"\nwhy = \"old\"\n";
    let mv = on("mv", &["base"]) + "[[overrides]]\nmod = \"a\"\nafter = \"c\"\n";
    for (below, left, says) in [
        (["rm", "mv"], &["b", "c", "a"][..], "what `mv` says counts"),
        (
            ["mv", "rm"],
            &["b", "c"][..],
            "that `rm` takes it out counts",
        ),
    ] {
        let whole = stack(&[&base, &rm, &mv, &on("own", &below)]);
        assert_eq!(names(&whole), left);
        assert_eq!(whole.notes.len(), 1);
        assert!(whole.notes[0].ends_with(says), "{:?}", whole.notes);
    }
    // What the later list adds goes behind what the earlier one moved to that place.
    let ad = on("ad", &["base"]) + &a_mod("x", 1, "") + &a_mod("y", 1, "after = \"a\"");
    let ad_then = stack(&[&base, &mv, &ad, &on("own", &["mv", "ad"])]);
    assert_eq!(names(&ad_then), ["b", "c", "a", "y", "x"]);
    let mv_then = stack(&[&base, &mv, &ad, &on("own", &["ad", "mv"])]);
    assert_eq!(names(&mv_then), ["y", "b", "c", "x", "a"]);
}

#[test]
fn a_heading_that_both_lists_have_is_there_once() {
    covers(&[ids::mods::modlist::LAYERS]);
    let group = |id: &str, title: &str| format!("[[groups]]\nid = \"{id}\"\ntitle = \"{title}\"\n");
    let evening = head("evening")
        + &group("group", "Графика")
        + &group("group-2", "Звук")
        + &a_mod("a", 1, "group = \"group-2\"");
    let night = head("night") + &group("group", "Звук") + &a_mod("b", 1, "group = \"group\"");
    let third = on("third", &["night"]) + &a_mod("c", 1, "group = \"group\"");
    let whole = stack(&[
        &evening,
        &night,
        &third,
        &on("own", &["evening", "night", "third"]),
    ]);
    let titles = whole.list.groups.iter().map(|one| one.title.as_str());
    assert_eq!(titles.collect::<Vec<_>>(), ["Графика", "Звук"]);
    for one in &whole.list.mods {
        assert_eq!(one.group.as_deref(), Some("group-2"), "{}", one.id);
    }
}

#[test]
fn a_folder_is_of_one_mod_whatever_ids_the_lists_have_for_it() {
    covers(&[ids::mods::modlist::LAYERS]);
    let base = plain("base", &["a", "b", "c"]);
    let of_b = |id: &str| a_mod(id, 5, "").replace(&format!("\"{}\"", id.to_uppercase()), "\"b\"");
    let one = on("one", &["base"]) + &of_b("other");
    let two = on("two", &["base"]) + "picks = [{ group = \"roads\", mod = \"b\" }]\n";
    for below in [["one", "two"], ["two", "one"]] {
        let whole = stack(&[&base, &one, &two, &on("own", &below)]);
        assert_eq!(names(&whole), ["a", "other", "c"], "{below:?}");
        assert_eq!(whole.list.picks[0].mod_id, "other");
    }
    // The id of one Mod and the folder of another: it takes the place of both.
    let whole = stack(&[&base, &(on("own", &["base"]) + &of_b("a"))]);
    assert_eq!(names(&whole), ["a", "c"]);
    assert!(
        whole.notes[0].contains("`a` in the place of `b`"),
        "{:?}",
        whole.notes
    );
    let renamed = on("own", &["base"]) + "[[overrides]]\nmod = \"c\"\nname = \"B\"\n";
    let whole = stack(&[&base, &renamed]);
    assert_eq!(names(&whole), ["a", "c"]);
    assert_eq!(whole.notes.len(), 1);
}

#[test]
fn a_list_goes_by_the_name_of_its_file_also_when_the_file_says_another_one() {
    covers(&[ids::mods::modlist::LAYERS_REFUSED]);
    let itself = Layer::parse(&on("mine", &["evening"])).unwrap();
    let lists = BTreeMap::from([("evening".to_owned(), itself.clone())]);
    let why = resolve(&itself, &lists).unwrap_err().to_string();
    assert!(
        why.ends_with("in a circle: mine -> evening -> evening"),
        "{why}"
    );
    // A copy that still has the id of the first is a list of its own.
    let lists = BTreeMap::from([
        (
            "mine".to_owned(),
            Layer::parse(&plain("mine", &["a"])).unwrap(),
        ),
        (
            "light".to_owned(),
            Layer::parse(&plain("mine", &["b"])).unwrap(),
        ),
    ]);
    let own = Layer::parse(&on("own", &["mine", "light"])).unwrap();
    assert_eq!(names(&resolve(&own, &lists).unwrap()), ["a", "b"]);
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
        "these mod lists are based on each other in a circle: c -> a -> b -> c"
    );
    let why = tried(&[&a]).unwrap_err().to_string();
    assert!(
        why.starts_with("the mod list `a` is based on `b`, and there is no list of that name here"),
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
    let why = broken(&(head("own") + &a_mod("x", 1, "after = \"\"")));
    assert!(why.contains("(`after`)"), "{why}");

    let many = (0..20_000).map(|n| format!("[[removes]]\nmod = \"m{n}\"\nwhy = \"old\"\n"));
    let why = broken(&(on("own", &["base"]) + &many.collect::<String>()));
    assert!(
        why.ends_with("20001 entries, and a mod list has 20000 at most"),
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
