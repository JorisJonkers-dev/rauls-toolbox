// SPDX-License-Identifier: GPL-3.0-only

//! The pure layer of the tool server: a spec as a tool, a tool call as a request, an outcome as a result.

use std::sync::Arc;

use nvbase_jobs::{Failure, FailureKind, Outcome};
use raul_job::{
    Done, Face, Job, Phase, Registry, Shell, ToolSet, plan_tool_description, request_from_json,
    tool_description,
};
use rmcp::ErrorData;
use rmcp::model::{CallToolResult, ContentBlock, JsonObject, Tool, ToolAnnotations};
use serde_json::Value;

/// Whether the tool server lists the job itself: the face is shown, the tool set is the server's, and the job changes
/// nothing or is of the lab. The player's tool set reads and plans only.
fn listed(job: &dyn Job, tool_set: ToolSet) -> bool {
    let spec = job.spec();
    let may_change = tool_set == ToolSet::Lab;
    spec.faces.contains(Face::Mcp) && spec.tool_set == tool_set && (may_change || !spec.changes)
}

/// Whether the tool server lists the plan of the job: the face is shown, the tool set is the server's, and the job
/// changes things and has a plan. In the player's set the plan is the only part of such a job that a tool reaches.
fn planned(job: &dyn Job, tool_set: ToolSet) -> bool {
    let spec = job.spec();
    spec.faces.contains(Face::Mcp) && spec.tool_set == tool_set && spec.changes && job.plans()
}

/// The tools of `tool_set`, in the order of the registry: each job that changes nothing, and for each job that
/// changes things and has a plan, a tool that only plans (`<name>_plan`). The lab's set also has the jobs that change
/// things; their hints say so, and a client can ask before it calls one.
#[must_use]
pub fn tools(registry: &Registry, tool_set: ToolSet) -> Vec<Tool> {
    registry
        .jobs()
        .iter()
        .flat_map(|job| {
            let direct = listed(job.as_ref(), tool_set).then(|| tool_description(job.spec()));
            let plan = planned(job.as_ref(), tool_set).then(|| plan_tool_description(job.spec()));
            direct.into_iter().chain(plan)
        })
        .map(|description| {
            let mut tool = Tool::new(
                description.name,
                description.description,
                Arc::new(description.input_schema),
            );
            tool.output_schema = Some(Arc::new(description.output_schema));
            tool.title = Some(description.title.clone());
            tool.annotations = Some(
                ToolAnnotations::with_title(description.title)
                    .read_only(description.read_only)
                    .destructive(!description.read_only)
                    .idempotent(description.read_only)
                    .open_world(false),
            );
            tool
        })
        .collect()
}

/// The job and the request that a call of the tool `name` with `arguments` means, and how far to take the job: a
/// tool of a job that changes nothing runs it, the `<name>_plan` tool of a job that changes things only plans it.
///
/// # Errors
///
/// An invalid-params error when there is no such tool in the set, when the job changes something on the machine and
/// the set is the player's (it is refused, never run: only its plan is a tool), or when the arguments name a parameter the tool server may
/// not pass, leave out a required one or are not an object.
pub fn prepare(
    registry: &Registry,
    tool_set: ToolSet,
    name: &str,
    arguments: Option<JsonObject>,
) -> Result<(Arc<dyn Job>, Value, Phase), ErrorData> {
    let shown = |job: &&Arc<dyn Job>| {
        job.spec().faces.contains(Face::Mcp) && job.spec().tool_set == tool_set
    };
    let direct = registry.by_name(name).filter(shown);
    let planning = name
        .strip_suffix("_plan")
        .and_then(|base| registry.by_name(base))
        .filter(shown)
        .filter(|job| planned(job.as_ref(), tool_set));
    let (job, phase) = match (direct, planning) {
        (Some(job), _) if listed(job.as_ref(), tool_set) => (job, Phase::Run),
        (Some(job), _) => {
            let hint = if planned(job.as_ref(), tool_set) {
                format!("; `{name}_plan` lists what it would change")
            } else {
                String::new()
            };
            return Err(ErrorData::invalid_params(
                format!(
                    "`{name}` changes things on the machine, which this tool server does not do{hint}"
                ),
                None,
            ));
        }
        (None, Some(job)) => (job, Phase::Plan),
        (None, None) => {
            return Err(ErrorData::invalid_params(
                format!("there is no tool `{name}`"),
                None,
            ));
        }
    };
    let request = request_from_json(
        job.spec(),
        Face::Mcp,
        &Value::Object(arguments.unwrap_or_default()),
    )
    .map_err(|error| ErrorData::invalid_params(error.to_string(), None))?;
    Ok((Arc::clone(job), request, phase))
}

