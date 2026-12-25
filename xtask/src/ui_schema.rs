// SPDX-License-Identifier: GPL-3.0-only

//! `cargo xtask ui-schema`: writes the job descriptions that the front end is built with, or
//! with `--check` fails when they are not what `raul schema` prints now.
//!
//! The front end (`apps/raul-ui/`) is a package of its own and reads nothing outside its folder,
//! so it holds a copy of the document. Its TypeScript types come from that copy, by a script of
//! the package (`pnpm types`), and `pnpm check` compares the two. This task keeps the copy true.
//!
//! The document is also the list of the commands there are, so the task checks the commands that
//! texts name against it (`job_texts`).

use std::collections::BTreeMap;
use std::path::Path;
use std::process::Command;

use anyhow::{Context, Result, bail};
use clap::Args;
use serde_json::Value;

use crate::{git, job_texts};

/// The copy of the document, from the repository root.
const COPY: &str = "apps/raul-ui/src/service/jobs.json";
/// How to bring the front end up to date.
const FIX: &str =
    "Run `cargo xtask ui-schema`, then `pnpm types` in apps/raul-ui, and commit both files.";

/// Arguments of `cargo xtask ui-schema`.
#[derive(Debug, Args)]
pub struct UiSchemaArgs {
    /// Do not write; fail when the copy is not what `raul schema` prints.
    #[arg(long)]
    check: bool,
}

