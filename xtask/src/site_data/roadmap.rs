// SPDX-License-Identifier: GPL-3.0-only

//! `roadmap.json`: the versions of Raul and of the Engine with their work and their features,
//! and for each track how many features no issue names yet.

use std::collections::{BTreeMap, BTreeSet};

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::issue::{self, Issue, Standing, one_line};
use super::version::{self, PRODUCTS, Version};

/// The name of the form of the document.
const SCHEMA: &str = "site-roadmap.v1";
/// The form of the progress that this reads.
const PROGRESS: &str = "tally-progress.v1";
/// The stage of a feature that nobody has built.
const NOT_BUILT: &str = "not_built";

/// What the roadmap needs of `progress.json`.
#[derive(Debug, Deserialize)]
pub struct Progress {
    schema: String,
    tracks: Vec<Track>,
}

#[derive(Debug, Deserialize)]
struct Track {
    id: String,
    title: String,
    capabilities: Vec<Capability>,
}

#[derive(Debug, Deserialize)]
struct Capability {
    feature_sets: Vec<FeatureSet>,
}

#[derive(Debug, Deserialize)]
struct FeatureSet {
    catalogue: String,
    features: Vec<Feature>,
}

#[derive(Debug, Deserialize)]
struct Feature {
    id: String,
    title: String,
    stage: String,
}

/// Reads `progress.json`.
pub fn read_progress(text: &str) -> Result<Progress> {
    let progress: Progress =
        serde_json::from_str(text).context("the progress is not what `tally site` writes")?;
    if progress.schema != PROGRESS {
        bail!(
            "the progress has the form `{}`, and this reads `{PROGRESS}`",
            progress.schema
        );
    }
    Ok(progress)
}

/// The document.
#[derive(Debug, Serialize)]
pub struct Roadmap {
    schema: &'static str,
    /// The address of the repository.
    repository: String,
    products: Vec<Product>,
    tracks: Vec<Rest>,
}

#[derive(Debug, Serialize)]
struct Product {
    id: &'static str,
    title: &'static str,
    /// In the order of their numbers.
    versions: Vec<Planned>,
}

/// A version of a product. It has no day: the roadmap promises none.
#[derive(Debug, Serialize)]
struct Planned {
    version: String,
    /// What the milestone says.
    #[serde(skip_serializing_if = "Option::is_none")]
    summary: Option<String>,
    /// Whether the milestone is closed.
    finished: bool,
    issues: Vec<Work>,
    features: Vec<Promise>,
}

#[derive(Debug, Serialize)]
struct Work {
    number: u64,
    title: String,
    done: bool,
}

/// A feature that an issue of the version names.
#[derive(Debug, Clone, Serialize, PartialEq, Eq, PartialOrd, Ord)]
struct Promise {
    title: String,
    stage: String,
}

/// The features of a track that are not built and stand in no version.
#[derive(Debug, Serialize, PartialEq, Eq)]
struct Rest {
    id: String,
    title: String,
    /// No issue names them.
    not_planned: usize,
    /// An open issue names them, and it has no version.
    without_version: usize,
}

impl Roadmap {
    /// How many versions the document holds.
    pub fn versions(&self) -> usize {
        self.products.iter().map(|one| one.versions.len()).sum()
    }
}

/// The features of the catalogues, found by the ids that people write.
struct Index<'a> {
    /// The id with its catalogue in front, which names one feature.
    full: BTreeMap<String, &'a Feature>,
    /// The id alone, with the full ids that end in it.
    short: BTreeMap<&'a str, Vec<String>>,
}

impl<'a> Index<'a> {
    fn new(progress: &'a Progress) -> Self {
        let mut index = Self {
            full: BTreeMap::new(),
            short: BTreeMap::new(),
        };
        for track in &progress.tracks {
            for (full, feature) in features(track) {
                let same = index.short.entry(&feature.id).or_default();
                same.push(full.clone());
                index.full.insert(full, feature);
            }
        }
        index
    }

    /// The full id that a line names. Without the catalogue it has to name one feature only.
    fn find(&self, line: &str) -> Option<String> {
        if self.full.contains_key(line) {
            return Some(line.to_owned());
        }
        match self.short.get(line).map(Vec::as_slice) {
            Some([one]) => Some(one.clone()),
            _ => None,
        }
    }
}