/// The text of a failure, with the job that comes first. Only a tool of this server is told to the caller as something
/// to call. What this server does not start is told as the command that the person at the machine can run.
fn failure_text(registry: &Registry, tool_set: ToolSet, failure: &Failure) -> String {
    let tool = registry.first(failure, Face::Mcp).filter(|first| {
        let job = registry.by_name(&first.spec.name);
        job.is_some_and(|job| listed(job.as_ref(), tool_set))
    });
    if let Some(first) = tool {
        return format!(
            "{failure}\ncall `{}` with {} first",
            first.spec.name, first.request
        );
    }
    let Some(first) = registry.first(failure, Face::Cli) else {
        return failure.to_string();
    };
    // A value that a tool may not pass, such as a path, is not told to its caller either: only that it is needed.
    let mut told = first.clone();
    let mut hidden = Vec::new();
    for (name, value) in told.request.as_object_mut().into_iter().flatten() {
        let param = first.spec.param(name);
        if !value.is_null() && param.is_none_or(|param| !param.faces.contains(Face::Mcp)) {
            *value = Value::Null;
            hidden.push(format!("`{name}`"));
        }
    }
    let what = if hidden.is_empty() {
        first.text(Shell::here())
    } else {
        let own = hidden.join(", ");
        let line = told.line(Shell::here());
        let line = line.unwrap_or_else(|| format!("raul {}", first.spec.command()));
        format!("do this first, with their own {own}: {line}")
    };
    format!(
        "{failure}\nthis server does not do what comes first; ask the person at the machine to {what}"
    )
}

/// The result of a call to a tool of `tool_set` in `registry`, from the outcome of the job.
///
/// A completed job is a result with the outcome as structured content and its text as content, also when the job
/// found a problem. A failure the caller can read is a tool error with the text, and with the job that comes first when
/// the failure names one. A request that did not fit is a protocol error. A cancelled job is a tool error.
///
/// # Errors
///
/// An invalid-params error when the job says the request was invalid.
pub fn result_of(
    registry: &Registry,
    tool_set: ToolSet,
    outcome: Outcome<Done, Failure>,
) -> Result<CallToolResult, ErrorData> {
    match outcome {
        Outcome::Completed(done) => {
            let mut result = CallToolResult::success(vec![ContentBlock::text(done.text)]);
            result.structured_content = Some(done.value);
            Ok(result)
        }
        Outcome::Cancelled => Ok(CallToolResult::error(vec![ContentBlock::text(
            "the job was cancelled",
        )])),
        Outcome::Failed(failure) if failure.kind == FailureKind::Invalid => {
            Err(ErrorData::invalid_params(failure.summary, None))
        }
        Outcome::Failed(failure) => Ok(CallToolResult::error(vec![ContentBlock::text(
            failure_text(registry, tool_set, &failure),
        )])),
    }
}

#[cfg(test)]
mod tests {
    use raul_job::{Entry, Faces, JobSpec, Verdict};
    use rmcp::model::ErrorCode;
    use serde::{Deserialize, Serialize};
    use serde_json::json;

    use super::*;

