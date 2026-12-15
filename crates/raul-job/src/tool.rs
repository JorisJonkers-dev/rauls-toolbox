// SPDX-License-Identifier: GPL-3.0-only

//! What a tool server needs of a spec, without naming any server library.

use serde_json::{Map, Value};

use crate::face::Face;
use crate::spec::JobSpec;

/// A job as a tool: what a client lists.
#[derive(Debug, Clone, PartialEq)]
pub struct ToolDescription {
    /// The tool's name.
    pub name: String,
    /// A title for a person: the summary.
    pub title: String,
    /// What the tool does: the summary and the help.
    pub description: String,
    /// The JSON Schema of the arguments: an object with only the parameters the tool server may pass.
    pub input_schema: Map<String, Value>,
    /// The JSON Schema of the result.
    pub output_schema: Map<String, Value>,
    /// Whether the tool changes nothing.
    pub read_only: bool,
}

fn object_of(value: &Value) -> Map<String, Value> {
    value.as_object().cloned().unwrap_or_default()
}

/// The tool description of a job. The input schema is the request's schema without the parameters that the tool
/// server may not pass, closed against other names.
#[must_use]
pub fn tool_description(spec: &JobSpec) -> ToolDescription {
    let mut input = object_of(&spec.request_schema);
    let visible = |name: &str| {
        spec.param(name)
            .is_some_and(|param| param.faces.contains(Face::Mcp))
    };
    if let Some(Value::Object(properties)) = input.get_mut("properties") {
        properties.retain(|name, _| visible(name));
    }
    if let Some(Value::Array(required)) = input.get_mut("required") {
        required.retain(|name| name.as_str().is_some_and(visible));
    }
    input.insert("type".to_owned(), Value::String("object".to_owned()));
    input
        .entry("properties".to_owned())
        .or_insert_with(|| Value::Object(Map::new()));
    input.insert("additionalProperties".to_owned(), Value::Bool(false));
    ToolDescription {
        name: spec.name.clone(),
        title: spec.summary.clone(),
        description: format!("{}\n\n{}", spec.summary, spec.help),
        input_schema: input,
        output_schema: object_of(&spec.outcome_schema),
        read_only: !spec.changes,
    }
}

/// The tool that offers only the first phase of a job that changes something: the same arguments, and a [`crate::Plan`]
/// for a result. It reads and plans, so it is read only; it is the one way a tool server reaches such a job.
#[must_use]
pub fn plan_tool_description(spec: &JobSpec) -> ToolDescription {
    let mut tool = tool_description(spec);
    tool.name = crate::registry::plan_tool_name(&spec.name);
    tool.title = format!("Plan: {}", spec.summary);
    tool.description = format!(
        "Plans this and changes nothing: lists what would be changed. {}\n\n{}",
        spec.summary, spec.help
    );
    tool.output_schema = object_of(&crate::plan::plan_schema());
    tool.read_only = true;
    tool
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::spec::fixtures::demo_spec;

    #[test]
    fn the_tool_has_the_name_the_words_and_the_output_schema_of_the_spec() {
        let spec = demo_spec();
        let tool = tool_description(&spec);
        assert_eq!(tool.name, "demo_run");
        assert_eq!(tool.title, "Run the demo.");
        assert_eq!(tool.description, "Run the demo.\n\nRuns the demo job.");
        assert!(tool.read_only);
        assert_eq!(tool.output_schema["type"], "object");
        assert!(tool.output_schema["properties"].get("found").is_some());
    }

    #[test]
    fn parameters_the_tool_server_may_not_pass_are_not_in_the_input_schema() {
        let tool = tool_description(&demo_spec());
        let properties = tool.input_schema["properties"].as_object().unwrap();
        assert!(!properties.contains_key("folder"));
        assert!(properties.contains_key("name"));
        assert_eq!(properties.len(), 7);
        assert_eq!(tool.input_schema["additionalProperties"], json!(false));
        assert_eq!(tool.input_schema["type"], "object");
    }

    #[test]
    fn required_names_that_are_hidden_are_dropped_and_visible_ones_kept() {
        #[derive(schemars::JsonSchema)]
        #[allow(dead_code)]
        struct Needs {
            /// A word.
            word: String,
            /// A hidden word.
            secret: String,
        }
        let spec = crate::JobSpec::of::<Needs, crate::spec::fixtures::Out>(&["a"], "S.", "H.", "p")
            .param_faces("secret", crate::Faces::only(Face::Cli))
            .faces(crate::Faces::only(Face::Cli))
            .finish()
            .unwrap();
        let tool = tool_description(&spec);
        assert_eq!(tool.input_schema["required"], json!(["word"]));
    }

    #[test]
    fn a_job_that_changes_something_is_not_read_only() {
        let spec = crate::JobSpec::of::<crate::spec::fixtures::Demo, crate::spec::fixtures::Out>(
            &["a"],
            "S.",
            "H.",
            "p",
        )
        .changes(true)
        .finish()
        .unwrap();
        assert!(!tool_description(&spec).read_only);
    }

    #[test]
    fn a_request_with_no_parameters_has_an_empty_properties_object() {
        #[derive(schemars::JsonSchema)]
        struct Nothing {}
        let spec =
            crate::JobSpec::of::<Nothing, crate::spec::fixtures::Out>(&["a"], "S.", "H.", "p")
                .finish()
                .unwrap();
        let tool = tool_description(&spec);
        assert_eq!(tool.input_schema["properties"], json!({}));
    }

    #[test]
    fn the_plan_tool_has_the_arguments_of_the_job_a_plan_for_a_result_and_is_read_only() {
        let spec = crate::JobSpec::of::<crate::spec::fixtures::Demo, crate::spec::fixtures::Out>(
            &["files", "move"],
            "Move a file.",
            "Moves it.",
            "p",
        )
        .changes(true)
        .finish()
        .unwrap();
        let job = tool_description(&spec);
        let plan = plan_tool_description(&spec);
        assert_eq!(plan.name, "files_move_plan");
        assert_eq!(plan.title, "Plan: Move a file.");
        assert!(
            plan.description
                .starts_with("Plans this and changes nothing")
        );
        assert!(plan.description.ends_with("Move a file.\n\nMoves it."));
        assert_eq!(plan.input_schema, job.input_schema);
        assert!(plan.output_schema["properties"].get("token").is_some());
        assert!(plan.read_only);
        assert!(!job.read_only, "the job itself changes things");
    }
}
