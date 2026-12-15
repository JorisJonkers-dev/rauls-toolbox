// SPDX-License-Identifier: GPL-3.0-only

//! The architecture rules of `docs/architecture.md`: every crate names its role, roles depend
//! in one direction, and the crates that hold rules stay free of input and output.
//!
//! `cargo xtask deps` runs the direction and dependency rules. `cargo xtask lint` runs the
//! purity rule over the source files.

use std::collections::BTreeMap;
use std::path::Path;

use serde::Deserialize;

use crate::{meta, test_rules};

/// What a crate is for. The role decides what it may depend on and whether it may do input and
/// output.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    /// Rules and models. No input or output.
    Domain,
    /// Versioned documents that cross a process or a disk. No input or output.
    Contract,
    /// Use cases over the domain. Input and output only in its edge files or behind a seam.
    Service,
    /// Binds one outside system and implements a seam.
    Adapter,
    /// Takes commands from a person or a program: a command line, a window, a tool server.
    Driver,
    /// Wires adapters to seams. A binary, or the library a binary is a thin shell around.
    App,
    /// Generators and fakes for tests.
    Testkit,
    /// Build helpers and development tooling. Never shipped; shipped code uses it only from a
    /// build script.
    Support,
    /// Arrived through the ledger and not yet sorted into a role. Outside the rules.
    Seeded,
}

impl Role {
    /// The roles a crate of this role may depend on, in `[dependencies]`.
    const fn may_use(self) -> &'static [Self] {
        match self {
            Self::Domain | Self::Contract => &[Self::Domain, Self::Contract],
            Self::Service => &[Self::Domain, Self::Contract, Self::Service],
            Self::Adapter => &[Self::Domain, Self::Contract, Self::Service, Self::Adapter],
            Self::Driver => &[Self::Domain, Self::Contract, Self::Service, Self::Driver],
            Self::App => &[
                Self::Domain,
                Self::Contract,
                Self::Service,
                Self::Adapter,
                Self::Driver,
                Self::App,
            ],
            Self::Testkit => &[
                Self::Domain,
                Self::Contract,
                Self::Service,
                Self::Adapter,
                Self::Testkit,
            ],
            Self::Support => &[
                Self::Domain,
                Self::Contract,
                Self::Service,
                Self::Adapter,
                Self::Driver,
                Self::App,
                Self::Testkit,
                Self::Support,
            ],
            Self::Seeded => &[],
        }
    }

    /// Whether the role's source files must be free of input and output outside edge files.
    const fn is_pure(self) -> bool {
        matches!(self, Self::Domain | Self::Contract | Self::Service)
    }

    /// Whether the role may name edge files at all.
    const fn may_have_edge(self) -> bool {
        matches!(self, Self::Service)
    }
}

/// Packages that bind an outside system, a user interface or an async runtime. A domain,
/// contract or service crate never depends on one; an adapter, a driver or an app does.
const OUTSIDE: &[&str] = &[
    "async-std",
    "bevy",
    "clap",
    "eframe",
    "egui",
    "hyper",
    "keyring",
    "reqwest",
    "rmcp",
    "rusqlite",
    "steamroom",
    "tokio",
    "ureq",
    "wgpu",
    "winit",
];

/// The program that may depend on the development lab, the lab crate, and the feature behind which it does.
/// docs/adr/0056-one-interface-raul.md, point 4: the tool set `lab` exists only in a build with this feature, which no
/// release build turns on.
const LAB_PROGRAM: &str = "raul";
const LAB_CRATE: &str = "nvdev-lab";
const LAB_FEATURE: &str = "lab";

