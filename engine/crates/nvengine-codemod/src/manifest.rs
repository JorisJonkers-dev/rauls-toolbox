// SPDX-License-Identifier: GPL-3.0-only

//! The manifest a code mod ships: `mod.toml` next to its program.

mod problem;
#[cfg(test)]
pub(crate) mod tests;

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::str::FromStr;

use nvdata_resolve::FormKey;
use nvdata_script::{Effect, Function, Param, Source, ValueType};
use nvsim_core::{ModId, Permission};
use nvsim_moddata::{Each, Field, Kind, Schema};
use semver::{Op, Version, VersionReq};
use serde::Deserialize;

use crate::budget::AskedBudget;
use crate::interface::Interface;
use crate::permission::{about_data, changes_the_game, parse_permission};
use crate::text::MOST_SHOWN;

pub use problem::ManifestProblem;

/// The version of the manifest that this crate reads. A file states it as `schema_version`.
pub const SCHEMA_VERSION: u32 = 2;

/// The largest manifest that is read, in bytes. A file with a hundred functions is a tenth of it.
pub const MOST_MANIFEST_BYTES: usize = 256 * 1024;

/// The most characters of an id, a version or the name of a function. They stand in many lines of
/// the run log.
pub const MOST_NAME: usize = 64;

/// The sandbox technology a mod's program needs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum RuntimeKind {
    /// A WebAssembly component built against the WIT interface.
    Component,
    /// A Luau script.
    Luau,
}

/// Which events or rows of a kind a mod wants.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum Scope {
    /// All of them, written `all`.
    #[default]
    All,
    /// Those of one form of a plugin, written `Plugin.esp:000801`.
    Form(FormKey),
}

impl FromStr for Scope {
    type Err = nvdata_resolve::Error;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        match text {
            "all" => Ok(Self::All),
            form => form.parse().map(Self::Form),
        }
    }
}

impl fmt::Display for Scope {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::All => f.write_str("all"),
            Self::Form(form) => form.fmt(f),
        }
    }
}

/// A kind of events or rows that a mod wants to be told about.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Interest {
    /// The name of the kind, as the engine offers it.
    pub kind: String,
    /// Which of them.
    pub scope: Scope,
}

/// The manifest of a code mod.
///
/// What it says is right by itself. Whether this engine has what it names is for
/// [`Offer::misfits`](crate::Offer::misfits) to say.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Manifest {
    /// The mod's id.
    pub id: ModId,
    /// The mod's name, as shown to the player.
    pub name: String,
    /// The mod's own version.
    pub version: Version,
    /// The SPDX expression of the mod's licence. It is compatible with GPL-3.0.
    pub license: String,
    /// The sandbox technology the program needs.
    pub runtime: RuntimeKind,
    /// The file name of the program, next to the manifest.
    pub program: String,
    /// The interface packages that the program was built for, each with its version.
    pub requires: BTreeMap<String, VersionReq>,
    /// The mods that this one needs, each with a version.
    pub depends: BTreeMap<ModId, VersionReq>,
    /// The permissions the mod asks for.
    pub permissions: BTreeSet<Permission>,
    /// The events that the mod wants to be told about.
    pub subscriptions: Vec<Interest>,
    /// The rows whose changes the mod wants to be told about.
    pub projections: Vec<Interest>,
    /// The hooks that the mod answers, by name.
    pub hooks: Vec<String>,
    /// The functions of the mod that scripts and other mods may call, as rows of the function
    /// table. Such a row is named `<mod>:<function>`.
    pub functions: Vec<Function>,
    /// What of the mod lasts, in the save and through an update. Without it nothing does.
    pub data: Option<Schema>,
    /// The budget the mod asks for. The host never gives more than its own limits.
    pub budget: AskedBudget,
}

impl Manifest {
    /// Whether this is a display mod: it can read, show and log, and has no hook, so it never
    /// changes the game. In a session every player may have others of these (D31).
    #[must_use]
    pub fn only_shows(&self) -> bool {
        self.hooks.is_empty() && !self.permissions.iter().copied().any(changes_the_game)
    }
}

