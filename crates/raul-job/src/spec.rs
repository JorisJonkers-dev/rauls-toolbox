// SPDX-License-Identifier: GPL-3.0-only

//! The description of one job, written once next to its request and outcome types.

use schemars::JsonSchema;
use serde::Serialize;
use serde_json::Value;

use crate::face::{Face, Faces, ToolSet};
use crate::params::{ParamKind, ParamSpec, params_of};

/// What a job is: its place on the command line, its words, its parameters, its two schemas and what it may do.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct JobSpec {
    /// The name of the job and of its tool: the command path joined with `_`.
    pub name: String,
    /// The command path: `["game", "find"]` is `raul game find`.
    pub path: Vec<String>,
    /// One line that says what the job does.
    pub summary: String,
    /// The long help.
    pub help: String,
    /// The feature page, without folder or extension, that documents the job.
    pub page: String,
    /// The parameters, derived from the request type.
    pub params: Vec<ParamSpec>,
    /// The JSON Schema of the request.
    pub request_schema: Value,
    /// The JSON Schema of the outcome.
    pub outcome_schema: Value,
    /// Which tool server's tool set the job is in.
    pub tool_set: ToolSet,
    /// Whether the job changes anything on the machine. A job that does is never a tool of the player's set.
    pub changes: bool,
    /// The faces that show the job.
    pub faces: Faces,
    /// Whether the text of the outcome is the job's result: it goes to standard output also when the job found a
    /// problem, and the exit code alone says there was one. Without it the text of a problem is a message and goes
    /// to standard error.
    pub report: bool,
}

/// Why a spec cannot be built.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpecError(pub String);

impl std::fmt::Display for SpecError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for SpecError {}

/// A change to one parameter, kept until the spec is finished so a wrong name is reported once.
#[derive(Debug, Clone)]
enum Hint {
    Path,
    Faces(Faces),
    Help(String),
}

/// A spec that is not checked yet. [`SpecDraft::finish`] checks it.
#[derive(Debug, Clone)]
pub struct SpecDraft {
    path: Vec<String>,
    summary: String,
    help: String,
    page: String,
    request_schema: Value,
    outcome_schema: Value,
    tool_set: ToolSet,
    changes: bool,
    faces: Faces,
    report: bool,
    hints: Vec<(String, Hint)>,
}

fn schema_value<T: JsonSchema>() -> Value {
    serde_json::to_value(schemars::schema_for!(T)).unwrap_or(Value::Null)
}

impl JobSpec {
    /// Starts a spec for a job with request type `R` and outcome type `O`. By default the job is a read-only job
    /// of the player's tool set, shown by every face.
    #[must_use]
    pub fn of<R: JsonSchema, O: JsonSchema>(
        path: &[&str],
        summary: &str,
        help: &str,
        page: &str,
    ) -> SpecDraft {
        SpecDraft {
            path: path.iter().map(|part| (*part).to_owned()).collect(),
            summary: summary.to_owned(),
            help: help.to_owned(),
            page: page.to_owned(),
            request_schema: schema_value::<R>(),
            outcome_schema: schema_value::<O>(),
            tool_set: ToolSet::Player,
            changes: false,
            faces: Faces::ALL,
            report: false,
            hints: Vec::new(),
        }
    }

    /// The parameter called `name`.
    #[must_use]
    pub fn param(&self, name: &str) -> Option<&ParamSpec> {
        self.params.iter().find(|param| param.name == name)
    }

    /// The parameters that `face` may pass.
    pub fn params_for(&self, face: Face) -> impl Iterator<Item = &ParamSpec> {
        self.params
            .iter()
            .filter(move |param| param.faces.contains(face))
    }

    /// The command as a person types it after the program name: `game find`.
    #[must_use]
    pub fn command(&self) -> String {
        self.path.join(" ")
    }
}

impl SpecDraft {
    /// Puts the job in `tool_set`.
    #[must_use]
    pub fn tool_set(mut self, tool_set: ToolSet) -> Self {
        self.tool_set = tool_set;
        self
    }

    /// Says whether the job changes anything on the machine.
    #[must_use]
    pub fn changes(mut self, changes: bool) -> Self {
        self.changes = changes;
        self
    }

