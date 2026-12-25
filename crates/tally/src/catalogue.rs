// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: tally/tally
//! The catalogue of one repository: `catalogue/tally.toml` (settings), `catalogue/sources.toml` (pinned reference
//! lists), `catalogue/ref/*.tsv` (the lists) and one TOML file per group in sub-directories.

use serde::Deserialize;
use std::collections::BTreeMap;
use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// Why something could not be read or reported.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    /// A mistake in what a file of the catalogue says; the file itself could be read.
    Data(String),
    /// A file could not be read, or something could not be run.
    Run(String),
}

impl Error {
    /// All errors as one, with a line for each, or nothing when there are none. One that could not be read outweighs
    /// the mistakes.
    #[must_use]
    pub fn all(errors: &[Error]) -> Option<Self> {
        let lines: Vec<String> = errors.iter().map(ToString::to_string).collect();
        let text = match lines.as_slice() {
            [] => return None,
            [one] => one.clone(),
            many => format!("{} problems\n  {}", many.len(), many.join("\n  ")),
        };
        if errors.iter().any(|e| matches!(e, Error::Run(_))) {
            Some(Error::Run(text))
        } else {
            Some(Error::Data(text))
        }
    }

    /// The same error with the place it is about in front.
    #[must_use]
    pub fn at(self, place: &str) -> Self {
        match self {
            Error::Data(e) => Error::Data(format!("{place}: {e}")),
            Error::Run(e) => Error::Run(format!("{place}: {e}")),
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Data(e) | Error::Run(e) => f.write_str(e),
        }
    }
}

impl From<String> for Error {
    fn from(e: String) -> Self {
        Error::Run(e)
    }
}

/// Where a feature comes from: the original program the repository reimplements, or this project.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, PartialOrd, Ord, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Origin {
    Original,
    Ours,
}

impl fmt::Display for Origin {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Origin::Original => "original",
            Origin::Ours => "ours",
        })
    }
}

/// What the catalogue says about an item. The states tally reports (tagged, passing, covered, gated) are computed
/// from this and the tests.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq)]
pub enum Declared {
    #[default]
    #[serde(rename = "missing")]
    Missing,
    #[serde(rename = "partial")]
    Partial,
    #[serde(rename = "implemented")]
    Implemented,
    #[serde(rename = "n/a")]
    NotApplicable,
    #[serde(rename = "deferred")]
    Deferred,
}

impl Declared {
    /// True for partial and implemented.
    #[must_use]
    pub fn is_implemented(self) -> bool {
        matches!(self, Declared::Partial | Declared::Implemented)
    }
}

/// Where a feature works. A feature that only the old programs have is built, and a player of this program does not have
/// it, so the progress pages ([`crate::stage`]) do not call it built.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, serde::Serialize)]
pub enum Reach {
    #[default]
    #[serde(rename = "this program")]
    ThisProgram,
    #[serde(rename = "old programs")]
    OldPrograms,
}

/// `catalogue/tally.toml`.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    #[serde(default)]
    pub repo: RepoSettings,
    #[serde(default)]
    pub scan: ScanSettings,
    #[serde(default)]
    pub ids: IdsSettings,
    /// Titles of the areas (the first segment of a group id).
    #[serde(default)]
    pub areas: BTreeMap<String, String>,
    #[serde(default)]
    pub report: ReportSettings,
    #[serde(default)]
    pub data: Vec<DataCases>,
    /// Covers maps: TSV files that tag tests in files the repository does not edit.
    #[serde(default)]
    pub map: Vec<CoverMaps>,
    #[serde(default)]
    pub evidence: Vec<Evidence>,
    #[serde(default)]
    pub check: CheckSettings,
    #[serde(default)]
    pub progress: ProgressSettings,
}

/// `[check]`: how strict `tally check` is.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CheckSettings {
    /// A title that is not fit for a reader ([`crate::titles`]) is an error; a warning when false.
    #[serde(default)]
    pub strict_titles: bool,
}

