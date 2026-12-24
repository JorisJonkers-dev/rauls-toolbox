// SPDX-License-Identifier: GPL-3.0-only

//! Which files of the game were missing or refused, for the check and the run log.

use std::collections::BTreeMap;

use bevy::app::AppExit;
use bevy::ecs::message::MessageReader;
use bevy::ecs::resource::Resource;
use bevy::ecs::system::ResMut;

use crate::source::{AssetError, AssetProblem};

/// How many files get a line of their own in the run log. A mod that lost its folder would fill the
/// log otherwise. After that the log says how many there are, once for every so many more.
pub const LOG_LIMIT: usize = 100;

/// The files that were asked for and could not be used, each once.
#[derive(Resource, Debug, Default)]
pub struct AssetReport {
    problems: BTreeMap<String, AssetProblem>,
    /// How many the run log knows of.
    logged: usize,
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
        self.problems.values()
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
        if self.problems.contains_key(&problem.path) {
            return;
        }
        let files = self.problems.len() + 1;
        match say(files) {
            Say::Line => {
                log(&problem);
                self.logged = files;
            }
            Say::Count => self.count(files),
            Say::Nothing => {}
        }
        self.problems.insert(problem.path.clone(), problem);
    }

    fn count(&mut self, files: usize) {
        tracing::warn!(files, "more files of the game are missing or refused");
        self.logged = files;
    }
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

/// Says the last count when the engine ends, so that the log has the whole number.
pub(crate) fn count_the_rest(mut exits: MessageReader<AppExit>, mut report: ResMut<AssetReport>) {
    let files = report.problems.len();
    if exits.read().next().is_some() && files > report.logged {
        report.count(files);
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
