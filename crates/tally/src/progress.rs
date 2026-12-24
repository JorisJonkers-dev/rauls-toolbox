// SPDX-License-Identifier: GPL-3.0-only
//! Progress as a reader sees it: tracks, their capabilities, feature sets and features, each with its stage counts.
//!
//! A catalogue names its track in `[progress]` of its `tally.toml`. [`crate::capability`] says which capability a
//! feature belongs to; several catalogues may feed one. A group is a feature set and an item is a feature; a group
//! whose features belong to several capabilities is a feature set of each.

use crate::capability;
use crate::catalogue::{self, Catalogue, Error, Item};
use crate::check::Finding;
use crate::import::Extent;
use crate::report;
use crate::results::Results;
use crate::scan::{self, Site};
use crate::stage::{Stage, StageCounts};
use crate::state::{self, ItemState, State};
use crate::tracks::{self, Track, Tracks};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

pub const SCHEMA: &str = "tally-progress.v1";

/// The progress of every catalogue of a repository (`tally report --tracks`).
#[derive(Clone, Debug, Serialize)]
pub struct Progress {
    pub schema: &'static str,
    pub tool: String,
    pub results: bool,
    pub tracks: Vec<TrackRow>,
    /// The catalogues that name no track; their features are in no count above.
    pub without_track: Vec<String>,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct TrackRow {
    pub id: String,
    pub title: String,
    pub counts: StageCounts,
    /// The catalogues the counts come from.
    pub catalogues: Vec<CatalogueRow>,
    /// The catalogues that name the track and have no feature in the total.
    pub empty_catalogues: Vec<CatalogueRow>,
    pub capabilities: Vec<CapabilityRow>,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct CatalogueRow {
    pub id: String,
    /// The name a reader sees; absent when the catalogue gives none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct CapabilityRow {
    pub id: String,
    pub title: String,
    pub counts: StageCounts,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub feature_sets: Vec<FeatureSetRow>,
}

/// One group of one catalogue. Two catalogues may use the same group id, so the row names its catalogue.
#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct FeatureSetRow {
    pub id: String,
    pub catalogue: String,
    pub title: String,
    pub counts: StageCounts,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub features: Vec<FeatureRow>,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct FeatureRow {
    pub id: String,
    pub title: String,
    pub stage: Stage,
    /// Deferred: not built, and marked "later" in a table.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub later: bool,
    /// Not built, but works another way.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub works_another_way: bool,
    /// Built or tested, and needs the game to be proven.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub needs_game: bool,
}

/// The row of one feature, or nothing for one that is in no total.
fn feature(it: &Item, s: &ItemState, works: bool) -> Option<FeatureRow> {
    Some(FeatureRow {
        id: it.id.clone(),
        title: it.title.clone(),
        stage: Stage::of(s)?,
        later: s.state == State::Deferred,
        works_another_way: works && s.state == State::Missing,
        needs_game: s.state == State::Gated,
    })
}

/// The tracks file that belongs to a catalogue: `tracks.toml` next to the catalogue's folder.
#[must_use]
pub fn tracks_file(cat: &Catalogue) -> PathBuf {
    cat.dir
        .parent()
        .map_or_else(|| PathBuf::from(tracks::FILE), |p| p.join(tracks::FILE))
}

fn track<'a>(tracks: &'a Tracks, id: &str) -> Result<&'a Track, String> {
    tracks.get(id).ok_or_else(|| {
        format!(
            "progress.track names `{id}`, which is not a track of {} ({})",
            tracks::FILE,
            tracks.names()
        )
    })
}

fn no_capability(track: &Track, capability: &str, id: &str) -> String {
    format!(
        "`{id}` belongs to the capability `{capability}`, which {} does not list for the track `{}`; list it there, or map a prefix of the id in [progress.capabilities]",
        tracks::FILE,
        track.id
    )
}

/// The mapped prefixes that fit no id. This needs no tracks file.
fn unused_prefixes(cat: &Catalogue) -> Vec<String> {
    let overrides = &cat.settings.progress.capabilities;
    overrides
        .keys()
        .filter(|prefix| !cat.items().any(|i| capability::fits(prefix, &i.id)))
        .map(|p| format!("progress.capabilities maps `{p}`, but no id starts with it"))
        .collect()
}

