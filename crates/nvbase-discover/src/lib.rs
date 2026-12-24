// SPDX-License-Identifier: GPL-3.0-only

//! Build-script helpers that find entries as files.
//!
//! The repository keeps no list by hand (docs/PLAN.md, section 9): an entry is a file, and the
//! build finds it. This crate is the one implementation of that, used from `build.rs`:
//!
//! - [`data_files`] writes Rust code that embeds every data file of a folder;
//! - [`declared`] writes Rust code that declares every Rust file of a folder as a module;
//! - [`modules`] does that too, and calls one function of each;
//! - [`joined_enum`] writes an enum with one variant for every Rust file of a folder, which
//!   holds the type that the file exports, and a macro that does the same with each of them.
//!
//! All sort by file name, so the result does not depend on the file system's order. All
//! return the `cargo::rerun-if-changed` lines to print, so that adding a file rebuilds.
//!
//! Use it as a build dependency only.

#![forbid(unsafe_code)]

use std::fmt::Write as _;
use std::io;
use std::path::{Path, PathBuf};

/// Code for a build script to write, and the lines it must print.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Generated {
    /// Rust source to write into `OUT_DIR` and `include!` from the crate.
    pub code: String,
    /// The folder and the files found; print one `cargo::rerun-if-changed=` line for each.
    pub watch: Vec<PathBuf>,
    /// The stems of the files found, sorted.
    pub names: Vec<String>,
}

impl Generated {
    /// Writes the code to `OUT_DIR/<file_name>` and prints the rerun lines.
    ///
    /// # Errors
    ///
    /// Returns the I/O error when `OUT_DIR` is not set or the file cannot be written.
    pub fn emit(&self, file_name: &str) -> io::Result<()> {
        let out = std::env::var_os("OUT_DIR")
            .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "OUT_DIR is not set"))?;
        std::fs::write(Path::new(&out).join(file_name), &self.code)?;
        for path in &self.watch {
            println!("cargo::rerun-if-changed={}", path.display());
        }
        Ok(())
    }

    /// This code with `more` after it, for two pieces of code that are made from one folder and go into one file.
    #[must_use]
    pub fn and(mut self, more: &Self) -> Self {
        self.code.push('\n');
        self.code.push_str(&more.code);
        self
    }
}

/// The words of Rust that no module can be called.
const KEYWORDS: &[&str] = &[
    "_", "abstract", "as", "async", "await", "become", "box", "break", "const", "continue",
    "crate", "do", "dyn", "else", "enum", "extern", "false", "final", "fn", "for", "gen", "if",
    "impl", "in", "let", "loop", "macro", "match", "mod", "move", "mut", "override", "priv", "pub",
    "ref", "return", "self", "static", "struct", "super", "trait", "true", "try", "type", "typeof",
    "unsafe", "unsized", "use", "virtual", "where", "while", "yield",
];

/// Whether a file stem can be a Rust module name: an id that is no word of the language.
#[must_use]
pub fn is_module_name(stem: &str) -> bool {
    is_id(stem) && !KEYWORDS.contains(&stem)
}

/// Whether a file stem can be the id of an entry: lower case letters, digits and `_`, not
/// starting with a digit.
fn is_id(stem: &str) -> bool {
    let mut chars = stem.chars();
    chars
        .next()
        .is_some_and(|first| first.is_ascii_lowercase() || first == '_')
        && chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
}

/// The files of `dir` with the given extension, sorted by name. Folders and other files are
/// skipped. A file whose stem is not a module name is an error: the stem is the entry's id.
fn entries(dir: &Path, extension: &str) -> io::Result<Vec<(String, PathBuf)>> {
    let mut found = Vec::new();
    let unread =
        |error: io::Error| io::Error::new(error.kind(), format!("{}: {error}", dir.display()));
    for entry in std::fs::read_dir(dir).map_err(unread)? {
        let path = entry.map_err(unread)?.path();
        if !path.is_file() || path.extension().and_then(|e| e.to_str()) != Some(extension) {
            continue;
        }
        let stem = path
            .file_stem()
            .and_then(|stem| stem.to_str())
            .unwrap_or_default()
            .to_owned();
        if !is_id(&stem) {
            return Err(invalid(
                &path,
                "name the file with lower case letters, digits and `_` only",
            ));
        }
        found.push((stem, path));
    }
    found.sort();
    Ok(found)
}

/// The files of `dir` that become modules: every `*.rs` except `mod.rs`.
fn rust_files(dir: &Path) -> io::Result<Vec<(String, PathBuf)>> {
    let mut found = entries(dir, "rs")?;
    found.retain(|(stem, _)| stem != "mod");
    match found.iter().find(|(stem, _)| !is_module_name(stem)) {
        Some((stem, path)) => Err(invalid(
            path,
            &format!("a module cannot be called `{stem}`, a word of Rust"),
        )),
        None => Ok(found),
    }
}

