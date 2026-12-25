// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: nvmod-rs/nvmod-conflicts
//! The report and the tree that the view of `nvdata-vfs` gives. The layers go into the view and its copies into the
//! answer, both by move: of a long Mod list no file name is held twice.

use crate::{Contested, Kind, Layer, ModConflict, Report, Source, Tree, TreeEntry, vfs_of};
use nvmod_assets::PickOrder;
use std::collections::{BTreeSet, HashMap};

/// Compute the conflicts of `layers` (highest priority first). Base layers are left out.
#[must_use]
pub fn analyze(profile: &str, layers: Vec<Layer>) -> Report {
    analyze_with(profile, layers, &PickOrder::none())
}

/// What is counted for one layer.
struct Row {
    name: String,
    kind: Kind,
    files: usize,
    wins: usize,
    losses: usize,
    /// The places of the layers whose files it replaces.
    over: BTreeSet<usize>,
    /// The places of the layers that replace its files.
    under: BTreeSet<usize>,
}

impl Row {
    fn new(name: String, kind: Kind, files: usize) -> Self {
        Self {
            name,
            kind,
            files,
            wins: 0,
            losses: 0,
            over: BTreeSet::new(),
            under: BTreeSet::new(),
        }
    }
}

/// [`analyze`] with the winners the picks of a Profile give (see [`crate::pick_order`]).
#[must_use]
pub fn analyze_with(profile: &str, mut layers: Vec<Layer>, order: &PickOrder) -> Report {
    layers.retain(|l| l.kind != Kind::Base);
    let mut rows: Vec<Row> = layers
        .iter()
        .map(|l| Row::new(l.name.clone(), l.kind, l.files.len()))
        .collect();
    // Copies name their layer. A Mod that is listed twice counts for both of its rows.
    let place: HashMap<String, usize> = layers
        .iter()
        .enumerate()
        .map(|(at, l)| (l.name.clone(), at))
        .collect();
    let mut conflicts = Vec::new();
    for (key, copies) in vfs_of(layers, order).into_paths() {
        if copies.len() < 2 {
            continue;
        }
        // The VFS lists the weakest copy first.
        let mut strongest_first = copies.into_iter().rev().map(|copy| Source {
            name: copy.source,
            path: copy.spelling,
        });
        let Some(winner) = strongest_first.next() else {
            continue;
        };
        let losers: Vec<Source> = strongest_first.collect();
        let won = place[&winner.name];
        rows[won].wins += 1;
        for loser in &losers {
            let lost = place[&loser.name];
            rows[lost].losses += 1;
            rows[won].over.insert(lost);
            rows[lost].under.insert(won);
        }
        conflicts.push(Contested {
            path: key.to_string(),
            winner,
            losers,
        });
    }
    // The places are in priority order, and so are the lists of who replaces whom.
    let named = |places: &BTreeSet<usize>| -> Vec<String> {
        places.iter().map(|&at| rows[at].name.clone()).collect()
    };
    let mut position = 0;
    let mods = rows
        .iter()
        .map(|row| {
            let counted = &rows[place[&row.name]];
            let (wins, losses) = (counted.wins, counted.losses);
            if row.kind == Kind::Mod {
                position += 1;
            }
            ModConflict {
                name: row.name.clone(),
                kind: row.kind,
                position: (row.kind == Kind::Mod).then_some(position),
                files: row.files,
                wins,
                losses,
                overwrites: wins > 0,
                overwritten: losses > 0,
                mixed: wins > 0 && losses > 0,
                redundant: row.files > 0 && losses == row.files,
                overwrites_mods: named(&counted.over),
                overwritten_by_mods: named(&counted.under),
            }
        })
        .collect();
    Report {
        profile: profile.to_owned(),
        mods,
        conflicts,
        problems: Vec::new(),
        excluded: Vec::new(),
        archives: None,
    }
}

/// The virtual Data folder of `layers` (highest priority first, the base copy last).
#[must_use]
pub fn tree_of(profile: &str, layers: Vec<Layer>) -> Tree {
    tree_of_with(profile, layers, &PickOrder::none())
}

/// [`tree_of`] with the winners the picks of a Profile give (see [`crate::pick_order`]).
#[must_use]
pub fn tree_of_with(profile: &str, layers: Vec<Layer>, order: &PickOrder) -> Tree {
    let entries = vfs_of(layers, order)
        .into_paths()
        .filter_map(|(key, mut copies)| {
            let winner = copies.pop()?;
            Some(TreeEntry {
                path: key.to_string(),
                provider: winner.source,
                source_path: winner.spelling,
            })
        })
        .collect();
    Tree {
        profile: profile.to_owned(),
        entries,
    }
}
