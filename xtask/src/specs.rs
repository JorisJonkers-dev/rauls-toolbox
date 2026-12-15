// SPDX-License-Identifier: GPL-3.0-only

//! `cargo xtask specs check`: the rules of `specs/README.md` and docs/research-method.md for
//! behaviour specs, observation requests and the register of analysis requests.
//!
//! The check sees files only. It cannot see what someone has read; it makes sure that every
//! claim says where it came from, and that what it names exists and allows the claim.

use std::collections::{BTreeMap, BTreeSet};

use anyhow::{Result, bail};
use clap::{Args, Subcommand};

use crate::git;

/// Arguments of `cargo xtask specs`.
#[derive(Debug, Args)]
pub struct SpecsArgs {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Check every tracked file under `specs/`.
    Check,
}

const SPECS: &str = "specs/";
const OBSERVATIONS: &str = "specs/observations/";
const ANALYSIS: &str = "specs/analysis-requests/";

/// The fields every claim carries, in the order of the template.
const CLAIM_FIELDS: &[&str] = &[
    "claim",
    "tag",
    "source",
    "method",
    "tried",
    "date",
    "by",
    "confidence",
    "falsified-by",
];

const OBSERVATION_STATUS: &[&str] = &["open", "running", "done", "refuted", "withdrawn"];
const ANALYSIS_STATUS: &[&str] = &[
    "requested",
    "approved",
    "refused",
    "withdrawn",
    "done",
    "retired",
];
const VALUE_TYPES: &[&str] = &[
    "int", "float", "bool", "id", "enum", "count", "order", "duration",
];

/// The front matter of a file: the `key: value` lines between the first two `---` lines.
fn front_matter(text: &str) -> Option<BTreeMap<&str, &str>> {
    let mut lines = text.lines();
    if lines.next()?.trim() != "---" {
        return None;
    }
    let mut fields = BTreeMap::new();
    for line in lines {
        if line.trim() == "---" {
            return Some(fields);
        }
        if let Some((key, value)) = line.split_once(':') {
            fields.insert(key.trim(), value.trim());
        }
    }
    None
}

/// A field that is present and says something.
fn filled<'a>(fields: &BTreeMap<&str, &'a str>, key: &str) -> Option<&'a str> {
    fields
        .get(key)
        .copied()
        .filter(|value| !value.is_empty() && *value != "none" && *value != "[]")
}

/// Whether a path ends in one of the extensions.
pub fn has_extension(path: &str, extensions: &[&str]) -> bool {
    std::path::Path::new(path)
        .extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| extensions.contains(&extension))
}

/// The file name without `.md`.
fn stem(path: &str) -> &str {
    let name = path.rsplit('/').next().unwrap_or(path);
    name.strip_suffix(".md").unwrap_or(name)
}

/// The text without HTML comments, line numbers kept.
fn without_comments(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find("<!--") {
        out.push_str(&rest[..start]);
        let end = rest[start..]
            .find("-->")
            .map_or(rest.len(), |end| start + end + 3);
        out.extend(rest[start..end].chars().filter(|c| *c == '\n'));
        rest = &rest[end..];
    }
    out.push_str(rest);
    out
}

/// Whether a line of prose has the shape of a C statement or of an assembly instruction.
fn looks_like_code(line: &str) -> bool {
    let line = line.trim();
    if line.starts_with('|') || line.starts_with('#') {
        return false;
    }
    let body = line.trim_start_matches(['-', '*', ' ']);
    let c_statement = (body.ends_with(';') && (body.contains('(') || body.contains('=')))
        || body.ends_with('{')
        || body == "}"
        || ["if (", "for (", "while (", "switch (", "else {"]
            .iter()
            .any(|start| body.starts_with(start));
    let mut words = body.split_whitespace();
    let assembly = matches!(
        words.next(),
        Some(
            "mov"
                | "push"
                | "pop"
                | "call"
                | "jmp"
                | "jz"
                | "jnz"
                | "je"
                | "jne"
                | "lea"
                | "cmp"
                | "test"
                | "xor"
                | "ret"
                | "fld"
                | "fstp"
        )
    ) && words.next().is_none_or(|operand| {
        let operand = operand.trim_end_matches(',');
        operand.starts_with('[')
            || operand.starts_with("0x")
            || matches!(
                operand,
                "eax" | "ebx" | "ecx" | "edx" | "esi" | "edi" | "ebp" | "esp" | "dword" | "byte"
            )
    });
    c_statement || assembly
}

