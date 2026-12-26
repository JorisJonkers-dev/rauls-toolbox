// SPDX-License-Identifier: GPL-3.0-only
//! Progress as a reader sees it: tracks, their capabilities, feature sets and features, each with its stage counts.
//!
//! A catalogue names its track in `[progress]` of its `tally.toml`. [`crate::capability`] says which capability a
//! feature belongs to; several catalogues may feed one. A group is a feature set and an item is a feature; a group
//! whose features belong to several capabilities is a feature set of each.

use crate::apart;
use crate::capability;
use crate::catalogue::{self, Catalogue, Error, Item, Reach};
use crate::check::{self, Finding, Level};
use crate::date::Date;
use crate::import::Extent;
use crate::ports::{self, Ports};
use crate::report;
use crate::results::Results;
use crate::scan::{self, Scan};
use crate::stage::{self, Stage, StageCounts};
use crate::state::{self, ItemState, State};
use crate::tracks::{self, Track, Tracks};
use serde::Serialize;
use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

pub const SCHEMA: &str = "tally-progress.v1";

/// The progress of every catalogue of a repository (`tally report --tracks`).
#[derive(Clone, Debug, Serialize)]
pub struct Progress {
    pub schema: &'static str,
    pub tool: String,
    /// The day the counts are of; only `tally site` knows one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date: Option<Date>,
    pub results: bool,
    pub tracks: Vec<TrackRow>,
    /// Counts of something else than features, which are in no total of a track. Their parts have no page.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub apart: Vec<TrackRow>,
    /// Where the code of the features of the tracks came from: each source with a feature, the one with the most first,
    /// and then the project's own work.
    pub sources: Vec<SourceRow>,
    /// The programs the project builds and checks itself with. No track counts them.
    pub tooling: Vec<ToolRow>,
    /// The catalogues that name no track and are no tooling; their features are in no count above.
    pub without_track: Vec<String>,
    /// Those of `without_track` that a report of their own would refuse. `check` names the mistakes.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub broken: Vec<String>,
}

/// The features of the tracks whose code came from one source of `ports/sources.toml`, or the project's own work.
#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct SourceRow {
    /// The `ported_from` of its features; absent for the project's own work.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    pub name: String,
    /// As `ports/sources.toml` states it; absent for the project's own work.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub license: Option<String>,
    pub counts: StageCounts,
}

/// The name of the row of the project's own work.
pub const OWN_WORK: &str = "Own work";

/// One catalogue of the project's own tools.
#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct ToolRow {
    pub id: String,
    /// The name a reader sees; absent when the catalogue gives none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    pub counts: StageCounts,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub feature_sets: Vec<FeatureSetRow>,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct TrackRow {
    pub id: String,
    pub title: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,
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
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,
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
    /// Not built, but works another way, or in the old programs.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub works_another_way: bool,
    /// Built or tested, and needs the game to be proven.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub needs_game: bool,
    /// Where it works, for a feature that works in the old programs only.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reach: Option<Reach>,
    /// The source the code came from; none for the project's own work.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ported_from: Option<String>,
}

