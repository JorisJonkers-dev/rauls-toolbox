// SPDX-License-Identifier: GPL-3.0-only

//! Which files of the game were missing or refused, for the check and the run log.

use std::collections::{BTreeMap, HashSet};

use bevy::app::AppExit;
use bevy::ecs::message::MessageReader;
use bevy::ecs::resource::Resource;
use bevy::ecs::system::ResMut;
use nvdata_nif::model::{LeftOut, Why};

use crate::source::{AssetError, AssetProblem, SourceName};

/// How many files get a line of their own in the run log. A mod that lost its folder would fill the
/// log otherwise. After that the log says how many there are, once for every so many more.
pub const LOG_LIMIT: usize = 100;

/// The files that were asked for and could not be used, and those that are used and do not fit in every
/// way. Each list has a file once. It also counts what the models have that is not shown.
#[derive(Resource, Debug, Default)]
pub struct AssetReport {
    problems: Files<AssetProblem>,
    notes: Files<AssetNote>,
    gaps: BTreeMap<String, GapCount>,
    /// The models that are in the counts.
    counted: HashSet<String>,
}

/// How often the models of a game have something that is not shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct GapCount {
    /// In so many files.
    pub files: usize,
    /// In so many parts of all of them, or so many times where it is no matter of a part.
    pub times: usize,
}

/// What one file has that is not shown, each kind once with how many times.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Gaps {
    kinds: BTreeMap<String, usize>,
    /// The triangles that are not there because a corner of theirs is broken.
    broken: usize,
}

/// How many kinds are told apart, in one file and in the report. The names of types come from the files,
/// and a mod could make up any number of them.
const MAX_KINDS: usize = 256;

/// The name for the kinds beyond that.
const OTHERS: &str = "others";

/// The name under which a kind counts: its own, or that of the others when there are too many.
fn counted_as<'a, T>(all: &BTreeMap<String, T>, name: &'a str) -> &'a str {
    if all.contains_key(name) || all.len() < MAX_KINDS {
        name
    } else {
        OTHERS
    }
}

impl Gaps {
    /// Counts one more.
    pub(crate) fn add(&mut self, name: &str) {
        let name = counted_as(&self.kinds, name).to_owned();
        *self.kinds.entry(name).or_default() += 1;
    }

    /// Counts what the reader of models left out, but for what nobody misses and what is not for the eye.
    pub(crate) fn left_out(&mut self, left_out: &[LeftOut]) {
        for one in left_out {
            let why = match one.why {
                Why::Unknown => "not known",
                Why::Skin => "a skin that is not known",
                Why::Movement => "it does not move",
                Why::Property => "not known how it looks",
                Why::Damaged => "damaged",
                Why::Broken(triangles) => {
                    self.broken += usize::try_from(triangles).unwrap_or(usize::MAX);
                    "triangles with a broken corner"
                }
                _ => continue,
            };
            self.add(&format!("{}: {why}", one.kind));
        }
    }

    /// Each kind with how many times the file has it.
    pub fn iter(&self) -> impl Iterator<Item = (&str, usize)> {
        let kinds = self.kinds.iter();
        kinds.map(|(name, times)| (name.as_str(), *times))
    }

    /// What is said of a file that is shown without some of its triangles.
    pub(crate) fn note(&self) -> Option<String> {
        let broken = self.broken;
        (broken > 0).then(|| {
            format!("shown without {broken} of its triangles: a corner of each is no number")
        })
    }
}

/// A file of the game that is used, although something in it does not fit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssetNote {
    /// The path of the file, in the one spelling of `nvdata-vfs` when it is a path.
    pub path: String,
    /// Who provides it.
    pub from: Option<SourceName>,
    /// What does not fit.
    pub text: String,
}

/// Files by their paths.
#[derive(Debug)]
struct Files<T> {
    all: BTreeMap<String, T>,
    /// How many the run log knows of.
    logged: usize,
}

impl<T> Default for Files<T> {
    fn default() -> Self {
        Self {
            all: BTreeMap::new(),
            logged: 0,
        }
    }
}

