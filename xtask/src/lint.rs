// SPDX-License-Identifier: GPL-3.0-only

//! `cargo xtask lint`: the file rules of docs/PLAN.md, section 9, and the crate rules of
//! section 8.

use std::collections::BTreeSet;
use std::path::Path;

use anyhow::{Result, bail};

use crate::areas::{self, Areas};
use crate::deps::Family;
use crate::{form_ids, git, meta, specs, test_rules, workflows};

/// A hand-written Rust file may not be longer than this.
const MAX_LINES: usize = 1500;
/// From this length on, a Rust file gets a warning.
const WARN_LINES: usize = 800;

/// File names that are refused anywhere: each is a hand-kept central list or a status page
/// that every change would have to edit.
const BANNED_NAMES: &[&str] = &[
    "CHANGELOG.md",
    "STATUS.md",
    "PROGRESS.md",
    "TODO.md",
    "scenarios.toml",
    "DECISIONS.md",
];

/// The header every source file starts with.
const SPDX: &str = "SPDX-License-Identifier: GPL-3.0-only";

/// The key of a licence line, whatever licence it names.
const SPDX_KEY: &str = "SPDX-License-Identifier: ";

/// Checks that a crate sits where the flat layout puts it
/// (docs/adr/0047-flat-crates-folder.md): `crates/<package-name>` in the root workspace,
/// `engine/crates/<package-name>` in the engine workspace. The `xtask` and `workspace-hack`
/// packages are exempt: they sit at the repository root.
pub fn check_crate_dir(name: &str, dir: &str) -> Result<(), String> {
    let Some(family) = Family::of(name) else {
        return Err(format!("`{name}` fits no crate family"));
    };
    if family == Family::Repository {
        return if dir == name {
            Ok(())
        } else {
            Err(format!(
                "`{name}` lives in `{dir}`: it belongs at the repository root, in `{name}`; \
                 see docs/architecture.md"
            ))
        };
    }
    let expected = if family == Family::Engine {
        format!("engine/crates/{name}")
    } else {
        format!("crates/{name}")
    };
    if dir == expected {
        return Ok(());
    }
    let hint = if family == Family::Engine {
        "an engine crate lives in `engine/crates/`"
    } else {
        "a crate of the root workspace lives in `crates/`, never in `engine/`"
    };
    Err(format!(
        "`{name}` lives in `{dir}`: {hint}, in a folder named like its package; expected \
         `{expected}`; see docs/architecture.md"
    ))
}

/// Whether a file must carry the SPDX header, judged by its path.
fn needs_spdx(path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or(path);
    let extension = name.rsplit_once('.').map(|(_, extension)| extension);
    matches!(extension, Some("rs" | "sh" | "py" | "yml" | "yaml"))
        || (path.starts_with(".agents/hooks/") && extension.is_none())
}

/// The folder of the script function catalogue. Each `*.toml` file in it is a function group.
const SCRIPT_CATALOGUE: &str = "crates/nvdata-script/catalogue/";

/// Checks that every row of a script function group states its evidence, and that only the
/// example group is synthetic. The crate's own parser refuses a row without a source too; this
/// check says so before anything is built.
fn check_catalogue_sources(path: &str, text: &str) -> Vec<String> {
    let mut problems = Vec::new();
    let is_example = path.ends_with("/example.toml");
    let mut row: Option<(usize, bool)> = None;
    let close = |row: Option<(usize, bool)>, problems: &mut Vec<String>| {
        if let Some((line, false)) = row {
            problems.push(format!(
                "{path}:{line}: this function has no `source`. Give the https address of public \
                 documentation or `observation:<id>` (docs/extension-points.md)"
            ));
        }
    };
    for (index, line) in text.lines().enumerate() {
        let line = line.trim();
        if line == "[[function]]" {
            close(row.take(), &mut problems);
            row = Some((index + 1, false));
        } else if let Some(value) = line.strip_prefix("source") {
            let value = value.trim_start();
            if !value.starts_with('=') {
                continue;
            }
            if let Some(row) = row.as_mut() {
                row.1 = true;
            }
            if value.contains("\"synthetic\"") && !is_example {
                problems.push(format!(
                    "{path}:{}: only the example group may be synthetic",
                    index + 1
                ));
            }
        }
    }
    close(row, &mut problems);
    problems
}