/// The capabilities the track does not list: those the table maps to, and those of the features in the total. The
/// table is checked in full, so that a feature that enters the total later finds its place. An unknown capability is
/// named once, not once per feature.
fn unknown_capabilities(cat: &Catalogue, track: &Track) -> Vec<String> {
    let overrides = &cat.settings.progress.capabilities;
    let mut out = Vec::new();
    let mut seen = BTreeSet::new();
    for (prefix, id) in overrides {
        if track.get(id).is_none() && seen.insert(id.as_str()) {
            out.push(format!(
                "progress.capabilities maps `{prefix}` to `{id}`, which {} does not list for the track `{}`",
                tracks::FILE,
                track.id
            ));
        }
    }
    for it in cat.items().filter(|i| i.in_total()) {
        let id = capability::of(&it.id, overrides);
        if track.get(id).is_none() && seen.insert(id) {
            out.push(no_capability(track, id, &it.id));
        }
    }
    out
}

/// The feature sets of each capability, by capability id.
type Sets = BTreeMap<String, Vec<FeatureSetRow>>;

/// What the catalogues of one track gave.
#[derive(Default)]
struct Found {
    catalogues: Vec<CatalogueRow>,
    empty: Vec<CatalogueRow>,
    sets: Sets,
    /// The catalogue of each feature id counted so far.
    seen: BTreeMap<String, String>,
}

fn feature_sets(
    cat: &Catalogue,
    states: &[ItemState],
    extents: &BTreeMap<String, Extent>,
) -> Result<Sets, String> {
    let overrides = &cat.settings.progress.capabilities;
    let items = cat.items().count();
    if items != states.len() {
        return Err(format!(
            "{items} items but {} states, so no total would be right",
            states.len()
        ));
    }
    let mut states = states.iter();
    let mut out = Sets::new();
    for g in &cat.groups {
        for (it, s) in g.items.iter().zip(states.by_ref()) {
            let works = extents.get(&it.id).is_some_and(|x| x.works);
            let Some(row) = feature(it, s, works) else {
                continue;
            };
            let id = capability::of(&it.id, overrides);
            let sets = out.entry(id.to_string()).or_default();
            if sets.last().is_none_or(|s| s.id != g.head.id) {
                sets.push(FeatureSetRow {
                    id: g.head.id.clone(),
                    catalogue: cat.id(),
                    title: g.head.title.clone(),
                    counts: StageCounts::default(),
                    features: Vec::new(),
                });
            }
            if let Some(set) = sets.last_mut() {
                set.counts
                    .add(row.stage, row.works_another_way, row.needs_game);
                set.features.push(row);
            }
        }
    }
    Ok(out)
}

