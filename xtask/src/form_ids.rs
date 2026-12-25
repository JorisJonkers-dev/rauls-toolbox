// SPDX-License-Identifier: GPL-3.0-only

//! The tripwire of ADR 0049: the narrow form id types stay in their place.
//!
//! - `RawFormId` may appear only in `nvdata-resolve` and in the reader crates `nvdata-esm`, `nvdata-records` and
//!   `nvdata-fos`.
//! - A 32-bit form id type (a tuple struct or alias over `u32` named `FormId`, `FormID`,
//!   `GlobalFormId` or `RefId`) may not appear in the simulation, the engine, the play layer or
//!   the script table, so that a ported piece cannot bring one in.
//!
//! Both are rules about shipped code: test code is not read.

use std::path::Path;

use crate::lint::test_code;

/// The crates that may name `RawFormId`.
const RAW_ALLOWED: &[&str] = &[
    "nvdata-resolve",
    "nvdata-esm",
    "nvdata-fos",
    "nvdata-records",
];

/// The type names that must not be a 32-bit id.
const NARROW_NAMES: &[&str] = &["FormId", "FormID", "GlobalFormId", "RefId"];

const ADR: &str = "docs/adr/0049-no-fixed-limit-on-plugins-and-mods.md";

/// The package a source file belongs to: `crates/<package>/src/...` of the root workspace or
/// `engine/crates/<package>/src/...` of the engine workspace.
fn package_of(path: &str) -> Option<&str> {
    let rest = path
        .strip_prefix("engine/crates/")
        .or_else(|| path.strip_prefix("crates/"))?;
    let (package, tail) = rest.split_once('/')?;
    tail.starts_with("src/").then_some(package)
}

/// Whether the crate is one in which a narrow id type is refused.
fn refuses_narrow_ids(package: &str) -> bool {
    package.starts_with("nvsim-")
        || package == "nvengine"
        || package.starts_with("nvengine-")
        || package.starts_with("nvplay-")
        || package == "nvdata-script"
}

fn is_ident_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// Whether `line` holds `word` as a whole identifier.
fn has_word(line: &str, word: &str) -> bool {
    line.match_indices(word).any(|(at, _)| {
        let before = line[..at].chars().next_back();
        let after = line[at + word.len()..].chars().next();
        !before.is_some_and(is_ident_char) && !after.is_some_and(is_ident_char)
    })
}

/// The text after the keyword `keyword` (a whole word followed by a space) in `line`.
fn after_keyword<'a>(line: &'a str, keyword: &str) -> Option<&'a str> {
    line.match_indices(keyword).find_map(|(at, _)| {
        let before = line[..at].chars().next_back();
        let rest = line[at + keyword.len()..].strip_prefix(char::is_whitespace)?;
        (!before.is_some_and(is_ident_char)).then_some(rest.trim_start())
    })
}

/// The identifier at the start of `text`, and what follows it.
fn split_ident(text: &str) -> (&str, &str) {
    let end = text.find(|c: char| !is_ident_char(c)).unwrap_or(text.len());
    text.split_at(end)
}

/// Removes `pub` and `pub(...)` from the start of a field.
fn strip_visibility(field: &str) -> &str {
    let field = field.trim();
    let Some(rest) = field.strip_prefix("pub") else {
        return field;
    };
    let rest = rest.trim_start();
    match rest.strip_prefix('(') {
        Some(inner) => inner
            .split_once(')')
            .map_or(field, |(_, after)| after.trim()),
        None if field.len() > rest.len() && field[3..].starts_with(char::is_whitespace) => rest,
        None => field,
    }
}