/// The mark a seeded file over the line limit carries in its first lines, followed by the date
/// of the seed: `Seeded-Long-File: 2026-12-14`. A file written here never carries it.
const SEEDED_LONG: &str = "Seeded-Long-File: ";

/// Says whether a file carries the dated mark of a seeded file over the line limit.
fn seeded_long(text: &str) -> bool {
    text.lines().take(12).any(|line| {
        line.split_once(SEEDED_LONG).is_some_and(|(_, date)| {
            let date = date.trim().as_bytes();
            date.len() == 10
                && date.iter().enumerate().all(|(index, byte)| {
                    if index == 4 || index == 7 {
                        *byte == b'-'
                    } else {
                        byte.is_ascii_digit()
                    }
                })
        })
    })
}

/// Checks one text file and returns its problems and warnings.
pub fn check_text(path: &str, text: &str) -> (Vec<String>, Vec<String>) {
    let (mut problems, mut warnings) = (Vec::new(), Vec::new());
    if path.starts_with(SCRIPT_CATALOGUE)
        && Path::new(path)
            .extension()
            .is_some_and(|extension| extension == "toml")
    {
        problems.extend(check_catalogue_sources(path, text));
    }
    if workflows::is_workflow(path) {
        problems.extend(workflows::check(path, text));
    }
    // A ported file keeps the licence line its source gave it.
    let ported = text
        .lines()
        .take(12)
        .any(|line| line.contains("Ported-From: "));
    let stated = |line: &str| line.contains(SPDX) || (ported && line.contains(SPDX_KEY));
    if needs_spdx(path) && !text.lines().take(5).any(stated) {
        problems.push(format!("{path}: no `{SPDX}` header in the first lines"));
    }
    if Path::new(path)
        .extension()
        .is_some_and(|extension| extension == "rs")
    {
        let lines = text.lines().count();
        if lines > MAX_LINES && seeded_long(text) {
            warnings.push(format!(
                "{path}: {lines} lines; seeded over the limit of {MAX_LINES}, split it"
            ));
        } else if lines > MAX_LINES {
            problems.push(format!(
                "{path}: {lines} lines; the limit is {MAX_LINES}. Split the file."
            ));
        } else if lines > WARN_LINES {
            warnings.push(format!(
                "{path}: {lines} lines; split it before it reaches {MAX_LINES}"
            ));
        }
    }
    (problems, warnings)
}

/// Checks that a crate root forbids unsafe code, unless its README says why it needs it.
fn check_unsafe(root: &Path, member: &meta::Member) -> Option<String> {
    let dir = root.join(&member.dir);
    let forbids = ["src/lib.rs", "src/main.rs"].iter().any(|file| {
        std::fs::read_to_string(dir.join(file))
            .is_ok_and(|text| text.contains("#![forbid(unsafe_code)]"))
    });
    let explained = std::fs::read_to_string(dir.join("README.md"))
        .is_ok_and(|text| text.to_lowercase().contains("unsafe"));
    let has_readme = dir.join("README.md").is_file();
    if !has_readme {
        return Some(format!("`{}` has no README.md", member.name));
    }
    (!forbids && !explained && member.name != "xtask").then(|| {
        format!("`{}` does not `#![forbid(unsafe_code)]` and its README does not say why it needs unsafe", member.name)
    })
}

