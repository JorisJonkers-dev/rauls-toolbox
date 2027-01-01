// SPDX-License-Identifier: GPL-3.0-only

//! The server: `ServerHandler` over the pure layer and the driver, and the way to start it on standard input and output.

use std::sync::Arc;
use std::time::Duration;

use nvbase_jobs::CancelToken;
use raul_job::{Registry, ToolSet};
use rmcp::model::{
    CallToolRequestParams, CallToolResponse, Implementation, ListToolsResult,
    PaginatedRequestParams, ProgressNotificationParam, ServerCapabilities, ServerConfig,
};
use rmcp::service::{MaybeSendFuture, RequestContext};
use rmcp::transport::IntoTransport;
use rmcp::{ErrorData, RoleServer, ServerHandler, ServiceExt};
use tokio::sync::mpsc;

use crate::drive::drive;
use crate::pure::{prepare, result_of, tools};

/// How often the server looks whether it was stopped. A [`CancelToken`] is a flag and wakes nobody.
const LOOK_EVERY: Duration = Duration::from_millis(100);

/// Ends when `token` is cancelled.
async fn stopped(token: &CancelToken) {
    while !token.is_cancelled() {
        tokio::time::sleep(LOOK_EVERY).await;
    }
}

/// A tool server over the jobs of one tool set of a registry.
#[derive(Debug, Clone)]
pub struct JobServer {
    registry: Arc<Registry>,
    tool_set: ToolSet,
    /// Stops every job of the server.
    stop: CancelToken,
    /// A copy of it is held by each job that runs, so that [`serve`] can wait for them.
    running: Option<mpsc::Sender<()>>,
}

impl JobServer {
    /// A server for the jobs of `tool_set` in `registry`.
    #[must_use]
    pub fn new(registry: Arc<Registry>, tool_set: ToolSet) -> Self {
        Self {
            registry,
            tool_set,
            stop: CancelToken::new(),
            running: None,
        }
    }

    fn instructions(&self) -> &'static str {
        match self.tool_set {
            ToolSet::Player => {
                "Raul's tools for a player. They read and plan: no tool deletes, installs, deploys or starts the \
                 game. A tool takes names, never paths of files. No tool returns bytes of a game file."
            }
            ToolSet::Lab => {
                "The development lab of rauls-toolbox. Tools take ids, never paths, and return numbers and \
                 verdicts. No tool returns bytes of a game file."
            }
        }
    }
}

impl ServerHandler for JobServer {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_server_info(Implementation::new(
                "raul",
                include_str!("../../raul/version.txt").trim_ascii(),
            ))
            .with_instructions(self.instructions())
    }

    fn list_tools(
        &self,
        _request: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> impl Future<Output = Result<ListToolsResult, ErrorData>> + MaybeSendFuture + '_ {
        std::future::ready(Ok(ListToolsResult {
            tools: tools(&self.registry, self.tool_set),
            ..Default::default()
        }))
    }

    async fn call_tool(
        &self,
        request: CallToolRequestParams,
        context: RequestContext<RoleServer>,
    ) -> Result<CallToolResponse, ErrorData> {
        let (job, args, phase) = prepare(
            &self.registry,
            self.tool_set,
            &request.name,
            request.arguments,
        )?;
        let token = context.meta.get_progress_token();
        let peer = context.peer.clone();
        let cancelled = context.ct.clone();
        let stop = self.stop.clone();
        let (notes, mut events) = tokio::sync::mpsc::unbounded_channel();
        let run = drive(
            job,
            args,
            phase,
            self.running.clone(),
            async move {
                tokio::select! {
                    () = cancelled.cancelled() => {}
                    () = stopped(&stop) => {}
                }
            },
            move |event| {
                // The forwarder below ends when this closure is dropped with the run.
                let _ = notes.send(event);
            },
        );
        let forward = async {
            while let Some(event) = events.recv().await {
                let Some(token) = token.clone() else {
                    continue;
                };
                let mut note = ProgressNotificationParam::new(token, as_number(event.done))
                    .with_message(event.label);
                if event.total > 0 {
                    note = note.with_total(as_number(event.total));
                }
                // A client that went away is not a reason to stop the job.
                let _ = peer.notify_progress(note).await;
            }
        };
        let (outcome, ()) = tokio::join!(run, forward);
        result_of(&self.registry, self.tool_set, outcome).map(CallToolResponse::from)
    }
}

/// A count as the number a progress notification carries. Counts of jobs stay far below 2^52, where a `f64` is exact.
#[allow(
    clippy::cast_precision_loss,
    reason = "the protocol's progress is a floating point number"
)]
fn as_number(count: u64) -> f64 {
    count as f64
}

/// Why the server could not run.
#[derive(Debug)]
pub struct ServeError(pub String);

impl std::fmt::Display for ServeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for ServeError {}

/// Serves the jobs of `tool_set` on `transport` until the client closes it or `stop` is cancelled. A job that still
/// runs then is cancelled, and the server ends after it, so nothing is left half done.
///
/// # Errors
///
/// Fails when the connection breaks.
pub async fn serve<T, E, A>(
    registry: Arc<Registry>,
    tool_set: ToolSet,
    stop: &CancelToken,
    transport: T,
) -> Result<(), ServeError>
where
    T: IntoTransport<RoleServer, E, A>,
    E: std::error::Error + Send + Sync + 'static,
{
    let (running, mut jobs) = mpsc::channel(1);
    let server = JobServer {
        running: Some(running),
        ..JobServer::new(registry, tool_set)
    };
    let end = server.stop.clone();
    let serving = async move {
        let service = server
            .serve(transport)
            .await
            .map_err(|error| ServeError(error.to_string()))?;
        service
            .waiting()
            .await
            .map_err(|error| ServeError(error.to_string()))?;
        Ok(())
    };
    let ended = tokio::select! {
        ended = serving => ended,
        () = stopped(stop) => Ok(()),
    };
    end.cancel();
    // Nothing is ever sent: this ends when the last job has let go of its copy.
    let _ = jobs.recv().await;
    ended
}

/// Runs the tool server of `tool_set` on standard input and output until the client closes it or `stop` is cancelled.
///
/// Nothing but protocol messages goes to standard output while it runs.
///
/// # Errors
///
/// Fails when the runtime cannot start or the connection breaks.
pub fn serve_stdio(
    registry: Arc<Registry>,
    tool_set: ToolSet,
    stop: &CancelToken,
) -> Result<(), ServeError> {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|error| ServeError(error.to_string()))?;
    let ended = runtime.block_on(serve(registry, tool_set, stop, rmcp::transport::stdio()));
    // After a stop a thread still waits for a line of input. It is not worth waiting for; the jobs have ended.
    runtime.shutdown_background();
    ended
}
