// SPDX-License-Identifier: GPL-3.0-only

//! The job that a failure names as the one to do first, checked and in the words of a person.

use nvbase_jobs::{Failure, First};
use serde_json::Value;

use crate::args::request_from_json;
use crate::face::Face;
use crate::registry::Registry;
use crate::shell::{Shell, command_line};
use crate::spec::JobSpec;

/// A job to do first that a face can offer: the job is one of the registry that the face shows, and it takes the request
/// from that face.
#[derive(Debug, Clone, PartialEq)]
pub struct FirstStep<'a> {
    /// The job.
    pub spec: &'a JobSpec,
    /// The request, checked with [`request_from_json`] as every request is.
    pub request: Value,
}

impl Registry {
    /// What `failure` says to do first, for `face`. None when it says nothing, and when the face cannot offer it: then
    /// the failure stands without it, because a wrong offer is worse than none.
    #[must_use]
    pub fn first(&self, failure: &Failure, face: Face) -> Option<FirstStep<'_>> {
        let First { job, request } = failure.first.as_ref()?;
        let spec = self.by_name(job)?.spec();
        if !spec.faces.contains(face) {
            return None;
        }
        let request = serde_json::to_value(request).ok()?;
        let request = request_from_json(spec, face, &request).ok()?;
        Some(FirstStep { spec, request })
    }
}

impl FirstStep<'_> {
    /// The command that does it, as one line to paste into `shell`. None when a value cannot be written for that shell.
    #[must_use]
    pub fn line(&self, shell: Shell) -> Option<String> {
        command_line(self.spec, &self.request, shell).ok().flatten()
    }

    /// What to do, for the end of a message to a person: the line on a line of its own, so that it is taken over whole.
    /// Without a line for `shell`, the command and what to tell it.
    #[must_use]
    pub fn text(&self, shell: Shell) -> String {
        if let Some(line) = self.line(shell) {
            return format!("do this first:\n  {line}");
        }
        let values = self.request.as_object().into_iter().flatten();
        let told: Vec<String> = values
            .filter(|(_, value)| !value.is_null())
            .map(|(name, value)| match value {
                Value::String(text) => format!("{name}: {text}"),
                other => format!("{name}: {other}"),
            })
            .collect();
        format!(
            "do this first: raul {} ({})",
            self.spec.command(),
            told.join(", ")
        )
    }
}

#[cfg(test)]
pub(crate) mod fixtures {
    use std::sync::{Arc, Mutex};

    use crate::job::fixtures::{changing_job, demo_job};
    use crate::registry::Registry;

    /// A registry with a job that reads and one that moves a file.
    pub fn registry() -> Registry {
        let disk = Arc::new(Mutex::new(vec!["old".to_owned()]));
        Registry::new(
            vec![Arc::new(demo_job()), Arc::new(changing_job(&disk))],
            [("demo", "Demo."), ("files", "Files.")]
                .map(|(group, summary)| (vec![group.to_owned()], summary.to_owned()))
                .into(),
        )
        .unwrap()
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::fixtures::registry;
    use super::*;

    fn refused(job: &str, request: Value) -> Failure {
        Failure::refused("no").with_first(job, request)
    }

    #[test]
    fn a_job_that_the_face_shows_with_a_request_that_fits_is_offered() {
        let registry = registry();
        let failure = refused("files_move", json!({"from": "old", "to": "a new one"}));
        for face in Face::ALL {
            let first = registry.first(&failure, face).unwrap();
            assert_eq!(first.spec.name, "files_move");
            assert_eq!(first.request["to"], "a new one");
        }
        let first = registry.first(&failure, Face::Cli).unwrap();
        assert_eq!(
            first.line(Shell::Posix).as_deref(),
            Some("raul files move --from old --to 'a new one'")
        );
        assert_eq!(
            first.text(Shell::Posix),
            "do this first:\n  raul files move --from old --to 'a new one'"
        );
    }

    #[test]
    fn a_failure_that_names_nothing_or_what_does_not_fit_is_offered_without_it() {
        let registry = registry();
        assert_eq!(registry.first(&Failure::refused("no"), Face::Cli), None);
        for (job, request) in [
            ("files_copy", json!({})),
            ("files_move", json!({"where": "x"})),
            ("files_move", json!(["old"])),
        ] {
            assert_eq!(
                registry.first(&refused(job, request), Face::Cli),
                None,
                "{job}"
            );
        }
        // The folder is for the command line only.
        let folder = refused("demo_run", json!({"folder": "/f"}));
        assert!(registry.first(&folder, Face::Cli).is_some());
        assert_eq!(registry.first(&folder, Face::Window), None);
    }

    #[test]
    fn a_value_that_the_shell_cannot_take_is_told_and_not_put_into_a_line() {
        let registry = registry();
        let failure = refused("files_move", json!({"from": "$HOME", "to": null}));
        let first = registry.first(&failure, Face::Cli).unwrap();
        assert_eq!(first.line(Shell::Windows), None);
        assert_eq!(
            first.text(Shell::Windows),
            "do this first: raul files move (from: $HOME)"
        );
    }
}