/// The rows of all levels for some catalogues. Tracks and capabilities come in the order of `tracks.toml`, feature
/// sets by catalogue and then in catalogue order, features in catalogue order. A track that a catalogue
/// names is always there, also with zero counts; a capability or feature set with no feature in its total is left out,
/// and so is a catalogue that names no track.
///
/// # Errors
/// With every mistake found: when a file of a catalogue could not be read or does not parse, a catalogue names a track that `tracks` does not have, its capabilities have a mistake, two
/// catalogues of a track count a feature with the same id, or its evidence files cannot be read.
pub fn rows(
    tracks: &Tracks,
    catalogues: &[(&Catalogue, &[Site])],
    results: Option<&Results>,
) -> Result<Vec<TrackRow>, Error> {
    let mut found: BTreeMap<&str, Found> = BTreeMap::new();
    let mut errors: Vec<Error> = Vec::new();
    for (cat, sites) in catalogues {
        let Some(id) = &cat.settings.progress.track else {
            continue;
        };
        if !cat.errors.is_empty() {
            errors.extend_from_slice(&cat.errors);
            continue;
        }
        let place = format!("catalogue `{}`", cat.id());
        let mut mistakes = unused_prefixes(cat);
        let track = track(tracks, id);
        match &track {
            Ok(t) => mistakes.extend(unknown_capabilities(cat, t)),
            Err(e) => mistakes.push(e.clone()),
        }
        errors.extend(mistakes.iter().map(|e| Error::Data(e.clone()).at(&place)));
        let sets = report::extents(cat).and_then(|extents| {
            let states = state::all(cat, sites, results);
            feature_sets(cat, &states, &extents)
        });
        let (track, sets) = match (track, sets) {
            (Ok(track), Ok(sets)) => (track, sets),
            (_, Err(e)) => {
                errors.push(Error::Run(e).at(&place));
                continue;
            }
            (Err(_), _) => continue,
        };
        let of_track = found.entry(track.id.as_str()).or_default();
        let list = if sets.is_empty() {
            &mut of_track.empty
        } else {
            &mut of_track.catalogues
        };
        list.push(CatalogueRow {
            id: cat.id(),
            name: cat.settings.progress.name.clone(),
        });
        for row in sets.values().flatten().flat_map(|s| &s.features) {
            let Some(other) = of_track.seen.insert(row.id.clone(), cat.id()) else {
                continue;
            };
            errors.push(Error::Data(if other == cat.id() {
                format!("{place}: the feature `{}` is defined twice", row.id)
            } else {
                format!(
                    "the feature `{}` is in the catalogue `{other}` and in the catalogue `{}`, so the track `{}` would count it twice",
                    row.id,
                    cat.id(),
                    track.id
                )
            }));
        }
        for (capability, mut more) in sets {
            of_track
                .sets
                .entry(capability)
                .or_default()
                .append(&mut more);
        }
    }
    if let Some(e) = Error::all(&errors) {
        return Err(e);
    }
    let mut out = Vec::new();
    for t in &tracks.track {
        let Some(mut of_track) = found.remove(t.id.as_str()) else {
            continue;
        };
        let mut row = TrackRow {
            id: t.id.clone(),
            title: t.title.clone(),
            counts: StageCounts::default(),
            catalogues: of_track.catalogues,
            empty_catalogues: of_track.empty,
            capabilities: Vec::new(),
        };
        for c in &t.capability {
            let Some(feature_sets) = of_track.sets.remove(&c.id) else {
                continue;
            };
            let mut counts = StageCounts::default();
            for s in &feature_sets {
                counts.merge(&s.counts);
            }
            row.counts.merge(&counts);
            row.capabilities.push(CapabilityRow {
                id: c.id.clone(),
                title: c.title.clone(),
                counts,
                feature_sets,
            });
        }
        out.push(row);
    }
    Ok(out)
}

/// Leaves out the levels below `depth`: 1 keeps tracks and capabilities, 2 the feature sets too, 3 everything.
pub fn cut(tracks: &mut [TrackRow], depth: u8) {
    for c in tracks.iter_mut().flat_map(|t| &mut t.capabilities) {
        if depth < 2 {
            c.feature_sets.clear();
        }
        if depth < 3 {
            for s in &mut c.feature_sets {
                s.features.clear();
            }
        }
    }
}

/// The rows of one catalogue, or none when it names no track.
///
/// # Errors
/// When the tracks file cannot be read, or as [`rows`].
pub fn of_catalogue(
    cat: &Catalogue,
    sites: &[Site],
    results: Option<&Results>,
) -> Result<Vec<TrackRow>, Error> {
    if cat.settings.progress.track.is_none() {
        return Ok(Vec::new());
    }
    let tracks = tracks::load(&tracks_file(cat))?;
    rows(&tracks, &[(cat, sites)], results)
}

/// The folders in `dir` that hold a `tally.toml`, sorted. Only a folder without that file is no catalogue; an entry
/// that cannot be read is an error, since a catalogue may be behind it.
fn catalogue_folders(dir: &Path) -> Result<Vec<PathBuf>, Error> {
    let at = |p: &Path, e: &io::Error| Error::Run(format!("{}: {e}", p.display()));
    let mut out = Vec::new();
    for entry in fs::read_dir(dir).map_err(|e| at(dir, &e))? {
        let folder = entry.map_err(|e| at(dir, &e))?.path();
        let is_folder = fs::metadata(&folder).map_err(|e| at(&folder, &e))?.is_dir();
        if is_folder && catalogue::is_there(&folder.join("tally.toml"))? {
            out.push(folder);
        }
    }
    out.sort();
    Ok(out)
}

