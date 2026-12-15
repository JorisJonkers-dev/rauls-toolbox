// SPDX-License-Identifier: GPL-3.0-only

//! What a command prints for a finished job, as a pure function.

use std::fmt::Write as _;

use nvbase_jobs::{Failure, Outcome};
use serde_json::{Value, json};

use crate::exit::{ExitCode, Verdict};
use crate::job::Done;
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

fn error_json(kind: &str, summary: &str) -> String {
    format!("{}\n", json!({"error": {"kind": kind, "summary": summary}}))
}

/// What `raul <command>` prints for `outcome`. The result of a job goes to standard output; a problem the job found
/// and every failure go to standard error, prefixed with the command, in text, or as one line of JSON.
#[must_use]
pub fn render(spec: &JobSpec, outcome: &Outcome<Done, Failure>, format: Format) -> Rendered {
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
            error_json("cancelled", "the job was cancelled"),
        ),
        (Outcome::Cancelled, Format::Text) => (String::new(), error_line(spec, "cancelled")),
        (Outcome::Failed(failure), Format::Json) => (
            String::new(),
            error_json(failure.kind.word(), &failure.summary),
        ),
        (Outcome::Failed(failure), Format::Text) => {
            (String::new(), error_line(spec, &failure.to_string()))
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