fn invalid(path: &Path, problem: &str) -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidInput,
        format!("{}: {problem}", path.display()),
    )
}

fn watch(dir: &Path, found: &[(String, PathBuf)]) -> Vec<PathBuf> {
    std::iter::once(dir.to_path_buf())
        .chain(found.iter().map(|(_, path)| path.clone()))
        .collect()
}

/// Embeds every `*.<extension>` file of `dir`.
///
/// The code defines `pub const <const_name>: &[(&str, &str)]`: the file stem and the file's
/// text, sorted by stem.
///
/// # Errors
///
/// Returns the I/O error when the folder cannot be read or a file name is not an id.
pub fn data_files(dir: &Path, extension: &str, const_name: &str) -> io::Result<Generated> {
    let found = entries(dir, extension)?;
    let mut code = format!(
        "/// Every `*.{extension}` file of the folder: its stem and its text.\npub const {const_name}: &[(&str, &str)] = &[\n"
    );
    for (stem, path) in &found {
        // Writing to a `String` cannot fail.
        let _ = writeln!(
            code,
            "    ({stem:?}, include_str!({:?})),",
            path.display().to_string()
        );
    }
    code.push_str("];\n");
    Ok(Generated {
        code,
        watch: watch(dir, &found),
        names: found.into_iter().map(|(stem, _)| stem).collect(),
    })
}

/// Declares every `*.rs` file of `dir`, except `mod.rs`, as a public module.
///
/// # Errors
///
/// Returns the I/O error when the folder cannot be read or a file name is not a module name.
pub fn declared(dir: &Path) -> io::Result<Generated> {
    let found = rust_files(dir)?;
    let mut code = String::new();
    for (stem, path) in &found {
        // Writing to a `String` cannot fail.
        let _ = writeln!(
            code,
            "#[path = {:?}]\npub mod {stem};",
            path.display().to_string()
        );
    }
    Ok(Generated {
        code,
        watch: watch(dir, &found),
        names: found.into_iter().map(|(stem, _)| stem).collect(),
    })
}

/// Declares the files like [`declared`], and defines
/// `pub fn <function>(target: &mut <target_type>)` that calls `<module>::<function>(target)`
/// for each, in name order.
///
/// # Errors
///
/// Like [`declared`].
pub fn modules(dir: &Path, function: &str, target_type: &str) -> io::Result<Generated> {
    let mut generated = declared(dir)?;
    let code = &mut generated.code;
    let _ = writeln!(
        code,
        "\n/// Calls `{function}` of every module of the folder, in name order.\npub fn {function}(target: &mut {target_type}) {{"
    );
    if generated.names.is_empty() {
        code.push_str("    let _ = target;\n");
    }
    for stem in &generated.names {
        let _ = writeln!(code, "    {stem}::{function}(target);");
    }
    code.push_str("}\n");
    Ok(generated)
}