/// The file as its author writes it, before its texts are read.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Written {
    /// Looked at before, so that another version gives words of its own.
    #[serde(rename = "schema_version")]
    _schema_version: u32,
    id: String,
    name: String,
    version: String,
    license: String,
    runtime: RuntimeKind,
    program: String,
    #[serde(default)]
    requires: BTreeMap<String, String>,
    #[serde(default)]
    depends: BTreeMap<String, String>,
    #[serde(default)]
    permissions: Vec<String>,
    #[serde(default, rename = "subscription")]
    subscriptions: Vec<WrittenInterest>,
    #[serde(default, rename = "projection")]
    projections: Vec<WrittenInterest>,
    #[serde(default)]
    hooks: Vec<String>,
    #[serde(default, rename = "function")]
    functions: Vec<WrittenFunction>,
    data: Option<WrittenData>,
    #[serde(default)]
    budget: AskedBudget,
}

/// What the mod keeps: `visits = { kind = "int" }`, or `each = "form"` for a value of each form.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WrittenData {
    schema: u32,
    #[serde(default)]
    values: BTreeMap<String, WrittenValue>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WrittenValue {
    kind: WrittenKind,
    #[serde(default)]
    each: WrittenEach,
}

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "kebab-case")]
enum WrittenKind {
    Int,
    Float,
    Text,
}