    #[derive(Debug, Default, Deserialize, schemars::JsonSchema)]
    #[serde(default, deny_unknown_fields)]
    struct Req {
        /// A word.
        word: String,
        /// Only the command line may pass this.
        folder: String,
    }

    #[derive(Debug, Serialize, schemars::JsonSchema)]
    struct Out {
        /// A count.
        n: u32,
    }

    fn entry(path: &[&str], changes: bool, set: ToolSet, faces: Faces) -> Arc<dyn Job> {
        let mut draft = JobSpec::of::<Req, Out>(path, "Does a thing.", "Long help.", "page");
        if changes {
            draft = draft.changes(true).no_plan("Under test.");
        }
        let spec = draft
            .param_faces("folder", Faces::only(Face::Cli))
            .tool_set(set)
            .faces(faces)
            .finish()
            .unwrap();
        Arc::new(Entry::new(
            spec,
            |_request: Req, _progress, _cancel| Outcome::<Out, Failure>::Completed(Out { n: 1 }),
            |out| format!("n={}", out.n),
            |_| Verdict::Clean,
        ))
    }

    fn registry() -> Registry {
        Registry::new(
            vec![
                entry(&["read"], false, ToolSet::Player, Faces::ALL),
                entry(&["write"], true, ToolSet::Player, Faces::ALL),
                entry(
                    &["cli-only"],
                    false,
                    ToolSet::Player,
                    Faces::only(Face::Cli),
                ),
                entry(&["lab-read"], false, ToolSet::Lab, Faces::ALL),
            ],
            vec![],
        )
        .unwrap()
    }

    #[test]
    fn the_player_set_lists_only_read_only_jobs_that_show_the_mcp_face() {
        let tools = tools(&registry(), ToolSet::Player);
        let names: Vec<&str> = tools.iter().map(|tool| tool.name.as_ref()).collect();
        assert_eq!(names, ["read"]);
        let lab = super::tools(&registry(), ToolSet::Lab);
        assert_eq!(lab.len(), 1);
        assert_eq!(lab[0].name, "lab_read");
    }

    #[test]
    fn a_tool_carries_the_description_the_schemas_and_the_hints_of_its_spec() {
        let tools = tools(&registry(), ToolSet::Player);
        let tool = &tools[0];
        assert_eq!(tool.title.as_deref(), Some("Does a thing."));
        assert_eq!(
            tool.description.as_deref(),
            Some("Does a thing.\n\nLong help.")
        );
        let properties = tool.input_schema["properties"].as_object().unwrap();
        assert!(properties.contains_key("word") && !properties.contains_key("folder"));
        assert!(
            tool.output_schema.as_ref().unwrap()["properties"]
                .get("n")
                .is_some()
        );
        let hints = tool.annotations.as_ref().unwrap();
        assert_eq!(hints.read_only_hint, Some(true));
        assert_eq!(hints.destructive_hint, Some(false));
        assert_eq!(hints.idempotent_hint, Some(true));
        assert_eq!(hints.open_world_hint, Some(false));
    }

    #[test]
    fn a_call_becomes_the_job_and_its_request() {
        let arguments = json!({"word": "w"}).as_object().cloned();
        let (job, request, phase) =
            prepare(&registry(), ToolSet::Player, "read", arguments).unwrap();
        assert_eq!(job.spec().name, "read");
        assert_eq!(request, json!({"word": "w"}));
        assert_eq!(phase, Phase::Run);
        let (_, request, _) = prepare(&registry(), ToolSet::Player, "read", None).unwrap();
        assert_eq!(request, json!({}));
    }

    #[test]
    fn an_unknown_tool_and_a_tool_of_another_set_or_face_are_invalid_params() {
        for (set, name) in [
            (ToolSet::Player, "nope"),
            (ToolSet::Player, "lab_read"),
            (ToolSet::Player, "cli_only"),
            (ToolSet::Lab, "read"),
        ] {
            let error = prepare(&registry(), set, name, None).err().unwrap();
            assert_eq!(error.code, ErrorCode::INVALID_PARAMS, "{name}");
            assert!(
                error.message.contains(&format!("no tool `{name}`")),
                "{}",
                error.message
            );
        }
    }