/// Reads every catalogue under `dir` (one folder with a `tally.toml` each) and the tracks file in it.
///
/// # Errors
/// When a file cannot be read or does not parse, or as [`rows`]. A catalogue that names a track is never
/// skipped because of a mistake in it, since its features would then be missing from a total.
pub fn of_folder(root: &Path, dir: &Path, results: Option<&Results>) -> Result<Progress, Error> {
    let mut errors = Vec::new();
    let tracks = tracks::load(&dir.join(tracks::FILE)).unwrap_or_else(|e| {
        errors.push(e);
        Tracks::default()
    });
    let mut read = Vec::new();
    let mut without_track = Vec::new();
    for folder in catalogue_folders(dir)? {
        // The settings alone say whether the catalogue is in a total. When it is not, its items are for `check`.
        match catalogue::load_settings(root, &folder) {
            Err(e) => {
                errors.push(e);
                continue;
            }
            Ok(s) if s.progress.track.is_none() => {
                without_track.push(catalogue::folder_name(&folder));
                continue;
            }
            Ok(_) => {}
        }
        let cat = catalogue::load(root, &folder)?;
        let sites = scan::scan(&cat).sites;
        read.push((cat, sites));
    }
    if let Some(e) = Error::all(&errors) {
        return Err(e);
    }
    let catalogues: Vec<(&Catalogue, &[Site])> =
        read.iter().map(|(c, s)| (c, s.as_slice())).collect();
    Ok(Progress {
        schema: SCHEMA,
        tool: format!("tally {}", env!("CARGO_PKG_VERSION")),
        results: results.is_some(),
        tracks: rows(&tracks, &catalogues, results)?,
        without_track,
    })
}

/// The checks of `[progress]`. A catalogue that names no track passes them, whatever else the table says.
pub fn check(cat: &Catalogue, out: &mut Vec<Finding>) {
    let p = &cat.settings.progress;
    let file = format!("{}/tally.toml", catalogue::rel(&cat.root, &cat.dir));
    let Some(id) = &p.track else { return };
    if p.name.as_deref().is_none_or(|n| n.trim().is_empty()) {
        out.push(Finding::warning(
            "track-name",
            format!("{file}: progress.name, the name a reader sees for the catalogue, is not set"),
        ));
    }
    for e in unused_prefixes(cat) {
        out.push(Finding::error("capability-prefix", format!("{file}: {e}")));
    }
    let tracks = match tracks::load(&tracks_file(cat)) {
        Ok(t) => t,
        Err(e) => {
            out.push(Finding::of("tracks-file", &e));
            return;
        }
    };
    match track(&tracks, id) {
        Ok(track) => out.extend(
            unknown_capabilities(cat, track)
                .iter()
                .map(|e| Finding::error("capability-unknown", format!("{file}: {e}"))),
        ),
        Err(e) => out.push(Finding::error("track-unknown", format!("{file}: {e}"))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalogue::{Settings, Sources};
    use crate::own::{covers, ids};

    #[test]
    fn items_and_states_of_different_numbers_are_an_error_and_not_a_short_total() {
        covers(&[ids::progress::model::TOTAL]);
        let cat = Catalogue {
            root: PathBuf::new(),
            dir: PathBuf::from("catalogue/demo"),
            settings: Settings::default(),
            sources: Sources::default(),
            groups: Vec::new(),
            errors: Vec::new(),
        };
        let one = [ItemState {
            id: "a.b.c".into(),
            state: State::Missing,
            tests: Vec::new(),
            platforms: BTreeMap::new(),
        }];
        let e = feature_sets(&cat, &one, &BTreeMap::new()).unwrap_err();
        assert!(e.starts_with("0 items but 1 states"), "{e}");
        assert_eq!(feature_sets(&cat, &[], &BTreeMap::new()), Ok(Sets::new()));
    }
}