/// Refuses code blocks and code-shaped lines: a spec is plain language.
fn check_code_shape(path: &str, text: &str, problems: &mut Vec<String>) {
    for (index, line) in without_comments(text).lines().enumerate() {
        let number = index + 1;
        if line.trim_start().starts_with("```") || line.trim_start().starts_with("~~~") {
            problems.push(format!(
                "{path}:{number}: a code block. A spec holds no code or pseudocode; say it in a \
                 sentence or in plain arithmetic"
            ));
        } else if looks_like_code(line) {
            problems.push(format!(
                "{path}:{number}: this line has the shape of code. Say it in a sentence"
            ));
        }
    }
}

/// What the other files need to know about an observation request.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
struct Observation {
    status: String,
    provisional: bool,
    reproduced: bool,
}

/// The types in the "Recorded values" table.
fn recorded_types(text: &str) -> Vec<String> {
    let mut types = Vec::new();
    let mut in_section = false;
    for line in without_comments(text).lines() {
        if let Some(title) = line.strip_prefix("## ") {
            in_section = title.trim() == "Recorded values";
        } else if in_section && line.trim_start().starts_with('|') {
            let cells: Vec<&str> = line.trim().trim_matches('|').split('|').collect();
            if let Some(kind) = cells.get(1).map(|cell| cell.trim())
                && kind != "Type"
                && !kind.starts_with("---")
            {
                types.push(kind.to_owned());
            }
        }
    }
    types
}

fn check_observation(path: &str, text: &str, problems: &mut Vec<String>) -> Observation {
    let mut refuse = |what: String| problems.push(format!("{path}: {what}"));
    let Some(fields) = front_matter(text) else {
        refuse("no front matter. Copy specs/_templates/observation.md".into());
        return Observation::default();
    };
    let get = |key: &str| fields.get(key).copied().unwrap_or("");
    if get("id") != stem(path) {
        refuse(format!("`id` must be `{}`, the file name", stem(path)));
    }
    let status = get("status");
    if !OBSERVATION_STATUS.contains(&status) {
        refuse(format!(
            "`status: {status}` is not one of {OBSERVATION_STATUS:?}"
        ));
    }
    let rung = get("rung");
    if !matches!(rung, "2" | "3") {
        refuse("`rung` must be 2 or 3".into());
    }
    let class = get("oracle-class");
    if !matches!(class, "A" | "B" | "none") {
        refuse("`oracle-class` must be A, B or none".into());
    }
    let provisional = get("provisional");
    if !matches!(provisional, "yes" | "no") {
        refuse("`provisional` must be yes or no".into());
    }
    if rung == "2" && class != "none" {
        refuse("`oracle-class` is `none` on rung 2: no game runs".into());
    }
    if provisional == "yes" && class != "B" {
        refuse("only a class B capture can be provisional (ADR 0040)".into());
    }
    let types = recorded_types(text);
    for kind in &types {
        if !VALUE_TYPES.contains(&kind.as_str()) {
            refuse(format!(
                "recorded value type `{kind}` does not exist; the types are {VALUE_TYPES:?}"
            ));
        }
    }
    if class == "B" && types.iter().any(|kind| kind == "duration") {
        refuse(
            "a timing (type `duration`) is recorded on oracle class A only (ADR 0040). Leave the \
             request `open` until a class A machine exists"
                .into(),
        );
    }
    if matches!(status, "done" | "refuted") {
        let mut required = vec!["game", "language", "capture"];
        if rung == "3" {
            required.extend(["oracle-class", "extender", "scenario"]);
        }
        for key in required {
            if filled(&fields, key).is_none() {
                refuse(format!("`{key}` must be filled for status `{status}`"));
            }
        }
        let count: u32 = get("runs").parse().unwrap_or(0);
        let least = if rung == "3" { 3 } else { 1 };
        if count < least {
            refuse(format!(
                "`runs` must be at least {least} for status `{status}`"
            ));
        }
    }
    Observation {
        status: status.to_owned(),
        provisional: provisional == "yes",
        reproduced: filled(&fields, "reproduced-by").is_some(),
    }
}