/// `[progress]`: where the features show on the progress pages ([`crate::progress`]).
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProgressSettings {
    /// The folder the catalogue's paths are relative to, when `report --tracks` reads it from the root of the
    /// repository with the others. A report of its own gets that folder as `--root`.
    pub root: Option<String>,
    /// The track of `tracks.toml` ([`crate::tracks`]) every feature belongs to; a catalogue without one shows on no
    /// track.
    pub track: Option<String>,
    /// A program the project builds and checks itself with. It is on no track; the site has a page of its own for it.
    #[serde(default)]
    pub tooling: bool,
    /// The name a reader sees for the catalogue.
    pub name: Option<String>,
    /// The capability of the ids that start with a prefix, where it is not the first segment ([`crate::capability`]).
    #[serde(default)]
    pub capabilities: crate::capability::Overrides,
}

/// Covers maps (`[[map]]`): each file matching `files` is a TSV of `test<TAB>covers[<TAB>table]` rows
/// ([`crate::scan::map_rows`]).
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CoverMaps {
    /// A path pattern relative to the repository root (`.fork/catalogue/covers.d/*.tsv`).
    pub files: String,
}

/// `[report]`: what the headline row of a report (the first bar, the total line) counts.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReportSettings {
    /// Show the headline row at all; `false` leaves only the per-area rows.
    #[serde(default = "yes")]
    pub total: bool,
    /// Areas whose items the headline row leaves out, such as a very large area that would hide every other one.
    /// They keep their own row, and `totals` in the JSON (which the ratchet reads) still counts them.
    #[serde(default)]
    pub leave_out_of_total: Vec<String>,
    /// How reports name the items (and the share) that work another way (evidence `works`).
    #[serde(default = "works_label")]
    pub works_label: String,
    /// How reports name the done part of a share (evidence `share_column`): the second bar reads
    /// "`share_label` share" and "N% `share_label` on average".
    #[serde(default = "share_label")]
    pub share_label: String,
}

impl Default for ReportSettings {
    fn default() -> Self {
        ReportSettings {
            total: true,
            leave_out_of_total: Vec::new(),
            works_label: works_label(),
            share_label: share_label(),
        }
    }
}

fn works_label() -> String {
    "works another way".into()
}

fn share_label() -> String {
    "done".into()
}

fn yes() -> bool {
    true
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RepoSettings {
    /// The cargo package name, which nextest uses as the test binary id (`<package>`, `<package>::<test file>`).
    /// Read from `Cargo.toml` when absent.
    pub package: Option<String>,
    /// A display name for reports; the package name when absent.
    pub name: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScanSettings {
    /// Directories (relative to the repository root) whose `.rs` files are scanned for `covers(&[...])`.
    #[serde(default = "default_scan_paths")]
    pub paths: Vec<String>,
}

impl Default for ScanSettings {
    fn default() -> Self {
        ScanSettings {
            paths: default_scan_paths(),
        }
    }
}

fn default_scan_paths() -> Vec<String> {
    vec!["src".into(), "tests".into()]
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IdsSettings {
    /// The copy of the generator build.rs includes; `tally check` fails when it differs from this tally's.
    #[serde(default = "default_generator")]
    pub generator: Option<String>,
}

impl Default for IdsSettings {
    fn default() -> Self {
        IdsSettings {
            generator: default_generator(),
        }
    }
}

#[allow(clippy::unnecessary_wraps)]
fn default_generator() -> Option<String> {
    Some("catalogue/tally_ids_gen.rs".into())
}

/// Data-driven test cases: each file matching `files` lists `covers = [...]`, run by the test `test`.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DataCases {
    /// A path pattern relative to the repository root; `*` matches one path segment (`tests/golden/*/covers.toml`).
    pub files: String,
    /// The test that runs these cases: `<file>::<function>`, for example `tests/golden.rs::every_case_passes`.
    pub test: String,
}

/// An importer whose rows say which items are implemented; the catalogue must agree with it.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Evidence {
    /// `tsv`, `ledger`, `capabilities` or `contracts`.
    pub kind: String,
    /// The file, relative to the repository root.
    pub path: String,
    /// The column with the full item id (TSV, default `id`), or the function address (ledger, default `address`).
    pub key_column: Option<String>,
    /// The column with the state. TSV: when absent every row counts as implemented. Ledger: default `status`.
    pub status_column: Option<String>,
    /// The values of `status_column` that mean implemented. Ledger default: `translated`, `static init (table)`.
    #[serde(default)]
    pub implemented: Vec<String>,
    /// Only these groups are compared; all groups when empty. A ledger names exactly one: the group of the functions.
    #[serde(default)]
    pub groups: Vec<String>,
    /// TSV only: the values of `status_column` that mean the item is not implemented but works another way (for
    /// example through a fallback). Reports show such items as their own segment; they still count as missing.
    #[serde(default)]
    pub works: Vec<String>,
    /// TSV only: a column with each item's share as `done/works/total` (whole units, such as functions): how many
    /// units are done, how many more work another way, out of how many. Reports show the average share of an area.
    pub share_column: Option<String>,
}

/// `catalogue/sources.toml`.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sources {
    #[serde(default)]
    pub source: Vec<Source>,
}

