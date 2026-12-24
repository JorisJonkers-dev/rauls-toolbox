// SPDX-License-Identifier: GPL-3.0-only

//! What one file of this crate brings to the registry.
//!
//! Every family of commands has a file with a function `family`, and [`crate::registry`] has one line for it. A step
//! that adds the commands of a family edits that file only. The families of the plan are all here already; one that has
//! no command yet has its group and its summary, because another family may put a command in that group first:
//! `mods install` is of the packages and `mods` is of the mods.

use std::sync::Arc;

use raul_job::Job;

/// The jobs of a family and the summaries of its groups of commands.
#[derive(Default)]
pub(crate) struct Family {
    /// The jobs.
    pub jobs: Vec<Arc<dyn Job>>,
    /// The groups, as `(path, summary)`.
    pub groups: Vec<(Vec<String>, String)>,
}

impl Family {
    /// A family with nothing in it.
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds the summary of the group at `path`. A group that no job is in is not shown anywhere. A path that is also a
    /// job, such as `sort`, needs none: the job has a summary.
    #[must_use]
    pub fn group(mut self, path: &[&str], summary: &str) -> Self {
        let path = path.iter().map(|word| (*word).to_owned()).collect();
        self.groups.push((path, summary.to_owned()));
        self
    }

    /// Adds a job.
    #[must_use]
    pub fn job(mut self, job: Arc<dyn Job>) -> Self {
        self.jobs.push(job);
        self
    }
}