/// Checks one analysis request and returns its status.
fn check_analysis(path: &str, text: &str, problems: &mut Vec<String>) -> String {
    let mut refuse = |what: String| problems.push(format!("{path}: {what}"));
    let Some(fields) = front_matter(text) else {
        refuse("no front matter. Copy specs/_templates/analysis-request.md".into());
        return String::new();
    };
    let get = |key: &str| fields.get(key).copied().unwrap_or("");
    if get("id") != stem(path) {
        refuse(format!("`id` must be `{}`, the file name", stem(path)));
    }
    let status = get("status");
    if !ANALYSIS_STATUS.contains(&status) {
        refuse(format!(
            "`status: {status}` is not one of {ANALYSIS_STATUS:?}"
        ));
    }
    if !matches!(get("executable"), "gog" | "steam") {
        refuse("`executable` must be gog or steam".into());
    }
    let mut required: Vec<&str> = Vec::new();
    if matches!(status, "approved" | "done" | "retired") {
        required.extend(["approved-by", "approved-on"]);
    }
    if matches!(status, "done" | "retired") {
        required.extend(["analyst", "reviewed-by", "closed-on"]);
        if get("analyst") == get("reviewed-by") {
            refuse("`reviewed-by` may not be the analyst".into());
        }
    }
    if status == "retired" {
        required.push("retired-by");
    }
    for key in required {
        if filled(&fields, key).is_none() {
            refuse(format!("`{key}` must be filled for status `{status}`"));
        }
    }
    status.to_owned()
}

/// The claims of a spec: number, line, and the fields under the heading.
fn claims(text: &str) -> Vec<(String, usize, BTreeMap<String, String>)> {
    let mut out: Vec<(String, usize, BTreeMap<String, String>)> = Vec::new();
    let mut in_claims = false;
    for (index, line) in without_comments(text).lines().enumerate() {
        if let Some(title) = line.strip_prefix("## ") {
            in_claims = title.trim() == "Claims";
        } else if !in_claims {
        } else if let Some(number) = line.strip_prefix("### ") {
            out.push((number.trim().to_owned(), index + 1, BTreeMap::new()));
        } else if let Some((key, value)) = line
            .trim_start()
            .strip_prefix("- ")
            .and_then(|field| field.split_once(':'))
            && let Some(claim) = out.last_mut()
        {
            claim
                .2
                .insert(key.trim().to_owned(), value.trim().to_owned());
        }
    }
    out
}

fn check_claim(
    at: &str,
    fields: &BTreeMap<String, String>,
    observations: &BTreeMap<String, Observation>,
    analyses: &BTreeMap<String, String>,
    problems: &mut Vec<String>,
) {
    let mut refuse = |what: String| problems.push(format!("{at}: {what}"));
    for key in CLAIM_FIELDS {
        if fields.get(*key).is_none_or(String::is_empty) {
            refuse(format!("field `{key}` is missing"));
        }
    }
    let get = |key: &str| fields.get(key).map_or("", String::as_str);
    let (tag, source, confidence) = (get("tag"), get("source"), get("confidence"));
    if !matches!(confidence, "high" | "medium" | "low") {
        refuse("`confidence` must be high, medium or low".into());
    }
    match tag {
        "documented" => {
            if !source.starts_with("https://") {
                refuse("tag `documented` needs `source:` with the https address of public documentation".into());
            }
        }
        "observed" => match source
            .strip_prefix("observation:")
            .map(|id| observations.get(id))
        {
            Some(Some(observation)) => {
                if observation.status != "done" {
                    refuse(format!(
                        "`{source}` has status `{}`; an observed claim needs `done`",
                        observation.status
                    ));
                }
                if confidence == "high" && (observation.provisional || !observation.reproduced) {
                    refuse(format!(
                        "confidence `high` needs `{source}` to be repeated (`reproduced-by`) and \
                         not provisional"
                    ));
                }
            }
            Some(None) => refuse(format!("`{source}` names no file in {OBSERVATIONS}")),
            None => refuse("tag `observed` needs `source: observation:<id>`".into()),
        },
        "analysed" => match source.strip_prefix("analysis:").map(|id| analyses.get(id)) {
            Some(Some(status)) => {
                if !matches!(status.as_str(), "approved" | "done") {
                    refuse(format!(
                        "`{source}` has status `{status}`; an analysed claim needs a request the \
                         owner approved"
                    ));
                }
            }
            Some(None) => refuse(format!("`{source}` names no file in {ANALYSIS}")),
            None => refuse("tag `analysed` needs `source: analysis:<id>`".into()),
        },
        "hypothesis" => {
            if source != "none" && !source.starts_with("lead:") {
                refuse("tag `hypothesis` needs `source: none` or `source: lead:<...>`".into());
            }
            if confidence != "low" {
                refuse("a hypothesis is always confidence `low`".into());
            }
        }
        other => refuse(format!(
            "`tag: {other}` is not documented, observed, analysed or hypothesis (rule 6)"
        )),
    }
}

