// SPDX-License-Identifier: GPL-3.0-only

//! The plan of a job that changes something, and the token that ties applying it to exactly that plan.
//!
//! A job that changes anything on the machine has two phases. The first, `plan`, reads and decides, and lists what
//! it would change; it changes nothing. The second, `apply`, takes that plan and does it. The command line runs both
//! one after the other, and with `--dry-run` runs the first only and prints it. A tool server offers the first only,
//! so an assistant can show a person what would happen and never make it happen.

use nvbase_digest::Sha256;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// What a job would change, and the token that says this is the plan that was made.
///
/// The token is the digest of the job, the request, the lines and the job's own data, so a plan that was edited, or
/// is shown to another job, is refused by `apply` before anything is done. It guards against a mistake, not against
/// someone who can write a whole plan: whoever can run `apply` can run the job.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Plan {
    /// The name of the job the plan is for.
    pub job: String,
    /// The request the plan was made for, as the job reads it.
    pub request: Value,
    /// What the job would change, one line each, for a person. No line means nothing to change.
    pub changes: Vec<String>,
    /// What the job needs to apply the plan: its own typed state of the plan, as JSON.
    pub data: Value,
    /// The digest that ties the four above together.
    pub token: String,
}

impl Plan {
    /// A plan with its token.
    #[must_use]
    pub fn new(job: &str, request: Value, changes: Vec<String>, data: Value) -> Self {
        let token = token_of(job, &request, &changes, &data);
        Self {
            job: job.to_owned(),
            request,
            changes,
            data,
            token,
        }
    }

    /// Whether the token is the one of the plan's contents.
    #[must_use]
    pub fn is_intact(&self) -> bool {
        self.token == token_of(&self.job, &self.request, &self.changes, &self.data)
    }

    /// The plan as text for a person: one line for each change, or a line that says there is nothing to change.
    #[must_use]
    pub fn text(&self) -> String {
        if self.changes.is_empty() {
            return "nothing to change".to_owned();
        }
        let mut lines = vec![format!("{} would change:", self.job.replace('_', " "))];
        lines.extend(self.changes.iter().map(|change| format!("  {change}")));
        lines.join("\n")
    }
}

fn token_of(job: &str, request: &Value, changes: &[String], data: &Value) -> String {
    let bytes = serde_json::to_vec(&(job, request, changes, data)).unwrap_or_default();
    Sha256::of(&bytes).to_hex()
}

/// What the first phase of a job of request `R` returns: the lines for a person, and the typed state to apply.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Planned<P> {
    /// What the job would change, one line each.
    pub changes: Vec<String>,
    /// What `apply` needs.
    pub data: P,
}

/// The JSON Schema of [`Plan`], the output schema of the plan tool of every changing job.
#[must_use]
pub fn plan_schema() -> Value {
    serde_json::to_value(schemars::schema_for!(Plan)).unwrap_or(Value::Null)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn plan() -> Plan {
        Plan::new(
            "files_move",
            json!({"to": "b"}),
            vec!["move a to b".to_owned()],
            json!({"from": "a"}),
        )
    }

    #[test]
    fn a_new_plan_is_intact_and_has_a_hex_token() {
        let plan = plan();
        assert!(plan.is_intact());
        assert_eq!(plan.token.len(), 64);
        assert!(plan.token.chars().all(|c| c.is_ascii_hexdigit()));
    }

    #[test]
    fn a_change_to_any_part_breaks_the_token() {
        let mut other = plan();
        other.job = "files_copy".to_owned();
        assert!(!other.is_intact());
        let mut other = plan();
        other.request = json!({"to": "c"});
        assert!(!other.is_intact());
        let mut other = plan();
        other.changes.push("also delete b".to_owned());
        assert!(!other.is_intact());
        let mut other = plan();
        other.data = json!({"from": "z"});
        assert!(!other.is_intact());
        let mut other = plan();
        other.token = "0".repeat(64);
        assert!(!other.is_intact());
    }

    #[test]
    fn the_token_does_not_depend_on_the_order_keys_were_written_in() {
        let a = Plan::new("j", json!({"a": 1, "b": 2}), vec![], json!({}));
        let b = Plan::new(
            "j",
            serde_json::from_str(r#"{"b":2,"a":1}"#).unwrap(),
            vec![],
            json!({}),
        );
        assert_eq!(a.token, b.token);
    }

    #[test]
    fn the_text_lists_each_change_or_says_there_is_none() {
        assert_eq!(plan().text(), "files move would change:\n  move a to b");
        let none = Plan::new("files_move", json!({}), vec![], json!(null));
        assert_eq!(none.text(), "nothing to change");
    }

    #[test]
    fn a_plan_round_trips_through_json_and_has_a_schema_of_an_object() {
        let text = serde_json::to_string(&plan()).unwrap();
        let back: Plan = serde_json::from_str(&text).unwrap();
        assert_eq!(back, plan());
        assert!(back.is_intact());
        let schema = plan_schema();
        assert_eq!(schema["type"], "object");
        for field in ["job", "request", "changes", "data", "token"] {
            assert!(schema["properties"].get(field).is_some(), "{field}");
        }
    }
}