    /// Says that the text of the outcome is the job's result and goes to standard output also when the job found a
    /// problem, as the text of a report does.
    #[must_use]
    pub fn report(mut self, report: bool) -> Self {
        self.report = report;
        self
    }

    /// Limits the job to `faces`.
    #[must_use]
    pub fn faces(mut self, faces: Faces) -> Self {
        self.faces = faces;
        self
    }

    /// Marks the parameter as a path. The schema only knows it is text.
    #[must_use]
    pub fn path_param(mut self, name: &str) -> Self {
        self.hints.push((name.to_owned(), Hint::Path));
        self
    }

    /// Limits the faces that may pass the parameter.
    #[must_use]
    pub fn param_faces(mut self, name: &str, faces: Faces) -> Self {
        self.hints.push((name.to_owned(), Hint::Faces(faces)));
        self
    }

    /// Sets the help of the parameter, in place of the doc comment of its field.
    #[must_use]
    pub fn param_help(mut self, name: &str, help: &str) -> Self {
        self.hints
            .push((name.to_owned(), Hint::Help(help.to_owned())));
        self
    }

    /// Checks the draft and makes the spec.
    ///
    /// # Errors
    ///
    /// Fails when the path or a word is malformed, when the request is not a struct of parameters, when a hint names
    /// a parameter that does not exist, or when a required parameter is hidden from a face that shows the job.
    pub fn finish(self) -> Result<JobSpec, SpecError> {
        check_path(&self.path)?;
        let name = self.path.join("_").replace('-', "_");
        let problem = |text: &str| SpecError(format!("job `{name}`: {text}"));
        if self.summary.trim().is_empty() || self.summary.contains('\n') {
            return Err(problem("the summary must be one line and not empty"));
        }
        if self.help.trim().is_empty() {
            return Err(problem("the help is empty"));
        }
        if self.page.is_empty() || self.page.contains(['/', '.']) {
            return Err(problem(
                "the page must be the name of a feature page, without folder or extension",
            ));
        }
        let mut params =
            params_of(&self.request_schema).map_err(|error| problem(&error.to_string()))?;
        if self.outcome_schema.get("type").and_then(Value::as_str) != Some("object") {
            return Err(problem(
                "the outcome must be a struct, so that it has a schema of an object",
            ));
        }
        for (target, hint) in &self.hints {
            let Some(param) = params.iter_mut().find(|param| param.name == *target) else {
                return Err(problem(&format!(
                    "there is no parameter `{target}` to change"
                )));
            };
            match hint {
                Hint::Path if param.kind == ParamKind::Text => param.kind = ParamKind::Path,
                Hint::Path => {
                    return Err(problem(&format!(
                        "parameter `{target}` is not text, so it cannot be a path"
                    )));
                }
                Hint::Faces(faces) => param.faces = *faces,
                Hint::Help(help) => param.help.clone_from(help),
            }
        }
        for param in &params {
            if RESERVED.contains(&param.name.as_str()) {
                return Err(problem(&format!(
                    "`{}` cannot be the name of a parameter: the command line uses it",
                    param.name
                )));
            }
            if param.required && !param.faces.covers(self.faces) {
                return Err(problem(&format!(
                    "parameter `{}` is required but hidden from a face that shows the job",
                    param.name
                )));
            }
            if param.help.trim().is_empty() {
                return Err(problem(&format!(
                    "parameter `{}` has no help: give its field a doc comment",
                    param.name
                )));
            }
        }
        Ok(JobSpec {
            name,
            path: self.path,
            summary: self.summary,
            help: self.help,
            page: self.page,
            params,
            request_schema: self.request_schema,
            outcome_schema: self.outcome_schema,
            tool_set: self.tool_set,
            changes: self.changes,
            faces: self.faces,
            report: self.report,
        })
    }
}

/// Names the command line uses for its own options.
const RESERVED: [&str; 3] = ["json", "help", "version"];