/// What `raul schema` prints in this checkout.
fn exported(root: &Path) -> Result<String> {
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let output = Command::new(cargo)
        .args(["run", "--quiet", "--locked", "-p", "raul", "--", "schema"])
        .current_dir(root)
        .output()
        .context("cannot run cargo")?;
    if !output.status.success() {
        bail!(
            "`raul schema` failed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        );
    }
    String::from_utf8(output.stdout).context("`raul schema` did not print UTF-8")
}

/// The document as the copy has it: one line for each part of a job. In the wide layout of `raul schema` it would be over
/// the size that `cargo xtask guard` allows, and in one line a diff would not show which part changed.
fn laid_out(exported: &str) -> Result<String> {
    /// The document, the list of jobs and a job.
    const OPEN: usize = 3;
    fn put(value: &Value, depth: usize, out: &mut String) {
        let indent = "  ".repeat(depth + 1);
        let (ends, items): (_, Vec<(String, &Value)>) = match value {
            Value::Object(map) if depth < OPEN && !map.is_empty() => {
                let key = |key: &String| format!("{}: ", Value::from(key.as_str()));
                (['{', '}'], map.iter().map(|(k, v)| (key(k), v)).collect())
            }
            Value::Array(list) if depth < OPEN && !list.is_empty() => (
                ['[', ']'],
                list.iter().map(|v| (String::new(), v)).collect(),
            ),
            _ => return out.push_str(&value.to_string()),
        };
        out.push(ends[0]);
        for (at, (key, value)) in items.iter().enumerate() {
            out.push_str(if at == 0 { "\n" } else { ",\n" });
            out.push_str(&indent);
            out.push_str(key);
            put(value, depth + 1, out);
        }
        out.push('\n');
        out.push_str(&indent[2..]);
        out.push(ends[1]);
    }
    let document: Value =
        serde_json::from_str(exported).context("`raul schema` did not print a JSON document")?;
    let mut out = String::new();
    put(&document, 0, &mut out);
    out.push('\n');
    Ok(out)
}

/// The parts of a document by name: each job, and every other key.
fn parts(document: &Value) -> BTreeMap<String, &Value> {
    let mut found = BTreeMap::new();
    for (key, value) in document.as_object().into_iter().flatten() {
        if key != "jobs" {
            found.insert(format!("`{key}`"), value);
        }
    }
    for job in document["jobs"].as_array().into_iter().flatten() {
        let name = job["name"].as_str().unwrap_or("without a name");
        found.insert(format!("job `{name}`"), job);
    }
    found
}

/// Whether a document lists jobs and each has a name, which all that reads the copy relies on.
fn has_named_jobs(document: &Value) -> bool {
    document["jobs"]
        .as_array()
        .is_some_and(|jobs| jobs.iter().all(|job| job["name"].is_string()))
}

/// What differs between the copy and what `raul schema` prints, in words; empty when they are the
/// same text. Both have the layout of the copy.
fn differences(copy: &str, exported: &str) -> Result<Vec<String>> {
    if copy == exported {
        return Ok(Vec::new());
    }
    let new: Value =
        serde_json::from_str(exported).context("`raul schema` did not print a JSON document")?;
    if !has_named_jobs(&new) {
        bail!("`raul schema` did not print a list of jobs that have names");
    }
    let Ok(old) = serde_json::from_str::<Value>(copy) else {
        return Ok(vec![
            "the copy is missing or is no JSON document".to_owned(),
        ]);
    };
    let (old, new) = (parts(&old), parts(&new));
    let mut found = Vec::new();
    for (name, value) in &new {
        match old.get(name) {
            None => found.push(format!("{name} is new")),
            Some(before) if before != value => found.push(format!("{name} changed")),
            Some(_) => {}
        }
    }
    for name in old.keys().filter(|name| !new.contains_key(*name)) {
        found.push(format!("{name} is gone"));
    }
    if found.is_empty() {
        found.push("only the layout of the text differs".to_owned());
    }
    Ok(found)
}

/// Writes or checks the copy, and checks the commands that texts name.
pub fn run(args: &UiSchemaArgs) -> Result<()> {
    let root = git::root()?;
    let exported = laid_out(&exported(&root)?)?;
    let path = root.join(COPY);
    let copy = std::fs::read_to_string(&path).unwrap_or_default();
    let found = differences(&copy, &exported)?;
    let mut problems = Vec::new();
    if args.check && !found.is_empty() {
        problems.push(format!(
            "{COPY} is out of date: {}. {FIX}",
            found.join(", ")
        ));
    } else if !found.is_empty() {
        std::fs::write(&path, &exported).with_context(|| format!("cannot write {COPY}"))?;
        println!("{COPY}: {}", found.join(", "));
        println!("Now run `pnpm types` in apps/raul-ui.");
    }
    let document = serde_json::from_str(&exported).context("the document is no JSON")?;
    let wrong = job_texts::check(&root, &git::tracked_paths(&root)?, &document);
    if !wrong.is_empty() {
        problems.push(format!(
            "these texts name a command that `raul` does not have:\n  {}",
            wrong.join("\n  ")
        ));
    }
    if !problems.is_empty() {
        bail!("{}", problems.join("\n"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn text(value: &Value) -> String {
        format!("{}\n", serde_json::to_string_pretty(value).unwrap())
    }

    fn document(jobs: &[(&str, &str)]) -> String {
        let jobs: Vec<Value> = jobs
            .iter()
            .map(|(name, summary)| json!({"name": name, "summary": summary}))
            .collect();
        text(&json!({"jobs": jobs, "run_event": {"title": "RunEvent"}}))
    }

    #[test]
    fn the_same_text_has_no_difference() {
        let same = document(&[("demo", "One.")]);
        assert_eq!(differences(&same, &same).unwrap(), Vec::<String>::new());
    }

    #[test]
    fn a_difference_names_each_job_that_is_new_changed_or_gone() {
        let old = document(&[("changed", "One."), ("gone", "Two."), ("same", "Three.")]);
        let new = document(&[("changed", "Else."), ("new", "Four."), ("same", "Three.")]);
        assert_eq!(
            differences(&old, &new).unwrap(),
            [
                "job `changed` changed",
                "job `new` is new",
                "job `gone` is gone"
            ]
        );
    }

    #[test]
    fn a_change_outside_the_jobs_is_named_by_its_key() {
        let old = text(&json!({"jobs": [], "run_event": {"title": "Old"}}));
        let new = text(&json!({"jobs": [], "run_event": {"title": "New"}}));
        assert_eq!(differences(&old, &new).unwrap(), ["`run_event` changed"]);
    }

    #[test]
    fn a_missing_or_broken_copy_and_another_layout_are_differences() {
        let new = document(&[("demo", "One.")]);
        for copy in ["", "{"] {
            assert_eq!(
                differences(copy, &new).unwrap(),
                ["the copy is missing or is no JSON document"]
            );
        }
        let packed = serde_json::from_str::<Value>(&new).unwrap().to_string();
        assert_eq!(
            differences(&packed, &new).unwrap(),
            ["only the layout of the text differs"]
        );
    }

    #[test]
    fn the_copy_has_one_line_for_each_part_of_a_job() {
        let document = json!({
            "jobs": [{"name": "demo", "params": [{"name": "a"}, "b \"c\""]}, {"name": "empty"}],
            "none": [],
            "run_event": {"title": "RunEvent", "type": {}},
        });
        let laid = laid_out(&document.to_string()).unwrap();
        assert_eq!(serde_json::from_str::<Value>(&laid).unwrap(), document);
        assert_eq!(
            laid,
            r#"{
  "jobs": [
    {
      "name": "demo",
      "params": [{"name":"a"},"b \"c\""]
    },
    {
      "name": "empty"
    }
  ],
  "none": [],
  "run_event": {
    "title": "RunEvent",
    "type": {}
  }
}
"#
        );
        assert!(laid_out("warning: no").is_err());
    }

    #[test]
    fn an_export_that_is_no_document_is_an_error() {
        for exported in [
            "warning: no\n",
            "{}",
            r#"{"jobs": {}}"#,
            r#"{"jobs": [{"summary": "No name."}]}"#,
        ] {
            assert!(differences("", exported).is_err(), "{exported}");
        }
    }
}