/// The name of a tuple struct over `u32` or of an alias of `u32` declared on this line.
fn narrow_declaration(line: &str) -> Option<&str> {
    let line = line.trim();
    if line.starts_with("//") {
        return None;
    }
    if let Some(rest) = after_keyword(line, "struct") {
        let (name, tail) = split_ident(rest);
        let inner = tail.trim_start().strip_prefix('(')?;
        let field = strip_visibility(inner).split_once(')')?.0;
        return (field.trim().trim_end_matches(',').trim() == "u32").then_some(name);
    }
    if let Some(rest) = after_keyword(line, "type") {
        let (name, tail) = split_ident(rest);
        let value = tail.trim_start().strip_prefix('=')?;
        let value = value.trim().trim_end_matches(';').trim();
        return (value == "u32").then_some(name);
    }
    None
}

/// Checks one file and returns its problems.
#[must_use]
pub fn check(path: &str, text: &str) -> Vec<String> {
    let Some(package) = package_of(path) else {
        return Vec::new();
    };
    let mut problems = Vec::new();
    let narrow = refuses_narrow_ids(package);
    for (index, line) in test_code::shipped_text(text).lines().enumerate() {
        let at = index + 1;
        if !RAW_ALLOWED.contains(&package) && has_word(line, "RawFormId") {
            problems.push(format!(
                "{path}:{at}: `RawFormId` is the form id as a plugin file stores it; only \
                 nvdata-resolve, nvdata-esm, nvdata-fos and nvdata-records may name it. Take a `FormId` from \
                 nvdata-resolve instead ({ADR})"
            ));
        }
        if narrow
            && let Some(name) = narrow_declaration(line)
            && NARROW_NAMES.contains(&name)
        {
            problems.push(format!(
                "{path}:{at}: `{name}` over `u32` is a 32-bit form id; there is none in `{package}`. \
                 Use `FormId` of nvdata-resolve, which is 64 bits ({ADR})"
            ));
        }
    }
    problems
}

/// Checks every source file of `shipped`, the tracked paths without the test files.
#[must_use]
pub fn check_tracked(root: &Path, shipped: &[String]) -> Vec<String> {
    shipped
        .iter()
        .filter(|path| {
            Path::new(path).extension().is_some_and(|ext| ext == "rs") && package_of(path).is_some()
        })
        .filter_map(|path| {
            let text = std::fs::read_to_string(root.join(path)).ok()?;
            Some(check(path, &text))
        })
        .flatten()
        .collect()
}

#[cfg(test)]
#[allow(clippy::assert_is_empty)] // `is_empty` says it better than a comparison with `[]`
mod tests {
    use super::*;

    #[test]
    fn raw_form_id_is_refused_outside_its_crates_with_the_file_and_the_adr() {
        let problems = check(
            "crates/nvmod-sort/src/lib.rs",
            "use x;\nfn f(id: RawFormId) {}\n",
        );
        assert_eq!(problems.len(), 1);
        assert!(problems[0].contains("crates/nvmod-sort/src/lib.rs:2"));
        assert!(problems[0].contains("0049"));
        assert_eq!(
            check("engine/crates/nvengine-app/src/a.rs", "RawFormId").len(),
            1
        );
        assert_eq!(
            check("crates/nvsim-world/src/a/b.rs", "x: Vec<RawFormId>").len(),
            1
        );
    }

    #[test]
    fn raw_form_id_is_allowed_in_the_resolver_and_the_readers() {
        for package in ["nvdata-resolve", "nvdata-esm", "nvdata-fos"] {
            let path = format!("crates/{package}/src/lib.rs");
            assert!(check(&path, "pub struct RawFormId(u32);").is_empty());
        }
    }

    #[test]
    fn a_longer_identifier_is_not_the_raw_form_id() {
        assert!(
            check(
                "crates/a/src/lib.rs",
                "struct RawFormIds; struct MyRawFormId;"
            )
            .is_empty()
        );
    }

    #[test]
    fn a_test_module_may_name_what_shipped_code_may_not() {
        let path = "crates/nvsim-world/src/lib.rs";
        let test = "#[cfg(test)]\nmod tests {\n    pub struct FormId(u32);\n    fn a(x: RawFormId) {}\n}\n";
        assert!(check(path, test).is_empty());
        // The code after the module is shipped.
        let problems = check(path, &format!("{test}fn b(x: RawFormId) {{}}\n"));
        assert_eq!(problems.len(), 1);
        assert!(
            problems[0].contains(&format!("{path}:6")),
            "{}",
            problems[0]
        );
    }

