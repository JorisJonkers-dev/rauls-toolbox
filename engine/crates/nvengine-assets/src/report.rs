// SPDX-License-Identifier: GPL-3.0-only

//! Which files of the game were missing or refused, for the check and the run log.

use std::collections::BTreeMap;

use bevy::app::AppExit;
use bevy::ecs::message::MessageReader;
use bevy::ecs::resource::Resource;
use bevy::ecs::system::ResMut;

use crate::source::{AssetError, AssetProblem, SourceName};

/// How many files get a line of their own in the run log. A mod that lost its folder would fill the
/// log otherwise. After that the log says how many there are, once for every so many more.
pub const LOG_LIMIT: usize = 100;

/// The files that were asked for and could not be used, and those that are used and do not fit in every
/// way. Each list has a file once.
#[derive(Resource, Debug, Default)]
pub struct AssetReport {
    problems: Files<AssetProblem>,
    notes: Files<AssetNote>,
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
    /// animation with bones that its skeleton does not have. They are neither missing nor refused.
    pub fn notes(&self) -> impl Iterator<Item = &AssetNote> {
        self.notes.all.values()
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
