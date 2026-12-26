// SPDX-License-Identifier: GPL-3.0-only
//! Two lists side by side, as one list that is based on both has them.
//!
//! What is the same in both is found before anything changes, by the names that the lists that bring it gave it
//! ([`Names`]). An id does not say it: two lists can use one id for different Mods, and then one of them gets another id.

use std::collections::{BTreeMap, BTreeSet};

use super::{Builder, Gone, Head, Known, Names, Row, Whole, find, quoted};
use crate::error::Error;
use crate::export::unique;
use crate::model::{ModEntry, Source, Target};

/// Something that two rows or headings have in common when they are the same.
type Sign = (String, String);

/// How sure a sign is, the surest first.
const RANKS: [u8; 3] = [0, 1, 2];

trait Signs: Known {
    fn names(&self) -> &Names;

    /// The signs of a rank after the first one, which is [`Signs::names`].
    fn other(&self, rank: u8) -> Option<Sign>;

    fn signs(&self, rank: u8) -> Vec<Sign> {
        match rank {
            0 => self.names().iter().cloned().collect(),
            _ => self.other(rank).into_iter().collect(),
        }
    }
}

impl Signs for Row {
    fn names(&self) -> &Names {
        &self.names
    }

    /// The folder, then the id together with the page.
    fn other(&self, rank: u8) -> Option<Sign> {
        match (rank, &self.entry.source) {
            (1, _) => Some((String::new(), self.entry.name.to_ascii_lowercase())),
            (_, Source::Nexus { game, mod_id, .. }) => {
                Some((self.entry.id.clone(), format!("{game} {mod_id}")))
            }
            _ => None,
        }
    }
}

impl Signs for Head {
    fn names(&self) -> &Names {
        &self.names
    }

    /// The id together with the title, then the title: two headings of one list can have the same one.
    fn other(&self, rank: u8) -> Option<Sign> {
        let id = if rank == 1 { self.id() } else { "" };
        Some((id.to_owned(), self.group.title.clone()))
    }
}

/// For each of `later` the same one in `earlier`, if there is one. No two have the same.
fn pairs<T: Signs>(earlier: &[T], later: &[T]) -> Vec<Option<usize>> {
    let mut pairs = vec![None; later.len()];
    let mut is_free = vec![true; earlier.len()];
    for rank in RANKS {
        let mut with: BTreeMap<Sign, Vec<usize>> = BTreeMap::new();
        for (at, one) in earlier.iter().enumerate().filter(|(at, _)| is_free[*at]) {
            for sign in one.signs(rank) {
                with.entry(sign).or_default().push(at);
            }
        }
        for (one, pair) in later.iter().zip(&mut pairs) {
            if pair.is_none() {
                let signs = one.signs(rank);
                let mut same = signs.iter().filter_map(|sign| with.get(sign)).flatten();
                *pair = same.find(|at| is_free[**at]).copied();
                if let Some(at) = *pair {
                    is_free[at] = false;
                }
            }
        }
    }
    pairs
}

/// Where one of the later list goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Place {
    /// Both have it at the same place, which is where it is in the earlier list.
    Here,
    /// The earlier list moved it, and it stays there.
    Moved,
    /// Where the later list has it, because that one moved it or only that one has it.
    Later,
}

/// One of the result, by its number in the list that it is from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Of {
    Earlier(usize),
    Later(usize),
}

/// The order of both together. What goes where the later list has it, goes behind what is before it there, and behind what
/// only the earlier list has at that place.
fn weave(earlier: usize, pairs: &[Option<usize>], places: &[Place]) -> Vec<Of> {
    let mut stays = vec![true; earlier];
    let mut is_fixed = vec![false; earlier];
    for (pair, place) in pairs.iter().zip(places) {
        if let Some(at) = *pair {
            stays[at] = *place != Place::Later;
            is_fixed[at] = *place == Place::Here;
        }
    }
    let mut all: Vec<Of> = (0..earlier)
        .filter(|at| stays[*at])
        .map(Of::Earlier)
        .collect();
    let mut at = 0;
    for (number, (pair, place)) in pairs.iter().zip(places).enumerate() {
        let there = pair.filter(|_| *place != Place::Later);
        let there = there.and_then(|pair| all.iter().position(|one| *one == Of::Earlier(pair)));
        if let Some(there) = there {
            at = there + 1;
            continue;
        }
        while all
            .get(at)
            .is_some_and(|one| !matches!(one, Of::Earlier(one) if is_fixed[*one]))
        {
            at += 1;
        }
        all.insert(at, Of::Later(number));
        at += 1;
    }
    all
}