fn check_path(path: &[String]) -> Result<(), SpecError> {
    if path.is_empty() {
        return Err(SpecError("a job has an empty command path".to_owned()));
    }
    for word in path {
        let mut chars = word.chars();
        let first_ok = chars.next().is_some_and(|c| c.is_ascii_lowercase());
        if !first_ok || !chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-') {
            return Err(SpecError(format!(
                "`{word}` in the command path `{}` is not a lower case word of letters, digits and `-`",
                path.join(" ")
            )));
        }
    }
    Ok(())
}

#[cfg(test)]
pub(crate) mod fixtures {
    use schemars::JsonSchema;
    use serde::{Deserialize, Serialize};

    /// A request with one parameter of every kind.
    #[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
    #[serde(default, deny_unknown_fields)]
    #[allow(missing_docs)]
    pub struct Demo {
        /// The name.
        pub name: String,
        /// How many.
        pub count: u32,
        /// How much.
        pub ratio: f64,
        /// Change nothing.
        pub dry_run: bool,
        /// Which mode.
        pub mode: Mode,
        /// Folders.
        pub folders: Vec<String>,
        /// An optional word.
        pub note: Option<String>,
        /// A folder, on the command line only.
        pub folder: String,
    }

    /// A choice.
    #[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
    #[serde(rename_all = "kebab-case")]
    #[allow(missing_docs)]
    pub enum Mode {
        #[default]
        Fast,
        Slow,
    }

    /// An outcome.
    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
    #[allow(missing_docs)]
    pub struct Out {
        /// How many were found.
        pub found: u32,
    }

    pub fn demo_spec() -> crate::JobSpec {
        crate::JobSpec::of::<Demo, Out>(
            &["demo", "run"],
            "Run the demo.",
            "Runs the demo job.",
            "demo-page",
        )
        .path_param("folder")
        .param_faces("folder", crate::Faces::only(crate::Face::Cli))
        .finish()
        .unwrap()
    }
}

#[cfg(test)]
mod tests {
    use super::fixtures::{Demo, Out, demo_spec};
    use super::*;

    fn draft() -> SpecDraft {
        JobSpec::of::<Demo, Out>(&["demo", "run"], "Run the demo.", "Long help.", "demo-page")
    }

    #[test]
    fn a_spec_has_a_name_from_its_path_and_the_parameters_of_its_request() {
        let spec = demo_spec();
        assert_eq!(spec.name, "demo_run");
        assert_eq!(spec.command(), "demo run");
        assert_eq!(spec.params.len(), 8);
        assert_eq!(spec.tool_set, ToolSet::Player);
        assert!(!spec.changes);
        assert_eq!(spec.faces, Faces::ALL);
        assert_eq!(spec.page, "demo-page");
        assert_eq!(spec.request_schema["type"], "object");
        assert_eq!(spec.outcome_schema["type"], "object");
    }

    #[test]
    fn a_hyphen_in_the_path_becomes_an_underscore_in_the_name() {
        let spec = JobSpec::of::<Demo, Out>(&["show-me", "x"], "S.", "H.", "p")
            .finish()
            .unwrap();
        assert_eq!(spec.name, "show_me_x");
        assert_eq!(spec.path, ["show-me", "x"]);
    }

    #[test]
    fn hints_change_the_parameters_they_name() {
        let spec = demo_spec();
        let folder = spec.param("folder").unwrap();
        assert_eq!(folder.kind, ParamKind::Path);
        assert_eq!(folder.faces, Faces::only(Face::Cli));
        assert_eq!(spec.param("name").unwrap().kind, ParamKind::Text);
        let faces: Vec<&str> = spec
            .params_for(Face::Mcp)
            .map(|param| param.name.as_str())
            .collect();
        assert!(!faces.contains(&"folder"));
        assert!(faces.contains(&"name"));
        assert_eq!(spec.params_for(Face::Cli).count(), 8);
        let spec = draft()
            .param_help("name", "Another help.")
            .finish()
            .unwrap();
        assert_eq!(spec.param("name").unwrap().help, "Another help.");
    }

    #[test]
    fn the_flags_of_the_draft_are_kept() {
        let spec = draft()
            .tool_set(ToolSet::Lab)
            .changes(true)
            .faces(Faces::only(Face::Cli))
            .finish()
            .unwrap();
        assert_eq!(spec.tool_set, ToolSet::Lab);
        assert!(spec.changes);
        assert_eq!(spec.faces, Faces::only(Face::Cli));
    }