/// One pinned reference: an upstream repository at a tag and commit, and the list made from it.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Source {
    pub id: String,
    pub name: Option<String>,
    /// `https://github.com/<owner>/<repo>`.
    pub repo: String,
    /// The release tag the list was read from.
    pub tag: String,
    /// The commit the tag points to (40 hex digits).
    pub commit: String,
    pub licence: String,
    /// The date the upstream files were read (YYYY-MM-DD).
    pub read: String,
    /// How the list is made: `manual` (written by hand from `upstream`), `tsv` (taken from an upstream TSV file),
    /// `ledger` (one row per function of an nv-rs ledger or engine map).
    pub extractor: String,
    /// The list, relative to the catalogue directory (`ref/<name>.tsv`).
    pub list: String,
    /// SHA-256 of the list file.
    pub sha256: String,
    /// SHA-256 of each upstream file at `commit`, by its path in the upstream repository.
    #[serde(default)]
    pub upstream: BTreeMap<String, String>,
    /// For `extractor = "tsv"`: which upstream file and columns.
    pub tsv: Option<TsvExtract>,
    /// For `extractor = "ledger"`: which upstream file.
    pub ledger: Option<LedgerExtract>,
    /// Base URL of the raw files; `https://raw.githubusercontent.com/<owner>/<repo>` when absent.
    pub raw: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TsvExtract {
    /// The upstream path of the TSV file (one of `upstream`).
    pub from: String,
    pub key_column: String,
    pub title_column: String,
    /// Keep only rows whose `where_column` equals `where_value`.
    pub where_column: Option<String>,
    pub where_value: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LedgerExtract {
    /// The upstream path of the ledger or engine map (one of `upstream`), with `address` and `name` columns.
    pub from: String,
}

/// One group file.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GroupFile {
    pub group: GroupHead,
    #[serde(default)]
    pub item: Vec<ItemDecl>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GroupHead {
    pub id: String,
    pub title: String,
    pub origin: Origin,
    /// The source (`sources.toml` id) the group follows, if any.
    pub reference: Option<String>,
    /// A reference list (relative to the catalogue directory) whose rows become items.
    pub items_from: Option<String>,
    /// The state of items that come from `items_from` and have no `[[item]]` of their own.
    pub items_from_status: Option<Declared>,
    /// Where the items work that do not say it themselves; in this program when absent.
    pub reach: Option<Reach>,
    /// The source of `ports/sources.toml` ([`crate::ports`]) that the code of the items came from, when they do not say
    /// it themselves; the project's own work when absent.
    pub ported_from: Option<String>,
    pub notes: Option<String>,
    /// Column headings for `tally doc` tables.
    pub item_column: Option<String>,
    pub status_column: Option<String>,
    pub notes_column: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ItemDecl {
    pub id: String,
    pub title: Option<String>,
    #[serde(default)]
    pub status: Declared,
    /// The status text in generated tables, when it says more than the state (`supported, except look-around`).
    pub label: Option<String>,
    pub notes: Option<String>,
    /// Why an item is n/a or deferred.
    pub reason: Option<String>,
    /// Why the item cannot be covered by CI (it needs game data or an oracle).
    pub gated: Option<String>,
    /// Rows of reference lists this item answers: `<source id>:<key>`.
    #[serde(default, rename = "ref")]
    pub refs: Vec<String>,
    /// Where it is implemented: `<path>` or `<path>#<text the file contains>`, relative to the repository root.
    #[serde(default)]
    pub evidence: Vec<String>,
    /// Where it works, when that is not what the group says.
    pub reach: Option<Reach>,
    /// Earlier full ids of this item.
    #[serde(default)]
    pub aliases: Vec<String>,
    /// Why the item is retired. Its id stays reserved.
    pub retired: Option<String>,
    pub origin: Option<Origin>,
    /// The source the code came from, when that is not what the group says.
    pub ported_from: Option<String>,
}

/// An item with its group's context, as the rest of tally sees it.
#[derive(Clone, Debug)]
pub struct Item {
    pub id: String,
    pub group: String,
    pub title: String,
    pub origin: Origin,
    pub declared: Declared,
    pub label: Option<String>,
    pub notes: Option<String>,
    pub reason: Option<String>,
    pub gated: Option<String>,
    pub refs: Vec<String>,
    pub evidence: Vec<String>,
    pub reach: Reach,
    /// The reach its own `[[item]]` gives, for the check of that line.
    pub own_reach: Option<Reach>,
    /// The source the code came from; none for the project's own work.
    pub ported_from: Option<String>,
    pub aliases: Vec<String>,
    pub retired: Option<String>,
    /// The file it is declared in (relative to the repository root, `/` separators).
    pub file: String,
}

impl Item {
    /// The item an `[[item]]` declares in a group.
    pub(crate) fn declared(group: &GroupHead, d: &ItemDecl, file: &str) -> Self {
        Item {
            id: format!("{}.{}", group.id, d.id),
            group: group.id.clone(),
            title: d.title.clone().unwrap_or_else(|| d.id.clone()),
            origin: d.origin.unwrap_or(group.origin),
            declared: d.status,
            label: d.label.clone(),
            notes: d.notes.clone(),
            reason: d.reason.clone(),
            gated: d.gated.clone(),
            refs: d.refs.clone(),
            evidence: d.evidence.clone(),
            reach: d.reach.or(group.reach).unwrap_or_default(),
            own_reach: d.reach,
            ported_from: d.ported_from.clone().or_else(|| group.ported_from.clone()),
            aliases: d.aliases.clone(),
            retired: d.retired.clone(),
            file: file.to_string(),
        }
    }

    /// The item of a row of the group's list that has no `[[item]]`.
    fn listed(group: &GroupHead, row: &RefRow, file: &str) -> Self {
        Item {
            id: format!("{}.{}", group.id, row.key),
            group: group.id.clone(),
            title: row.title.clone(),
            origin: group.origin,
            declared: group.items_from_status.unwrap_or_default(),
            label: None,
            notes: None,
            reason: None,
            gated: None,
            refs: group
                .reference
                .iter()
                .map(|s| format!("{s}:{}", row.key))
                .collect(),
            evidence: Vec::new(),
            reach: group.reach.unwrap_or_default(),
            own_reach: None,
            ported_from: group.ported_from.clone(),
            aliases: Vec::new(),
            retired: None,
            file: file.to_string(),
        }
    }

    /// Counted in a total: neither not needed nor retired.
    #[must_use]
    pub fn in_total(&self) -> bool {
        self.retired.is_none() && self.declared != Declared::NotApplicable
    }
}

/// A group with its items.
#[derive(Clone, Debug)]
pub struct Group {
    pub head: GroupHead,
    pub file: String,
    pub items: Vec<Item>,
}

impl Group {
    #[must_use]
    pub fn area(&self) -> &str {
        self.head.id.split('.').next().unwrap_or("")
    }
}

/// A row of a reference list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RefRow {
    pub key: String,
    pub title: String,
}

/// Everything read from one repository.
#[derive(Clone, Debug)]
pub struct Catalogue {
    pub root: PathBuf,
    pub dir: PathBuf,
    pub settings: Settings,
    pub sources: Sources,
    pub groups: Vec<Group>,
    /// Problems found while reading: a file that does not parse is reported here so the other checks still run.
    pub errors: Vec<Error>,
    /// Whether every group file and list was read. When not, `groups` may lack an id that a file does have.
    pub complete: bool,
}

impl Catalogue {
    /// Every item, retired ones included.
    pub fn items(&self) -> impl Iterator<Item = &Item> {
        self.groups.iter().flat_map(|g| g.items.iter())
    }

    /// The cargo package name.
    #[must_use]
    pub fn package(&self) -> String {
        if let Some(p) = &self.settings.repo.package {
            return p.clone();
        }
        package_from_cargo(&self.root).unwrap_or_else(|| "crate".into())
    }

    /// The cargo package a file belongs to and the file's path inside it: the nearest directory above the file,
    /// up to the repository root, whose `Cargo.toml` has a `[package]`. A file of the root package (or of no
    /// package) belongs to [`Catalogue::package`]. So one catalogue covers a workspace of many packages:
    /// `crates/jip/src/lib.rs` is `("jip", "src/lib.rs")`.
    #[must_use]
    pub fn package_for(&self, file: &str) -> (String, String) {
        let parts: Vec<&str> = file.split('/').collect();
        for n in (1..parts.len()).rev() {
            let dir = parts[..n].join("/");
            if let Some(name) = package_from_cargo(&self.root.join(&dir)) {
                return (name, parts[n..].join("/"));
            }
        }
        (self.package(), file.to_string())
    }

    /// The settings file as a message names it.
    #[must_use]
    pub fn settings_file(&self) -> String {
        format!("{}/tally.toml", rel(&self.root, &self.dir))
    }

    /// The name of the catalogue's folder (`loot` for `catalogue/loot`), which with a feature's id names the feature
    /// among all catalogues.
    #[must_use]
    pub fn id(&self) -> String {
        folder_name(&self.dir)
    }

    /// The display name.
    #[must_use]
    pub fn name(&self) -> String {
        self.settings
            .repo
            .name
            .clone()
            .unwrap_or_else(|| self.package())
    }
}

/// The last part of a catalogue's path, or the whole path when it has no name (`.`).
#[must_use]
pub fn folder_name(dir: &Path) -> String {
    dir.file_name()
        .unwrap_or(dir.as_os_str())
        .to_string_lossy()
        .into_owned()
}

/// Path relative to `root` with `/` separators.
#[must_use]
pub fn rel(root: &Path, path: &Path) -> String {
    let p = path.strip_prefix(root).unwrap_or(path);
    p.components()
        .map(|c| c.as_os_str().to_string_lossy().into_owned())
        .collect::<Vec<_>>()
        .join("/")
}

pub(crate) fn package_from_cargo(root: &Path) -> Option<String> {
    let text = fs::read_to_string(root.join("Cargo.toml")).ok()?;
    let value: toml::Table = toml::from_str(&text).ok()?;
    value
        .get("package")?
        .get("name")?
        .as_str()
        .map(str::to_string)
}

/// Reads a TSV reference list: a header line naming the columns (`key` and `title` first), then one row per line.
///
/// # Errors
/// When the file cannot be read or has no header.
pub fn read_list(path: &Path) -> Result<Vec<RefRow>, Error> {
    let at = |e: String| format!("{}: {e}", path.display());
    let text = fs::read_to_string(path).map_err(|e| Error::Run(at(e.to_string())))?;
    parse_list(&text).map_err(|e| Error::Data(at(e)))
}

/// Parses the text of a reference list.
///
/// # Errors
/// When the header is not `key<TAB>title...` or a row has an empty key.
pub fn parse_list(text: &str) -> Result<Vec<RefRow>, String> {
    let mut lines = text.lines();
    let header = lines
        .next()
        .ok_or("empty list: the first line must be `key<TAB>title`")?;
    let cols: Vec<&str> = header.split('\t').collect();
    if cols.len() < 2 || cols[0] != "key" || cols[1] != "title" {
        return Err("the first line must be `key<TAB>title`".into());
    }
    let mut rows = Vec::new();
    for (n, line) in lines.enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let mut parts = line.split('\t');
        let key = parts.next().unwrap_or("").trim().to_string();
        let title = parts.next().unwrap_or("").trim().to_string();
        if key.is_empty() {
            return Err(format!("line {}: empty key", n + 2));
        }
        rows.push(RefRow { key, title });
    }
    Ok(rows)
}