/// What is at the places of `order`. Of what both have, `earlier` holds what counts.
fn in_order<T>(
    order: &[Of],
    pairs: &[Option<usize>],
    earlier: Vec<T>,
    later: Vec<T>,
) -> Vec<Option<T>> {
    let mut earlier: Vec<Option<T>> = earlier.into_iter().map(Some).collect();
    let mut later: Vec<Option<T>> = later.into_iter().map(Some).collect();
    let mut take = |of: &Of| match *of {
        Of::Earlier(at) => earlier[at].take(),
        Of::Later(number) => match pairs[number] {
            Some(at) => earlier[at].take(),
            None => later[number].take(),
        },
    };
    order.iter().map(&mut take).collect()
}

fn ids<T: Known>(all: &[T]) -> BTreeSet<String> {
    all.iter().map(|one| one.id().to_owned()).collect()
}

/// `id` as `now` has it.
fn follow(id: &mut String, now: &BTreeMap<String, String>) {
    if let Some(now) = now.get(id) {
        id.clone_from(now);
    }
}

/// What a list says of a Mod that another one takes out.
enum Out {
    /// Nothing that the other one did not know.
    Quiet,
    /// Something of its own. The list that takes the Mod out has this name.
    Differs(String),
}

/// What takes out each of `rows`, if anything of `gone` does.
fn taken(gone: &BTreeSet<Gone>, rows: &[Row]) -> Vec<Option<Out>> {
    let mut with: BTreeMap<&Sign, Vec<&Gone>> = BTreeMap::new();
    for one in gone {
        for name in &one.names {
            with.entry(name).or_default().push(one);
        }
    }
    let out = |row: &Row| {
        let names = row.names.iter();
        let of: Vec<&Gone> = names
            .filter_map(|name| with.get(name))
            .flatten()
            .copied()
            .filter(|gone| gone.is(row))
            .collect();
        let first = of.first()?;
        Some(if of.iter().any(|gone| gone.knew(row)) {
            Out::Quiet
        } else {
            Out::Differs(first.by.clone())
        })
    };
    rows.iter().map(out).collect()
}