/// The features of a track with their full ids.
fn features(track: &Track) -> impl Iterator<Item = (String, &Feature)> {
    let sets = track.capabilities.iter().flat_map(|one| &one.feature_sets);
    sets.flat_map(|set| {
        let full = |feature: &Feature| format!("{}.{}", set.catalogue, feature.id);
        set.features.iter().map(move |one| (full(one), one))
    })
}

/// Builds the document from what GitHub lists. The second part says what somebody should look at.
pub fn build(
    repo: &str,
    progress: &Progress,
    milestones: &[Value],
    issues: &[Value],
) -> (Roadmap, Vec<String>) {
    let index = Index::new(progress);
    let mut notes = Vec::new();
    let mut versions = versions(milestones, &mut notes);
    let (mut planned, mut named) = (BTreeSet::new(), BTreeSet::new());
    for issue in issues.iter().filter_map(issue::read) {
        notes.extend(wrong_label(&issue));
        if issue.standing == Standing::Dropped {
            continue;
        }
        let mut found = BTreeSet::new();
        for line in &issue.features {
            match index.find(line) {
                Some(full) => drop(found.insert(full)),
                None => notes.push(format!(
                    "issue #{} names `{line}`, which is no feature of one catalogue",
                    issue.number
                )),
            }
        }
        if let Some(version) = issue.version {
            let promises = found.iter().map(|full| Promise {
                title: index.full[full].title.clone(),
                stage: index.full[full].stage.clone(),
            });
            let entry = versions.entry(version.clone()).or_insert_with(|| Planned {
                version: version.text(),
                summary: None,
                finished: false,
                issues: Vec::new(),
                features: Vec::new(),
            });
            entry.features.extend(promises);
            entry.issues.push(Work {
                number: issue.number,
                title: issue.title,
                done: issue.standing == Standing::Done,
            });
            planned.append(&mut found);
        } else if issue.standing == Standing::Open {
            named.append(&mut found);
        }
    }
    let roadmap = Roadmap {
        schema: SCHEMA,
        repository: format!("https://github.com/{repo}"),
        products: products(versions),
        tracks: progress
            .tracks
            .iter()
            .map(|track| rest(track, &planned, &named))
            .collect(),
    };
    (roadmap, notes)
}

/// The versions that the milestones name, without their issues.
fn versions(milestones: &[Value], notes: &mut Vec<String>) -> BTreeMap<Version, Planned> {
    let mut versions = BTreeMap::new();
    for milestone in milestones {
        let title = milestone["title"].as_str().unwrap_or_default();
        let Some(version) = version::of_milestone(title) else {
            notes.push(format!(
                "the milestone {} is no version, such as `Raul 0.1`, so the roadmap leaves it out",
                milestone["number"]
            ));
            continue;
        };
        let summary = one_line(milestone["description"].as_str().unwrap_or_default());
        let planned = Planned {
            version: version.text(),
            summary: (!summary.is_empty()).then_some(summary),
            finished: milestone["state"] == "closed",
            issues: Vec::new(),
            features: Vec::new(),
        };
        let label = version.label();
        if versions.insert(version, planned).is_some() {
            notes.push(format!(
                "two milestones are the version of `{label}`, and the roadmap shows what the second one says"
            ));
        }
    }
    versions
}

/// A `release:` label that does not follow the milestone, which is what counts.
fn wrong_label(issue: &Issue) -> Option<String> {
    let wanted: Vec<String> = issue.version.iter().map(Version::label).collect();
    (issue.labels != wanted).then(|| {
        format!(
            "the `release:` labels of issue #{} do not follow its milestone",
            issue.number
        )
    })
}

/// Every product with its versions; the issues and the features of a version once and in order.
fn products(versions: BTreeMap<Version, Planned>) -> Vec<Product> {
    let mut products: Vec<Product> = PRODUCTS
        .iter()
        .map(|(id, title, _)| Product {
            id,
            title,
            versions: Vec::new(),
        })
        .collect();
    for (version, mut planned) in versions {
        planned.issues.sort_by_key(|work| (work.done, work.number));
        planned.features.sort();
        planned.features.dedup();
        for product in &mut products {
            if product.id == version.product {
                product.versions.push(planned);
                break;
            }
        }
    }
    products
}

