// SPDX-License-Identifier: GPL-3.0-only
//! What a Profile has otherwise than a list, as a list on top of it. Made-up lists only.

use std::collections::BTreeMap;

use raul_modlist::difference::on_top_of;
use raul_modlist::layer::Layer;
use raul_modlist::library::Library;
use raul_modlist::stack::{Stack, resolve};
use raul_modlist::{ModEntry, ModList, Source};
use raul_testkit::{covers, ids};

const BASE: &str = r#"
schema = "raul-modlist/1"
id = "base"
name = "Base"
target = "vanilla"
plugins = "loot"
picks = [{ group = "roads", mod = "b" }]
[[groups]]
id = "looks-2"
title = "Looks"
[[mods]]
id = "a"
name = "Alpha"
group = "looks-2"
version = "1"
source = { type = "nexus", game = "newvegas", mod = 7, file = 70 }
[[mods]]
id = "b"
name = "Beta"
source = { type = "nexus", game = "newvegas", mod = 8 }
[[mods]]
id = "c"
name = "Gamma"
source = { type = "manual", note = "on an old disc" }
[[mods]]
id = "d"
name = "Delta"
enabled = false
why_off = "old"
source = { type = "manual" }
[[mods]]
id = "far"
name = "Far view"
source = { type = "generated", tool = "lodwright" }
"#;

fn base() -> Stack {
    resolve(&Layer::parse(BASE).unwrap(), &BTreeMap::new()).unwrap()
}

/// What an export of a Profile with these Mods says: the ids are made from the names of the folders.
fn profile(mods: Vec<ModEntry>) -> ModList {
    let mut list = base().list;
    "mine".clone_into(&mut list.id);
    list.groups.clear();
    list.picks.clear();
    list.mods = mods;
    for entry in &mut list.mods {
        entry.id = entry.name.to_lowercase().replace(' ', "-");
        entry.group = None;
    }
    list
}

fn of(name: &str) -> ModEntry {
    let mods = base().list.mods;
    mods.into_iter().find(|one| one.name == name).unwrap()
}

/// `list` on top of the base, and the whole list that they make.
fn on_base(list: ModList) -> (Layer, Stack) {
    let layer = on_top_of(&base(), list, "it is not there");
    let read = Layer::parse(&layer.to_toml().unwrap()).unwrap();
    assert_eq!(read, layer);
    let lists = BTreeMap::from([("base".to_owned(), Layer::parse(BASE).unwrap())]);
    let whole = resolve(&layer, &lists).unwrap();
    assert_eq!(whole.notes, [""; 0]);
    (layer, whole)
}

fn names(whole: &Stack) -> Vec<&str> {
    whole
        .list
        .mods
        .iter()
        .map(|one| one.name.as_str())
        .collect()
}

#[test]
fn a_profile_that_is_the_list_adds_nothing_to_it() {
    let (layer, whole) = on_base(profile(vec![of("Alpha"), of("Beta"), of("Gamma")]));
    assert!(layer.mods.is_empty() && layer.overrides.is_empty() && layer.removes.is_empty());
    assert_eq!(whole.list.mods, base().list.mods);
    assert_eq!(whole.list.picks, base().list.picks);
}

#[test]
fn what_the_profile_has_otherwise_is_in_the_list_and_nothing_else() {
    covers(&[ids::mods::modlist::LAYER_FROM_PROFILE]);
    let mut newer = of("Alpha");
    newer.version = Some("2".to_owned());
    if let Source::Nexus { file, .. } = &mut newer.source {
        *file = Some(71);
    }
    let mut off = of("Beta");
    off.enabled = false;
    off.why_off = Some("switched off in the Profile".to_owned());
    let mut own = of("Delta");
    // Its id is taken in the list below, by another folder.
    own.name = "A".to_owned();
    let (layer, whole) = on_base(profile(vec![off, own, newer]));

    assert_eq!(names(&whole), ["Beta", "A", "Alpha", "Delta", "Far view"]);
    assert_eq!(layer.mods[0].item.id, "a-2");
    let out: Vec<&str> = layer
        .removes
        .iter()
        .map(|one| one.mod_id.as_str())
        .collect();
    assert_eq!(out, ["c"], "what is off and what a program makes stays");
    let changed: Vec<&str> = layer
        .overrides
        .iter()
        .map(|one| one.mod_id.as_str())
        .collect();
    assert_eq!(changed.len(), 2, "{changed:?}");
    let alpha = whole.list.mods.iter().find(|one| one.id == "a").unwrap();
    assert_eq!(alpha.version.as_deref(), Some("2"));
    assert_eq!(alpha.group.as_deref(), Some("looks-2"));
    assert!(!whole.list.mods[0].enabled);
}

