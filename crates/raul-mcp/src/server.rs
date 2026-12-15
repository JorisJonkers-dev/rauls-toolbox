// SPDX-License-Identifier: GPL-3.0-only

//! The server: `ServerHandler` over the pure layer and the driver, and the way to start it on standard input and output.

use std::sync::Arc;

use raul_job::{Registry, ToolSet};
use rmcp::model::{
    CallToolRequestParams, CallToolResponse, Implementation, ListToolsResult,
    PaginatedRequestParams, ProgressNotificationParam, ServerCapabilities, ServerConfig,
};
use rmcp::service::{MaybeSendFuture, RequestContext};
use rmcp::{ErrorData, RoleServer, ServerHandler, ServiceExt};

use crate::drive::drive;
use crate::pure::{prepare, result_of, tools};

/// A tool server over the jobs of one tool set of a registry.
#[derive(Debug, Clone)]
pub struct JobServer {
    registry: Arc<Registry>,
    tool_set: ToolSet,
}

impl JobServer {
    /// A server for the jobs of `tool_set` in `registry`.
    #[must_use]
    pub fn new(registry: Arc<Registry>, tool_set: ToolSet) -> Self {
        Self { registry, tool_set }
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
            .with_server_info(Implementation::new("raul", env!("CARGO_PKG_VERSION")))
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
        let stop = context.ct.clone();
        let (notes, mut events) = tokio::sync::mpsc::unbounded_channel();
        let run = drive(
            job,
            args,
            phase,
            async move { stop.cancelled().await },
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
        result_of(outcome).map(CallToolResponse::from)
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

/// Runs the tool server of `tool_set` on standard input and output until the client closes it.
///
/// Nothing but protocol messages goes to standard output while it runs.
///
/// # Errors
///
/// Fails when the runtime cannot start or the connection breaks.
pub fn serve_stdio(registry: Arc<Registry>, tool_set: ToolSet) -> Result<(), ServeError> {
    let server = JobServer::new(registry, tool_set);
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|error| ServeError(error.to_string()))?;
    runtime.block_on(async {
        let running = server
            .serve(rmcp::transport::stdio())
            .await
            .map_err(|error| ServeError(error.to_string()))?;
        running
            .waiting()
            .await
            .map_err(|error| ServeError(error.to_string()))?;
        Ok(())
    })
}