    #[test]
    fn a_job_that_changes_something_is_refused_and_not_run() {
        let error = prepare(&registry(), ToolSet::Player, "write", None)
            .err()
            .unwrap();
        assert_eq!(error.code, ErrorCode::INVALID_PARAMS);
        assert!(
            error.message.contains("changes things on the machine"),
            "{}",
            error.message
        );
    }

    #[test]
    fn arguments_the_server_may_not_pass_are_refused_without_the_value() {
        let arguments = json!({"folder": "/made/up/path"}).as_object().cloned();
        let error = prepare(&registry(), ToolSet::Player, "read", arguments)
            .err()
            .unwrap();
        assert_eq!(error.code, ErrorCode::INVALID_PARAMS);
        assert!(error.message.contains("`folder`"), "{}", error.message);
        assert!(!error.message.contains("made/up"), "{}", error.message);
        let arguments = json!({"other": 1}).as_object().cloned();
        assert!(prepare(&registry(), ToolSet::Player, "read", arguments).is_err());
    }

    #[test]
    fn a_completed_outcome_is_text_and_structured_content_and_not_an_error() {
        let done = Done {
            value: json!({"n": 1}),
            text: "n=1".to_owned(),
            verdict: Verdict::Problem,
        };
        let result = result_of(&registry(), ToolSet::Player, Outcome::Completed(done)).unwrap();
        assert_eq!(result.is_error, Some(false));
        assert_eq!(result.structured_content, Some(json!({"n": 1})));
        assert_eq!(result.content.len(), 1);
        assert_eq!(
            result.content[0].as_text().map(|text| text.text.as_str()),
            Some("n=1")
        );
    }

    #[test]
    fn a_failure_is_a_tool_error_with_its_text_and_an_invalid_request_is_a_protocol_error() {
        let result = result_of(
            &registry(),
            ToolSet::Player,
            Outcome::Failed(Failure::refused("no folder")),
        )
        .unwrap();
        assert_eq!(result.is_error, Some(true));
        assert_eq!(
            result.content[0].as_text().map(|text| text.text.as_str()),
            Some("refused: no folder")
        );
        let error = result_of(
            &registry(),
            ToolSet::Player,
            Outcome::Failed(Failure::invalid("does not fit")),
        )
        .unwrap_err();
        assert_eq!(error.code, ErrorCode::INVALID_PARAMS);
        assert_eq!(error.message, "does not fit");
        let result = result_of(&registry(), ToolSet::Player, Outcome::Cancelled).unwrap();
        assert_eq!(result.is_error, Some(true));
        assert_eq!(
            result.content[0].as_text().map(|text| text.text.as_str()),
            Some("the job was cancelled")
        );
    }