fn check_spec(
    path: &str,
    text: &str,
    observations: &BTreeMap<String, Observation>,
    analyses: &BTreeMap<String, String>,
    problems: &mut Vec<String>,
) {
    match front_matter(text) {
        None => problems.push(format!(
            "{path}: no front matter. Copy specs/_templates/spec.md"
        )),
        Some(fields) => {
            if fields.get("topic").copied() != Some(stem(path)) {
                problems.push(format!(
                    "{path}: `topic` must be `{}`, the file name",
                    stem(path)
                ));
            }
            if !matches!(fields.get("status").copied(), Some("draft" | "reviewed")) {
                problems.push(format!("{path}: `status` must be draft or reviewed"));
            }
        }
    }
    let mut seen = BTreeSet::new();
    for (number, line, fields) in claims(text) {
        let at = format!("{path}:{line}");
        let digits = number.strip_prefix('C').unwrap_or("");
        if digits.is_empty() || !digits.bytes().all(|byte| byte.is_ascii_digit()) {
            problems.push(format!("{at}: a claim heading is `### C<number>`"));
        }
        if !seen.insert(number.clone()) {
            problems.push(format!("{at}: claim `{number}` appears twice"));
        }
        check_claim(&at, &fields, observations, analyses, problems);
    }
}

/// Checks the files under `specs/`, given as `(path, text)`, and returns the problems.
pub fn check(files: &[(String, String)]) -> Vec<String> {
    let mut problems = Vec::new();
    let checked: Vec<&(String, String)> = files
        .iter()
        .filter(|(path, _)| {
            path.starts_with(SPECS)
                && has_extension(path, &["md"])
                && !path.starts_with("specs/_templates/")
                && !path.ends_with("README.md")
        })
        .collect();
    let (mut observations, mut analyses) = (BTreeMap::new(), BTreeMap::new());
    for (path, text) in &checked {
        if path.starts_with(OBSERVATIONS) {
            let observation = check_observation(path, text, &mut problems);
            observations.insert(stem(path).to_owned(), observation);
        } else if path.starts_with(ANALYSIS) {
            let status = check_analysis(path, text, &mut problems);
            analyses.insert(stem(path).to_owned(), status);
        }
    }
    for (path, text) in &checked {
        check_code_shape(path, text, &mut problems);
        if path.starts_with(OBSERVATIONS) || path.starts_with(ANALYSIS) {
            continue;
        }
        if path[SPECS.len()..].matches('/').count() == 1 {
            check_spec(path, text, &observations, &analyses, &mut problems);
        } else {
            problems.push(format!(
                "{path}: a spec lives at specs/<system>/<topic>.md (specs/README.md)"
            ));
        }
    }
    problems
}

/// Reads the tracked files under `specs/` and checks them.
pub fn check_tracked() -> Result<Vec<String>> {
    let root = git::root()?;
    let files: Vec<(String, String)> = git::tracked_paths(&root)?
        .into_iter()
        .filter(|path| path.starts_with(SPECS))
        .filter_map(|path| {
            let text = std::fs::read_to_string(root.join(&path)).ok()?;
            Some((path, text))
        })
        .collect();
    Ok(check(&files))
}

