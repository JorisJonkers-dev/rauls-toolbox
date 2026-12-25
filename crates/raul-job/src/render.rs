// SPDX-License-Identifier: GPL-3.0-only

//! What a command prints for a finished job, as a pure function.

use std::fmt::Write as _;

use nvbase_jobs::{Failure, Outcome};
use serde_json::{Value, json};

use crate::exit::{ExitCode, Verdict};
use crate::face::Face;
use crate::first::FirstStep;
use crate::job::Done;
use crate::registry::Registry;
use crate::shell::Shell;
use crate::spec::JobSpec;

/// How a command prints.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    /// Text for a person.
    Text,
    /// JSON for a program.
    Json,
}

/// What a command prints and how it exits.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rendered {
    /// For standard output.
    pub stdout: String,
    /// For standard error.
    pub stderr: String,
    /// The exit code.
    pub code: ExitCode,
}

fn with_newline(text: &str) -> String {
    if text.is_empty() || text.ends_with('\n') {
        text.to_owned()
    } else {
        format!("{text}\n")
    }
}

fn error_line(spec: &JobSpec, text: &str) -> String {
    let mut out = String::new();
    for line in text.lines() {
        let _ = writeln!(out, "raul {}: {line}", spec.command());
    }
    out
}

fn error_json(kind: &str, summary: &str, first: Option<&FirstStep<'_>>) -> String {
    let mut error = json!({"kind": kind, "summary": summary});
    if let Some(first) = first {
        error["first"] = json!({"job": first.spec.name, "request": first.request});
    }
    format!("{}\n", json!({ "error": error }))
}

impl Registry {
    /// What the command of `spec`, a job of this registry, prints for `outcome`: as [`render`], and a failure that says
    /// what to do first says it, as a command for the shell of this machine or in the JSON.
    #[must_use]
    pub fn render(
        &self,
        spec: &JobSpec,
        outcome: &Outcome<Done, Failure>,
        format: Format,
    ) -> Rendered {
        let first = match outcome {
            Outcome::Failed(failure) => self.first(failure, Face::Cli),
            _ => None,
        };
        rendered(spec, outcome, format, first.as_ref())
    }
}

/// What `raul <command>` prints for `outcome`. The result of a job goes to standard output; a problem the job found
/// and every failure go to standard error, prefixed with the command, in text, or as one line of JSON. Only a registry
/// knows the job that a failure names as the first one to do; [`Registry::render`] prints that as well.
#[must_use]
pub fn render(spec: &JobSpec, outcome: &Outcome<Done, Failure>, format: Format) -> Rendered {
    rendered(spec, outcome, format, None)
}

fn rendered(
    spec: &JobSpec,
    outcome: &Outcome<Done, Failure>,
    format: Format,
    first: Option<&FirstStep<'_>>,
) -> Rendered {
    let code = ExitCode::of_outcome(outcome);
    let (stdout, stderr) = match (outcome, format) {
        (Outcome::Completed(done), Format::Json) => (pretty(&done.value), String::new()),
        (Outcome::Completed(done), Format::Text)
            if done.verdict == Verdict::Clean || spec.report =>
        {
            (with_newline(&done.text), String::new())
        }
        (Outcome::Completed(done), Format::Text) => {
            let text = if done.text.is_empty() {
                "the job found a problem"
            } else {
                done.text.as_str()
            };
            (String::new(), error_line(spec, text))
        }
        (Outcome::Cancelled, Format::Json) => (
            String::new(),
            error_json("cancelled", "the job was cancelled", None),
        ),
        (Outcome::Cancelled, Format::Text) => (String::new(), error_line(spec, "cancelled")),
        (Outcome::Failed(failure), Format::Json) => (
            String::new(),
            error_json(failure.kind.word(), &failure.summary, first),
        ),
        (Outcome::Failed(failure), Format::Text) => {
            let mut lines = error_line(spec, &failure.to_string());
            if let Some(first) = first {
                // Only its first line has the command in front, so that the line to paste stands alone.
                let _ = writeln!(
                    lines,
                    "raul {}: {}",
                    spec.command(),
                    first.text(Shell::here())
                );
            }
            (String::new(), lines)
        }
    };
    Rendered {
        stdout,
        stderr,
        code,
    }
}