/// Joins one type of every `*.rs` file of `dir`, except `mod.rs`, into one enum.
///
/// The code defines `pub enum <name>` with one variant for each file, in the order of the file
/// names. The variant is named like the file, in upper camel case, and holds the type `part` of
/// that file: with `part` = `Command`, the file `wide_world.rs` gives
/// `WideWorld(wide_world::Command)`. Each part converts into the enum with `From`, `NAMES` is the
/// list of the file names, and `name` says which file a value comes from.
///
/// A macro called like the enum does one thing with every part. It can be used below the place where the code is
/// included, in the same Rust module. For an enum `Command`:
///
/// - `command!(value, part => part.apply(world))` calls `apply` of the part that the value holds;
/// - `command!(name, type Part => Part::read(bytes).into(), _ => return None)` calls `read` of the type that the file
///   with this name exports, and does the last thing when there is no such file.
///
/// The enum derives `Debug`, `Clone` and `PartialEq`, so every part has to have them. The code
/// does not declare the modules: [`declared`] or [`modules`] over the same folder does, once,
/// however many enums a crate joins from it. Include both in the same Rust module.
///
/// # Errors
///
/// Returns the I/O error when the folder cannot be read or is empty, when a file name is not a
/// module name, or when two files would give the same variant. It names the folder or the file.
pub fn joined_enum(dir: &Path, name: &str, part: &str) -> io::Result<Generated> {
    let found = rust_files(dir)?;
    if found.is_empty() {
        return Err(invalid(dir, "no `*.rs` file for a variant"));
    }
    let mut variants: Vec<(String, &str)> = Vec::new();
    for (stem, path) in &found {
        let variant = camel_case(stem);
        if !variant.starts_with(|first: char| first.is_ascii_uppercase()) {
            return Err(invalid(path, "the name gives no name for a variant"));
        }
        if let Some((_, other)) = variants.iter().find(|(known, _)| *known == variant) {
            return Err(invalid(
                path,
                &format!("the variant would be `{variant}`, like that of `{other}.rs`"),
            ));
        }
        variants.push((variant, stem));
    }

    let mut code = format!(
        "/// One variant for every file of the folder, in the order of their names.\n\
         #[derive(Debug, Clone, PartialEq)]\n\
         pub enum {name} {{\n"
    );
    for (variant, stem) in &variants {
        // Writing to a `String` cannot fail.
        let _ = writeln!(
            code,
            "    /// From `{stem}.rs`.\n    {variant}({stem}::{part}),"
        );
    }
    let _ = write!(
        code,
        "}}\n\n\
         impl {name} {{\n    \
             /// The names of the files, in the order of the variants.\n    \
             #[rustfmt::skip]\n    \
             pub const NAMES: &'static [&'static str] = &[\n"
    );
    for (_, stem) in &variants {
        let _ = writeln!(code, "        {stem:?},");
    }
    code.push_str(
        "    ];\n\n    \
             /// The name of the file that this variant comes from, one of [`Self::NAMES`].\n    \
             #[must_use]\n    \
             pub const fn name(&self) -> &'static str {\n        \
                 match self {\n",
    );
    for (variant, stem) in &variants {
        let _ = writeln!(code, "            Self::{variant}(_) => {stem:?},");
    }
    code.push_str("        }\n    }\n}\n");
    for (variant, stem) in &variants {
        let _ = write!(
            code,
            "\nimpl From<{stem}::{part}> for {name} {{\n    \
                 fn from(part: {stem}::{part}) -> Self {{\n        \
                     Self::{variant}(part)\n    }}\n}}\n"
        );
    }
    let _ = write!(
        code,
        "\n\
         /// Gives `$result` for the part of a value, or for the type of the file with this name.\n\
         #[allow(unused_macros)]\n\
         macro_rules! {} {{\n    \
             ($name:expr, type $part:ident => $result:expr, _ => $none:expr) => {{\n        \
                 match $name {{\n",
        snake_case(name)
    );
    for (_, stem) in &variants {
        let _ = writeln!(
            code,
            "            {stem:?} => {{\n                type $part = {stem}::{part};\n                $result\n            }}"
        );
    }
    code.push_str(
        "            _ => $none,\n        }\n    };\n    \
             ($value:expr, $part:ident => $result:expr) => {\n        \
                 match $value {\n",
    );
    for (variant, _) in &variants {
        let _ = writeln!(code, "            {name}::{variant}($part) => $result,");
    }
    code.push_str("        }\n    };\n}\n");
    Ok(Generated {
        code,
        watch: watch(dir, &found),
        names: found.into_iter().map(|(stem, _)| stem).collect(),
    })
}

/// `WideWorld` as `wide_world`.
fn snake_case(name: &str) -> String {
    let mut snake = String::new();
    for letter in name.chars() {
        if letter.is_ascii_uppercase() && !snake.is_empty() {
            snake.push('_');
        }
        snake.push(letter.to_ascii_lowercase());
    }
    snake
}