#[test]
fn the_same_file_in_other_words_is_no_change_and_another_file_of_that_page_is() {
    let with = |version: &str, more: &str| {
        let entry = format!(
            "version = \"{version}\"\nsource = {{ type = \"nexus\", game = \"newvegas\", mod = 8{more} }}\n"
        );
        let text = BASE.replace(
            "source = { type = \"nexus\", game = \"newvegas\", mod = 8 }\n",
            &entry,
        );
        resolve(&Layer::parse(&text).unwrap(), &BTreeMap::new()).unwrap()
    };
    let changes = |below: &Stack, own: &Stack| {
        let list = profile(own.list.mods[..3].to_vec());
        on_top_of(below, list, "out").overrides.len()
    };
    // Mod Organizer 2 has four parts in a version.
    assert_eq!(changes(&with("1.0", ""), &with("1.0.0.0", "")), 0);
    assert_eq!(changes(&with("1.0", ""), &with("1.0.1.0", "")), 1);
    let named = |name: &str| with("1.0", &format!(", file_name = \"{name}\""));
    assert_eq!(
        changes(&named("Roads-8-1-0.7z"), &named("roads-8-1-0.7z")),
        0
    );
    assert_eq!(
        changes(&named("Roads-8-1-0.7z"), &named("Roads small-8-1-0.7z")),
        1
    );
    let at = |time: u32, version: &str| with(version, &format!(", uploaded = {time}"));
    assert_eq!(
        changes(&at(1_700_000_000, "1.0"), &at(1_700_000_001, "1.0")),
        1
    );
    assert_eq!(
        changes(&at(1_700_000_000, "1.0"), &at(1_700_000_000, "1.0a")),
        0
    );
}

#[test]
fn a_heading_with_the_same_title_is_the_same_and_another_one_comes_along() {
    let mut list = profile(vec![of("Alpha"), of("Beta"), of("Gamma")]);
    for (id, title) in [("looks", "Looks"), ("looks-2", "Mine")] {
        list.groups.push(raul_modlist::Group {
            id: id.to_owned(),
            title: title.to_owned(),
        });
    }
    list.mods[0].group = Some("looks".to_owned());
    list.mods[1].group = Some("looks-2".to_owned());
    let (layer, whole) = on_base(list);
    assert_eq!(layer.overrides.len(), 1);
    assert_eq!(whole.list.groups.len(), 2);
    assert_eq!(whole.list.mods[1].group.as_deref(), Some("looks-2-2"));
    assert_eq!(whole.list.groups[1].title, "Mine");
}

/// Every order of the Mods of Beautiful is another list that adds nothing and only gives Mods another place.
#[test]
fn any_order_comes_back_as_it_was() {
    let library = Library::default();
    let base = library.stack("beautiful").unwrap();
    let mut list = base.list.clone();
    "mine".clone_into(&mut list.id);
    list.mods.rotate_left(40);
    list.mods.swap(3, 200);
    let ids = |list: &ModList| {
        list.mods
            .iter()
            .map(|one| one.id.clone())
            .collect::<Vec<_>>()
    };
    let wanted = ids(&list);
    let layer = on_top_of(&base, list, "out");
    assert!(layer.mods.is_empty() && layer.removes.is_empty());
    assert!(layer.overrides.len() < 45, "{}", layer.overrides.len());
    assert_eq!(ids(&library.whole(&layer).unwrap().list), wanted);
}

/// Profiles that somebody made of Beautiful by hand: Mods gone, others added, some switched off, and some moved.
#[test]
fn a_profile_that_differs_in_everything_comes_back_as_it_was() {
    let library = Library::default();
    let base = library.stack("beautiful").unwrap();
    let mut seed = 7_u32;
    let mut below = |most: usize| {
        seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        (seed >> 16) as usize % most
    };
    for _ in 0..20 {
        let mut list = base.list.clone();
        list.id = "mine".to_owned();
        for number in 0..30 {
            let mods = &mut list.mods;
            mods.remove(below(mods.len()));
            let moved = mods.remove(below(mods.len()));
            mods.insert(below(mods.len()), moved);
            let mut own = mods[below(mods.len())].clone();
            own.id = format!("own-{number}");
            own.name = format!("Own {number}");
            mods.insert(below(mods.len() + 1), own);
            let at = below(mods.len());
            mods[at].enabled = false;
            mods[at].why_off = Some("off in the Profile".to_owned());
        }
        let layer = on_top_of(&base, list.clone(), "it is not there");
        let whole = library.whole(&layer).unwrap();
        assert_eq!(whole.notes, [""; 0]);
        let out: Vec<&str> = layer
            .removes
            .iter()
            .map(|one| one.mod_id.as_str())
            .collect();
        let is_kept = |id: &str| base.list.mods.iter().any(|one| one.id == id);
        let mut mods = whole.list.mods;
        // What the list has switched off or a program makes stays in it, also when the Profile does not have it.
        mods.retain(|one| list.mods.iter().any(|own| own.id == one.id) || !is_kept(&one.id));
        assert_eq!(mods.len(), list.mods.len());
        for (is, wanted) in mods.iter().zip(&list.mods) {
            assert_eq!(is, wanted);
        }
        assert!(!list.mods.iter().any(|one| out.contains(&one.id.as_str())));
    }
}