impl Builder<'_> {
    /// `earlier` and `later` side by side. `named` are the lists that they are of, for a person.
    pub(super) fn join(
        &mut self,
        earlier: Whole,
        mut later: Whole,
        named: &[String],
    ) -> Result<Whole, Error> {
        if earlier.game != later.game {
            return Err(Error::Stack(format!(
                "the Mod lists {} are for different games, so no list can be based on them together",
                quoted(named)
            )));
        }
        let mut whole = earlier;
        self.headings(&mut whole, &mut later, named);
        self.taken_out(&mut whole, &mut later, named);
        self.mods(&mut whole, &mut later, named);
        whole.gone.append(&mut later.gone);
        // What a list says again is not out any more.
        let is_out = taken(&whole.gone, &whole.rows);
        let back = whole.rows.iter().zip(is_out);
        let back: Vec<&Row> = back.filter_map(|(row, out)| out.map(|_| row)).collect();
        whole
            .gone
            .retain(|gone| !back.iter().any(|row| gone.is(row)));
        whole.target = match (whole.target, later.target) {
            (Some(Target::Ttw), _) | (_, Some(Target::Ttw)) => Some(Target::Ttw),
            (target, _) => target,
        };
        for game in later.requires {
            if !whole.requires.contains(&game) {
                whole.requires.push(game);
            }
        }
        whole.graphics = later.graphics.over(whole.graphics);
        whole.pick(later.picks);
        Ok(whole)
    }

    /// The headings of both.
    fn headings(&mut self, whole: &mut Whole, later: &mut Whole, named: &[String]) {
        let pairs = pairs(&whole.heads, &later.heads);
        let there = ids(&whole.heads);
        let mut used = &there | &ids(&later.heads);
        let mut now = BTreeMap::new();
        for (head, pair) in later.heads.iter_mut().zip(&pairs) {
            let was = head.group.id.clone();
            if let Some(at) = *pair {
                let here = &mut whole.heads[at];
                if !head.trail.leads_to(&here.trail) {
                    if !here.trail.leads_to(&head.trail) && here.group.title != head.group.title {
                        self.notes.push(format!(
                            "the lists {} have other words for the heading `{}`; `{}` counts",
                            quoted(named),
                            here.group.id,
                            head.group.title
                        ));
                    }
                    here.group.title.clone_from(&head.group.title);
                    here.trail = head.trail.clone();
                }
                here.names.append(&mut head.names);
                head.group.id.clone_from(&here.group.id);
            } else if there.contains(&was) {
                head.group.id = unique(&was, &mut used);
            }
            now.insert(was, head.group.id.clone());
        }
        for row in &mut later.rows {
            if let Some(group) = &mut row.entry.group {
                follow(group, &now);
            }
        }
        let place = |pair: &Option<usize>| match pair {
            Some(_) => Place::Here,
            None => Place::Later,
        };
        let places: Vec<Place> = pairs.iter().map(place).collect();
        let order = weave(whole.heads.len(), &pairs, &places);
        let heads = std::mem::take(&mut whole.heads);
        let heads = in_order(&order, &pairs, heads, std::mem::take(&mut later.heads));
        whole.heads = heads.into_iter().flatten().collect();
    }

    /// What one of the two takes out. When the other one says something of its own about it, the later one counts.
    fn taken_out(&mut self, whole: &mut Whole, later: &mut Whole, named: &[String]) {
        let mut differ = |row: &Row, says: String| {
            self.notes.push(format!(
                "the lists {} say different things about the Mod `{}`; {says} counts",
                quoted(named),
                row.entry.name
            ));
        };
        let mut by_later = taken(&later.gone, &whole.rows).into_iter();
        let mut by_whole = taken(&whole.gone, &later.rows).into_iter();
        whole.rows.retain(|row| {
            let out = by_later.next().flatten();
            if let Some(Out::Differs(by)) = &out {
                differ(row, format!("that `{by}` takes it out"));
            }
            out.is_none()
        });
        later.rows.retain(|row| match by_whole.next().flatten() {
            Some(Out::Quiet) => false,
            Some(Out::Differs(_)) => {
                let says = row.places.last().map_or(row.trail.last(), String::as_str);
                differ(row, format!("what `{says}` says"));
                true
            }
            None => true,
        });
        // While the ids are still those of the list that says it: another Mod can have the id afterwards.
        for one in [whole, later] {
            let rows = &one.rows;
            one.picks.retain(|pick| find(rows, &pick.mod_id).is_some());
        }
    }

    /// The Mods of both: what counts of each, and where it goes.
    fn mods(&mut self, whole: &mut Whole, later: &mut Whole, named: &[String]) {
        let pairs = pairs(&whole.rows, &later.rows);
        let there = ids(&whole.rows);
        let mut used = &there | &ids(&later.rows);
        // The ids that the Mods of each of the two have here.
        let (mut then, mut now) = (BTreeMap::new(), BTreeMap::new());
        let mut places = Vec::with_capacity(pairs.len());
        let mut is_of_later = vec![false; whole.rows.len()];
        for (row, pair) in later.rows.iter_mut().zip(&pairs) {
            let own = row.entry.id.clone();
            let Some(at) = *pair else {
                places.push(Place::Later);
                if there.contains(&own) {
                    row.entry.id = unique(&own, &mut used);
                    self.notes.push(format!(
                        "the lists {} have two Mods with the id `{own}`; `{}` has the id `{}` here",
                        quoted(named),
                        row.entry.name,
                        row.entry.id
                    ));
                }
                now.insert(own, row.entry.id.clone());
                continue;
            };
            let here = &mut whole.rows[at];
            let id = here.entry.id.clone();
            if !row.trail.leads_to(&here.trail) {
                let same = ModEntry {
                    id: id.clone(),
                    ..row.entry.clone()
                };
                if !here.trail.leads_to(&row.trail) && here.entry != same {
                    self.notes.push(format!(
                        "the lists {} say different things about the Mod `{}`; what `{}` says counts",
                        quoted(named),
                        row.entry.name,
                        row.trail.last()
                    ));
                }
                // The id of the later one, unless another Mod has it here.
                here.entry = if there.contains(&own) {
                    same
                } else {
                    row.entry.clone()
                };
                here.trail = row.trail.clone();
                is_of_later[at] = true;
            }
            places.push(self.place_of(here, row, named));
            here.names.append(&mut row.names);
            then.insert(id, here.entry.id.clone());
            now.insert(own, here.entry.id.clone());
        }
        let order = weave(whole.rows.len(), &pairs, &places);

        let two = self.two_of_a_folder(whole, later, &pairs, &is_of_later, named);
        let rows = std::mem::take(&mut whole.rows);
        let rows = in_order(&order, &pairs, rows, std::mem::take(&mut later.rows));
        whole.rows = rows.into_iter().flatten().collect();
        for (id, other) in two {
            if let Some(at) = find(&whole.rows, &id) {
                let by = named.last().map_or("", String::as_str);
                let gone = whole.rows.remove(at).gone(by);
                whole.gone.insert(gone);
            }
            for ids in [&mut then, &mut now] {
                for is in ids.values_mut().filter(|is| **is == id) {
                    is.clone_from(&other);
                }
            }
            then.insert(id, other);
        }
        for pick in &mut whole.picks {
            follow(&mut pick.mod_id, &then);
        }
        for pick in &mut later.picks {
            follow(&mut pick.mod_id, &now);
        }
    }

    /// Where `row` of the later list goes, which is `here` in the earlier one. Where a list puts it is a word of its own.
    fn place_of(&mut self, here: &mut Row, row: &Row, named: &[String]) -> Place {
        if here.places == row.places {
            return Place::Here;
        }
        if here.places.starts_with(&row.places) {
            return Place::Moved;
        }
        if !row.places.starts_with(&here.places) {
            self.notes.push(format!(
                "the lists {} put the Mod `{}` in different places; where `{}` puts it counts",
                quoted(named),
                row.entry.name,
                row.places.last().map_or("", String::as_str)
            ));
        }
        here.places.clone_from(&row.places);
        Place::Later
    }

    /// The Mods of `whole` whose folder has the name of another Mod of `later`, and that one: a folder is of one Mod, and
    /// what the later list says of it counts.
    fn two_of_a_folder(
        &mut self,
        whole: &Whole,
        later: &Whole,
        pairs: &[Option<usize>],
        is_of_later: &[bool],
        named: &[String],
    ) -> Vec<(String, String)> {
        let paired = whole.rows.iter().zip(is_of_later);
        let of_later = paired.filter_map(|(row, is_of_later)| is_of_later.then_some(row));
        let new = later.rows.iter().zip(pairs);
        let new = new.filter_map(|(row, pair)| pair.is_none().then_some(row));
        let folder = |row: &Row| row.entry.name.to_ascii_lowercase();
        let folders: BTreeMap<String, &str> = of_later
            .chain(new)
            .map(|row| (folder(row), row.id()))
            .collect();
        let mut two = Vec::new();
        for (row, is_of_later) in whole.rows.iter().zip(is_of_later) {
            let other = folders.get(&folder(row)).filter(|_| !is_of_later);
            if let Some(other) = other {
                self.notes.push(format!(
                    "the lists {} have two Mods with the folder name `{}`; `{other}` counts",
                    quoted(named),
                    row.entry.name
                ));
                two.push((row.entry.id.clone(), (*other).to_owned()));
            }
        }
        two
    }
}