    #[test]
    fn a_first_job_that_is_a_tool_is_to_call_and_any_other_is_for_the_person() {
        let said = |set: ToolSet, job: &str, request: Value| {
            let failure = Failure::refused("no").with_first(job, request);
            let result = result_of(&registry(), set, Outcome::Failed(failure)).unwrap();
            assert_eq!(result.is_error, Some(true));
            result.content[0].as_text().unwrap().text.clone()
        };
        let word = || json!({"word": "w"});
        assert_eq!(
            said(ToolSet::Player, "read", word()),
            "refused: no\ncall `read` with {\"word\":\"w\"} first"
        );
        for (set, job, line) in [
            (ToolSet::Player, "write", "raul write --word w"),
            (ToolSet::Player, "cli_only", "raul cli-only --word w"),
            (ToolSet::Player, "lab_read", "raul lab-read --word w"),
            (ToolSet::Lab, "read", "raul read --word w"),
        ] {
            let text = said(set, job, word());
            assert!(!text.contains("call `"), "{text}");
            assert!(
                text.ends_with(&format!(
                    "ask the person at the machine to do this first:\n  {line}"
                )),
                "{text}"
            );
        }
        // Nothing to offer: the failure stands alone.
        assert_eq!(said(ToolSet::Player, "gone", word()), "refused: no");
        // A path that a tool may not pass is not in the text.
        let text = said(ToolSet::Player, "read", json!({"folder": "/made/up"}));
        assert!(
            text.ends_with("do this first, with their own `folder`: raul read"),
            "{text}"
        );
        // The rest of the request is.
        let text = said(
            ToolSet::Player,
            "read",
            json!({"folder": "/made/up", "word": "w"}),
        );
        assert!(
            text.ends_with("with their own `folder`: raul read --word w"),
            "{text}"
        );
        // One that is not given hides nothing.
        let text = said(ToolSet::Lab, "read", json!({"folder": null, "word": "w"}));
        assert!(text.ends_with("raul read --word w"), "{text}");
    }

    mod plans {
        use std::sync::Mutex;

        use raul_job::{ChangingEntry, Planned};

        use super::*;

        /// Moves a made-up file: plans a line, applies by changing the list.
        pub fn mover(disk: &Arc<Mutex<Vec<String>>>) -> Arc<dyn Job> {
            mover_in(disk, ToolSet::Player, Faces::ALL)
        }

        fn mover_in(disk: &Arc<Mutex<Vec<String>>>, set: ToolSet, faces: Faces) -> Arc<dyn Job> {
            let spec =
                JobSpec::of::<Req, Out>(&["files", "move"], "Moves a file.", "Long help.", "page")
                    .param_faces("folder", Faces::only(Face::Cli))
                    .changes(true)
                    .tool_set(set)
                    .faces(faces)
                    .finish()
                    .unwrap();
            let applying = Arc::clone(disk);
            Arc::new(ChangingEntry::<Req, String, Out>::new(
                spec,
                |request, _progress, _cancel| {
                    Outcome::<Planned<String>, Failure>::Completed(Planned {
                        changes: vec![format!("move {}", request.word)],
                        data: request.word.clone(),
                    })
                },
                move |_request, data, _progress, _cancel| {
                    applying.lock().unwrap().push(data);
                    Outcome::<Out, Failure>::Completed(Out { n: 1 })
                },
                |out| format!("n={}", out.n),
                |_| Verdict::Clean,
            ))
        }

        fn with_mover() -> (Registry, Arc<Mutex<Vec<String>>>) {
            let disk = Arc::new(Mutex::new(Vec::new()));
            let registry = Registry::new(
                vec![
                    mover(&disk),
                    entry(&["read"], false, ToolSet::Player, Faces::ALL),
                    entry(&["write"], true, ToolSet::Player, Faces::ALL),
                ],
                vec![(vec!["files".to_owned()], "Files.".to_owned())],
            )
            .unwrap();
            (registry, disk)
        }

        #[test]
        fn a_job_that_changes_things_is_listed_by_its_plan_only() {
            let (registry, _) = with_mover();
            let listed = tools(&registry, ToolSet::Player);
            let names: Vec<&str> = listed.iter().map(|tool| tool.name.as_ref()).collect();
            assert_eq!(
                names,
                ["files_move_plan", "read"],
                "no tool applies, and a changing job without a plan is not listed"
            );
            let tool = &listed[0];
            assert_eq!(
                tool.annotations.as_ref().unwrap().read_only_hint,
                Some(true)
            );
            assert_eq!(
                tool.annotations.as_ref().unwrap().destructive_hint,
                Some(false)
            );
            assert!(
                tool.output_schema.as_ref().unwrap()["properties"]
                    .get("token")
                    .is_some()
            );
            assert!(
                tool.description
                    .as_deref()
                    .unwrap()
                    .starts_with("Plans this and changes nothing")
            );
            let properties = tool.input_schema["properties"].as_object().unwrap();
            assert!(properties.contains_key("word") && !properties.contains_key("folder"));
        }