/// The features that `start` switches on, itself included, following the features that name other features.
fn feature_closure(features: &BTreeMap<String, Vec<String>>, start: &str) -> Vec<String> {
    let mut seen = vec![start.to_owned()];
    let mut next = 0;
    while next < seen.len() {
        let name = seen[next].clone();
        next += 1;
        for entry in features.get(&name).into_iter().flatten() {
            let target = entry.strip_prefix("dep:").unwrap_or(entry);
            if !seen.iter().any(|known| known == entry) && features.contains_key(target) {
                seen.push(target.to_owned());
            }
            if !seen.iter().any(|known| known == entry) {
                seen.push(entry.clone());
            }
        }
    }
    seen
}

/// The rule for the one dependency of the app on the development lab: `raul` may depend on `nvdev-lab` only as an
/// optional dependency that the feature `lab` switches on, and `lab` is not among the default features.
fn check_lab(member: &Crate) -> Vec<String> {
    let mut problems = Vec::new();
    let name = &member.name;
    if !member.optional.iter().any(|optional| optional == LAB_CRATE) {
        problems.push(format!(
            "`{name}` depends on `{LAB_CRATE}` without `optional = true`; that dependency is allowed only behind the feature `{LAB_FEATURE}`"
        ));
    }
    let dependency_entry = format!("dep:{LAB_CRATE}");
    match member.features.get(LAB_FEATURE) {
        Some(entries) if entries.contains(&dependency_entry) => {}
        _ => problems.push(format!(
            "`{name}` must have the feature `{LAB_FEATURE} = [\"{dependency_entry}\"]` for its dependency on `{LAB_CRATE}`"
        )),
    }
    for (feature, entries) in &member.features {
        let names_lab_crate = entries
            .iter()
            .any(|entry| entry == &dependency_entry || entry == LAB_CRATE);
        if feature != LAB_FEATURE && names_lab_crate {
            problems.push(format!(
                "feature `{feature}` of `{name}` switches on `{LAB_CRATE}`; only the feature `{LAB_FEATURE}` may"
            ));
        }
    }
    let on_by_default = feature_closure(&member.features, "default");
    if on_by_default
        .iter()
        .any(|on| on == LAB_FEATURE || on == &dependency_entry || on == LAB_CRATE)
    {
        problems.push(format!(
            "the feature `{LAB_FEATURE}` of `{name}` is switched on by default; a build of the player's `raul` must not link `{LAB_CRATE}`"
        ));
    }
    problems
}

/// Text that shows input or output in a source line.
const IO_MARKS: &[&str] = &[
    "std::fs",
    "std::net",
    "std::process",
    "std::env::var",
    "SystemTime::now",
    "Instant::now",
    "fs::read",
    "fs::write",
    "File::open",
    "File::create",
    "Command::new",
];

/// Paths, system types and platform names that make a crate platform-sensitive. Each matches
/// only as a whole token (`Path` does not match `Pathology`), in any line of a source file,
/// tests and benches included.
const PLATFORM_MARKS: &[&str] = &[
    "std::path",
    "Path",
    "PathBuf",
    "OsStr",
    "OsString",
    "std::os",
    "std::env",
    "target_os",
    "target_family",
];

/// Words that name a platform on a line with `cfg`: `cfg(windows)`, `cfg(any(unix, ..))`,
/// `cfg!(target_os = ..)`. Any target setting counts, since a test may branch on it.
const CFG_PLATFORM_TOKENS: &[&str] = &[
    "windows",
    "unix",
    "target_os",
    "target_family",
    "target_env",
    "target_arch",
    "target_vendor",
    "target_pointer_width",
    "target_endian",
];

/// Packages that bind a system or build native code, besides `OUTSIDE`. A crate that depends
/// on one may behave differently per system. Names ending in `-sys` count too.
const SYSTEM: &[&str] = &[
    "cc",
    "cmake",
    "bindgen",
    "pkg-config",
    "vcpkg",
    "libc",
    "nix",
    "rustix",
    "windows",
    "windows-sys",
    "dirs",
    "dirs-sys",
    "directories",
    "home",
    "tempfile",
    "getrandom",
    "libloading",
    "memmap2",
    "mio",
    "socket2",
    "signal-hook",
    "sysinfo",
    "which",
    "same-file",
    "filetime",
    "notify",
];