fn read_toml<T: serde::de::DeserializeOwned>(path: &Path, root: &Path) -> Result<T, Error> {
    let file = rel(root, path);
    let text = fs::read_to_string(path).map_err(|e| Error::Run(format!("{file}: {e}")))?;
    parse_toml(&text, &file)
}

/// Parses the text of a file; a mistake in it names the file.
fn parse_toml<T: serde::de::DeserializeOwned>(text: &str, file: &str) -> Result<T, Error> {
    toml::from_str(text).map_err(|e| Error::Data(format!("{file}: {}", e.to_string().trim_end())))
}

/// Whether there is something with this name. A link whose target is gone is there, so that reading it fails and it
/// does not pass for a file nobody wrote.
///
/// # Errors
/// When that cannot be told.
pub fn is_there(path: &Path) -> Result<bool, Error> {
    match fs::symlink_metadata(path) {
        Ok(_) => Ok(true),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(e) => Err(unread(path, &e)),
    }
}

/// The error for a path that could not be read.
pub(crate) fn unread(path: &Path, e: &io::Error) -> Error {
    Error::Run(format!("{}: {e}", path.display()))
}

/// What is in a folder, sorted, each with whether it is a folder itself. What cannot be read goes to `errors`, also a
/// link to nothing: a whole area may have been behind it.
pub(crate) fn list(dir: &Path, errors: &mut Vec<Error>) -> Vec<(PathBuf, bool)> {
    let mut out = Vec::new();
    let entries: io::Result<Vec<fs::DirEntry>> = fs::read_dir(dir).and_then(Iterator::collect);
    match entries {
        Ok(entries) => {
            for path in entries.iter().map(fs::DirEntry::path) {
                match fs::metadata(&path) {
                    Ok(m) => out.push((path, m.is_dir())),
                    Err(e) => errors.push(unread(&path, &e)),
                }
            }
        }
        Err(e) => errors.push(unread(dir, &e)),
    }
    out.sort();
    out
}