    #[test]
    fn each_tracked_source_is_read_and_gives_its_problems_under_its_path() {
        let root = std::env::temp_dir().join(format!("xtask-form-ids-{}", std::process::id()));
        let folder = root.join("crates").join("nvsim-core").join("src");
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join("clean.rs"), "fn a() {}\n").unwrap();
        std::fs::write(folder.join("raw.rs"), "use x::RawFormId;\n").unwrap();
        let shipped =
            ["clean", "raw", "gone"].map(|name| format!("crates/nvsim-core/src/{name}.rs"));
        let problems = check_tracked(&root, &shipped);
        std::fs::remove_dir_all(&root).unwrap();
        assert_eq!(problems.len(), 1, "{problems:?}");
        assert!(problems[0].starts_with("crates/nvsim-core/src/raw.rs:1:"));
    }

    #[test]
    fn files_outside_crate_sources_are_not_looked_at() {
        assert!(check("crates/a/tests/t.rs", "RawFormId").is_empty());
        assert!(check("docs/adr/x.rs", "RawFormId").is_empty());
        assert!(check("xtask/src/form_ids.rs", "RawFormId").is_empty());
        assert!(check("crates/a/README.md", "RawFormId").is_empty());
    }

    #[test]
    fn a_narrow_form_id_is_refused_in_the_simulation_engine_play_and_script_crates() {
        for path in [
            "crates/nvsim-world/src/lib.rs",
            "engine/crates/nvengine/src/lib.rs",
            "engine/crates/nvengine-app/src/lib.rs",
            "crates/nvplay-contract/src/lib.rs",
            "crates/nvdata-script/src/lib.rs",
        ] {
            for line in [
                "struct FormId(u32);",
                "pub struct FormId(pub u32);",
                "pub struct FormID(pub(crate) u32);",
                "#[derive(Clone)] pub struct GlobalFormId(u32);",
                "pub struct RefId(u32,);",
                "pub type FormId = u32;",
                "type RefId=u32;",
                "pub type GlobalFormId = u32 ;",
            ] {
                let problems = check(path, &format!("// header\n{line}\n"));
                assert_eq!(problems.len(), 1, "{path}: {line}");
                assert!(problems[0].contains(&format!("{path}:2")));
                assert!(problems[0].contains("0049"));
            }
        }
    }

    #[test]
    fn the_wide_id_and_other_names_pass() {
        let path = "crates/nvsim-world/src/lib.rs";
        for line in [
            "pub struct FormId(u64);",
            "pub struct FormId(pub u64);",
            "pub type FormId = u64;",
            "pub struct Count(u32);",
            "pub type Index = u32;",
            "pub struct FormIdList(u32);",
            "pub struct FormId { id: u32 }",
            "pub struct FormId;",
            "// struct FormId(u32);",
            "let x: FormId = FormId(3);",
            "pub use nvdata_resolve::FormId;",
        ] {
            assert!(check(path, line).is_empty(), "{line}");
        }
    }

    #[test]
    fn a_narrow_form_id_is_allowed_in_other_crates() {
        // Other crates are not watched for it: the readers and the formats keep what they read.
        for path in [
            "crates/nvdata-esm/src/lib.rs",
            "crates/nvmod-sort/src/lib.rs",
            "crates/nvsimulator/src/lib.rs",
        ] {
            assert!(check(path, "pub struct FormId(u32);").is_empty(), "{path}");
        }
    }

    #[test]
    fn the_package_comes_from_the_path() {
        assert_eq!(package_of("crates/a/src/lib.rs"), Some("a"));
        assert_eq!(package_of("engine/crates/b/src/x/y.rs"), Some("b"));
        assert_eq!(package_of("crates/a/tests/t.rs"), None);
        assert_eq!(package_of("xtask/src/lib.rs"), None);
        assert_eq!(package_of("crates/a"), None);
    }
}