        #[test]
        fn the_plan_tool_is_prepared_as_a_plan_and_the_job_itself_is_refused_with_a_pointer_to_it()
        {
            let (registry, _) = with_mover();
            let arguments = json!({"word": "w"}).as_object().cloned();
            let (job, request, phase) =
                prepare(&registry, ToolSet::Player, "files_move_plan", arguments).unwrap();
            assert_eq!(
                (job.spec().name.as_str(), phase),
                ("files_move", Phase::Plan)
            );
            assert_eq!(request, json!({"word": "w"}));
            let error = prepare(&registry, ToolSet::Player, "files_move", None)
                .err()
                .unwrap();
            assert!(
                error.message.contains("changes things on the machine"),
                "{}",
                error.message
            );
            assert!(
                error
                    .message
                    .contains("`files_move_plan` lists what it would change"),
                "{}",
                error.message
            );
            let error = prepare(&registry, ToolSet::Player, "write_plan", None)
                .err()
                .unwrap();
            assert!(
                error.message.contains("no tool `write_plan`"),
                "{}",
                error.message
            );
            let error = prepare(&registry, ToolSet::Lab, "files_move_plan", None)
                .err()
                .unwrap();
            assert!(error.message.contains("no tool"), "{}", error.message);
        }

        #[test]
        fn the_lab_offers_a_job_that_changes_things_next_to_its_plan() {
            let disk = Arc::new(Mutex::new(Vec::new()));
            let lab = Registry::new(
                vec![
                    mover_in(&disk, ToolSet::Lab, Faces::ALL),
                    entry(&["write"], true, ToolSet::Lab, Faces::ALL),
                ],
                vec![(vec!["files".to_owned()], "Files.".to_owned())],
            )
            .unwrap();
            let listed = tools(&lab, ToolSet::Lab);
            let hints: Vec<(&str, Option<bool>, Option<bool>)> = listed
                .iter()
                .map(|tool| {
                    let hints = tool.annotations.as_ref().unwrap();
                    (
                        tool.name.as_ref(),
                        hints.read_only_hint,
                        hints.destructive_hint,
                    )
                })
                .collect();
            assert_eq!(
                hints,
                [
                    ("files_move", Some(false), Some(true)),
                    ("files_move_plan", Some(true), Some(false)),
                    ("write", Some(false), Some(true)),
                ]
            );
            let phase = |name| prepare(&lab, ToolSet::Lab, name, None).unwrap().2;
            assert_eq!(phase("files_move"), Phase::Run);
            assert_eq!(phase("files_move_plan"), Phase::Plan);
            assert_eq!(phase("write"), Phase::Run);
        }

        #[test]
        fn a_plan_is_listed_only_in_its_own_tool_set_and_only_when_the_job_shows_the_mcp_face() {
            let disk = Arc::new(Mutex::new(Vec::new()));
            let group = vec![(vec!["files".to_owned()], "Files.".to_owned())];
            let lab = Registry::new(
                vec![mover_in(&disk, ToolSet::Lab, Faces::ALL)],
                group.clone(),
            )
            .unwrap();
            assert_eq!(tools(&lab, ToolSet::Player).len(), 0);
            assert_eq!(tools(&lab, ToolSet::Lab).len(), 2);
            assert!(prepare(&lab, ToolSet::Player, "files_move_plan", None).is_err());
            let cli_only = Registry::new(
                vec![mover_in(&disk, ToolSet::Player, Faces::only(Face::Cli))],
                group,
            )
            .unwrap();
            assert_eq!(tools(&cli_only, ToolSet::Player).len(), 0);
            assert!(prepare(&cli_only, ToolSet::Player, "files_move_plan", None).is_err());
        }
    }
}
