// SPDX-License-Identifier: GPL-3.0-only

//! The workflow rule of ADR 0041: code from a pull request never runs on a machine of the
//! owner. A workflow that a pull request can start names no self-hosted runner, and no
//! workflow uses `pull_request_target`.
//!
//! The check reads lines, not YAML: it would sooner refuse a harmless file than miss one.

/// Whether a path is a workflow file.
pub fn is_workflow(path: &str) -> bool {
    path.starts_with(".github/workflows/") && crate::specs::has_extension(path, &["yml", "yaml"])
}

/// A line without its comment.
fn code(line: &str) -> &str {
    let line = match line.find(" #") {
        Some(at) => &line[..at],
        None => line,
    };
    if line.trim_start().starts_with('#') {
        ""
    } else {
        line.trim()
    }
}

/// Whether a line names a trigger, as a key, a list item, or in an inline `on:` value.
fn names_trigger(line: &str, trigger: &str) -> bool {
    let item = line.trim_start_matches("- ").trim_matches(['"', '\'']);
    let key = item
        .strip_suffix(':')
        .unwrap_or(item)
        .trim_matches(['"', '\'']);
    if key == trigger {
        return true;
    }
    let inline = line
        .strip_prefix("on:")
        .or_else(|| line.strip_prefix("\"on\":"))
        .or_else(|| line.strip_prefix("'on':"));
    inline.is_some_and(|value| {
        value
            .split(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
            .any(|word| word == trigger)
    })
}

/// Checks one workflow file and returns its problems.
pub fn check(path: &str, text: &str) -> Vec<String> {
    let mut problems = Vec::new();
    let lines: Vec<(usize, &str)> = text
        .lines()
        .enumerate()
        .map(|(index, line)| (index + 1, code(line)))
        .filter(|(_, line)| !line.is_empty())
        .collect();
    let mut from_pull_request = false;
    for (number, line) in &lines {
        if names_trigger(line, "pull_request_target") {
            problems.push(format!(
                "{path}:{number}: no workflow uses `pull_request_target` (ADR 0041)"
            ));
            from_pull_request = true;
        } else if names_trigger(line, "pull_request") {
            from_pull_request = true;
        }
    }
    if from_pull_request {
        for (number, line) in &lines {
            if line.contains("self-hosted") {
                problems.push(format!(
                    "{path}:{number}: a workflow that a pull request starts names a self-hosted \
                     runner. Code from a pull request never runs on a machine of the owner \
                     (ADR 0041); move the job to a workflow that runs on `schedule` or \
                     `workflow_dispatch`"
                ));
            }
        }
    }
    problems
}

#[cfg(test)]
mod tests {
    use super::*;

    const PATH: &str = ".github/workflows/a.yml";

    fn workflow(on: &str, runs_on: &str) -> String {
        format!("name: A\n{on}\njobs:\n  a:\n    runs-on: {runs_on}\n    steps: []\n")
    }

    #[test]
    fn a_pull_request_never_reaches_a_self_hosted_runner() {
        let hosted = "ubuntu-latest";
        let own = "[self-hosted, game-data]";
        for on in [
            "on:\n  pull_request:",
            "on:\n  pull_request:\n    branches: [main]",
            "on: pull_request",
            "on: [push, pull_request]",
            "on:\n  - push\n  - pull_request",
            "\"on\":\n  \"pull_request\":",
        ] {
            assert_eq!(
                check(PATH, &workflow(on, hosted)),
                Vec::<String>::new(),
                "{on}"
            );
            assert_eq!(check(PATH, &workflow(on, own)).len(), 1, "{on}");
        }
        // A matrix can hide the label in another line; any mention is refused.
        let matrix = "on: pull_request\njobs:\n  a:\n    strategy:\n      matrix:\n        \
                      runner: [self-hosted]\n    runs-on: ${{ matrix.runner }}\n";
        assert_eq!(check(PATH, matrix).len(), 1);
    }

    #[test]
    fn other_triggers_may_use_a_self_hosted_runner() {
        let own = "[self-hosted, gpu-metal]";
        for on in [
            "on:\n  schedule:\n    - cron: \"1 2 * * *\"",
            "on: workflow_dispatch",
            "on: [push]",
        ] {
            assert_eq!(
                check(PATH, &workflow(on, own)),
                Vec::<String>::new(),
                "{on}"
            );
        }
        // A condition that mentions the event is not a trigger.
        let condition = format!(
            "{}    if: github.event_name != 'pull_request'\n",
            workflow("on: workflow_dispatch", own)
        );
        assert_eq!(check(PATH, &condition), Vec::<String>::new());
    }

    #[test]
    fn pull_request_target_is_refused_and_comments_do_not_count() {
        let target = workflow("on:\n  pull_request_target:", "ubuntu-latest");
        assert_eq!(check(PATH, &target).len(), 1);
        let commented = workflow(
            "on:\n  pull_request:\n# runs-on: [self-hosted]",
            "ubuntu-latest # not self-hosted",
        );
        assert_eq!(check(PATH, &commented), Vec::<String>::new());
    }

    #[test]
    fn only_workflow_files_are_workflows() {
        assert!(is_workflow(".github/workflows/pr.yml"));
        assert!(!is_workflow(".github/actions/setup/action.yml"));
        assert!(!is_workflow("docs/ci.md"));
    }
}