#[derive(Clone, Copy, Default, Deserialize)]
#[serde(rename_all = "kebab-case")]
enum WrittenEach {
    #[default]
    Game,
    Form,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WrittenInterest {
    kind: String,
    #[serde(default)]
    scope: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WrittenFunction {
    name: String,
    summary: String,
    returns: ValueType,
    #[serde(default)]
    params: Vec<Param>,
}

/// The licences a code mod may state. Each is compatible with GPL-3.0. A licence is added only
/// after checking that it is; the list matches the allow-list in `deny.toml`.
const COMPATIBLE_LICENSES: &[&str] = &[
    "0BSD",
    "Apache-2.0",
    "BSD-2-Clause",
    "BSD-3-Clause",
    "BSL-1.0",
    "CC0-1.0",
    "GPL-3.0-only",
    "GPL-3.0-or-later",
    "ISC",
    "MIT",
    "MIT-0",
    "MPL-2.0",
    "Unlicense",
    "Zlib",
];

/// Whether an SPDX expression names only licences compatible with GPL-3.0.
///
/// `A OR B` is accepted when one side is; `A AND B` when both are. Anything else, such as an
/// exception clause or brackets, is refused: a person checks it and extends the list.
#[must_use]
pub fn license_is_compatible(expression: &str) -> bool {
    let known = |id: &str| COMPATIBLE_LICENSES.contains(&id.trim());
    if expression.contains('(') || expression.contains(" WITH ") {
        return false;
    }
    expression
        .split(" OR ")
        .any(|side| !side.trim().is_empty() && side.split(" AND ").all(known))
}

/// Reads a manifest and checks it. Returns every problem found.
///
/// # Errors
///
/// Returns the problems when the text is not a manifest or the manifest breaks a rule. A manifest
/// of the format before this one is refused with what its author has to change.
pub fn parse_manifest(text: &str) -> Result<Manifest, Vec<ManifestProblem>> {
    if text.len() > MOST_MANIFEST_BYTES {
        return Err(vec![ManifestProblem::TooLong]);
    }
    let unreadable = |error: toml::de::Error| {
        let line = error.span().map(|span| {
            let before = text.get(..span.start).unwrap_or(text);
            before.matches('\n').count() + 1
        });
        let message = error.message().to_owned();
        vec![ManifestProblem::Unreadable { line, message }]
    };
    let table: toml::Table = toml::from_str(text).map_err(unreadable)?;
    match table
        .get("schema_version")
        .and_then(toml::Value::as_integer)
    {
        Some(version) if version == i64::from(SCHEMA_VERSION) => {}
        Some(version) if version > i64::from(SCHEMA_VERSION) => {
            return Err(vec![ManifestProblem::NewerFormat(version)]);
        }
        _ => return Err(vec![ManifestProblem::OldFormat(changes(&table))]),
    }
    check(toml::from_str(text).map_err(unreadable)?)
}

/// What the author of a manifest of the first format has to change in it.
fn changes(old: &toml::Table) -> Vec<String> {
    let mut changes = vec![format!("add `schema_version = {SCHEMA_VERSION}`")];
    if old.contains_key("interface") {
        let (major, minor, _) = nvengine_modsdk::INTERFACE_VERSION;
        changes.push(format!(
            "build the program for the interface of today, and write a table `[requires]` with \
             `\"{}\" = \"{major}.{minor}\"` instead of `interface`",
            nvengine_modsdk::PACKAGE
        ));
    }
    let permissions = old.get("permissions").and_then(toml::Value::as_array);
    if permissions.is_some_and(|all| !all.is_empty()) {
        changes.push("write a permission with its level: `log` is `log.write`".to_owned());
    }
    let budget = old.get("budget").and_then(toml::Value::as_table);
    if budget.is_some_and(|budget| budget.contains_key("fuel")) {
        changes.push("write `steps` instead of `fuel` in `[budget]`".to_owned());
    }
    changes
}

/// Reads the texts of a manifest and checks its rules.
fn check(written: Written) -> Result<Manifest, Vec<ManifestProblem>> {
    let mut problems = Vec::new();
    let id = mod_id(&written.id);
    if id.is_none() {
        problems.push(ManifestProblem::BadId(written.id.clone()));
    }
    let name_ends = written.name.chars().nth(MOST_SHOWN).is_none();
    if written.name.trim().is_empty() || !name_ends || written.name != crate::shown(&written.name) {
        problems.push(ManifestProblem::BadName(written.name.clone()));
    }
    let version = version(&written.version);
    if version.is_none() {
        problems.push(ManifestProblem::BadVersion(written.version));
    }
    if !license_is_compatible(&written.license) {
        problems.push(ManifestProblem::License(written.license.clone()));
    }
    let program = &written.program;
    if program.is_empty() || program.starts_with('.') || program.contains(['/', '\\', ':']) {
        problems.push(ManifestProblem::BadProgram(program.clone()));
    }
    if written.requires.is_empty() {
        problems.push(ManifestProblem::NoInterface);
    }
    let mut requires = BTreeMap::new();
    for (package, wanted) in written.requires {
        match wanted_version(&wanted) {
            Some(wanted) => _ = requires.insert(package, wanted),
            None => problems.push(ManifestProblem::BadWanted {
                of: package,
                wanted,
            }),
        }
    }
    let mut depends = BTreeMap::new();
    for (other, wanted) in written.depends {
        match (mod_id(&other), wanted_version(&wanted)) {
            (None, _) => problems.push(ManifestProblem::BadId(other)),
            (_, None) => problems.push(ManifestProblem::BadWanted { of: other, wanted }),
            (Some(other), Some(wanted)) => _ = depends.insert(other, wanted),
        }
    }
    let mut permissions = BTreeSet::new();
    for text in written.permissions {
        match parse_permission(&text) {
            None => problems.push(ManifestProblem::BadPermission(text)),
            Some(permission) => {
                if !permissions.insert(permission) {
                    problems.push(ManifestProblem::twice("permission", text));
                }
            }
        }
    }
    let subscriptions = interests("event", written.subscriptions, &mut problems);
    let projections = interests("projection", written.projections, &mut problems);
    let mut seen = BTreeSet::new();
    for hook in &written.hooks {
        if !seen.insert(hook) {
            problems.push(ManifestProblem::twice("hook", hook.clone()));
        }
    }
    // Which version is wanted is known by now, or it is one of the problems.
    let has_forms = Interface::among(&requires).is_none_or(Interface::has_forms);
    let functions = functions(&written.id, written.functions, has_forms, &mut problems);
    let data = data(written.data, &permissions, &mut problems);
    match (id, version) {
        (Some(id), Some(version)) if problems.is_empty() => Ok(Manifest {
            id,
            name: written.name,
            version,
            license: written.license,
            runtime: written.runtime,
            program: written.program,
            requires,
            depends,
            permissions,
            subscriptions,
            projections,
            hooks: written.hooks,
            functions,
            data,
            budget: written.budget,
        }),
        _ => Err(problems),
    }
}

fn mod_id(text: &str) -> Option<ModId> {
    (text.len() <= MOST_NAME).then(|| text.parse().ok())?
}

fn version(text: &str) -> Option<Version> {
    (text.len() <= MOST_NAME).then(|| Version::parse(text).ok())?
}

/// Reads a version that is wanted of something else: `1.2` means 1.2 or newer, up to the next
/// version that breaks. Nothing else is a wish, so nobody can say that every version fits.
fn wanted_version(text: &str) -> Option<VersionReq> {
    let wanted = (text.len() <= MOST_NAME).then(|| VersionReq::parse(text).ok())??;
    matches!(&wanted.comparators[..], [one] if one.op == Op::Caret).then_some(wanted)
}

/// A wanted version as its author wrote it.
pub(crate) fn plain(wanted: &VersionReq) -> String {
    wanted.to_string().trim_start_matches('^').to_owned()
}

fn interests(
    what: &'static str,
    written: Vec<WrittenInterest>,
    problems: &mut Vec<ManifestProblem>,
) -> Vec<Interest> {
    let mut interests = Vec::new();
    for WrittenInterest { kind, scope } in written {
        let Ok(wanted) = scope.as_deref().map_or(Ok(Scope::All), str::parse) else {
            let scope = scope.unwrap_or_default();
            problems.push(ManifestProblem::BadScope { what, kind, scope });
            continue;
        };
        let interest = Interest {
            kind,
            scope: wanted,
        };
        if interests.contains(&interest) {
            problems.push(ManifestProblem::twice(what, interest.kind));
        } else {
            interests.push(interest);
        }
    }
    interests
}

/// What the mod keeps, with a permission for it. Neither is there without the other: a mod with the
/// permission and no schema could reach what another mod with its id left behind.
fn data(
    written: Option<WrittenData>,
    permissions: &BTreeSet<Permission>,
    problems: &mut Vec<ManifestProblem>,
) -> Option<Schema> {
    let Some(written) = written else {
        let mut asked = permissions.iter().copied();
        if let Some(asked) = asked.find(|asked| about_data(*asked)) {
            problems.push(ManifestProblem::NoData(asked));
        }
        return None;
    };
    if !permissions.contains(&nvsim_moddata::WRITE) {
        problems.push(ManifestProblem::DataNotAllowed);
    }
    let fields = written.values.into_iter().map(|(name, value)| {
        let kind = match value.kind {
            WrittenKind::Int => Kind::Int,
            WrittenKind::Float => Kind::Float,
            WrittenKind::Text => Kind::Text,
        };
        let each = match value.each {
            WrittenEach::Game => Each::Game,
            WrittenEach::Form => Each::Form,
        };
        (name, Field { kind, each })
    });
    let schema = Schema::new(written.schema, fields);
    schema
        .map_err(|problem| problems.push(ManifestProblem::BadData(problem)))
        .ok()
}

/// The functions of the mod `id` as rows of the function table.
fn functions(
    id: &str,
    written: Vec<WrittenFunction>,
    has_forms: bool,
    problems: &mut Vec<ManifestProblem>,
) -> Vec<Function> {
    let mut names = BTreeSet::new();
    let mut functions = Vec::new();
    for WrittenFunction {
        name,
        summary,
        returns,
        params,
    } in written
    {
        let word = |c: char| c.is_ascii_alphanumeric() || c == '_';
        let plain = name.starts_with(|c: char| c.is_ascii_alphabetic()) && name.chars().all(word);
        if !plain || name.len() > MOST_NAME {
            problems.push(ManifestProblem::BadFunctionName(name));
            continue;
        }
        // Scripts compare the names of functions without regard to case.
        if !names.insert(name.to_ascii_lowercase()) {
            problems.push(ManifestProblem::twice("function", name));
            continue;
        }
        let has_value = |ty| match ty {
            ValueType::Int | ValueType::Float | ValueType::Text => true,
            ValueType::Form => has_forms,
            _ => false,
        };
        let bad = params
            .iter()
            .map(|param| param.ty)
            .find(|ty| !has_value(*ty));
        let bad = bad.or((!has_value(returns) && returns != ValueType::Nothing).then_some(returns));
        if let Some(ty) = bad {
            problems.push(ManifestProblem::BadFunctionType { function: name, ty });
            continue;
        }
        functions.push(Function {
            params,
            // A mod is not asked. What the function does is seen, and checked, when it does it.
            effect: Effect::Unsorted,
            built: true,
            // It says nothing about the game, and that is what the word "synthetic" means.
            ..Function::new(
                id,
                format!("{id}:{name}"),
                returns,
                Source::Synthetic,
                summary,
            )
        });
    }
    functions
}