/// What of a track stands in no version.
fn rest(track: &Track, planned: &BTreeSet<String>, named: &BTreeSet<String>) -> Rest {
    let open = features(track)
        .filter(|(full, feature)| feature.stage == NOT_BUILT && !planned.contains(full));
    let (without_version, not_planned): (Vec<_>, Vec<_>) =
        open.partition(|(full, _)| named.contains(full));
    Rest {
        id: track.id.clone(),
        title: track.title.clone(),
        not_planned: not_planned.len(),
        without_version: without_version.len(),
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    /// Two tracks: Raul with three features of two catalogues, and Foundations with one.
    fn progress() -> Progress {
        let set = |catalogue: &str, features: &[(&str, &str, &str)]| {
            let features: Vec<Value> = features
                .iter()
                .map(|(id, title, stage)| json!({"id": id, "title": title, "stage": stage}))
                .collect();
            json!({"id": "x", "catalogue": catalogue, "features": features})
        };
        let raul = [
            set(
                "app",
                &[
                    ("play.start", "Start the game", "not_built"),
                    ("play.stop", "Stop the game", "tested"),
                    ("both.list", "List the mods", "not_built"),
                ],
            ),
            set("sorter", &[("both.list", "List the rules", "not_built")]),
        ];
        let text = json!({
            "schema": PROGRESS, "date": "2026-12-25",
            "tracks": [
                {"id": "raul", "title": "Raul", "capabilities": [{"feature_sets": raul}]},
                {"id": "foundations", "title": "Foundations", "capabilities": [{"feature_sets": [
                    set("data", &[("mesh.read", "Read a mesh", "not_built")])
                ]}]}
            ]
        });
        read_progress(&text.to_string()).unwrap()
    }

    fn milestone(title: &str, state: &str) -> Value {
        json!({"number": 3, "title": title, "state": state, "description": "", "due_on": "2027-01-01T00:00:00Z"})
    }

    fn issue(number: u64, milestone: Option<&str>, features: &str) -> Value {
        let labels: Vec<Value> = milestone
            .and_then(version::of_milestone)
            .map(|version| json!({"name": version.label()}))
            .into_iter()
            .collect();
        json!({
            "number": number, "title": format!("Work {number}"), "state": "open", "labels": labels,
            "milestone": milestone.map(|title| json!({"title": title})),
            "body": format!("### Features\n\n{features}\n"),
        })
    }

    fn document(milestones: &[Value], issues: &[Value]) -> (Value, Vec<String>) {
        let (roadmap, notes) = build("o/r", &progress(), milestones, issues);
        (serde_json::to_value(&roadmap).unwrap(), notes)
    }

    #[test]
    fn without_milestones_and_issues_every_feature_is_not_planned_yet() {
        let (document, notes) = document(&[], &[]);
        assert_eq!(
            document,
            json!({
                "schema": "site-roadmap.v1",
                "repository": "https://github.com/o/r",
                "products": [
                    {"id": "raul", "title": "Raul", "versions": []},
                    {"id": "engine", "title": "Engine", "versions": []}
                ],
                "tracks": [
                    {"id": "raul", "title": "Raul", "not_planned": 3, "without_version": 0},
                    {"id": "foundations", "title": "Foundations", "not_planned": 1, "without_version": 0}
                ]
            })
        );
        assert_eq!(notes, Vec::<String>::new());
    }

    #[test]
    fn a_version_has_its_issues_and_the_features_they_name() {
        let mut done = issue(9, Some("Raul 0.1"), "app.play.stop\napp.play.start");
        done["state"] = json!("closed");
        let issues = [
            done,
            issue(12, Some("Raul 0.1"), "play.start\nmesh.read"),
            issue(10, Some("Raul 0.1"), "_No response_"),
            issue(11, None, "sorter.both.list"),
        ];
        let mut first = milestone("Raul 0.1", "open");
        first["description"] = json!("The core\nmod manager.");
        let (document, notes) = document(&[first], &issues);
        assert_eq!(
            document["products"][0]["versions"],
            json!([{
                "version": "0.1",
                "summary": "The core mod manager.",
                "finished": false,
                "issues": [
                    {"number": 10, "title": "Work 10", "done": false},
                    {"number": 12, "title": "Work 12", "done": false},
                    {"number": 9, "title": "Work 9", "done": true}
                ],
                "features": [
                    {"title": "Read a mesh", "stage": "not_built"},
                    {"title": "Start the game", "stage": "not_built"},
                    {"title": "Stop the game", "stage": "tested"}
                ]
            }])
        );
        assert_eq!(
            document["tracks"],
            json!([
                {"id": "raul", "title": "Raul", "not_planned": 1, "without_version": 1},
                {"id": "foundations", "title": "Foundations", "not_planned": 0, "without_version": 0}
            ])
        );
        assert_eq!(notes, Vec::<String>::new());
    }

    #[test]
    fn versions_are_in_order_and_no_day_is_written() {
        let milestones = ["Raul 0.10", "Raul 0.2", "Engine 0.1"].map(|it| milestone(it, "open"));
        let mut milestones = milestones.to_vec();
        milestones.push(milestone("Raul 0.1", "closed"));
        let (document, _) = document(&milestones, &[]);
        let versions = |product: usize| -> Vec<(String, bool)> {
            let versions = document["products"][product]["versions"]
                .as_array()
                .unwrap();
            versions
                .iter()
                .map(|it| {
                    (
                        it["version"].as_str().unwrap().to_owned(),
                        it["finished"] == true,
                    )
                })
                .collect()
        };
        let expected = [("0.1", true), ("0.2", false), ("0.10", false)];
        assert_eq!(
            versions(0),
            expected.map(|(text, closed)| (text.to_owned(), closed))
        );
        assert_eq!(versions(1), [("0.1".to_owned(), false)]);
        assert!(!document.to_string().contains("2027"), "{document}");
    }

    #[test]
    fn an_issue_that_was_dropped_plans_nothing() {
        let mut dropped = issue(5, Some("Raul 0.1"), "app.play.start");
        dropped["state"] = json!("closed");
        dropped["state_reason"] = json!("not_planned");
        let (document, _) = document(&[milestone("Raul 0.1", "open")], &[dropped]);
        assert_eq!(document["products"][0]["versions"][0]["issues"], json!([]));
        assert_eq!(document["tracks"][0]["not_planned"], 3);
    }

    #[test]
    fn an_issue_that_is_done_plans_nothing_without_a_version() {
        let mut done = issue(5, None, "app.play.start");
        done["state"] = json!("closed");
        let (document, _) = document(&[], &[done]);
        assert_eq!(document["tracks"][0]["without_version"], 0);
        assert_eq!(document["tracks"][0]["not_planned"], 3);
    }

    #[test]
    fn two_milestones_of_one_version_are_named() {
        let milestones = ["Raul 0.1", "raul 0.1"].map(|it| milestone(it, "open"));
        let (document, notes) = document(&milestones, &[]);
        assert_eq!(
            document["products"][0]["versions"]
                .as_array()
                .unwrap()
                .len(),
            1
        );
        assert_eq!(
            notes,
            [
                "two milestones are the version of `release:raul-0.1`, and the roadmap shows what the second one says"
            ]
        );
    }

    #[test]
    fn what_somebody_should_look_at_is_named_and_leaves_the_document_whole() {
        let mut label = issue(8, Some("Raul 0.1"), "");
        label["labels"] = json!([]);
        let (document, notes) = document(
            &[milestone("Christmas", "open")],
            &[issue(6, None, "app.play.gone\nboth.list"), label],
        );
        assert_eq!(
            notes,
            [
                "the milestone 3 is no version, such as `Raul 0.1`, so the roadmap leaves it out",
                "issue #6 names `app.play.gone`, which is no feature of one catalogue",
                "issue #6 names `both.list`, which is no feature of one catalogue",
                "the `release:` labels of issue #8 do not follow its milestone",
            ]
        );
        assert_eq!(document["products"][0]["versions"][0]["version"], "0.1");
    }

    #[test]
    fn another_form_of_the_progress_is_refused() {
        for text in ["", "{}", r#"{"schema": "tally-progress.v2", "tracks": []}"#] {
            assert!(read_progress(text).is_err(), "{text}");
        }
    }
}