    #[test]
    fn a_malformed_path_is_refused() {
        for path in [
            &[][..],
            &["Game"],
            &["game", ""],
            &["a b"],
            &["1x"],
            &["a_b"],
        ] {
            let error = JobSpec::of::<Demo, Out>(path, "S.", "H.", "p")
                .finish()
                .unwrap_err();
            assert!(
                error.0.contains("command path") || error.0.contains("empty"),
                "{path:?}: {error}"
            );
        }
    }

    #[test]
    fn empty_words_are_refused() {
        let cases = [
            JobSpec::of::<Demo, Out>(&["a"], "", "H.", "p"),
            JobSpec::of::<Demo, Out>(&["a"], "two\nlines", "H.", "p"),
            JobSpec::of::<Demo, Out>(&["a"], "S.", "  ", "p"),
            JobSpec::of::<Demo, Out>(&["a"], "S.", "H.", ""),
            JobSpec::of::<Demo, Out>(&["a"], "S.", "H.", "dir/page"),
            JobSpec::of::<Demo, Out>(&["a"], "S.", "H.", "page.md"),
        ];
        for draft in cases {
            assert!(draft.finish().is_err());
        }
    }

    #[test]
    fn a_hint_for_a_missing_parameter_or_a_path_that_is_not_text_is_refused() {
        let error = draft().path_param("nope").finish().unwrap_err();
        assert!(error.0.contains("no parameter `nope`"), "{error}");
        let error = draft().param_help("nope", "x").finish().unwrap_err();
        assert!(error.0.contains("`nope`"), "{error}");
        let error = draft().path_param("count").finish().unwrap_err();
        assert!(error.0.contains("not text"), "{error}");
    }

    #[test]
    fn a_required_parameter_must_be_seen_by_every_face_that_shows_the_job() {
        #[derive(JsonSchema)]
        #[allow(dead_code)]
        struct Needs {
            /// A word.
            word: String,
        }
        let hidden = JobSpec::of::<Needs, Out>(&["a"], "S.", "H.", "p")
            .param_faces("word", Faces::only(Face::Cli));
        assert!(hidden.clone().finish().unwrap_err().0.contains("hidden"));
        assert!(hidden.faces(Faces::only(Face::Cli)).finish().is_ok());
    }

    #[test]
    fn a_parameter_without_help_is_refused() {
        #[derive(JsonSchema)]
        #[allow(dead_code)]
        struct Bare {
            word: String,
        }
        let error = JobSpec::of::<Bare, Out>(&["a"], "S.", "H.", "p")
            .finish()
            .unwrap_err();
        assert!(error.0.contains("no help"), "{error}");
        let fixed = JobSpec::of::<Bare, Out>(&["a"], "S.", "H.", "p").param_help("word", "A word.");
        assert!(fixed.finish().is_ok());
    }

    #[test]
    fn a_parameter_named_like_a_standard_option_is_refused() {
        #[derive(JsonSchema)]
        #[allow(dead_code)]
        struct Clash {
            /// Clashes with `--json`.
            json: bool,
        }
        let error = JobSpec::of::<Clash, Out>(&["a"], "S.", "H.", "p")
            .finish()
            .unwrap_err();
        assert!(error.0.contains("`json` cannot be the name"), "{error}");
    }

    #[test]
    fn a_request_that_is_not_a_struct_is_refused() {
        let error = JobSpec::of::<u8, Out>(&["a"], "S.", "H.", "p")
            .finish()
            .unwrap_err();
        assert!(
            error.0.contains("job `a`") && error.0.contains("not a struct"),
            "{error}"
        );
    }

    #[test]
    fn an_outcome_that_is_a_bare_value_is_refused() {
        let error = JobSpec::of::<Demo, u8>(&["a"], "S.", "H.", "p")
            .finish()
            .unwrap_err();
        assert!(error.0.contains("outcome must be a struct"), "{error}");
    }

    #[test]
    fn a_spec_says_whether_its_text_is_a_report() {
        assert!(!demo_spec().report);
        assert!(draft().report(true).finish().unwrap().report);
        assert!(!draft().report(true).report(false).finish().unwrap().report);
    }
}
