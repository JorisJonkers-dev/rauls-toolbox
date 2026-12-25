// SPDX-License-Identifier: GPL-3.0-only

//! The job registry's types.
//!
//! A job is described once, by a [`JobSpec`], next to its request and outcome types. The command line, the window
//! and the tool server are derived from the specs by pure functions: parameters come from the request type's JSON
//! Schema, help from its doc comments, arguments to a request through [`request_from_args`], an outcome to text and
//! JSON through [`render`], an outcome to an exit code through [`ExitCode::of_outcome`], and a spec to a tool through
//! [`tool_description`].
//!
//! A job has the uniform shape of `nvbase-jobs` (a request, progress, a cancel token, an outcome) and nothing
//! else; the [`Job`] trait and the typed [`Entry`] hold it.

#![forbid(unsafe_code)]

mod args;
mod exit;
mod face;
mod first;
mod job;
mod params;
mod person;
mod plan;
mod registry;
mod render;
mod shell;
mod spec;
mod tool;

pub use args::{
    ArgError, RawArgs, cli_arguments, raw_args_from_request, request_from_args, request_from_json,
};
pub use exit::{ExitCode, Verdict};
pub use face::{Face, Faces, ToolSet};
pub use first::FirstStep;
pub use job::{
    ChangingEntry, Done, Entry, Job, Phase, apply_guarded, ask_guarded, plan_guarded,
    preview_guarded, run_guarded, run_phase,
};
pub use params::{ParamKind, ParamSpec, ParamsError, params_of};
pub use person::Person;
pub use plan::{Plan, Planned, plan_schema};
pub use registry::{Registry, RegistryError, plan_tool_name};
pub use render::{Format, Rendered, render};
pub use shell::{Shell, command_line};
pub use spec::{JobSpec, SpecDraft, SpecError};
pub use tool::{ToolDescription, plan_tool_description, tool_description};
