// SPDX-License-Identifier: GPL-3.0-only

//! The tool server as a client talks to it: JSON-RPC lines over an in-process pipe, with the real registry and with a
//! fake job that waits.
//!
//! No lower level shows that the handler is wired to the library: that the list, the call, the progress
//! notifications and the client's cancel reach the code of this crate.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use nvbase_jobs::{CancelToken, Event, Failure, Outcome, ProgressSink};
use raul_job::{
    ChangingEntry, Entry, Face, Faces, Job, JobSpec, Planned, Registry, ToolSet, Verdict,
};
use raul_jobs::Env;
use raul_mcp::ServeError;
use raul_testkit::{covers, ids};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader, DuplexStream, ReadHalf, WriteHalf};

const WAIT: Duration = Duration::from_secs(20);

struct Wire {
    writer: WriteHalf<DuplexStream>,
    reader: BufReader<ReadHalf<DuplexStream>>,
    /// Stops the server.
    stop: CancelToken,
    server: tokio::task::JoinHandle<Result<(), ServeError>>,
}

impl Wire {
    fn start(registry: Registry) -> Self {
        let (client, server) = tokio::io::duplex(64 * 1024);
        let stop = CancelToken::new();
        let token = stop.clone();
        let server = tokio::spawn(async move {
            raul_mcp::serve(Arc::new(registry), ToolSet::Player, &token, server).await
        });
        let (reader, writer) = tokio::io::split(client);
        Self {
            writer,
            reader: BufReader::new(reader),
            stop,
            server,
        }
    }

    async fn send(&mut self, message: &Value) {
        self.writer
            .write_all(format!("{message}\n").as_bytes())
            .await
            .unwrap();
    }

    async fn next(&mut self) -> Value {
        let mut line = String::new();
        let read = tokio::time::timeout(WAIT, self.reader.read_line(&mut line))
            .await
            .expect("no message in time");
        assert!(read.unwrap() > 0, "the server closed");
        serde_json::from_str(&line).unwrap()
    }

    /// Reads until the response to `id`; returns it and the notifications that came before it.
    async fn response(&mut self, id: i64) -> (Value, Vec<Value>) {
        let mut notes = Vec::new();
        loop {
            let message = self.next().await;
            if message.get("id") == Some(&json!(id)) {
                return (message, notes);
            }
            notes.push(message);
        }
    }

    async fn initialize(&mut self) {
        self.send(&json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{
            "protocolVersion":"2024-11-05","capabilities":{},"clientInfo":{"name":"test","version":"0"}}}))
            .await;
        let (response, _) = self.response(1).await;
        assert_eq!(response["result"]["serverInfo"]["name"], "raul");
        self.send(&json!({"jsonrpc":"2.0","method":"notifications/initialized"}))
            .await;
    }

    async fn call(&mut self, id: i64, name: &str, arguments: &Value, token: Option<i64>) {
        let mut params = json!({"name": name, "arguments": arguments});
        if let Some(token) = token {
            params["_meta"] = json!({"progressToken": token});
        }
        self.send(&json!({"jsonrpc":"2.0","id":id,"method":"tools/call","params":params}))
            .await;
    }
}

#[derive(Debug, Default, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
struct WaitReq {}

#[derive(Debug, Serialize, JsonSchema)]
struct WaitOut {
    /// Nothing.
    n: u32,
}

fn waiting_job(saw_cancel: Arc<AtomicBool>) -> Arc<dyn Job> {
    let spec =
        JobSpec::of::<WaitReq, WaitOut>(&["wait"], "Waits.", "Waits until cancelled.", "page")
            .faces(Faces::ALL)
            .finish()
            .unwrap();
    Arc::new(Entry::new(
        spec,
        move |_request: WaitReq, progress: &mut dyn ProgressSink, cancel: &CancelToken| {
            progress.report(&Event::new("waiting", 0, 1));
            while !cancel.is_cancelled() {
                std::thread::sleep(Duration::from_millis(2));
            }
            // It is only told after the way to a safe point, so that a server that does not wait for the job is seen.
            std::thread::sleep(Duration::from_millis(100));
            saw_cancel.store(true, Ordering::SeqCst);
            Outcome::<WaitOut, Failure>::Cancelled
        },
        |out| out.n.to_string(),
        |_| Verdict::Clean,
    ))
}