/// `wide_world` as `WideWorld`.
fn camel_case(stem: &str) -> String {
    stem.split('_')
        .flat_map(|word| {
            let (first, rest) = word.split_at(word.len().min(1));
            [first.to_ascii_uppercase(), rest.to_owned()]
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder(files: &[&str]) -> tempfile::TempDir {
        let dir = tempfile::tempdir().expect("a temporary folder");
        for file in files {
            std::fs::write(dir.path().join(file), "x").expect("a file");
        }
        dir
    }

    #[test]
    fn data_files_are_embedded_in_name_order() {
        let dir = folder(&["zeta.toml", "alpha.toml", "notes.md"]);
        std::fs::create_dir(dir.path().join("sub.toml")).expect("a folder");
        let generated = data_files(dir.path(), "toml", "GROUPS").expect("generated");
        assert_eq!(generated.names, ["alpha", "zeta"]);
        assert!(generated.code.starts_with("/// Every `*.toml` file"));
        assert!(
            generated
                .code
                .contains("pub const GROUPS: &[(&str, &str)] = &[")
        );
        let alpha = generated.code.find("\"alpha\"").expect("alpha");
        let zeta = generated.code.find("\"zeta\"").expect("zeta");
        assert!(alpha < zeta);
        assert_eq!(generated.watch.len(), 3);
    }

    #[test]
    fn modules_are_declared_and_called_and_mod_rs_is_skipped() {
        let dir = folder(&["second.rs", "first.rs", "mod.rs"]);
        let generated = modules(dir.path(), "register", "Table").expect("generated");
        assert_eq!(generated.names, ["first", "second"]);
        assert!(generated.code.contains("pub mod first;"));
        assert!(
            generated
                .code
                .contains("pub fn register(target: &mut Table) {")
        );
        assert!(
            generated
                .code
                .contains("    first::register(target);\n    second::register(target);")
        );
        assert!(!generated.code.contains("mod mod;"));
    }

    #[test]
    fn a_folder_without_a_function_is_only_declared() {
        let dir = folder(&["second.rs", "first.rs", "mod.rs"]);
        let generated = declared(dir.path()).expect("generated");
        assert_eq!(generated.names, ["first", "second"]);
        assert_eq!(generated.watch.len(), 3);
        let lines: Vec<_> = generated.code.lines().collect();
        assert_eq!((lines[1], lines[3]), ("pub mod first;", "pub mod second;"));
        assert_eq!(lines.len(), 4, "nothing but the modules");
    }

    #[test]
    fn two_pieces_of_code_go_into_one_file() {
        let dir = folder(&["door.rs"]);
        let modules = declared(dir.path()).expect("generated");
        let command = joined_enum(dir.path(), "Command", "Command").expect("generated");
        let both = modules.clone().and(&command);
        assert_eq!(both.code, format!("{}\n{}", modules.code, command.code));
        assert_eq!(
            (both.names, both.watch),
            (command.names.clone(), command.watch)
        );
    }

    #[test]
    fn an_empty_folder_gives_an_empty_list_and_a_function_that_does_nothing() {
        let dir = folder(&[]);
        let data = data_files(dir.path(), "toml", "GROUPS").expect("generated");
        assert_eq!(data.names.len(), 0);
        let code = modules(dir.path(), "register", "Table")
            .expect("generated")
            .code;
        assert!(code.contains("let _ = target;"));
    }

    #[test]
    fn a_file_name_that_is_no_id_is_refused() {
        for name in ["Bad-Name.toml", "9lives.toml", "with space.toml"] {
            let dir = folder(&[name]);
            assert!(data_files(dir.path(), "toml", "GROUPS").is_err(), "{name}");
        }
    }

    #[test]
    fn a_missing_folder_is_an_error_that_names_it() {
        let none = folder(&[]).path().join("none");
        let error = data_files(&none, "toml", "GROUPS").unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::NotFound);
        assert!(error.to_string().contains(&*none.to_string_lossy()));
    }

    /// The message of the refusal of a folder with these files.
    fn refusal(files: &[&str]) -> String {
        let dir = folder(files);
        joined_enum(dir.path(), "Command", "Command")
            .expect_err("refused")
            .to_string()
    }

    #[test]
    fn an_enum_has_one_variant_per_file_in_name_order() {
        let dir = folder(&["world.rs", "actor.rs", "mod.rs", "mod_data.rs", "notes.md"]);
        std::fs::create_dir(dir.path().join("golden")).expect("a folder");
        let generated = joined_enum(dir.path(), "Event", "Happened").expect("generated");
        assert_eq!(generated.names, ["actor", "mod_data", "world"]);
        assert_eq!(generated.watch.len(), 4);
        let places: Vec<_> = [
            "pub enum Event {",
            "    Actor(actor::Happened),",
            "    ModData(mod_data::Happened),",
            "    World(world::Happened),",
        ]
        .map(|line| generated.code.find(line).expect(line))
        .into();
        assert!(places.is_sorted());
    }

    #[test]
    fn the_macro_of_an_enum_is_called_like_it() {
        let code = |name| {
            joined_enum(folder(&["door.rs"]).path(), name, "Command")
                .expect("generated")
                .code
        };
        assert!(code("WorldCommand").contains("macro_rules! world_command {"));
        assert!(code("Command").contains("macro_rules! command {"));
    }

    #[test]
    fn a_file_name_that_is_no_module_name_is_refused() {
        for name in ["Bad.rs", "9lives.rs", "with-dash.rs", "move.rs", "_.rs"] {
            assert!(refusal(&["good.rs", name]).contains(name), "{name}");
        }
        assert!(modules(folder(&["type.rs"]).path(), "register", "Table").is_err());
        assert!(data_files(folder(&["type.toml"]).path(), "toml", "GROUPS").is_ok());
    }

    #[test]
    fn a_file_that_cannot_be_a_variant_of_its_own_is_refused() {
        let twice = refusal(&["mod_data.rs", "mod__data.rs"]);
        assert!(twice.contains("mod_data.rs") && twice.contains("mod__data.rs"));
        for name in ["__.rs", "_1.rs"] {
            assert!(refusal(&[name]).contains(name), "{name}");
        }
    }

    #[test]
    fn an_enum_of_an_empty_folder_is_refused() {
        assert!(refusal(&["mod.rs", "notes.md"]).contains("no `*.rs` file"));
    }
}