/// Whether a package outside the workspace binds a system or builds native code.
#[must_use]
pub fn is_system_package(name: &str) -> bool {
    OUTSIDE.contains(&name) || SYSTEM.contains(&name) || name.ends_with("-sys")
}

/// Whether `mark` occurs in `line` as whole tokens: a side of the mark that is a letter, digit
/// or underscore must not touch another such character in the line.
fn has_token(line: &str, mark: &str) -> bool {
    let is_word = |c: char| c.is_alphanumeric() || c == '_';
    let starts_word = mark.chars().next().is_some_and(is_word);
    let ends_word = mark.chars().last().is_some_and(is_word);
    line.match_indices(mark).any(|(at, _)| {
        let before = line[..at].chars().next_back();
        let after = line[at + mark.len()..].chars().next();
        (!starts_word || before.is_none_or(|c| !is_word(c)))
            && (!ends_word || after.is_none_or(|c| !is_word(c)))
    })
}

/// The lines of a source file that show a path, a system type, a platform gate or input and
/// output, with the mark each one shows. Comment lines are skipped; the whole file is read,
/// test modules included.
#[must_use]
pub fn platform_marks(text: &str) -> Vec<(usize, String)> {
    let mut found = Vec::new();
    for (index, line) in text.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.starts_with("//") {
            continue;
        }
        let mark = PLATFORM_MARKS
            .iter()
            .chain(IO_MARKS)
            .find(|mark| has_token(trimmed, mark))
            .map(|mark| (*mark).to_owned())
            .or_else(|| {
                has_token(trimmed, "cfg")
                    .then(|| {
                        CFG_PLATFORM_TOKENS
                            .iter()
                            .find(|token| has_token(trimmed, token))
                    })
                    .flatten()
                    .map(|token| format!("cfg({token})"))
            });
        if let Some(mark) = mark {
            found.push((index + 1, mark));
        }
    }
    found
}

#[derive(Deserialize, Default)]
struct PackageTable {
    build: Option<toml::Value>,
    links: Option<toml::Value>,
}

#[derive(Deserialize)]
struct Manifest {
    #[serde(default)]
    package: PackageTable,
    #[serde(default)]
    dependencies: BTreeMap<String, toml::Value>,
    #[serde(default, rename = "build-dependencies")]
    build_dependencies: BTreeMap<String, toml::Value>,
    #[serde(default, rename = "dev-dependencies")]
    dev_dependencies: BTreeMap<String, toml::Value>,
    #[serde(default)]
    features: BTreeMap<String, Vec<String>>,
}

/// Whether a dependency of a manifest is declared `optional = true`.
fn is_optional(value: &toml::Value) -> bool {
    value.get("optional").and_then(toml::Value::as_bool) == Some(true)
}

/// Whether a dependency of a manifest asks for the feature `lab`.
fn asks_for_lab(value: &toml::Value) -> bool {
    value
        .get("features")
        .and_then(toml::Value::as_array)
        .is_some_and(|features| {
            features
                .iter()
                .any(|feature| feature.as_str() == Some(LAB_FEATURE))
        })
}

/// What the rules need to know about one crate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Crate {
    /// The package name.
    pub name: String,
    /// The declared role.
    pub role: Role,
    /// The files that may do input and output, relative to the crate folder.
    pub edge: Vec<String>,
    /// The names under `[dependencies]`.
    pub dependencies: Vec<String>,
    /// The names under `[build-dependencies]`.
    pub build_dependencies: Vec<String>,
    /// The names under `[dev-dependencies]`.
    pub dev_dependencies: Vec<String>,
    /// Whether the crate has a build script, or names a native library with `links`.
    pub build_script: bool,
    /// The names under `[dependencies]` that are `optional = true`.
    pub optional: Vec<String>,
    /// The `[features]` table.
    pub features: BTreeMap<String, Vec<String>>,
    /// The names, in any dependency table, of the crates this one asks to build with the feature `lab`.
    pub asks_lab_of: Vec<String>,
}

