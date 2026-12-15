// SPDX-License-Identifier: GPL-3.0-only

//! The MCP server of the development lab.
//!
//! One tool per request of `nvdev-lab`, and no logic: each tool calls the lab and returns
//! the lab's result struct.

#![forbid(unsafe_code)]

use std::sync::Arc;

use nvdev_lab::policy::{Classified, Destination};
use nvdev_lab::request::{
    EngineCheckResult, FixtureGenerate, FixtureResult, RunsListResult, StatusResult,
};
use nvdev_lab::{Lab, LabError};
use rmcp::handler::server::wrapper::{Json, Parameters};
use rmcp::{ErrorData, ServerHandler, tool, tool_handler, tool_router};

/// The lab as an MCP server.
#[derive(Debug, Clone)]
pub struct LabServer {
    lab: Arc<Lab>,
    destination: Destination,
}

impl LabServer {
    /// A server for `lab` whose tool results go to `destination`.
    #[must_use]
    pub fn new(lab: Lab, destination: Destination) -> Self {
        Self {
            lab: Arc::new(lab),
            destination,
        }
    }

    /// Turns a result of the lab into a tool result, or into an error the caller can read.
    fn answer<T>(&self, result: Result<T, LabError>) -> Result<Json<T>, ErrorData> {
        let value = result.map_err(|error| match error {
            LabError::Invalid(_) | LabError::FixtureExists => {
                ErrorData::invalid_params(error.to_string(), None)
            }
            LabError::Store(_) => ErrorData::internal_error(error.to_string(), None),
        })?;
        // Every request of today gives a shareable result. The release still goes through
        // the policy, so a later tool cannot skip it.
        Classified::shareable(value)
            .release(self.destination)
            .map(Json)
            .map_err(|withheld| ErrorData::invalid_request(withheld.to_string(), None))
    }
}

#[tool_router]
impl LabServer {
    /// See [`nvdev_lab::request::RequestKind::Status`].
    #[tool(
        name = "status",
        description = "Report the state of the lab: store, run count, engine, game data."
    )]
    fn status(&self) -> Result<Json<StatusResult>, ErrorData> {
        self.answer(self.lab.status())
    }

    /// See [`nvdev_lab::request::RequestKind::RunsList`].
    #[tool(
        name = "runs_list",
        description = "List the runs in the lab store, oldest first."
    )]
    fn runs_list(&self) -> Result<Json<RunsListResult>, ErrorData> {
        self.answer(self.lab.runs_list())
    }

    /// See [`nvdev_lab::request::RequestKind::FixtureGenerate`].
    #[tool(
        name = "fixture_generate",
        description = "Write a synthetic plugin file with made-up content into the lab store."
    )]
    fn fixture_generate(
        &self,
        Parameters(request): Parameters<FixtureGenerate>,
    ) -> Result<Json<FixtureResult>, ErrorData> {
        self.answer(self.lab.fixture_generate(&request))
    }

    /// See [`nvdev_lab::request::RequestKind::EngineCheck`].
    #[tool(
        name = "engine_check",
        description = "Ask the configured engine program to describe itself and compare its verbs."
    )]
    fn engine_check(&self) -> Result<Json<EngineCheckResult>, ErrorData> {
        self.answer(self.lab.engine_check())
    }
}

#[allow(
    clippy::unused_async_trait_impl,
    reason = "the functions come from the `tool_handler` macro"
)]
#[tool_handler(
    name = "nvdev-mcp",
    instructions = "The development lab of rauls-toolbox. Tools take ids, never paths, and return numbers and verdicts. No tool returns bytes of a game file."
)]
impl ServerHandler for LabServer {}

#[cfg(test)]
mod tests {
    use nvdev_lab::LabConfig;
    use nvdev_lab::request::RequestKind;

    use super::*;

    fn server() -> (tempfile::TempDir, LabServer) {
        let dir = tempfile::tempdir().unwrap();
        let lab = Lab::open(LabConfig::new(dir.path().join("store"))).unwrap();
        (dir, LabServer::new(lab, Destination::Remote))
    }

    #[test]
    fn the_tools_are_exactly_the_requests_of_the_lab() {
        let mut tools: Vec<(String, String)> = LabServer::tool_router()
            .list_all()
            .into_iter()
            .map(|tool| {
                (
                    tool.name.to_string(),
                    tool.description.unwrap_or_default().to_string(),
                )
            })
            .collect();
        tools.sort();
        let mut requests: Vec<(String, String)> = RequestKind::ALL
            .iter()
            .map(|kind| (kind.name().to_owned(), kind.about().to_owned()))
            .collect();
        requests.sort();
        assert_eq!(tools, requests);
    }

    #[test]
    fn a_tool_returns_the_result_struct_of_the_lab() {
        let (_dir, server) = server();
        let Json(status) = server.status().unwrap();
        assert_eq!(status.runs, 0);
        let request = FixtureGenerate {
            name: "made-up".to_owned(),
            ..FixtureGenerate::default()
        };
        let Json(fixture) = server.fixture_generate(Parameters(request)).unwrap();
        assert_eq!(fixture.handle, "fixtures/made-up.esp");
        let Json(runs) = server.runs_list().unwrap();
        assert_eq!(runs.runs.len(), 1);
        let Json(check) = server.engine_check().unwrap();
        assert_eq!(check.verbs.len(), 0);
    }

    #[test]
    fn refused_parameters_are_an_invalid_params_error_without_the_value() {
        let (_dir, server) = server();
        let request = FixtureGenerate {
            name: "../made/up/path".to_owned(),
            ..FixtureGenerate::default()
        };
        let Err(error) = server.fixture_generate(Parameters(request)) else {
            panic!("a path as a name must be refused");
        };
        assert_eq!(error.code, rmcp::model::ErrorCode::INVALID_PARAMS);
        assert!(!error.message.contains("made/up"), "{}", error.message);
    }
}
