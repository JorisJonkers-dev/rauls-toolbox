// SPDX-License-Identifier: GPL-3.0-only

//! One issue as the roadmap needs it: its version, how it stands, and the features it names.

use serde_json::Value;

use super::version::{self, Version};

/// How an issue stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Standing {
    /// Somebody still has to do it.
    Open,
    /// It is done.
    Done,
    /// It was closed without doing it, so it is part of no plan.
    Dropped,
}

/// An issue of the repository.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Issue {
    /// Its number.
    pub number: u64,
    /// Its title, on one line.
    pub title: String,
    /// How it stands.
    pub standing: Standing,
    /// The version of its milestone.
    pub version: Option<Version>,
    /// Its `release:` labels.
    pub labels: Vec<String>,
    /// The lines of its Features field, not checked against any catalogue.
    pub features: Vec<String>,
}

/// Reads an entry of the list of issues; `None` for a pull request, which GitHub lists as well.
pub fn read(entry: &Value) -> Option<Issue> {
    if entry.get("pull_request").is_some_and(|it| !it.is_null()) {
        return None;
    }
    let closed = entry["state"] == "closed";
    let dropped = ["not_planned", "duplicate"]
        .iter()
        .any(|reason| entry["state_reason"] == *reason);
    Some(Issue {
        number: entry["number"].as_u64()?,
        title: one_line(entry["title"].as_str().unwrap_or_default()),
        standing: match (closed, dropped) {
            (false, _) => Standing::Open,
            (true, false) => Standing::Done,
            (true, true) => Standing::Dropped,
        },
        version: entry["milestone"]["title"]
            .as_str()
            .and_then(version::of_milestone),
        labels: entry["labels"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|label| label["name"].as_str())
            .filter(|name| name.starts_with("release:"))
            .map(str::to_owned)
            .collect(),
        features: features(entry["body"].as_str().unwrap_or_default()),
    })
}

/// A text of a stranger on one line, without the characters that turn or hide what follows them.
pub fn one_line(text: &str) -> String {
    let hidden = |c: char| matches!(c, '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2060}'..='\u{2069}' | '\u{feff}');
    let shown: String = text
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .filter(|c| !hidden(*c))
        .collect();
    shown.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The ids under the heading `### Features`, which the Task form writes: one on each line, in a
/// code block or not. What cannot be an id is left out, such as the `_No response_` of an empty
/// field.
fn features(body: &str) -> Vec<String> {
    let id = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || "._-".contains(c);
    let mut found: Vec<String> = body
        .lines()
        .map(str::trim)
        .skip_while(|line| *line != "### Features")
        .skip(1)
        .take_while(|line| !line.starts_with('#'))
        .map(|line| line.trim_start_matches(['-', '*', ' ']).trim_matches('`'))
        .filter(|line| line.contains('.') && line.chars().all(id))
        .map(str::to_owned)
        .collect();
    found.sort();
    found.dedup();
    found
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn an_issue_has_a_standing_a_version_and_its_release_labels() {
        let read = |state: &str, reason: Value| {
            read(&json!({
                "number": 4, "title": " A\ttitle ", "state": state, "state_reason": reason,
                "milestone": {"title": "Engine 0.2"}, "body": null,
                "labels": [{"name": "release:engine-0.2"}, {"name": "claimed"}]
            }))
            .unwrap()
        };
        let open = read("open", Value::Null);
        assert_eq!((open.number, open.title.as_str()), (4, "A title"));
        assert_eq!(open.version.unwrap().text(), "0.2");
        assert_eq!(open.labels, ["release:engine-0.2"]);
        assert_eq!(open.standing, Standing::Open);
        // An issue that was opened again keeps a reason.
        assert_eq!(read("open", json!("reopened")).standing, Standing::Open);
        assert_eq!(read("closed", json!("completed")).standing, Standing::Done);
        assert_eq!(read("closed", Value::Null).standing, Standing::Done);
        for reason in ["not_planned", "duplicate"] {
            assert_eq!(read("closed", json!(reason)).standing, Standing::Dropped);
        }
    }

    #[test]
    fn a_pull_request_is_no_issue() {
        assert_eq!(read(&json!({"number": 1, "pull_request": {}})), None);
        assert!(read(&json!({"number": 1, "pull_request": null})).is_some());
    }

    #[test]
    fn the_features_are_read_as_the_form_writes_them_and_as_people_do() {
        let form = "### Goal\r\n\r\nx.y\r\n\r\n### Features\r\n\r\n```text\r\nraul.mods.install.zip\r\n\
                    raul.play.launch.start\r\n```\r\n\r\n### Lane\r\n\r\na.b\r\n";
        assert_eq!(
            features(form),
            ["raul.mods.install.zip", "raul.play.launch.start"]
        );
        let hand = "### Features\n- `b.c`\n* a.b\na.b\n";
        assert_eq!(features(hand), ["a.b", "b.c"]);
    }

    #[test]
    fn what_cannot_be_an_id_is_left_out() {
        for body in [
            "",
            "### Goal\na.b",
            "### Features\n\n_No response_\n",
            "### Features\n\n### Lane\na.b",
            "### Features\nNone yet.\n::error::a.b\n<b>a.b</b>\nword\n",
        ] {
            assert_eq!(features(body), Vec::<String>::new(), "{body}");
        }
    }

    #[test]
    fn a_title_is_one_line_that_nothing_turns_around() {
        assert_eq!(one_line("a\n\u{202e}b\u{200b}\u{7}c "), "a b c");
        assert_eq!(one_line("<b>é & ü</b>"), "<b>é & ü</b>");
    }
}