/// Runs every lint over the tracked files and both workspaces.
pub fn run() -> Result<()> {
    let root = git::root()?;
    let areas = Areas::load(&root)?;
    let tracked = git::tracked_paths(&root)?;
    let (mut problems, mut warnings) = (Vec::new(), Vec::new());

    for path in areas::unmapped(&areas, &tracked) {
        problems.push(format!("{path}: belongs to no area in areas.toml"));
    }
    for path in &tracked {
        let name = path.rsplit('/').next().unwrap_or(path);
        if BANNED_NAMES.contains(&name) {
            problems.push(format!(
                "{path}: `{name}` is a hand-kept central file; keep one file per entry instead"
            ));
        }
        if let Ok(text) = std::fs::read_to_string(root.join(path)) {
            let (more_problems, more_warnings) = check_text(path, &text);
            problems.extend(more_problems);
            warnings.extend(more_warnings);
        }
    }
    let workspaces = meta::load_all(&root)?;
    let crate_names: BTreeSet<String> = workspaces
        .iter()
        .flat_map(|workspace| workspace.members.iter().map(|member| member.name.clone()))
        .collect();
    let read = |path: &String| {
        let text = std::fs::read_to_string(root.join(path)).ok()?;
        Some((path.clone(), text))
    };
    let fuzz_targets: Vec<(String, String)> = tracked
        .iter()
        .filter(|path| test_rules::is_fuzz_target(path))
        .filter_map(read)
        .collect();
    for manifest in tracked
        .iter()
        .filter(|path| crate::fuzz::is_workspace_manifest(path))
    {
        let dir = manifest.trim_end_matches("/Cargo.toml");
        let text = std::fs::read_to_string(root.join(manifest)).unwrap_or_default();
        let own: Vec<(String, String)> = fuzz_targets
            .iter()
            .filter(|(path, _)| path.starts_with(&format!("{dir}/")))
            .cloned()
            .collect();
        problems.extend(test_rules::check_fuzz_workspace(
            dir,
            &text,
            &crate_names,
            &own,
        ));
    }
    for workspace in &workspaces {
        for member in &workspace.members {
            let manifest = std::fs::read_to_string(root.join(&member.dir).join("Cargo.toml"))
                .unwrap_or_default();
            if let Err(problem) = check_crate_dir(&member.name, &member.dir) {
                problems.push(problem);
            }
            problems.extend(check_unsafe(&root, member));
            let prefix = format!("{}/", member.dir);
            let files: Vec<(String, String)> = tracked
                .iter()
                .filter(|path| path.starts_with(&prefix))
                .filter_map(read)
                .collect();
            problems.extend(test_rules::check_crate(
                &member.name,
                &member.dir,
                &manifest,
                &files,
                &fuzz_targets,
            ));
        }
    }

    problems.extend(crate::roles::check_sources(&root, &workspaces, &tracked));
    for name in crate::roles::seeded(&root, &workspaces) {
        warnings.push(format!(
            "`{name}` is seeded: sort it into a role (docs/architecture.md)"
        ));
    }
    problems.extend(specs::check_tracked()?);
    problems.extend(form_ids::check_tracked(&root, &tracked));
    problems.extend(crate::provenance_rows::check_tracked(&root, &tracked));
    problems.extend(crate::process_ban::check_tracked(&root, &tracked));
    problems.extend(crate::quarantine::check_tracked(&root, &tracked));
    problems.extend(crate::port_marks::check_tracked(&root, &tracked));
    problems.extend(crate::quoted_text::check_tracked(&root, &tracked));

    for warning in &warnings {
        eprintln!("warning: {warning}");
    }
    if problems.is_empty() {
        return Ok(());
    }
    for problem in &problems {
        eprintln!("refused: {problem}");
    }
    bail!("{} lint problem(s)", problems.len());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_crate_sits_in_a_folder_named_like_its_package() {
        assert_eq!(check_crate_dir("nvdata-esm", "crates/nvdata-esm"), Ok(()));
        assert_eq!(
            check_crate_dir("nvplay-contract", "crates/nvplay-contract"),
            Ok(())
        );
        assert_eq!(check_crate_dir("raul", "crates/raul"), Ok(()));
        assert_eq!(check_crate_dir("loot-cli", "crates/loot-cli"), Ok(()));
        assert_eq!(check_crate_dir("xtask", "xtask"), Ok(()));
        assert_eq!(check_crate_dir("workspace-hack", "workspace-hack"), Ok(()));
        assert_eq!(
            check_crate_dir("nvengine-app", "engine/crates/nvengine-app"),
            Ok(())
        );
        assert_eq!(
            check_crate_dir("nvengine", "engine/crates/nvengine"),
            Ok(())
        );
    }

    #[test]
    fn the_old_nested_folders_are_refused() {
        assert!(check_crate_dir("nvdata-esm", "kernel/nvdata/parts/esm").is_err());
        assert!(check_crate_dir("nvmod-core", "mods/nvmod/core").is_err());
        assert!(check_crate_dir("raul", "apps/raul/app").is_err());
        assert!(check_crate_dir("nvdata-esm", "crates/data/nvdata-esm").is_err());
        assert!(check_crate_dir("nvdata-esm", "crates/nvdata-esm/inner").is_err());
        assert!(check_crate_dir("nvengine-app", "engine/app/app").is_err());
        assert!(check_crate_dir("xtask", "tools/xtask").is_err());
        assert!(check_crate_dir("workspace-hack", "crates/workspace-hack").is_err());
    }

    #[test]
    fn the_folder_is_named_like_the_package() {
        assert!(check_crate_dir("nvdata-esm", "crates/nvdata-vfs").is_err());
        assert!(check_crate_dir("nvdata-esm", "crates/esm").is_err());
        assert!(check_crate_dir("raul", "crates/raul-app").is_err());
    }

    #[test]
    fn the_engine_family_is_in_the_engine_workspace_and_no_other_is() {
        assert!(check_crate_dir("nvengine-app", "crates/nvengine-app").is_err());
        assert!(check_crate_dir("nvdata-esm", "engine/crates/nvdata-esm").is_err());
        assert!(check_crate_dir("nvmod-core", "engine/crates/nvmod-core").is_err());
    }

    #[test]
    fn a_name_without_a_family_is_refused() {
        let why = check_crate_dir("mystery-x", "crates/mystery-x").unwrap_err();
        assert!(why.contains("mystery-x") && why.contains("family"));
    }

    #[test]
    fn the_refusal_names_the_crate_the_folder_the_expected_folder_and_the_page() {
        let why = check_crate_dir("nvdata-esm", "kernel/nvdata/parts/esm").unwrap_err();
        assert!(why.contains("nvdata-esm") && why.contains("kernel/nvdata/parts/esm"));
        assert!(why.contains("crates/nvdata-esm"));
        assert!(why.contains("docs/architecture.md"));
    }

    #[test]
    fn source_files_need_the_header_and_documents_do_not() {
        let header = format!("// {SPDX}\n\nfn main() {{}}\n");
        assert_eq!(check_text("a/src/lib.rs", &header).0, Vec::<String>::new());
        assert_eq!(check_text("a/src/lib.rs", "fn main() {}\n").0.len(), 1);
        assert_eq!(
            check_text(".agents/hooks/guard-read", "#!/bin/sh\n")
                .0
                .len(),
            1
        );
        assert_eq!(check_text("README.md", "# Title\n").0, Vec::<String>::new());
    }

    #[test]
    fn a_script_function_row_needs_a_source_and_only_the_example_is_synthetic() {
        let row = |source: &str| format!("origin = \"x\"\n\n[[function]]\nname = \"A\"\n{source}");
        let group = "crates/nvdata-script/catalogue/made_up.toml";
        let example = "crates/nvdata-script/catalogue/example.toml";
        let documented = row("source = \"https://docs.example.org/A\"\n");
        assert_eq!(check_text(group, &documented).0, Vec::<String>::new());
        assert_eq!(check_text(group, &row("")).0.len(), 1);
        assert_eq!(
            check_text(group, &row("source = \"synthetic\"\n")).0.len(),
            1
        );
        assert_eq!(
            check_text(example, &row("source = \"synthetic\"\n")).0,
            Vec::<String>::new()
        );
        // The second row has no source; the first one's does not count for it.
        let two = format!("{documented}\n[[function]]\nname = \"B\"\n");
        assert_eq!(check_text(group, &two).0.len(), 1);
        // Other files are not catalogue files.
        assert_eq!(check_text("a/b.toml", &row("")).0, Vec::<String>::new());
    }

    #[test]
    fn a_ported_file_keeps_the_licence_line_of_its_source() {
        let ported = "// SPDX-License-Identifier: MIT\n// Ported-From: a/b\n";
        assert_eq!(check_text("a/src/lib.rs", ported).0, Vec::<String>::new());
        let ours = "// SPDX-License-Identifier: MIT\n";
        assert_eq!(check_text("a/src/lib.rs", ours).0.len(), 1);
    }

    #[test]
    fn long_rust_files_warn_and_then_fail() {
        let file = |lines: usize| format!("// {SPDX}\n{}", "x\n".repeat(lines));
        assert_eq!(check_text("a.rs", &file(WARN_LINES)).1.len(), 1);
        assert_eq!(check_text("a.rs", &file(MAX_LINES)).0.len(), 1);
        assert_eq!(check_text("a.rs", &file(10)), (Vec::new(), Vec::new()));
    }
}