impl<T> Files<T> {
    /// Adds a file, unless it is known, and tells the run log: a line for the file, or how many there
    /// are.
    fn add(&mut self, path: String, file: T, line: fn(&T), count: fn(usize)) {
        if self.all.contains_key(&path) {
            return;
        }
        let files = self.all.len() + 1;
        match say(files) {
            Say::Line => {
                line(&file);
                self.logged = files;
            }
            Say::Count => {
                count(files);
                self.logged = files;
            }
            Say::Nothing => {}
        }
        self.all.insert(path, file);
    }

    /// Tells the run log how many there are, unless it knows.
    fn count_the_rest(&mut self, count: fn(usize)) {
        let files = self.all.len();
        if files > self.logged {
            count(files);
            self.logged = files;
        }
    }
}

/// What the run log gets for one more file.
#[derive(Debug, PartialEq, Eq)]
enum Say {
    Line,
    Count,
    Nothing,
}

const fn say(files: usize) -> Say {
    if files <= LOG_LIMIT {
        Say::Line
    } else if files.is_multiple_of(LOG_LIMIT) {
        Say::Count
    } else {
        Say::Nothing
    }
}

impl AssetReport {
    /// Every file with what is wrong with it, by its path.
    pub fn problems(&self) -> impl Iterator<Item = &AssetProblem> {
        self.problems.all.values()
    }

    /// The files that are used although something in them does not fit, by their paths: a model or an
    /// animation with bones that its skeleton does not have, or a model that is shown without some of its
    /// triangles. They are neither missing nor refused.
    pub fn notes(&self) -> impl Iterator<Item = &AssetNote> {
        self.notes.all.values()
    }

    /// What the models have that is not shown yet, each kind once: a [feature](crate::Feature) that the
    /// backend does not draw, or a part of a file that is not known. A model counts once, however often it
    /// is loaded.
    pub fn gaps(&self) -> impl Iterator<Item = (&str, GapCount)> {
        self.gaps
            .iter()
            .map(|(name, count)| (name.as_str(), *count))
    }

    /// Adds what a file has that is not shown, unless the file is known. The run log gets a line for each
    /// kind that is new, up to the limit.
    pub(crate) fn count(&mut self, path: &str, gaps: &Gaps) {
        if gaps.kinds.is_empty() || !self.counted.insert(path.to_owned()) {
            return;
        }
        let mut others = false;
        for (name, times) in gaps.iter() {
            let name = counted_as(&self.gaps, name);
            let count = self.gaps.entry(name.to_owned()).or_default();
            count.times += times;
            // However many of its kinds are among the others, it is one file.
            if name == OTHERS && std::mem::replace(&mut others, true) {
                continue;
            }
            count.files += 1;
            let new = count.files == 1;
            if new && self.gaps.len() <= LOG_LIMIT {
                tracing::warn!(
                    what = name,
                    path,
                    "models have something that is not shown yet"
                );
            }
        }
    }

    /// The files that no mod has.
    pub fn missing(&self) -> impl Iterator<Item = &AssetProblem> {
        self.problems()
            .filter(|problem| problem.reason == AssetError::Missing)
    }

    /// The files that a mod has and that cannot be used.
    pub fn refused(&self) -> impl Iterator<Item = &AssetProblem> {
        self.problems()
            .filter(|problem| problem.reason != AssetError::Missing)
    }

    /// Adds a file, unless it is known, and tells the run log.
    pub(crate) fn add(&mut self, problem: AssetProblem) {
        let path = problem.path.clone();
        self.problems.add(path, problem, log, count);
    }

    /// Adds a file that is used all the same, unless it is known, and tells the run log.
    pub(crate) fn note(&mut self, note: AssetNote) {
        let path = note.path.clone();
        self.notes.add(path, note, log_note, count_notes);
    }
}

fn count(files: usize) {
    tracing::warn!(files, "more files of the game are missing or refused");
}

fn count_notes(files: usize) {
    tracing::warn!(files, "more files of the game do not fit in every way");
}

fn log_note(note: &AssetNote) {
    let AssetNote { path, from, text } = note;
    let from = from.as_ref();
    tracing::warn!(
        path,
        "mod" = from.map(|from| from.mod_name.as_str()),
        archive = from.and_then(|from| from.archive.as_deref()),
        reason = %text,
        "a file of the game is used and does not fit in every way"
    );
}

