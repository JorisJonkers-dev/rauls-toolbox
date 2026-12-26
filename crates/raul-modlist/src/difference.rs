// SPDX-License-Identifier: GPL-3.0-only
//! The list that a player has on top of another one: what a Profile adds to it, changes, and does not have
//! ([`on_top_of`]). It is the way back from [`crate::stack::resolve`].

use std::collections::{BTreeMap, BTreeSet};

use crate::export::unique;
use crate::layer::{Layer, Override, Placed, Remove};
use crate::model::{Group, ModEntry, ModList, Source};
use crate::stack::Stack;

/// `whole`, which was written from a Profile, as a list that is based on `base`. A Mod is the same one when its folder has
/// the same name. `why` is said of each Mod that `base` wants and `whole` does not have.
///
/// What a Profile cannot show is not said: a Mod that `base` has switched off or that a program makes stays in the list
/// when the Profile does not have it, and so does a pick of `base`.
#[must_use]
pub fn on_top_of(base: &Stack, whole: ModList, why: &str) -> Layer {
    let of_base = |name: &str| {
        let mut mods = base.list.mods.iter();
        mods.find(|entry| entry.name.eq_ignore_ascii_case(name))
    };
    let mut used: BTreeSet<String> = base.list.mods.iter().map(|one| one.id.clone()).collect();
    // The ids of the Mods in the new list, by those that they have in `whole`.
    let mut ids = BTreeMap::new();
    for entry in &whole.mods {
        let id =
            of_base(&entry.name).map_or_else(|| unique(&entry.id, &mut used), |b| b.id.clone());
        ids.insert(entry.id.clone(), id);
    }
    let (groups, headings) = headings(base, &whole);
    let order: Vec<&str> = whole.mods.iter().map(|one| ids[&one.id].as_str()).collect();
    let known: BTreeSet<&str> = base.list.mods.iter().map(|one| one.id.as_str()).collect();

    let there: BTreeSet<&str> = order.iter().copied().collect();
    let is_out = |entry: &&ModEntry| {
        let has_archive = !matches!(
            entry.source,
            Source::Tool { .. } | Source::Generated { .. } | Source::Addon { .. }
        );
        entry.enabled && has_archive && !there.contains(entry.id.as_str())
    };
    let removes = base.list.mods.iter().filter(is_out).map(|entry| Remove {
        mod_id: entry.id.clone(),
        why: why.to_owned(),
    });
    let mut overrides = Vec::new();
    let moved = moves(&base.list, &order, &known);
    for (entry, id) in whole.mods.iter().zip(&order) {
        let Some(below) = of_base(&entry.name) else {
            continue;
        };
        // Two headings of a list can have one title, and a Profile has them as one.
        let is_same = title(&base.list, below) == title(&whole, entry);
        let group = entry.group.as_ref().filter(|_| !is_same);
        let group = group.map(|group| &headings[group]);
        let own = Override {
            mod_id: (*id).to_owned(),
            after: moved.get(id).map(|after| (*after).to_owned()),
            fields: changes(below, entry, group),
        };
        if own.after.is_some() || !own.fields.is_empty() {
            overrides.push(own);
        }
    }
    let mut mods = Vec::new();
    let mut before = "";
    for (entry, id) in whole.mods.iter().zip(&order) {
        if !known.contains(id) {
            // Behind another one that the list adds it goes by itself.
            let after = before.is_empty() || known.contains(before);
            mods.push(Placed {
                after: after.then(|| before.to_owned()),
                item: ModEntry {
                    id: (*id).to_owned(),
                    group: entry.group.as_ref().map(|group| headings[group].clone()),
                    ..entry.clone()
                },
            });
        }
        before = id;
    }
    let mut picks = whole.picks;
    for pick in &mut picks {
        if let Some(id) = ids.get(&pick.mod_id) {
            pick.mod_id.clone_from(id);
        }
    }
    if picks == base.list.picks {
        picks.clear();
    }
    Layer {
        schema: whole.schema,
        id: whole.id,
        name: whole.name,
        description: whole.description,
        based_on: vec![base.list.id.clone()],
        game: None,
        target: (whole.target != base.list.target).then_some(whole.target),
        plugins: None,
        // Another base game needs other games.
        requires: if whole.target == base.list.target {
            Vec::new()
        } else {
            whole.requires
        },
        graphics: None,
        groups,
        removes: removes.collect(),
        overrides,
        mods,
        picks,
    }
}

/// The headings that `whole` has and `base` does not, and the id of each heading of `whole` in the new list. The same title
/// is the same heading.
fn headings(base: &Stack, whole: &ModList) -> (Vec<Placed<Group>>, BTreeMap<String, String>) {
    let mut used: BTreeSet<String> = base.list.groups.iter().map(|one| one.id.clone()).collect();
    let (mut own, mut ids) = (Vec::new(), BTreeMap::new());
    let mut before = None;
    for group in &whole.groups {
        let there = base
            .list
            .groups
            .iter()
            .filter(|one| one.title == group.title);
        // Two headings can have one title. Then the id says which of them it is.
        let same = there.clone().find(|one| one.id == group.id);
        let id = if let Some(same) = same.or_else(|| there.clone().next()) {
            same.id.clone()
        } else {
            let id = unique(&group.id, &mut used);
            own.push(Placed {
                after: Some(before.unwrap_or_default()),
                item: Group {
                    id: id.clone(),
                    title: group.title.clone(),
                },
            });
            id
        };
        before = Some(id.clone());
        ids.insert(group.id.clone(), id);
    }
    (own, ids)
}