/// The group files below a folder of an area.
fn group_files(dir: &Path, out: &mut Vec<PathBuf>, errors: &mut Vec<Error>) {
    for (path, is_dir) in list(dir, errors) {
        if is_dir {
            group_files(&path, out, errors);
        } else if path.extension().is_some_and(|e| e == "toml") {
            out.push(path);
        }
    }
}

/// Reads only the settings of the catalogue in `dir`; the defaults when it has no `tally.toml`.
///
/// # Errors
/// When the file cannot be read or does not parse.
pub fn load_settings(root: &Path, dir: &Path) -> Result<Settings, Error> {
    let path = dir.join("tally.toml");
    if is_there(&path)? {
        read_toml(&path, root)
    } else {
        Ok(Settings::default())
    }
}

fn load_sources(root: &Path, dir: &Path) -> Result<Sources, Error> {
    let path = dir.join("sources.toml");
    if is_there(&path)? {
        read_toml(&path, root)
    } else {
        Ok(Sources::default())
    }
}

/// Reads the catalogue under `root` (the repository) from `dir` (usually `root/catalogue`).
///
/// # Errors
/// When `dir` does not exist. Problems inside files are collected in [`Catalogue::errors`].
pub fn load(root: &Path, dir: &Path) -> Result<Catalogue, String> {
    if !dir.is_dir() {
        return Err(format!("no catalogue directory at {}", dir.display()));
    }
    let mut errors = Vec::new();
    let settings = load_settings(root, dir).unwrap_or_else(|e| {
        errors.push(e);
        Settings::default()
    });
    let sources = load_sources(root, dir).unwrap_or_else(|e| {
        errors.push(e);
        Sources::default()
    });

    // The group files are the ones the generator of the ids reads (`idsgen::group_files`), which stops at what it
    // cannot read. Top-level files other than the two settings files are mistakes: groups live in sub-directories. No
    // id is expected in them, so they leave the catalogue complete.
    let before = errors.len();
    let mut files = Vec::new();
    let mut misplaced = Vec::new();
    for (p, is_dir) in list(dir, &mut errors) {
        let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if is_dir && name != "ref" {
            group_files(&p, &mut files, &mut errors);
        } else if !is_dir
            && p.extension().is_some_and(|e| e == "toml")
            && name != "tally.toml"
            && name != "sources.toml"
        {
            misplaced.push(Error::Data(format!(
                "{}: group files belong in a sub-directory named after the area",
                rel(root, &p)
            )));
        }
    }
    files.sort();

    let mut groups = Vec::new();
    for file in files {
        let gf: GroupFile = match read_toml(&file, root) {
            Ok(gf) => gf,
            Err(e) => {
                errors.push(e);
                continue;
            }
        };
        let file_rel = rel(root, &file);
        let mut items: Vec<Item> = gf
            .item
            .iter()
            .map(|d| Item::declared(&gf.group, d, &file_rel))
            .collect();
        if let Some(list) = &gf.group.items_from {
            match read_list(&dir.join(list)) {
                Ok(rows) => {
                    let declared: BTreeMap<String, usize> = items
                        .iter()
                        .enumerate()
                        .map(|(n, i)| (i.id.clone(), n))
                        .collect();
                    for row in rows {
                        let id = format!("{}.{}", gf.group.id, row.key);
                        // An [[item]] of a listed row states only what differs: it keeps the row's title (unless
                        // it gives its own) and answers the row of the group's reference (unless it names refs).
                        if let Some(&n) = declared.get(&id) {
                            let it = &mut items[n];
                            let decl = &gf.item[n];
                            if decl.title.is_none() {
                                it.title.clone_from(&row.title);
                            }
                            if decl.refs.is_empty() {
                                it.refs = gf
                                    .group
                                    .reference
                                    .iter()
                                    .map(|s| format!("{s}:{}", row.key))
                                    .collect();
                            }
                            continue;
                        }
                        items.push(Item::listed(&gf.group, &row, &file_rel));
                    }
                }
                Err(e) => errors.push(e.at(&format!("{file_rel}: items_from"))),
            }
        }
        groups.push(Group {
            head: gf.group,
            file: file_rel,
            items,
        });
    }
    let complete = errors.len() == before;
    errors.append(&mut misplaced);
    Ok(Catalogue {
        root: root.to_path_buf(),
        dir: dir.to_path_buf(),
        settings,
        sources,
        groups,
        complete,
        errors,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::own::{covers, ids};

    /// A group file with these lines in its head and in its one item.
    fn group(head: &str, item: &str) -> Result<GroupFile, Error> {
        let text = format!(
            "[group]\nid = \"a.b\"\ntitle = \"B\"\norigin = \"ours\"\n{head}\n\n[[item]]\nid = \"c\"\n{item}\n"
        );
        parse_toml(&text, "catalogue/a/b.toml")
    }

    const THIS: &str = "reach = \"this program\"";
    const OLD: &str = "reach = \"old programs\"";

    #[test]
    fn the_reach_of_an_item_goes_before_the_one_of_its_group() {
        covers(&[ids::progress::model::REACH]);
        for (head, line, reach, own) in [
            ("", "", Reach::ThisProgram, None),
            (THIS, "", Reach::ThisProgram, None),
            (OLD, "", Reach::OldPrograms, None),
            ("", OLD, Reach::OldPrograms, Some(Reach::OldPrograms)),
            (THIS, OLD, Reach::OldPrograms, Some(Reach::OldPrograms)),
            (OLD, THIS, Reach::ThisProgram, Some(Reach::ThisProgram)),
        ] {
            let gf = group(head, line).unwrap();
            let it = Item::declared(&gf.group, &gf.item[0], "b.toml");
            assert_eq!((it.reach, it.own_reach), (reach, own), "{head:?} {line:?}");
        }
    }

    #[test]
    fn an_item_that_comes_only_from_a_list_has_the_reach_of_its_group() {
        covers(&[ids::progress::model::REACH]);
        let row = RefRow {
            key: "d".into(),
            title: "D".into(),
        };
        for (head, reach) in [
            ("", Reach::ThisProgram),
            (THIS, Reach::ThisProgram),
            (OLD, Reach::OldPrograms),
        ] {
            let gf = group(head, "").unwrap();
            let it = Item::listed(&gf.group, &row, "b.toml");
            assert_eq!((it.reach, it.own_reach), (reach, None), "{head:?}");
        }
    }

    #[test]
    fn a_reach_other_than_the_two_is_a_mistake_that_names_the_file() {
        covers(&[ids::progress::model::REACH]);
        for value in ["\"old program\"", "\"Old programs\"", "\"\"", "true"] {
            let line = format!("reach = {value}");
            for read in [group(&line, ""), group("", &line)] {
                let e = read.unwrap_err();
                assert!(matches!(e, Error::Data(_)), "{value}: {e}");
                assert!(e.to_string().starts_with("catalogue/a/b.toml: "), "{e}");
                assert!(e.to_string().contains(&line), "{e}");
            }
        }
    }
}