fn log(problem: &AssetProblem) {
    let AssetProblem { path, from, reason } = problem;
    let from = from.as_ref();
    tracing::warn!(
        path,
        "mod" = from.map(|from| from.mod_name.as_str()),
        archive = from.and_then(|from| from.archive.as_deref()),
        reason = %reason,
        "a file of the game cannot be used"
    );
}

/// Says the last counts when the engine ends, so that the log has the whole numbers.
pub(crate) fn count_the_rest(mut exits: MessageReader<AppExit>, mut report: ResMut<AssetReport>) {
    if exits.read().next().is_some() {
        report.problems.count_the_rest(count);
        report.notes.count_the_rest(count_notes);
    }
}

#[cfg(test)]
mod tests {
    use std::fmt::{Debug, Write as _};
    use std::sync::{Arc, Mutex};

    use bevy::app::{App, Last};
    use bevy::ecs::schedule::SingleThreadedExecutor;
    use tracing::field::{Field, Visit};
    use tracing::{Event, Metadata, Subscriber, span};

    use super::*;
    use crate::GameFilesPlugin;
    use crate::source::SourceName;

    fn problem(path: &str) -> AssetProblem {
        AssetProblem {
            path: path.to_owned(),
            from: None,
            reason: AssetError::Missing,
        }
    }

    /// Collects every event as one line of its fields.
    #[derive(Clone, Default)]
    struct Lines(Arc<Mutex<Vec<String>>>);

    impl Visit for Lines {
        fn record_debug(&mut self, field: &Field, value: &dyn Debug) {
            let mut lines = self.0.lock().unwrap();
            let line = lines.last_mut().unwrap();
            write!(line, "{field}={value:?};").unwrap();
        }
    }

    impl Subscriber for Lines {
        fn enabled(&self, _: &Metadata<'_>) -> bool {
            true
        }
        fn new_span(&self, _: &span::Attributes<'_>) -> span::Id {
            span::Id::from_u64(1)
        }
        fn record(&self, _: &span::Id, _: &span::Record<'_>) {}
        fn record_follows_from(&self, _: &span::Id, _: &span::Id) {}
        fn event(&self, event: &Event<'_>) {
            self.0.lock().unwrap().push(String::new());
            event.record(&mut self.clone());
        }
        fn enter(&self, _: &span::Id) {}
        fn exit(&self, _: &span::Id) {}
    }

    fn logged(work: impl FnOnce()) -> Vec<String> {
        let lines = Lines::default();
        tracing::subscriber::with_default(lines.clone(), work);
        lines.0.lock().unwrap().clone()
    }

    #[test]
    fn a_refused_file_is_logged_with_its_mod_archive_and_reason() {
        let lines = logged(|| {
            AssetReport::default().add(AssetProblem {
                from: Some(SourceName {
                    mod_name: "Better Roads".to_owned(),
                    archive: Some("Roads.bsa".to_owned()),
                }),
                reason: AssetError::Format("input too short".to_owned()),
                ..problem("textures/up.dds")
            });
        });
        let [line] = &lines[..] else {
            panic!("{lines:?}")
        };
        for part in [
            "message=a file of the game cannot be used;",
            "path=\"textures/up.dds\";",
            "mod=\"Better Roads\";",
            "archive=\"Roads.bsa\";",
            "reason=input too short;",
        ] {
            assert!(line.contains(part), "{part} in {line}");
        }
    }

    #[test]
    fn the_log_gets_a_line_for_each_file_up_to_the_limit_and_then_a_count() {
        let mut app = App::new();
        // On this thread, where the lines are collected.
        app.add_plugins(GameFilesPlugin)
            .edit_schedule(Last, |last| {
                last.set_executor(SingleThreadedExecutor::new());
            });
        let lines = logged(|| {
            let mut report = app.world_mut().resource_mut::<AssetReport>();
            for number in 0..LOG_LIMIT * 2 + 7 {
                report.add(problem(&format!("{number}.dds")));
            }
            app.update();
            app.world_mut().write_message(AppExit::Success);
            app.update();
        });
        let (files, counts) = lines.split_at(LOG_LIMIT);
        assert!(files.iter().all(|line| line.contains("path=")));
        assert_eq!(counts.len(), 2, "{counts:?}");
        assert!(counts[0].contains("files=200;") && counts[1].contains("files=207;"));
        let report = app.world().resource::<AssetReport>();
        assert_eq!(report.missing().count(), LOG_LIMIT * 2 + 7);
    }