#[tokio::test]
async fn the_server_lists_the_player_tool_and_runs_it_with_progress() {
    covers(&[ids::cli::assistant::TOOLS, ids::cli::assistant::PROGRESS]);
    let temp = tempfile::tempdir().unwrap();
    let game = nvplay_testkit::InstallTree::new(temp.path().join("game")).write();
    let env = Env {
        known_game_folders: vec![game.root.clone(), temp.path().join("empty")],
        ..Env::default()
    };
    let registry = raul_jobs::registry(&env).unwrap();
    // A job that changes something is listed by its plan. The exact list, with made-up jobs, is tested in `pure.rs`.
    let expected: Vec<String> = registry
        .visible(Face::Mcp, ToolSet::Player)
        .map(|job| {
            let end = if job.spec().changes { "_plan" } else { "" };
            format!("{}{end}", job.spec().name)
        })
        .collect();
    let mut wire = Wire::start(registry);
    wire.initialize().await;

    wire.send(&json!({"jsonrpc":"2.0","id":2,"method":"tools/list"}))
        .await;
    let (listed, _) = wire.response(2).await;
    let tools = listed["result"]["tools"].as_array().unwrap();
    let names: Vec<&str> = tools
        .iter()
        .map(|tool| tool["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, expected);
    let properties_of = |name: &str| {
        let tool = tools.iter().find(|tool| tool["name"] == name).unwrap();
        tool["inputSchema"]["properties"].as_object().unwrap()
    };
    assert!(properties_of("game_find").is_empty());
    for tool in tools {
        assert_eq!(tool["annotations"]["readOnlyHint"], true);
    }
    for name in ["doctor", "verify"] {
        let properties = properties_of(name);
        assert!(properties.contains_key("instance") && properties.contains_key("fail_on"));
        assert!(!properties.contains_key("base") && !properties.contains_key("masterlist"));
    }

    wire.call(3, "game_find", &json!({}), Some(7)).await;
    let (result, notes) = wire.response(3).await;
    assert_eq!(result["result"]["isError"], false);
    assert_eq!(
        result["result"]["structuredContent"]["installs"][0]["version"],
        "1.0.0.1"
    );
    let progress: Vec<&Value> = notes
        .iter()
        .filter(|note| note["method"] == "notifications/progress")
        .collect();
    assert_eq!(progress.len(), 3, "{notes:?}");
    assert_eq!(progress[0]["params"]["progressToken"], 7);
    assert_eq!(progress[2]["params"]["progress"], 2.0);
    assert_eq!(progress[2]["params"]["total"], 2.0);
}

#[tokio::test]
async fn doctor_without_an_instance_is_a_tool_error_that_says_what_to_do() {
    covers(&[ids::cli::assistant::REASONS]);
    let mut wire = Wire::start(raul_jobs::registry(&Env::default()).unwrap());
    wire.initialize().await;
    wire.call(2, "doctor", &json!({}), None).await;
    let (result, _) = wire.response(2).await;
    assert_eq!(result["result"]["isError"], true);
    let text = result["result"]["content"][0]["text"].as_str().unwrap();
    assert!(text.contains("no Instance is set up"), "{text}");
    wire.call(3, "doctor", &json!({"base": "/made/up"}), None)
        .await;
    let (response, _) = wire.response(3).await;
    assert_eq!(response["error"]["code"], -32602);
}

#[tokio::test]
async fn a_path_cannot_be_passed_and_a_missing_folder_is_a_tool_error() {
    covers(&[ids::cli::assistant::NO_PATHS, ids::cli::assistant::REASONS]);
    let mut wire = Wire::start(raul_jobs::registry(&Env::default()).unwrap());
    wire.initialize().await;
    wire.call(2, "game_find", &json!({"path": ["/made/up/folder"]}), None)
        .await;
    let (response, _) = wire.response(2).await;
    assert_eq!(response["error"]["code"], -32602);
    let message = response["error"]["message"].as_str().unwrap();
    assert!(
        message.contains("`path` cannot be given on the mcp"),
        "{message}"
    );
    assert!(!message.contains("made/up"), "{message}");

    wire.call(3, "game_find", &json!({}), None).await;
    let (response, _) = wire.response(3).await;
    assert_eq!(response["result"]["isError"], true);
    assert!(
        response["result"]["content"][0]["text"]
            .as_str()
            .unwrap()
            .starts_with("refused:")
    );

    wire.call(4, "no_such_tool", &json!({}), None).await;
    let (response, _) = wire.response(4).await;
    assert_eq!(response["error"]["code"], -32602);
}

#[tokio::test]
async fn the_clients_cancel_reaches_the_running_job() {
    covers(&[ids::cli::assistant::PROGRESS]);
    let saw_cancel = Arc::new(AtomicBool::new(false));
    let mut wire = wire_with_a_running_job(&saw_cancel).await;
    wire.send(&json!({"jsonrpc":"2.0","method":"notifications/cancelled","params":{"requestId":5,"reason":"test"}})).await;
    tokio::time::timeout(WAIT, async {
        while !saw_cancel.load(Ordering::SeqCst) {
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    })
    .await
    .expect("the job never saw the cancel");
}

/// Starts the waiting job on a server and returns when the job runs.
async fn wire_with_a_running_job(saw_cancel: &Arc<AtomicBool>) -> Wire {
    let registry = Registry::new(vec![waiting_job(Arc::clone(saw_cancel))], vec![]).unwrap();
    let mut wire = Wire::start(registry);
    wire.initialize().await;
    wire.call(5, "wait", &json!({}), Some(1)).await;
    while wire.next().await["method"] != "notifications/progress" {}
    wire
}

#[tokio::test]
async fn a_stop_of_the_program_and_the_end_of_the_input_end_the_server_after_its_jobs() {
    for client_goes_away in [false, true] {
        let saw_cancel = Arc::new(AtomicBool::new(false));
        let wire = wire_with_a_running_job(&saw_cancel).await;
        let Wire {
            writer,
            reader,
            stop,
            server,
        } = wire;
        let mut kept = None;
        if client_goes_away {
            drop((writer, reader));
        } else {
            kept = Some((writer, reader));
            stop.cancel();
        }
        let ended = tokio::time::timeout(WAIT, server)
            .await
            .expect("the server never ended")
            .unwrap();
        assert!(ended.is_ok(), "{ended:?}");
        assert!(saw_cancel.load(Ordering::SeqCst), "the job ended first");
        drop(kept);
    }
}

#[derive(Debug, Default, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
struct MoveReq {
    /// The file to move.
    from: String,
}

#[tokio::test]
async fn a_job_that_changes_things_is_reached_by_its_plan_only_and_nothing_is_applied() {
    covers(&[ids::cli::assistant::READ_ONLY]);
    let applied = Arc::new(AtomicBool::new(false));
    let flag = Arc::clone(&applied);
    let spec =
        JobSpec::of::<MoveReq, WaitOut>(&["files", "move"], "Moves.", "Moves a file.", "page")
            .changes(true)
            .finish()
            .unwrap();
    let job: Arc<dyn Job> = Arc::new(ChangingEntry::<MoveReq, String, WaitOut>::new(
        spec,
        |request, _progress, _cancel| {
            Outcome::<Planned<String>, Failure>::Completed(Planned {
                changes: vec![format!("move {}", request.from)],
                data: request.from.clone(),
            })
        },
        move |_request, _data, _progress, _cancel| {
            flag.store(true, Ordering::SeqCst);
            Outcome::<WaitOut, Failure>::Completed(WaitOut { n: 1 })
        },
        |out| out.n.to_string(),
        |_| Verdict::Clean,
    ));
    let registry = Registry::new(
        vec![job],
        vec![(vec!["files".to_owned()], "Files.".to_owned())],
    )
    .unwrap();
    let mut wire = Wire::start(registry);
    wire.initialize().await;
    wire.send(&json!({"jsonrpc":"2.0","id":2,"method":"tools/list"}))
        .await;
    let (listed, _) = wire.response(2).await;
    let tools = listed["result"]["tools"].as_array().unwrap();
    assert_eq!(tools.len(), 1);
    assert_eq!(tools[0]["name"], "files_move_plan");
    assert_eq!(tools[0]["annotations"]["readOnlyHint"], true);

    wire.call(3, "files_move_plan", &json!({"from": "a"}), None)
        .await;
    let (result, _) = wire.response(3).await;
    assert_eq!(result["result"]["isError"], false);
    assert_eq!(
        result["result"]["structuredContent"]["changes"],
        json!(["move a"])
    );
    assert_eq!(
        result["result"]["structuredContent"]["token"]
            .as_str()
            .map(str::len),
        Some(64)
    );

    wire.call(4, "files_move", &json!({"from": "a"}), None)
        .await;
    let (response, _) = wire.response(4).await;
    assert_eq!(response["error"]["code"], -32602);
    assert!(
        response["error"]["message"]
            .as_str()
            .unwrap()
            .contains("changes things on the machine")
    );
    assert!(!applied.load(Ordering::SeqCst), "nothing was applied");
}