/// Reads one crate from the text of its manifest.
pub fn read(name: &str, manifest: &str) -> Result<Crate, String> {
    let settings = test_rules::settings(manifest)?;
    let role = settings.role.ok_or_else(|| {
        format!(
            "`{name}` names no role: add `role = \"...\"` under `[package.metadata.raul]`; \
             see docs/architecture.md"
        )
    })?;
    let parsed: Manifest = toml::from_str(manifest).map_err(|error| error.to_string())?;
    Ok(Crate {
        name: name.to_owned(),
        role,
        edge: settings.edge,
        optional: parsed
            .dependencies
            .iter()
            .filter(|(_, value)| is_optional(value))
            .map(|(name, _)| name.clone())
            .collect(),
        asks_lab_of: [
            &parsed.dependencies,
            &parsed.build_dependencies,
            &parsed.dev_dependencies,
        ]
        .into_iter()
        .flatten()
        .filter(|(_, value)| asks_for_lab(value))
        .map(|(name, _)| name.clone())
        .collect(),
        features: parsed.features,
        dependencies: parsed.dependencies.into_keys().collect(),
        build_dependencies: parsed.build_dependencies.into_keys().collect(),
        dev_dependencies: parsed.dev_dependencies.into_keys().collect(),
        build_script: match parsed.package.build {
            Some(toml::Value::Boolean(false)) | None => parsed.package.links.is_some(),
            Some(_) => true,
        },
    })
}

impl Crate {
    /// A crate with no manifest settings: the given name and role, no edge and no dependency.
    #[must_use]
    pub fn plain(name: &str, role: Role) -> Self {
        Self {
            name: name.to_owned(),
            role,
            edge: Vec::new(),
            dependencies: Vec::new(),
            build_dependencies: Vec::new(),
            dev_dependencies: Vec::new(),
            build_script: false,
            optional: Vec::new(),
            features: BTreeMap::new(),
            asks_lab_of: Vec::new(),
        }
    }
}

/// Checks the direction and dependency rules over all crates of the repository.
#[must_use]
pub fn check_crates(crates: &[Crate]) -> Vec<String> {
    let roles: BTreeMap<&str, Role> = crates
        .iter()
        .map(|member| (member.name.as_str(), member.role))
        .collect();
    let mut problems = Vec::new();
    for member in crates {
        if !member.edge.is_empty() && !member.role.may_have_edge() {
            problems.push(format!(
                "`{}` is {:?} and names edge files; only a service has an edge",
                member.name, member.role
            ));
        }
        if member.role == Role::Seeded {
            continue;
        }
        for dependency in member
            .asks_lab_of
            .iter()
            .filter(|name| *name == LAB_PROGRAM)
        {
            problems.push(format!(
                "`{}` builds `{dependency}` with the feature `{LAB_FEATURE}`; only a developer's own command line may",
                member.name
            ));
        }
        for dependency in &member.dependencies {
            if member.name == LAB_PROGRAM && dependency == LAB_CRATE {
                problems.extend(check_lab(member));
                continue;
            }
            let Some(role) = roles.get(dependency.as_str()) else {
                if member.role.is_pure() && OUTSIDE.contains(&dependency.as_str()) {
                    problems.push(format!(
                        "`{}` is {:?} and depends on `{dependency}`, which binds an outside \
                         system; move that code to an adapter, a driver or an app",
                        member.name, member.role
                    ));
                }
                continue;
            };
            let allowed = *role == Role::Seeded || member.role.may_use().contains(role);
            if !allowed {
                problems.push(format!(
                    "`{}` ({:?}) must not depend on `{dependency}` ({role:?}); \
                     see docs/architecture.md",
                    member.name, member.role
                ));
            }
        }
        for dependency in &member.build_dependencies {
            if let Some(role) = roles.get(dependency.as_str())
                && !matches!(role, Role::Support | Role::Domain | Role::Contract)
            {
                problems.push(format!(
                    "`{}` builds with `{dependency}` ({role:?}); a build script may use \
                     support, domain and contract crates only",
                    member.name
                ));
            }
        }
    }
    problems
}