    #[test]
    fn a_file_that_does_not_fit_is_a_note_with_a_line_and_no_problem() {
        let note = |number| AssetNote {
            path: format!("meshes/{number}.nif"),
            from: None,
            text: "made up".to_owned(),
        };
        let mut report = AssetReport::default();
        let lines = logged(|| {
            for number in 0..LOG_LIMIT * 2 {
                report.note(note(number));
                report.note(note(number));
            }
        });
        assert_eq!(lines.len(), LOG_LIMIT + 1);
        for part in [
            "message=a file of the game is used and does not fit in every way;",
            "path=\"meshes/0.nif\";",
            "reason=made up;",
        ] {
            assert!(lines[0].contains(part), "{part} in {}", lines[0]);
        }
        assert!(lines[LOG_LIMIT].contains("files=200;"));
        assert_eq!(report.notes().count(), LOG_LIMIT * 2);
        assert_eq!(report.problems().count(), 0);
    }

    #[test]
    fn what_is_not_shown_is_counted_once_for_each_kind_and_each_file() {
        let mut gaps = Gaps::default();
        gaps.add("a stencil");
        gaps.add("a stencil");
        let left_out = [
            ("MadeUpProperty", Why::Property),
            ("NiFlipController", Why::Movement),
            // Another reader has it, and nobody misses it.
            ("bhkCollisionObject", Why::Physics),
            ("NiNode", Why::Hidden),
            ("NiTriShapeData", Why::Broken(2)),
            ("NiTriShapeData", Why::Broken(5)),
        ];
        assert_eq!(gaps.note(), None);
        gaps.left_out(&left_out.map(|(kind, why)| LeftOut {
            block: 0,
            kind: kind.to_owned(),
            why,
        }));
        let mut report = AssetReport::default();
        let lines = logged(|| {
            report.count("a.nif", &gaps);
            report.count("a.nif", &gaps);
            report.count("b.nif", &gaps);
            report.count("c.nif", &Gaps::default());
        });
        let count = |files, times| GapCount { files, times };
        let counted: Vec<_> = report.gaps().collect();
        let expected = [
            ("MadeUpProperty: not known how it looks", count(2, 2)),
            ("NiFlipController: it does not move", count(2, 2)),
            (
                "NiTriShapeData: triangles with a broken corner",
                count(2, 4),
            ),
            ("a stencil", count(2, 4)),
        ];
        assert_eq!(counted, expected);
        assert_eq!(lines.len(), 4, "{lines:?}");
        assert!(lines[3].contains("what=\"a stencil\";") && lines[3].contains("a.nif"));
        assert!(gaps.note().unwrap().contains("without 7 of its triangles"));
    }

    #[test]
    fn names_that_a_mod_makes_up_do_not_fill_the_report() {
        let mut report = AssetReport::default();
        for file in 0..3 {
            let mut gaps = Gaps::default();
            for number in 0..MAX_KINDS {
                gaps.add(&format!("{file} {number}"));
            }
            logged(|| report.count(&file.to_string(), &gaps));
        }
        assert_eq!(report.gaps().count(), MAX_KINDS + 1);
        let others = report.gaps().find(|(name, _)| *name == OTHERS).unwrap();
        let (files, times) = (2, 2 * MAX_KINDS);
        assert_eq!(others.1, GapCount { files, times });
    }

    #[test]
    fn a_file_is_reported_once_and_missing_is_not_refused() {
        let mut report = AssetReport::default();
        report.add(problem("a.dds"));
        report.add(problem("a.dds"));
        report.add(AssetProblem {
            reason: AssetError::TooLarge,
            ..problem("b.dds")
        });
        let paths = |problems: Vec<&AssetProblem>| -> Vec<String> {
            problems
                .iter()
                .map(|problem| problem.path.clone())
                .collect()
        };
        assert_eq!(paths(report.missing().collect()), ["a.dds"]);
        assert_eq!(paths(report.refused().collect()), ["b.dds"]);
        assert_eq!(report.problems().count(), 2);
    }
}