/// Runs `cargo xtask specs check`.
pub fn run(args: &SpecsArgs) -> Result<()> {
    let Command::Check = args.command;
    let problems = check_tracked()?;
    if problems.is_empty() {
        return Ok(());
    }
    for problem in &problems {
        eprintln!("refused: {problem}");
    }
    bail!("{} problem(s) in specs/", problems.len());
}

#[cfg(test)]
mod tests {
    use super::*;

    fn observation(
        id: &str,
        class: &str,
        provisional: &str,
        kind: &str,
        by: &str,
    ) -> (String, String) {
        (
            format!("specs/observations/{id}.md"),
            format!(
                "---\nid: {id}\nspec: combat/damage\nrung: 3\nstatus: done\ngame: gog 1.0\n\
                 oracle-class: {class}\nprovisional: {provisional}\nextender: x 1\nlanguage: en\n\
                 mods: none\nscenario: s1\ncapture: h1\nruns: 3\nreproduced-by: {by}\n---\n\n\
                 # Observation\n\n## Recorded values\n\n| Name | Type | Unit | Meaning |\n\
                 | --- | --- | --- | --- |\n| v | {kind} | points | A value |\n"
            ),
        )
    }

    fn analysis(id: &str, status: &str) -> (String, String) {
        (
            format!("specs/analysis-requests/{id}.md"),
            format!(
                "---\nid: {id}\nspec: combat/damage\nstatus: {status}\nexecutable: gog\n\
                 approved-by: owner\napproved-on: 2026-12-13\nanalyst: none\nreviewed-by: none\n\
                 closed-on: none\nretired-by: none\n---\n\n# Analysis request\n"
            ),
        )
    }

    fn spec(tag: &str, source: &str, confidence: &str) -> (String, String) {
        (
            "specs/combat/damage.md".to_owned(),
            format!(
                "---\ntopic: damage\nsystem: combat\nstatus: draft\n---\n\n# Damage\n\n## Claims\n\n\
                 ### C1\n\n- claim: Damage is base times a factor of 2.\n- tag: {tag}\n\
                 - source: {source}\n- method: read\n- tried: rung 1\n- date: 2026-12-13\n\
                 - by: someone\n- confidence: {confidence}\n- falsified-by: Any other factor.\n"
            ),
        )
    }

    fn count(files: &[(String, String)]) -> usize {
        let problems = check(files);
        for problem in &problems {
            eprintln!("{problem}");
        }
        problems.len()
    }

    #[test]
    fn a_claim_needs_a_tag_and_a_source_that_fits_it() {
        let page = "https://docs.example.org/damage";
        assert_eq!(count(&[spec("documented", page, "medium")]), 0);
        assert_eq!(count(&[spec("documented", "a book", "medium")]), 1);
        assert_eq!(count(&[spec("hypothesis", "none", "low")]), 0);
        assert_eq!(
            count(&[spec("hypothesis", "lead:nvforever@abc:a.rs", "low")]),
            0
        );
        assert_eq!(count(&[spec("hypothesis", "none", "medium")]), 1);
        assert_eq!(count(&[spec("guessed", "none", "low")]), 1);
        let untagged = spec("documented", page, "low")
            .1
            .replace("- tag: documented\n", "");
        assert_eq!(count(&[("specs/combat/damage.md".into(), untagged)]), 2);
    }

    #[test]
    fn an_observed_claim_needs_a_finished_observation() {
        let done = observation("o1", "A", "no", "float", "second");
        let claim = spec("observed", "observation:o1", "high");
        assert_eq!(count(&[done.clone(), claim.clone()]), 0);
        assert_eq!(count(std::slice::from_ref(&claim)), 1);
        let open = (
            done.0.clone(),
            done.1.replace("status: done", "status: open"),
        );
        assert_eq!(count(&[open, claim.clone()]), 1);
        // High confidence needs a repeat, and a capture that is not provisional.
        assert_eq!(
            count(&[observation("o1", "A", "no", "float", "none"), claim.clone()]),
            1
        );
        let provisional = observation("o1", "B", "yes", "float", "second");
        assert_eq!(count(&[provisional.clone(), claim]), 1);
        assert_eq!(
            count(&[provisional, spec("observed", "observation:o1", "medium")]),
            0
        );
    }