/// The lines of a source file that show input or output, before its test module starts.
#[must_use]
pub fn io_lines(text: &str) -> Vec<usize> {
    let mut found = Vec::new();
    for (index, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.starts_with("#[cfg(test)]") {
            break;
        }
        if line.starts_with("//") {
            continue;
        }
        if IO_MARKS.iter().any(|mark| line.contains(mark)) {
            found.push(index + 1);
        }
    }
    found
}

/// Checks the purity rule for one crate: `files` are its source files under `src/`, as paths
/// relative to the crate folder with their text.
#[must_use]
pub fn check_purity(member: &Crate, files: &[(String, String)]) -> Vec<String> {
    if !member.role.is_pure() {
        return Vec::new();
    }
    let mut problems = Vec::new();
    for edge in &member.edge {
        if !files.iter().any(|(path, _)| path == edge) {
            problems.push(format!(
                "`{}` names the edge file `{edge}`, which does not exist",
                member.name
            ));
        }
    }
    for (path, text) in files {
        if member.edge.contains(path) {
            continue;
        }
        if let Some(line) = io_lines(text).first() {
            problems.push(format!(
                "`{}` is {:?}; {path}:{line} does input or output. Put it behind a seam, or \
                 in an edge file of a service",
                member.name, member.role
            ));
        }
    }
    problems
}

/// Reads every crate of both workspaces. A crate without a role is a problem.
pub fn load(root: &Path, workspaces: &[meta::Workspace]) -> (Vec<(Crate, String)>, Vec<String>) {
    let (mut crates, mut problems) = (Vec::new(), Vec::new());
    for member in workspaces.iter().flat_map(|workspace| &workspace.members) {
        if member.name == "workspace-hack" {
            continue;
        }
        let manifest = root.join(&member.dir).join("Cargo.toml");
        match std::fs::read_to_string(&manifest)
            .map_err(|error| error.to_string())
            .and_then(|text| read(&member.name, &text))
        {
            Ok(mut found) => {
                // A `build.rs` next to the manifest is a build script even when the manifest says nothing.
                found.build_script |= root.join(&member.dir).join("build.rs").is_file();
                crates.push((found, member.dir.clone()));
            }
            Err(problem) => problems.push(problem),
        }
    }
    (crates, problems)
}

/// Runs the direction and dependency rules.
pub fn check_direction(root: &Path, workspaces: &[meta::Workspace]) -> Vec<String> {
    let (crates, mut problems) = load(root, workspaces);
    let crates: Vec<Crate> = crates.into_iter().map(|(found, _)| found).collect();
    problems.extend(check_crates(&crates));
    problems
}

/// The crates that still wait to be sorted into a role.
pub fn seeded(root: &Path, workspaces: &[meta::Workspace]) -> Vec<String> {
    load(root, workspaces)
        .0
        .into_iter()
        .filter(|(found, _)| found.role == Role::Seeded)
        .map(|(found, _)| found.name)
        .collect()
}

/// Runs the purity rule over the tracked source files.
pub fn check_sources(
    root: &Path,
    workspaces: &[meta::Workspace],
    tracked: &[String],
) -> Vec<String> {
    let (crates, _) = load(root, workspaces);
    let mut problems = Vec::new();
    for (member, dir) in &crates {
        let prefix = format!("{dir}/");
        let files: Vec<(String, String)> = tracked
            .iter()
            .filter_map(|path| path.strip_prefix(&prefix))
            .filter(|path| {
                path.starts_with("src/")
                    && Path::new(path)
                        .extension()
                        .is_some_and(|extension| extension == "rs")
            })
            .filter_map(|path| {
                std::fs::read_to_string(root.join(dir).join(path))
                    .ok()
                    .map(|text| (path.to_owned(), text))
            })
            .collect();
        problems.extend(check_purity(member, &files));
    }
    problems
}