fn pretty(value: &Value) -> String {
    format!(
        "{}\n",
        serde_json::to_string_pretty(value).unwrap_or_default()
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::spec::fixtures::demo_spec;

    fn done(text: &str, verdict: Verdict) -> Outcome<Done, Failure> {
        Outcome::Completed(Done {
            value: json!({"found": 1}),
            text: text.to_owned(),
            verdict,
        })
    }

    #[test]
    fn a_clean_result_is_text_on_stdout_with_one_newline() {
        let spec = demo_spec();
        let out = render(&spec, &done("one\ntwo", Verdict::Clean), Format::Text);
        assert_eq!(
            out,
            Rendered {
                stdout: "one\ntwo\n".to_owned(),
                stderr: String::new(),
                code: ExitCode::Ok
            }
        );
        let out = render(&spec, &done("one\n", Verdict::Clean), Format::Text);
        assert_eq!(out.stdout, "one\n");
        let out = render(&spec, &done("", Verdict::Clean), Format::Text);
        assert_eq!(out.stdout, "");
    }

    #[test]
    fn a_problem_is_on_stderr_by_line_with_the_command_and_exits_with_its_code() {
        let spec = demo_spec();
        let out = render(&spec, &done("a\nb", Verdict::Problem), Format::Text);
        assert_eq!(out.stdout, "");
        assert_eq!(out.stderr, "raul demo run: a\nraul demo run: b\n");
        assert_eq!(out.code, ExitCode::Problem);
        let out = render(&spec, &done("x", Verdict::Unverified), Format::Text);
        assert_eq!(out.code, ExitCode::VerificationFailed);
        let out = render(&spec, &done("", Verdict::Problem), Format::Text);
        assert_eq!(out.stderr, "raul demo run: the job found a problem\n");
    }

    #[test]
    fn json_is_the_value_pretty_printed_on_stdout_whatever_the_verdict() {
        let spec = demo_spec();
        for verdict in [Verdict::Clean, Verdict::Problem] {
            let out = render(&spec, &done("t", verdict), Format::Json);
            assert_eq!(out.stdout, "{\n  \"found\": 1\n}\n");
            assert_eq!(out.stderr, "");
        }
        assert_eq!(
            render(&spec, &done("t", Verdict::Problem), Format::Json).code,
            ExitCode::Problem
        );
    }

    #[test]
    fn a_failure_is_one_line_on_stderr_in_both_formats() {
        let spec = demo_spec();
        let failed: Outcome<Done, Failure> = Outcome::Failed(Failure::refused("no way"));
        let out = render(&spec, &failed, Format::Text);
        assert_eq!(
            out,
            Rendered {
                stdout: String::new(),
                stderr: "raul demo run: refused: no way\n".to_owned(),
                code: ExitCode::Refused
            }
        );
        let out = render(&spec, &failed, Format::Json);
        assert_eq!(out.stdout, "");
        assert_eq!(
            out.stderr,
            "{\"error\":{\"kind\":\"refused\",\"summary\":\"no way\"}}\n"
        );
        assert_eq!(out.code, ExitCode::Refused);
    }

    #[test]
    fn a_failure_with_a_first_job_ends_with_a_line_to_paste_and_the_json_has_the_job() {
        let registry = crate::first::fixtures::registry();
        let spec = demo_spec();
        let failure =
            Failure::refused("no file").with_first("files_move", json!({"from": "a", "to": "b"}));
        let failed: Outcome<Done, Failure> = Outcome::Failed(failure);
        let out = registry.render(&spec, &failed, Format::Text);
        assert_eq!(
            out,
            Rendered {
                stdout: String::new(),
                stderr: "raul demo run: refused: no file\nraul demo run: do this first:\n  \
                         raul files move --from a --to b\n"
                    .to_owned(),
                code: ExitCode::Refused
            }
        );
        let out = registry.render(&spec, &failed, Format::Json);
        assert_eq!(
            serde_json::from_str::<Value>(&out.stderr).unwrap(),
            json!({"error": {
                "kind": "refused",
                "summary": "no file",
                "first": {"job": "files_move", "request": {"from": "a", "to": "b"}},
            }})
        );
        // A job that is not there is not named.
        let failed = Outcome::Failed(Failure::refused("no").with_first("gone", json!({})));
        assert_eq!(
            registry.render(&spec, &failed, Format::Text),
            render(&spec, &failed, Format::Text)
        );
        let clean = done("one", Verdict::Clean);
        assert_eq!(registry.render(&spec, &clean, Format::Text).stdout, "one\n");
    }

    #[test]
    fn a_cancelled_job_says_so_and_exits_failed() {
        let spec = demo_spec();
        let out = render(&spec, &Outcome::Cancelled, Format::Text);
        assert_eq!(out.stderr, "raul demo run: cancelled\n");
        assert_eq!(out.code, ExitCode::Failed);
        let out = render(&spec, &Outcome::Cancelled, Format::Json);
        assert_eq!(
            out.stderr,
            "{\"error\":{\"kind\":\"cancelled\",\"summary\":\"the job was cancelled\"}}\n"
        );
        assert_eq!(out.stdout, "");
    }

    #[test]
    fn the_text_of_a_report_is_on_stdout_also_when_it_found_a_problem() {
        let spec = crate::JobSpec::of::<crate::spec::fixtures::Demo, crate::spec::fixtures::Out>(
            &["demo", "report"],
            "S.",
            "H.",
            "p",
        )
        .report(true)
        .finish()
        .unwrap();
        for (verdict, code) in [
            (Verdict::Problem, ExitCode::Problem),
            (Verdict::Unverified, ExitCode::VerificationFailed),
            (Verdict::Clean, ExitCode::Ok),
        ] {
            let out = render(&spec, &done("a\nb", verdict), Format::Text);
            assert_eq!(
                out,
                Rendered {
                    stdout: "a\nb\n".to_owned(),
                    stderr: String::new(),
                    code
                }
            );
        }
        // A failure is still a message on standard error.
        let failed: Outcome<Done, Failure> = Outcome::Failed(Failure::refused("no"));
        assert_eq!(render(&spec, &failed, Format::Text).stdout, "");
    }
}