/// The row of one feature, or nothing for one that is in no total.
fn feature(it: &Item, s: &ItemState, works: bool) -> Option<FeatureRow> {
    let old = stage::only_in_old_programs(s, it.reach);
    Some(FeatureRow {
        id: it.id.clone(),
        title: it.title.clone(),
        stage: Stage::of(s, it.reach)?,
        later: s.state == State::Deferred,
        works_another_way: old || (works && s.state == State::Missing),
        needs_game: s.state == State::Gated && !old,
        reach: old.then_some(it.reach),
        ported_from: it.ported_from.clone(),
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

/// A tool of the project is on no track, so a catalogue that says both is wrong.
fn both(cat: &Catalogue) -> Option<String> {
    let p = &cat.settings.progress;
    (p.tooling && p.track.is_some()).then(|| {
        "progress says both `track` and `tooling`; a tool of the project is on no track".into()
    })
}

/// The mapped prefixes that fit no id. This needs no tracks file. When a group file could not be read, nobody knows
/// which ids are in it, so nothing is said.
fn unused_prefixes(cat: &Catalogue) -> Vec<String> {
    if !cat.complete {
        return Vec::new();
    }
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

/// The feature sets of a catalogue by the capability that `capability` gives for the id of a feature.
fn feature_sets<'a>(
    cat: &'a Catalogue,
    states: &[ItemState],
    extents: &BTreeMap<String, Extent>,
    capability: impl Fn(&'a str) -> &'a str,
) -> Result<Sets, String> {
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
            let id = capability(&it.id);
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

/// A catalogue with everything its counts come from.
pub struct Counted {
    pub cat: Catalogue,
    pub scan: Scan,
    pub extents: BTreeMap<String, Extent>,
}

impl Counted {
    /// Reads the tags and the evidence of a catalogue. What could not be read or has a mistake, in the catalogue's
    /// own files too, goes to `errors`: its features would be missing from a count, or in the wrong place in it.
    fn read(cat: Catalogue, errors: &mut Vec<Error>) -> Self {
        let place = place(&cat);
        errors.extend_from_slice(&cat.errors);
        let scan = scan::scan(&cat);
        let settings = check::settings(&cat);
        let mut more: Vec<Error> = settings
            .into_iter()
            .map(|f| Error::Data(f.message))
            .collect();
        more.extend_from_slice(&scan.errors);
        let extents = report::extents(&cat, &mut more);
        errors.extend(more.into_iter().map(|e| e.at(&place)));
        Counted { cat, scan, extents }
    }
}

fn place(cat: &Catalogue) -> String {
    format!("catalogue `{}`", cat.id())
}

/// The rows of all levels for some catalogues. Tracks and capabilities come in the order of `tracks.toml`, feature
/// sets by catalogue and then in catalogue order, features in catalogue order. Every track is
/// there, also one with zero counts; a capability or feature set with no feature in its total is left out, and so is a
/// catalogue that names no track.
///
/// Every mistake goes to `errors`, and the rows are right only when there is none: a catalogue names a track that
/// `tracks` does not have, its capabilities have a mistake, or two catalogues of a track count a feature with the same
/// id. Without `tracks`, whose own mistake the caller names, the other mistakes are still found.
fn rows(
    tracks: Option<&Tracks>,
    catalogues: &[Counted],
    results: Option<&Results>,
    errors: &mut Vec<Error>,
) -> Vec<TrackRow> {
    let mut found: BTreeMap<&str, Found> = BTreeMap::new();
    for Counted { cat, scan, extents } in catalogues {
        let Some(id) = &cat.settings.progress.track else {
            continue;
        };
        let place = place(cat);
        errors.extend(check::ported(cat).into_iter().map(|f| {
            match f.level {
                Level::Unreadable => Error::Run(f.message),
                _ => Error::Data(f.message),
            }
            .at(&place)
        }));
        let mut mistakes = unused_prefixes(cat);
        mistakes.extend(both(cat));
        match tracks.map(|t| track(t, id)) {
            Some(Ok(t)) => mistakes.extend(unknown_capabilities(cat, t)),
            Some(Err(e)) => mistakes.push(e),
            None => {}
        }
        errors.extend(mistakes.into_iter().map(|e| Error::Data(e).at(&place)));
        let states = state::all(cat, &scan.sites, results);
        let sets = match feature_sets(cat, &states, extents, |id| {
            capability::of(id, &cat.settings.progress.capabilities)
        }) {
            Ok(sets) => sets,
            Err(e) => {
                errors.push(Error::Run(e).at(&place));
                continue;
            }
        };
        let of_track = found.entry(id.as_str()).or_default();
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
                    "the feature `{}` is in the catalogue `{other}` and in the catalogue `{}`, so the track `{id}` would count it twice",
                    row.id,
                    cat.id()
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
    let mut out = Vec::new();
    for t in tracks.iter().flat_map(|t| &t.track) {
        let mut of_track = found.remove(t.id.as_str()).unwrap_or_default();
        let mut row = TrackRow {
            id: t.id.clone(),
            title: t.title.clone(),
            summary: t.summary.clone(),
            counts: StageCounts::default(),
            catalogues: of_track.catalogues,
            empty_catalogues: of_track.empty,
            capabilities: Vec::new(),
        };
        for c in &t.capability {
            let Some(feature_sets) = of_track.sets.remove(&c.id) else {
                continue;
            };
            let counts = sum(&feature_sets);
            row.counts.merge(&counts);
            row.capabilities.push(CapabilityRow {
                id: c.id.clone(),
                title: c.title.clone(),
                summary: c.summary.clone(),
                counts,
                feature_sets,
            });
        }
        out.push(row);
    }
    out
}

fn sum(sets: &[FeatureSetRow]) -> StageCounts {
    let mut counts = StageCounts::default();
    for s in sets {
        counts.merge(&s.counts);
    }
    counts
}

/// The rows of the sources, counted from the features of the tracks, so by the stages and the rule of totals of those.
/// A source that `ports` does not have has no licence here; [`check::ported`] has refused it before.
fn sources(tracks: &[TrackRow], ports: &Ports) -> Vec<SourceRow> {
    let mut counts: BTreeMap<Option<&str>, StageCounts> = BTreeMap::new();
    let features = tracks
        .iter()
        .flat_map(|t| &t.capabilities)
        .flat_map(|c| &c.feature_sets)
        .flat_map(|s| &s.features);
    for f in features {
        counts.entry(f.ported_from.as_deref()).or_default().add(
            f.stage,
            f.works_another_way,
            f.needs_game,
        );
    }
    let mut out: Vec<SourceRow> = counts
        .into_iter()
        .map(|(id, counts)| SourceRow {
            id: id.map(str::to_string),
            name: id.unwrap_or(OWN_WORK).to_string(),
            license: id.and_then(|id| ports.get(id)).map(|p| p.license.clone()),
            counts,
        })
        .collect();
    out.sort_by_key(|s| (s.id.is_none(), Reverse(s.counts.total), s.id.clone()));
    out
}

/// The row of a catalogue of the project's own tools, with its feature sets in catalogue order.
fn tool(c: &Counted, results: Option<&Results>) -> Result<ToolRow, String> {
    let states = state::all(&c.cat, &c.scan.sites, results);
    // A tool has no capabilities, so all of its feature sets are in one list.
    let sets = feature_sets(&c.cat, &states, &c.extents, |_| "")?;
    let feature_sets: Vec<FeatureSetRow> = sets.into_values().flatten().collect();
    Ok(ToolRow {
        id: c.cat.id(),
        name: c.cat.settings.progress.name.clone(),
        counts: sum(&feature_sets),
        feature_sets,
    })
}

/// Leaves out the levels below `depth`: 1 keeps tracks and capabilities, 2 the feature sets too, 3 everything.
pub fn cut(tracks: &mut [TrackRow], depth: u8) {
    for c in tracks.iter_mut().flat_map(|t| &mut t.capabilities) {
        cut_sets(&mut c.feature_sets, depth);
    }
}

fn cut_sets(sets: &mut Vec<FeatureSetRow>, depth: u8) {
    if depth < 2 {
        sets.clear();
    }
    if depth < 3 {
        for s in sets {
            s.features.clear();
        }
    }
}

impl Progress {
    /// As [`cut`], for the tracks, the counts apart and the tools.
    pub fn cut(&mut self, depth: u8) {
        cut(&mut self.tracks, depth);
        cut(&mut self.apart, depth);
        for t in &mut self.tooling {
            cut_sets(&mut t.feature_sets, depth);
        }
    }
}

/// `value`, or all the errors as one.
fn unless<T>(errors: &[Error], value: T) -> Result<T, Error> {
    Error::all(errors).map_or(Ok(value), Err)
}

/// Everything the report of one catalogue counts from, and the row of its track; none when it names no track. The report is
/// the same check in every format.
///
/// # Errors
/// With every mistake found: when the tracks file of a catalogue with a track, a file of the catalogue, a tag or its
/// evidence cannot be read or has a mistake, or as [`rows`].
pub fn of_catalogue(
    cat: Catalogue,
    results: Option<&Results>,
) -> Result<(Counted, Vec<TrackRow>), Error> {
    let mut errors = Vec::new();
    let tracks = cat
        .settings
        .progress
        .track
        .as_ref()
        .and_then(|_| good(tracks::load(&tracks_file(&cat)), &mut errors));
    let one = [Counted::read(cat, &mut errors)];
    let mut rows = rows(tracks.as_ref(), &one, results, &mut errors);
    let [one] = one;
    rows.retain(|t| Some(&t.id) == one.cat.settings.progress.track.as_ref());
    unless(&errors, (one, rows))
}

/// What was read, or nothing after its error went to `errors`.
fn good<T>(read: Result<T, Error>, errors: &mut Vec<Error>) -> Option<T> {
    read.map_err(|e| errors.push(e)).ok()
}

/// The folders in `dir` that hold a `tally.toml`, sorted. Only a folder without that file is no catalogue; an entry
/// that cannot be read is an error, since a catalogue may be behind it.
fn catalogue_folders(dir: &Path, errors: &mut Vec<Error>) -> Vec<PathBuf> {
    let mut out = Vec::new();
    for (folder, is_dir) in catalogue::list(dir, errors) {
        if is_dir && good(catalogue::is_there(&folder.join("tally.toml")), errors) == Some(true) {
            out.push(folder);
        }
    }
    out
}

/// The tracks file in `dir`. A repository where no catalogue names a track (`needed` is false) may go without it.
fn tracks_in(dir: &Path, needed: bool) -> Result<Tracks, Error> {
    let file = dir.join(tracks::FILE);
    if needed || catalogue::is_there(&file)? {
        tracks::load(&file)
    } else {
        Ok(Tracks::default())
    }
}

/// Reads every catalogue under `dir` (one folder with a `tally.toml` each) and the tracks file in it.
///
/// # Errors
/// With every mistake found, when a file cannot be read or does not parse, or as [`rows`]. A catalogue that names a
/// track is never skipped because of a mistake in it, since its features would then be missing from a total.
pub fn of_folder(root: &Path, dir: &Path, results: Option<&Results>) -> Result<Progress, Error> {
    let mut errors = Vec::new();
    let mut read = Vec::new();
    let mut without_track = Vec::new();
    let mut broken = Vec::new();
    let mut tooling = Vec::new();
    for folder in catalogue_folders(dir, &mut errors) {
        // The settings alone say whether the catalogue is in a total.
        let Some(settings) = good(catalogue::load_settings(root, &folder), &mut errors) else {
            continue;
        };
        let mut own = Vec::new();
        let from = settings.progress.root.as_ref().map(|r| root.join(r));
        let cat = catalogue::load(from.as_deref().unwrap_or(root), &folder).map_err(Error::Run);
        let cat = good(cat, &mut own).map(|c| Counted::read(c, &mut own));
        if settings.progress.track.is_some() {
            errors.append(&mut own);
            read.extend(cat);
            continue;
        }
        if settings.progress.tooling {
            errors.append(&mut own);
            match cat.map(|c| tool(&c, results)) {
                Some(Ok(row)) => tooling.push(row),
                Some(Err(e)) => errors.push(Error::Run(e)),
                None => {}
            }
            continue;
        }
        let id = catalogue::folder_name(&folder);
        if !own.is_empty() {
            broken.push(id.clone());
        }
        without_track.push(id);
    }
    let tracks = good(tracks_in(dir, !read.is_empty()), &mut errors);
    let listed = tracks.iter().flat_map(|t| &t.apart);
    let apart = listed
        .filter_map(|a| good(apart::load(root, a), &mut errors))
        .collect();
    let tracks = rows(tracks.as_ref(), &read, results, &mut errors);
    // A file that cannot be read was named above, by the catalogue that names a source.
    let ports = ports::load(&ports::file(dir)).unwrap_or_default();
    let sources = sources(&tracks, &ports);
    unless(
        &errors,
        Progress {
            schema: SCHEMA,
            tool: format!("tally {}", env!("CARGO_PKG_VERSION")),
            date: None,
            results: results.is_some(),
            tracks,
            apart,
            sources,
            tooling,
            without_track,
            broken,
        },
    )
}

/// The checks of `[progress]`. A catalogue that names no track and is no tooling passes them, whatever else the table
/// says.
pub fn check(cat: &Catalogue, out: &mut Vec<Finding>) {
    let p = &cat.settings.progress;
    let file = cat.settings_file();
    if p.track.is_none() && !p.tooling {
        return;
    }
    if p.name.as_deref().is_none_or(|n| n.trim().is_empty()) {
        out.push(Finding::warning(
            "track-name",
            format!("{file}: progress.name, the name a reader sees for the catalogue, is not set"),
        ));
    }
    if let Some(e) = both(cat) {
        out.push(Finding::error("track-tooling", format!("{file}: {e}")));
    }
    let Some(id) = &p.track else { return };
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
    use crate::catalogue::{GroupFile, Settings, Sources};
    use crate::own::{covers, ids};
    use crate::scan::TestRef;
    use serde_json::{Value, json};

    /// The stage and the marks of a feature with these lines in its `[[item]]`, as the JSON has them.
    fn marks(lines: &str, reach: &str, tagged: bool, passed: bool, works: bool) -> Value {
        let text = format!(
            "[group]\nid = \"a.b\"\ntitle = \"B\"\norigin = \"ours\"\nreach = \"{reach}\"\n\n[[item]]\nid = \"c\"\n{lines}\n"
        );
        let gf: GroupFile = toml::from_str(&text).unwrap();
        let it = Item::declared(&gf.group, &gf.item[0], "b.toml");
        let tag = TestRef {
            file: "tests/a.rs".into(),
            function: "a".into(),
        };
        let tests = tagged.then_some(tag).into_iter().collect();
        let all_passed = |_: &TestRef, _: &str| Some(true);
        let results: Option<state::OutcomeOf<'_>> = if passed { Some(&all_passed) } else { None };
        let mut row = json!(feature(&it, &state::of(&it, &tests, results), works));
        if let Some(row) = row.as_object_mut() {
            row.retain(|key, _| key != "id" && key != "title");
        }
        row
    }

    #[test]
    fn a_built_feature_of_the_old_programs_is_not_built_and_works_another_way() {
        covers(&[
            ids::progress::model::REACH,
            ids::progress::model::NEEDS_GAME,
        ]);
        let old = json!({"stage": "not_built", "works_another_way": true, "reach": "old programs"});
        for status in ["implemented", "partial"] {
            for (gated, tagged, passed, this) in [
                (false, false, false, json!({"stage": "built"})),
                (false, true, false, json!({"stage": "tested"})),
                (false, true, true, json!({"stage": "proven"})),
                (
                    true,
                    false,
                    false,
                    json!({"stage": "built", "needs_game": true}),
                ),
                (
                    true,
                    true,
                    false,
                    json!({"stage": "tested", "needs_game": true}),
                ),
                (
                    true,
                    true,
                    true,
                    json!({"stage": "tested", "needs_game": true}),
                ),
            ] {
                let gated = if gated {
                    "\ngated = \"needs the game\""
                } else {
                    ""
                };
                let lines = format!("status = \"{status}\"{gated}");
                let got = |reach| marks(&lines, reach, tagged, passed, false);
                assert_eq!(got("this program"), this, "{lines} {tagged} {passed}");
                assert_eq!(got("old programs"), old, "{lines} {tagged} {passed}");
            }
        }
    }

    #[test]
    fn a_feature_that_works_nowhere_or_is_in_no_total_is_the_same_with_each_reach() {
        covers(&[
            ids::progress::model::REACH,
            ids::progress::model::WORKS,
            ids::progress::model::LATER,
            ids::progress::model::TOTAL,
        ]);
        let missing = json!({"stage": "not_built"});
        let works = json!({"stage": "not_built", "works_another_way": true});
        let later = json!({"stage": "not_built", "later": true});
        for (lines, another_way, want) in [
            ("status = \"missing\"", false, &missing),
            ("status = \"missing\"", true, &works),
            ("status = \"deferred\"", false, &later),
            ("status = \"n/a\"", false, &Value::Null),
            (
                "status = \"implemented\"\nretired = \"x\"",
                false,
                &Value::Null,
            ),
        ] {
            for reach in ["this program", "old programs"] {
                for (tagged, passed) in [(false, false), (true, false), (true, true)] {
                    let got = marks(lines, reach, tagged, passed, another_way);
                    assert_eq!(&got, want, "{lines} {reach} {tagged} {passed}");
                }
            }
        }
    }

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
            complete: true,
        };
        let one = [ItemState {
            id: "a.b.c".into(),
            state: State::Missing,
            tests: Vec::new(),
            platforms: BTreeMap::new(),
        }];
        let e = feature_sets(&cat, &one, &BTreeMap::new(), |id| id).unwrap_err();
        assert!(e.starts_with("0 items but 1 states"), "{e}");
        assert_eq!(
            feature_sets(&cat, &[], &BTreeMap::new(), |id| id),
            Ok(Sets::new())
        );
    }
}