#[cfg(test)]
mod tests {
    use super::*;

    fn member(name: &str, role: Role, dependencies: &[&str]) -> Crate {
        Crate {
            dependencies: dependencies.iter().map(|&name| name.to_owned()).collect(),
            ..Crate::plain(name, role)
        }
    }

    fn raul_with_lab(optional: bool, features: &[(&str, &[&str])]) -> Vec<Crate> {
        let mut program = member("raul", Role::App, &["nvdev-lab"]);
        if optional {
            program.optional = vec!["nvdev-lab".to_owned()];
        }
        program.features = features
            .iter()
            .map(|(name, entries)| {
                (
                    (*name).to_owned(),
                    entries.iter().map(|entry| (*entry).to_owned()).collect(),
                )
            })
            .collect();
        vec![program, member("nvdev-lab", Role::Support, &[])]
    }

    #[test]
    fn raul_may_depend_on_the_lab_only_as_an_optional_dependency_behind_the_feature_lab() {
        let good = raul_with_lab(true, &[("lab", &["dep:nvdev-lab"])]);
        assert_eq!(check_crates(&good), Vec::<String>::new());
        let default_off = raul_with_lab(true, &[("default", &[]), ("lab", &["dep:nvdev-lab"])]);
        assert_eq!(check_crates(&default_off), Vec::<String>::new());
    }

    #[test]
    fn a_lab_dependency_that_is_not_optional_or_has_no_lab_feature_is_refused() {
        let not_optional = raul_with_lab(false, &[("lab", &["dep:nvdev-lab"])]);
        assert_eq!(check_crates(&not_optional).len(), 1);
        assert!(check_crates(&not_optional)[0].contains("optional = true"));
        let no_feature = raul_with_lab(true, &[]);
        assert!(check_crates(&no_feature)[0].contains("must have the feature"));
        let wrong = raul_with_lab(true, &[("lab", &["other"])]);
        assert_eq!(check_crates(&wrong).len(), 1);
    }

    #[test]
    fn the_lab_feature_may_not_be_on_by_default_directly_or_through_another_feature() {
        let direct = raul_with_lab(true, &[("default", &["lab"]), ("lab", &["dep:nvdev-lab"])]);
        assert!(check_crates(&direct)[0].contains("on by default"));
        let through = raul_with_lab(
            true,
            &[
                ("default", &["extras"]),
                ("extras", &["lab"]),
                ("lab", &["dep:nvdev-lab"]),
            ],
        );
        assert!(check_crates(&through)[0].contains("on by default"));
        let by_dep = raul_with_lab(
            true,
            &[("default", &["dep:nvdev-lab"]), ("lab", &["dep:nvdev-lab"])],
        );
        assert_eq!(check_crates(&by_dep).len(), 2);
    }

    #[test]
    fn only_the_feature_lab_may_switch_on_the_lab_crate() {
        let other = raul_with_lab(
            true,
            &[("lab", &["dep:nvdev-lab"]), ("tools", &["dep:nvdev-lab"])],
        );
        let problems = check_crates(&other);
        assert_eq!(problems.len(), 1);
        assert!(problems[0].contains("feature `tools`"));
    }

    #[test]
    fn no_other_crate_may_depend_on_the_lab_or_build_raul_with_the_feature() {
        let mut other = member("raul-cli", Role::Driver, &["nvdev-lab"]);
        other.optional = vec!["nvdev-lab".to_owned()];
        let crates = [other, member("nvdev-lab", Role::Support, &[])];
        assert_eq!(check_crates(&crates).len(), 1);
        let mut user = member("nvdev-systest", Role::Support, &["raul"]);
        user.asks_lab_of = vec!["raul".to_owned()];
        let crates = [user, member("raul", Role::App, &[])];
        let problems = check_crates(&crates);
        assert_eq!(problems.len(), 1);
        assert!(problems[0].contains("with the feature `lab`"));
    }