    #[test]
    fn a_timing_is_never_recorded_on_class_b() {
        assert_eq!(
            count(&[observation("o1", "A", "no", "duration", "none")]),
            0
        );
        assert_eq!(
            count(&[observation("o1", "B", "no", "duration", "none")]),
            1
        );
        assert_eq!(count(&[observation("o1", "B", "yes", "order", "none")]), 0);
    }

    #[test]
    fn an_observation_states_its_oracle_class_and_keeps_to_the_value_types() {
        assert_eq!(count(&[observation("o1", "C", "no", "int", "none")]), 1);
        assert_eq!(count(&[observation("o1", "A", "maybe", "int", "none")]), 1);
        assert_eq!(count(&[observation("o1", "A", "yes", "int", "none")]), 1);
        assert_eq!(count(&[observation("o1", "A", "no", "text", "none")]), 1);
        // A finished observation of the running game names its class and has three runs.
        let (path, text) = observation("o1", "A", "no", "int", "none");
        let unnamed = text.replace("oracle-class: A", "oracle-class: none");
        assert_eq!(count(&[(path.clone(), unnamed)]), 1);
        assert_eq!(
            count(&[(path.clone(), text.replace("runs: 3", "runs: 1"))]),
            1
        );
        assert_eq!(count(&[("specs/observations/other.md".into(), text)]), 1);
    }

    #[test]
    fn an_analysed_claim_needs_a_request_the_owner_approved() {
        let claim = spec("analysed", "analysis:a1", "medium");
        assert_eq!(count(&[analysis("a1", "approved"), claim.clone()]), 0);
        assert_eq!(count(&[analysis("a1", "requested"), claim.clone()]), 1);
        assert_eq!(count(&[analysis("a1", "refused"), claim.clone()]), 1);
        assert_eq!(count(&[claim]), 1);
        // An approved request names who approved it and when.
        let (path, text) = analysis("a1", "approved");
        assert_eq!(
            count(&[(
                path,
                text.replace("approved-by: owner", "approved-by: none")
            )]),
            1
        );
        // A finished request was reviewed by someone who is not the analyst.
        let (path, text) = analysis("a1", "done");
        let closed = text
            .replace("analyst: none", "analyst: ann")
            .replace("closed-on: none", "closed-on: 2026-12-14");
        let same = closed.replace("reviewed-by: none", "reviewed-by: ann");
        let other = closed.replace("reviewed-by: none", "reviewed-by: bob");
        assert_eq!(count(&[(path.clone(), same)]), 1);
        assert_eq!(count(&[(path, other)]), 0);
    }

    #[test]
    fn a_spec_holds_no_code() {
        let (path, text) = spec("hypothesis", "none", "low");
        let with = |extra: &str| vec![(path.clone(), format!("{text}\n{extra}\n"))];
        assert_eq!(count(&with("```c\nint damage;\n```")), 2);
        assert_eq!(count(&with("damage = base * factor(skill);")), 1);
        assert_eq!(count(&with("if (skill > 50) {")), 1);
        assert_eq!(count(&with("mov eax, [ebp+8]")), 1);
        assert_eq!(count(&with("call 0x401000")), 1);
        // Plain language, arithmetic, tables and comments are fine.
        assert_eq!(
            count(&with("Damage is base times 2; armour is subtracted after.")),
            0
        );
        assert_eq!(count(&with("Test the door first, then call the guard.")), 0);
        assert_eq!(count(&with("| a | b; |\n<!-- x = f(y); -->")), 0);
    }

    #[test]
    fn templates_and_readmes_are_skipped_and_a_spec_has_its_place() {
        let skipped = [
            (
                "specs/_templates/spec.md".to_owned(),
                "```\nno front matter\n```".to_owned(),
            ),
            ("specs/README.md".to_owned(), "no front matter".to_owned()),
            ("specs/observations/README.md".to_owned(), "x".to_owned()),
        ];
        assert_eq!(count(&skipped), 0);
        let (_, text) = spec("hypothesis", "none", "low");
        assert_eq!(count(&[("specs/damage.md".into(), text.clone())]), 1);
        assert_eq!(count(&[("specs/combat/other.md".into(), text.clone())]), 1);
        let twice = format!("{text}\n### C1\n\n- claim: x\n");
        assert!(count(&[("specs/combat/damage.md".into(), twice)]) > 1);
    }
}