/// The title of the heading that `entry` of `list` stands under.
fn title<'a>(list: &'a ModList, entry: &ModEntry) -> Option<&'a str> {
    let id = entry.group.as_ref()?;
    let mut groups = list.groups.iter();
    groups
        .find(|group| group.id == *id)
        .map(|group| group.title.as_str())
}

/// What `entry`, from a Profile, says otherwise than `below`. `group` is the id of its heading when that is another one. A
/// Profile that does not say from which file a Mod is says nothing about it.
fn changes(below: &ModEntry, entry: &ModEntry, group: Option<&String>) -> toml::Table {
    let mut fields = toml::Table::new();
    let mut say = |key: &str, value: Option<toml::Value>| {
        if let Some(value) = value {
            fields.insert(key.to_owned(), value);
        }
    };
    if entry.enabled != below.enabled {
        say("enabled", Some(entry.enabled.into()));
        say("why_off", entry.why_off.clone().map(Into::into));
    }
    say("group", group.cloned().map(Into::into));
    if is_other_file(below, entry) {
        say("source", toml::Value::try_from(&entry.source).ok());
        say("version", entry.version.clone().map(Into::into));
    }
    if let Some(choices) = &entry.fomod
        && below.fomod.as_ref().map(crate::fomod::Choices::answers) != Some(choices.answers())
    {
        say("fomod", toml::Value::try_from(choices).ok());
    }
    fields
}

/// The parts of a version without the zeros at its end: Mod Organizer 2 writes `1.0` as `1.0.0.0`.
fn parts(version: &str) -> Vec<&str> {
    let mut parts: Vec<&str> = version.trim().split('.').collect();
    while let [_, .., last] = parts[..]
        && last.bytes().all(|digit| digit == b'0')
    {
        parts.pop();
    }
    parts
}

/// Whether both come from Nexus Mods and from different files there. The number of the file says it best, then the time
/// when it was put there, then its name, and the version at last.
fn is_other_file(below: &ModEntry, entry: &ModEntry) -> bool {
    let (
        Source::Nexus {
            mod_id: number,
            file: Some(file),
            ..
        },
        Source::Nexus {
            mod_id: own_number,
            file: Some(own),
            ..
        },
    ) = (&below.source, &entry.source)
    else {
        return is_other_archive(below, entry);
    };
    (number, file) != (own_number, own)
}

/// The same when one of them does not say the number of its file.
fn is_other_archive(below: &ModEntry, entry: &ModEntry) -> bool {
    let of = |entry: &ModEntry| match &entry.source {
        Source::Nexus {
            mod_id,
            uploaded,
            file_name,
            ..
        } => Some((*mod_id, *uploaded, file_name.clone())),
        _ => None,
    };
    let (Some((number, time, name)), Some((own_number, own_time, own_name))) =
        (of(below), of(entry))
    else {
        return false;
    };
    if number != own_number {
        return true;
    }
    if let (Some(time), Some(own)) = (time, own_time) {
        return time != own;
    }
    if let (Some(name), Some(own)) = (name, own_name) {
        return !name.eq_ignore_ascii_case(&own);
    }
    matches!((&below.version, &entry.version), (Some(was), Some(is)) if parts(was) != parts(is))
}

/// The Mods of `base` that stand in another place in `order`, each with the one of `base` that it goes behind there. As few
/// as possible move.
fn moves<'a>(
    base: &ModList,
    order: &[&'a str],
    known: &BTreeSet<&str>,
) -> BTreeMap<&'a str, &'a str> {
    let wanted: Vec<&str> = order
        .iter()
        .copied()
        .filter(|id| known.contains(id))
        .collect();
    let place = |id: &str| wanted.iter().position(|one| *one == id);
    let places: Vec<usize> = base.mods.iter().filter_map(|one| place(&one.id)).collect();
    let stays = longest_rise(&places);
    let mut moved = BTreeMap::new();
    let mut before = "";
    for (at, id) in wanted.into_iter().enumerate() {
        if !stays.contains(&at) {
            moved.insert(id, before);
        }
        before = id;
    }
    moved
}

/// The longest row of numbers in `all` that only rises.
fn longest_rise(all: &[usize]) -> BTreeSet<usize> {
    // For each number, how long the longest row up to it is, and the number before it there.
    let mut best: Vec<(usize, Option<usize>)> = Vec::with_capacity(all.len());
    for (at, number) in all.iter().enumerate() {
        let before = (0..at).filter(|other| all[*other] < *number);
        let before = before.max_by_key(|other| (best[*other].0, std::cmp::Reverse(*other)));
        best.push((before.map_or(1, |other| best[other].0 + 1), before));
    }
    let mut next = (0..all.len()).max_by_key(|at| best[*at].0);
    let mut row = BTreeSet::new();
    while let Some(at) = next {
        row.insert(all[at]);
        next = best[at].1;
    }
    row
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_version_is_the_same_with_zeros_behind_it() {
        assert_eq!(parts("1.0"), parts("1.0.0.0"));
        assert_eq!(parts("1.10"), ["1", "10"]);
        assert_eq!(parts("0.0"), ["0"]);
        assert_ne!(parts("1.0.1"), parts("1.0"));
        assert_eq!(parts(""), [""]);
    }

    #[test]
    fn as_few_as_possible_move() {
        let rise = |all: &[usize]| longest_rise(all).into_iter().collect::<Vec<_>>();
        assert_eq!(rise(&[0, 3, 1, 2, 4]), [0, 1, 2, 4]);
        assert_eq!(rise(&[2, 0, 1]), [0, 1]);
        assert_eq!(rise(&[]), [0; 0]);
    }
}