    #[test]
    fn a_manifest_gives_optional_dependencies_features_and_who_asks_for_lab() {
        let manifest = "[package]\nname = \"raul\"\n[package.metadata.raul]\nrole = \"app\"\n\
                        [features]\nlab = [\"dep:nvdev-lab\"]\n[dependencies]\n\
                        nvdev-lab = { path = \"../nvdev-lab\", optional = true }\n\
                        raul-cli = { path = \"../raul-cli\" }\n[dev-dependencies]\n\
                        raul-x = { path = \"../x\", features = [\"lab\"] }\n";
        let found = read("raul", manifest).unwrap();
        assert_eq!(found.optional, ["nvdev-lab"]);
        assert_eq!(found.features["lab"], ["dep:nvdev-lab"]);
        assert_eq!(found.asks_lab_of, ["raul-x"]);
    }

    #[test]
    fn a_manifest_without_a_role_is_refused() {
        let error = read("a", "[package]\nname = \"a\"\n").unwrap_err();
        assert!(error.contains("names no role"));
    }

    #[test]
    fn a_manifest_gives_role_edge_and_dependencies() {
        let manifest = "[package]\nname = \"a\"\n[package.metadata.raul]\nrole = \"service\"\n\
                        edge = [\"src/scan.rs\"]\n[dependencies]\nserde = \"1\"\n";
        let found = read("a", manifest).unwrap();
        assert_eq!(found.role, Role::Service);
        assert_eq!(found.edge, ["src/scan.rs"]);
        assert_eq!(found.dependencies, ["serde"]);
    }

    #[test]
    fn the_domain_does_not_depend_on_a_service_or_an_adapter() {
        let crates = [
            member("rules", Role::Domain, &["cases", "store"]),
            member("cases", Role::Service, &["rules"]),
            member("store", Role::Adapter, &["cases", "rules"]),
        ];
        assert_eq!(check_crates(&crates).len(), 2);
    }

    #[test]
    fn a_driver_reaches_an_adapter_only_through_an_app() {
        let crates = [
            member("cases", Role::Service, &[]),
            member("store", Role::Adapter, &["cases"]),
            member("cli", Role::Driver, &["cases", "store"]),
            member("bin", Role::App, &["cli", "store"]),
        ];
        let problems = check_crates(&crates);
        assert_eq!(problems.len(), 1);
        assert!(problems[0].contains("`cli`"));
    }

    #[test]
    fn a_pure_crate_does_not_link_an_outside_package() {
        let crates = [
            member("rules", Role::Domain, &["serde", "tokio"]),
            member("cli", Role::Driver, &["clap"]),
        ];
        let problems = check_crates(&crates);
        assert_eq!(problems.len(), 1);
        assert!(problems[0].contains("tokio"));
    }

    #[test]
    fn a_testkit_is_not_a_normal_dependency_of_shipped_code() {
        let crates = [
            member("kit", Role::Testkit, &[]),
            member("rules", Role::Domain, &["kit"]),
        ];
        assert_eq!(check_crates(&crates).len(), 1);
    }

    #[test]
    fn support_is_used_from_a_build_script_only() {
        let mut rules = member("rules", Role::Domain, &["helper"]);
        let crates = [member("helper", Role::Support, &[]), rules.clone()];
        assert_eq!(check_crates(&crates).len(), 1);
        rules.dependencies.clear();
        rules.build_dependencies = vec!["helper".to_owned()];
        let crates = [member("helper", Role::Support, &["rules"]), rules];
        assert_eq!(check_crates(&crates), Vec::<String>::new());
    }

    #[test]
    fn seeded_crates_are_outside_the_rules() {
        let crates = [
            member("old", Role::Seeded, &["bin", "tokio"]),
            member("bin", Role::App, &[]),
            member("rules", Role::Domain, &["old"]),
        ];
        assert_eq!(check_crates(&crates), Vec::<String>::new());
    }

    #[test]
    fn only_a_service_has_an_edge() {
        let mut rules = member("rules", Role::Domain, &[]);
        rules.edge = vec!["src/io.rs".to_owned()];
        assert_eq!(check_crates(&[rules]).len(), 1);
    }

    fn marks(text: &str) -> Vec<(usize, String)> {
        platform_marks(text)
    }

    #[test]
    fn a_path_or_system_type_marks_a_line_as_a_whole_token() {
        assert_eq!(
            marks("use std::path::Path;\n"),
            [(1, "std::path".to_owned())]
        );
        assert_eq!(marks("fn f(p: &PathBuf) {}\n"), [(1, "PathBuf".to_owned())]);
        assert_eq!(marks("let s: &OsStr = x;\n"), [(1, "OsStr".to_owned())]);
        assert_eq!(marks("let v = std::env::var(\"X\");\n").len(), 1);
        // A word that only contains a mark does not count.
        assert_eq!(
            marks("let pathology = Pathology::new();\nstruct MyPath;\n"),
            []
        );
        assert_eq!(marks("let x = std::pathology::thing;\n"), []);
    }

    #[test]
    fn a_platform_gate_marks_a_line_only_on_a_cfg_line() {
        assert_eq!(marks("#[cfg(windows)]\n"), [(1, "cfg(windows)".to_owned())]);
        assert_eq!(
            marks("#[cfg(any(unix, feature = \"x\"))]\n"),
            [(1, "cfg(unix)".to_owned())]
        );
        assert_eq!(
            marks("#[cfg(target_os = \"macos\")]\n"),
            [(1, "target_os".to_owned())]
        );
        assert_eq!(marks("if cfg!(target_family = \"unix\") {}\n").len(), 1);
        // The word alone, in a string, is not a gate.
        assert_eq!(marks("let name = \"windows\";\n"), []);
    }

    #[test]
    fn a_comment_line_marks_nothing_and_a_test_module_counts() {
        assert_eq!(marks("// uses std::path::Path\n/// Path docs\n"), []);
        let text = "fn a() {}\n#[cfg(test)]\nmod tests { use std::fs; }\n";
        assert_eq!(marks(text), [(3, "std::fs".to_owned())]);
    }

    #[test]
    fn a_system_package_is_one_that_binds_a_system_or_builds_native_code() {
        assert!(is_system_package("tokio"));
        assert!(is_system_package("libc"));
        assert!(is_system_package("libsqlite3-sys"));
        assert!(!is_system_package("serde"));
        assert!(!is_system_package("serde_json"));
    }

    #[test]
    fn input_and_output_is_found_outside_tests_and_comments() {
        let text = "// std::fs is not used\nfn a() {}\nuse std::fs;\n#[cfg(test)]\nmod tests { use std::process; }\n";
        assert_eq!(io_lines(text), [3]);
    }

    #[test]
    fn a_service_does_input_and_output_only_in_its_edge() {
        let mut cases = member("cases", Role::Service, &[]);
        cases.edge = vec!["src/scan.rs".to_owned()];
        let files = [
            ("src/scan.rs".to_owned(), "use std::fs;\n".to_owned()),
            ("src/lib.rs".to_owned(), "pub mod scan;\n".to_owned()),
        ];
        assert_eq!(check_purity(&cases, &files), Vec::<String>::new());
        let leak = [("src/lib.rs".to_owned(), "use std::fs;\n".to_owned())];
        // The edge file is missing, and the other file does input and output.
        assert_eq!(check_purity(&cases, &leak).len(), 2);
        let adapter = member("store", Role::Adapter, &[]);
        assert_eq!(check_purity(&adapter, &leak), Vec::<String>::new());
    }
}
