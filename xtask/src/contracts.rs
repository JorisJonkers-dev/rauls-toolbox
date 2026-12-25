// SPDX-License-Identifier: GPL-3.0-only

//! `cargo xtask contracts --base <rev>`: a committed schema or WIT file that changed in a way
//! that needs a new version cannot land without one (decision D42, docs/design/contracts.md).
//!
//! `xtask/contracts.toml` names every contract with its files, where the version of each file is
//! read, its open lists and its change list. The version of a JSON schema is the `.vN` of its
//! name, or else a constant of its crate; of a WIT file it is the version of its package.

mod diff;
mod schema;
mod wit;

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result, bail};
use clap::Args;
use globset::{GlobBuilder, GlobMatcher};
use serde::Deserialize;

use self::diff::{Difference, Rule};
use crate::git;

/// The list of the contracts, from the repository root.
const LIST: &str = "xtask/contracts.toml";

/// The words with which a line of a change list says that a change stays in its version.
const BREAKS: &str = "breaks readers";

#[derive(Debug, Args)]
pub struct ContractsArgs {
    /// The revision to compare with: its merge base with `HEAD` is what is read.
    #[arg(long)]
    base: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct List {
    /// Before 1.0 a breaking change may keep its version when its line says so.
    before_1_0: bool,
    #[serde(rename = "contract")]
    contracts: Vec<Contract>,
    #[serde(default)]
    left_out: Vec<LeftOut>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Contract {
    name: String,
    /// The change list; the first change that needs a line makes the file.
    changes: String,
    /// Lists that readers need not understand completely, as `<file name>#<pointer>`.
    #[serde(default)]
    open: Vec<String>,
    files: Vec<Entry>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Entry {
    path: String,
    /// `<file>:<constant>`, for files whose name has no `.vN`.
    version: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct LeftOut {
    path: String,
    reason: String,
}

/// The files of the repository at one time.
trait Tree {
    fn paths(&self) -> Result<Vec<String>>;
    fn read(&self, path: &str) -> Result<Option<String>>;

    /// The committed schema and WIT files.
    fn schemas(&self) -> Result<BTreeSet<String>> {
        Ok(self.paths()?.into_iter().filter(|p| is_schema(p)).collect())
    }
}

/// A folder named for schemas holds them, and one named `contracts` those with a `.vN`: beside them
/// lie examples.
fn is_schema(path: &str) -> bool {
    let (folders, name) = path.rsplit_once('/').unwrap_or(("", path));
    is_wit(path)
        || (name.rsplit_once('.').is_some_and(|(_, e)| e == "json")
            && (name.ends_with(".schema.json")
                || folders.split('/').any(|folder| {
                    folder == "schema"
                        || folder == "schemas"
                        || (folder == "contracts" && numbered(path).is_some())
                })))
}

fn is_wit(path: &str) -> bool {
    Path::new(path).extension().is_some_and(|e| e == "wit")
}

fn glob(pattern: &str) -> Result<GlobMatcher> {
    Ok(GlobBuilder::new(pattern)
        .literal_separator(true)
        .build()
        .with_context(|| format!("{LIST}: `{pattern}` is no pattern"))?
        .compile_matcher())
}

fn file_name(path: &str) -> &str {
    path.rsplit_once('/').map_or(path, |(_, name)| name)
}

/// The path without its `.vN` and the `N`, for a name such as `profile.v2.json`.
fn numbered(path: &str) -> Option<(&str, u32)> {
    let (stem, number) = path.strip_suffix(".json")?.rsplit_once(".v")?;
    Some((stem, number.parse().ok()?))
}

/// The highest number that the constant `name` holds: `= 2;` or `= &[1, 2];`.
fn constant(text: &str, name: &str) -> Option<u32> {
    let start = text.find(&format!("const {name}:"))?;
    let declared = &text[start..start + text[start..].find(';')?];
    let (_, value) = declared.split_once('=')?;
    // Only the digits a word starts with: `2u32` is 2, and `u32` is no number.
    value
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter_map(|word| {
            word.split(|c: char| !c.is_ascii_digit())
                .next()?
                .parse()
                .ok()
        })
        .max()
}

fn version_at(tree: &dyn Tree, source: &str) -> Result<Option<u32>> {
    let Some((file, name)) = source.rsplit_once(':') else {
        bail!("{LIST}: `{source}` is not `<file>:<constant>`");
    };
    Ok(tree.read(file)?.and_then(|text| constant(&text, name)))
}

impl List {
    fn read(tree: &dyn Tree) -> Result<Option<Self>> {
        tree.read(LIST)?
            .map(|text| toml::from_str(&text).with_context(|| format!("{LIST} is not valid")))
            .transpose()
    }

    /// Every entry of a contract that names the path.
    fn owners(&self, path: &str) -> Result<Vec<(&Contract, &Entry)>> {
        let mut found = Vec::new();
        for contract in &self.contracts {
            for entry in &contract.files {
                if glob(&entry.path)?.is_match(path) {
                    found.push((contract, entry));
                }
            }
        }
        Ok(found)
    }

    fn leaves_out(&self, path: &str) -> Result<bool> {
        for left in &self.left_out {
            if glob(&left.path)?.is_match(path) {
                return Ok(true);
            }
        }
        Ok(false)
    }
}

/// What the check found.
#[derive(Debug, Default)]
struct Outcome {
    faults: Vec<String>,
    /// What passes and should not be overlooked.
    notes: Vec<String>,
    compared: usize,
}

/// The pointers of the open lists of a contract that are in a file of this name.
fn open_places(contract: &Contract, name: &str) -> Result<BTreeSet<String>> {
    let mut found = BTreeSet::new();
    for entry in &contract.open {
        let (file, pointer) = entry
            .split_once('#')
            .with_context(|| format!("{LIST}: `{entry}` is not `<file name>#<pointer>`"))?;
        if glob(file)?.is_match(name) {
            found.insert(pointer.to_owned());
        }
    }
    Ok(found)
}

/// Whether the file holds something at the place.
fn holds(path: &str, text: &str, place: &str) -> bool {
    if is_wit(path) {
        wit::Package::read(text).is_ok_and(|package| package.items.contains_key(place))
    } else {
        serde_json::from_str::<serde_json::Value>(text)
            .is_ok_and(|schema| schema.pointer(place).is_some())
    }
}

/// Why a contract file cannot be read at all, when it cannot.
fn unreadable(path: &str, text: &str) -> Option<String> {
    if is_wit(path) {
        wit::Package::read(text).err().map(|e| format!("{e:#}"))
    } else {
        let read = serde_json::from_str::<serde_json::Value>(text);
        read.err().map(|e| format!("no JSON: {e}"))
    }
}

/// The faults of the list and its files: every committed schema is named once or left out and can
/// be read, and nothing in the list is stale.
fn check_list(list: &List, now: &dyn Tree, faults: &mut Vec<String>) -> Result<()> {
    let schemas = now.schemas()?;
    for path in &schemas {
        let owners = list.owners(path)?;
        let left = list.leaves_out(path)?;
        match owners.len() + usize::from(left) {
            0 => faults.push(format!(
                "{path}: no contract in {LIST} names it, and it is not left out"
            )),
            1 => {}
            _ => faults.push(format!("{path}: {LIST} names it more than once")),
        }
        let Some((_, entry)) = owners.first() else {
            continue;
        };
        // No line in a change list makes up for a file that nothing can read.
        if let Some(reason) = unreadable(path, &now.read(path)?.unwrap_or_default()) {
            faults.push(format!("{path}: it cannot be read ({reason})"));
        }
        if is_wit(path) || numbered(path).is_some() {
            continue;
        }
        match &entry.version {
            None => faults.push(format!(
                "{path}: its name has no `.vN`, so its entry in {LIST} needs `version`"
            )),
            Some(source) if version_at(now, source)?.is_none() => {
                faults.push(format!("{path}: no version number at `{source}`"));
            }
            Some(_) => {}
        }
    }
    let patterns = list.contracts.iter().flat_map(|c| &c.files);
    let left = list.left_out.iter().map(|left| &left.path);
    for pattern in patterns.map(|entry| &entry.path).chain(left) {
        let matcher = glob(pattern)?;
        if !schemas.iter().any(|path| matcher.is_match(path)) {
            faults.push(format!("{LIST}: `{pattern}` names no file"));
        }
    }
    for left in &list.left_out {
        if left.reason.trim().is_empty() {
            faults.push(format!(
                "{LIST}: `{}` is left out without a reason",
                left.path
            ));
        }
    }
    for contract in &list.contracts {
        let mut names = BTreeSet::new();
        let mut files = Vec::new();
        for path in &schemas {
            if list
                .owners(path)?
                .iter()
                .any(|(c, _)| c.name == contract.name)
            {
                if !names.insert(file_name(path)) {
                    faults.push(format!(
                        "{}: two files are named `{}`, so a change list cannot tell them apart",
                        contract.name,
                        file_name(path)
                    ));
                }
                files.push((path, now.read(path)?.unwrap_or_default()));
            }
        }
        for open in &contract.open {
            let (name, place) = open.split_once('#').unwrap_or((open, ""));
            let matcher = glob(name)?;
            if !files
                .iter()
                .any(|(path, text)| matcher.is_match(file_name(path)) && holds(path, text, place))
            {
                faults.push(format!(
                    "{LIST}: the open list `{open}` is in no file of `{}`",
                    contract.name
                ));
            }
        }
    }
    Ok(())
}

/// The file that takes the place of a removed one: the same text or the same name elsewhere, or
/// the next version.
fn successor<'a>(
    path: &str,
    text: &str,
    added: &[&'a String],
    now: &dyn Tree,
) -> Result<Option<&'a String>> {
    for candidate in added {
        if now.read(candidate)?.as_deref() == Some(text) {
            return Ok(Some(candidate));
        }
    }
    if let Some(moved) = added.iter().find(|c| file_name(c) == file_name(path)) {
        return Ok(Some(moved));
    }
    let Some((stem, old)) = numbered(path) else {
        return Ok(None);
    };
    Ok(added
        .iter()
        .filter_map(|c| Some((numbered(c).filter(|(s, n)| *s == stem && *n > old)?.1, *c)))
        .max()
        .map(|(_, c)| c))
}

/// The differences between two texts of a contract file, and whether the second is a new version
/// by what the files themselves say.
fn compare(
    path: &str,
    old: &str,
    new: &str,
    open: &BTreeSet<String>,
) -> (Vec<Difference>, Option<bool>) {
    let unread = |reason: String| (vec![Difference::new("", Rule::CannotCompare(reason))], None);
    if is_wit(path) {
        return match (wit::Package::read(old), wit::Package::read(new)) {
            (Ok(old), Ok(new)) => (
                wit::compare(&old, &new, open),
                Some(new.is_new_version_of(&old)),
            ),
            (Err(error), _) | (_, Err(error)) => unread(format!("{error:#}")),
        };
    }
    match (serde_json::from_str(old), serde_json::from_str(new)) {
        (Ok(old), Ok(new)) => (schema::compare(&old, &new, open), None),
        (Err(error), _) | (_, Err(error)) => unread(format!("no JSON: {error}")),
    }
}

/// Whether a changed JSON schema is of a new version: a higher `.vN`, or else a higher constant.
/// The base reads its constant where its own list said.
fn is_new_version(
    (base, now): (&dyn Tree, &dyn Tree),
    base_list: Option<&List>,
    (path, successor): (&str, &str),
    source: Option<&str>,
) -> Result<bool> {
    if let (Some((_, old)), Some((_, new))) = (numbered(path), numbered(successor)) {
        return Ok(new > old);
    }
    let Some(source) = source else {
        return Ok(false);
    };
    let was = match base_list {
        Some(list) => list
            .owners(path)?
            .first()
            .and_then(|(_, e)| e.version.clone()),
        None => None,
    };
    let before = version_at(base, was.as_deref().unwrap_or(source))?;
    Ok(version_at(now, source)?
        .zip(before)
        .is_some_and(|(now, before)| now > before))
}

/// The lines of a change list that the base does not have.
fn added_lines(base: &dyn Tree, now: &dyn Tree, path: &str) -> Result<Vec<String>> {
    let mut before: BTreeMap<String, usize> = BTreeMap::new();
    for line in base.read(path)?.unwrap_or_default().lines() {
        *before.entry(line.to_owned()).or_default() += 1;
    }
    Ok(now
        .read(path)?
        .unwrap_or_default()
        .lines()
        .filter(|line| match before.get_mut(*line) {
            Some(left) if *left > 0 => {
                *left -= 1;
                false
            }
            _ => true,
        })
        .map(str::to_owned)
        .collect())
}

/// Judges the differences of one file against its change list.
fn judge(
    contract: &Contract,
    name: &str,
    differences: &[Difference],
    new_version: bool,
    lines: &[String],
    before_1_0: bool,
    outcome: &mut Outcome,
) {
    let mut places: BTreeMap<&str, Vec<&Rule>> = BTreeMap::new();
    for difference in differences {
        places
            .entry(&difference.place)
            .or_default()
            .push(&difference.rule);
    }
    let changes = &contract.changes;
    for (place, rules) in places {
        let reference = format!("`{name}#{place}`");
        let said: Vec<String> = rules.iter().map(|rule| rule.text()).collect();
        let what = format!("{}: {name}#{place}: {}", contract.name, said.join("; "));
        let written: Vec<&String> = lines.iter().filter(|l| l.contains(&reference)).collect();
        let breaks = !new_version && rules.iter().any(|rule| rule.breaks());
        let admitted = written.iter().any(|l| l.to_lowercase().contains(BREAKS));
        let way_out = if before_1_0 {
            format!("it needs a new version, or a line that says `{BREAKS}`")
        } else {
            "it needs a new version".to_owned()
        };
        if written.is_empty() {
            let also = if breaks {
                format!(" ({way_out})")
            } else {
                String::new()
            };
            outcome.faults.push(format!(
                "{what}. Add a line to {changes} that holds {reference}{also}"
            ));
        } else if breaks && !(before_1_0 && admitted) {
            outcome.faults.push(format!("{what}: {way_out}"));
        } else if breaks {
            outcome
                .notes
                .push(format!("{what}: breaks readers and keeps its version"));
        }
        if rules.contains(&&Rule::NewFieldInClosedObject) {
            outcome.notes.push(format!("{what}: see its reader"));
        }
    }
}

fn check(base: &dyn Tree, now: &dyn Tree) -> Result<Outcome> {
    let list = List::read(now)?.with_context(|| format!("{LIST} is missing"))?;
    let base_list = List::read(base)?;
    let mut outcome = Outcome::default();
    check_list(&list, now, &mut outcome.faults)?;
    let (before, after) = (base.schemas()?, now.schemas()?);
    let added: Vec<&String> = after.difference(&before).collect();
    for path in &before {
        // A file that the list does not name any more is judged by the list of the base, also when
        // it is left out now.
        let mut owners = list.owners(path)?;
        if let Some(base_list) = &base_list
            && owners.is_empty()
        {
            owners = base_list.owners(path)?;
            if let Some((contract, _)) = owners.first()
                && after.contains(path)
            {
                outcome.notes.push(format!(
                    "{}: {path} has no promise any more: {LIST} leaves it out",
                    contract.name
                ));
            }
        }
        let Some((contract, entry)) = owners.first().copied() else {
            continue;
        };
        let old = base.read(path)?.unwrap_or_default();
        let successor = if after.contains(path) {
            Some(path)
        } else {
            let mut own = Vec::new();
            for candidate in &added {
                let owners = list.owners(candidate)?;
                if owners.iter().any(|(c, _)| c.name == contract.name) {
                    own.push(*candidate);
                }
            }
            successor(path, &old, &own, now)?
        };
        let (name, differences, new_version) = match successor {
            None => (
                file_name(path),
                vec![Difference::new("", Rule::Gone)],
                false,
            ),
            Some(successor) => {
                let new = now.read(successor)?.unwrap_or_default();
                if old == new {
                    continue;
                }
                let name = file_name(successor);
                let open = open_places(contract, name)?;
                let (differences, by_file) = compare(successor, &old, &new, &open);
                let new_version = match by_file {
                    Some(new_version) => new_version,
                    None => is_new_version(
                        (base, now),
                        base_list.as_ref(),
                        (path, successor),
                        entry.version.as_deref(),
                    )?,
                };
                (name, differences, new_version)
            }
        };
        outcome.compared += 1;
        if differences.is_empty() {
            continue;
        }
        let lines = added_lines(base, now, &contract.changes)?;
        judge(
            contract,
            name,
            &differences,
            new_version,
            &lines,
            list.before_1_0,
            &mut outcome,
        );
    }
    Ok(outcome)
}

/// Runs `git` in `root` and returns its standard output.
fn output(root: &Path, args: &[&str]) -> Result<String> {
    let output = Command::new("git")
        .current_dir(root)
        .args(args)
        .output()
        .context("cannot run git")?;
    if !output.status.success() {
        bail!(
            "git {} failed: {}",
            args.join(" "),
            String::from_utf8_lossy(&output.stderr).trim()
        );
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

fn split(paths: &str) -> impl Iterator<Item = String> {
    paths
        .split('\0')
        .filter(|path| !path.is_empty())
        .map(str::to_owned)
}

/// A commit.
struct Commit {
    root: PathBuf,
    id: String,
    paths: BTreeSet<String>,
}

impl Commit {
    fn new(root: &Path, id: String) -> Result<Self> {
        let paths = output(root, &["ls-tree", "-r", "-z", "--name-only", &id])?;
        Ok(Self {
            root: root.to_owned(),
            paths: split(&paths).collect(),
            id,
        })
    }
}

impl Tree for Commit {
    fn paths(&self) -> Result<Vec<String>> {
        Ok(self.paths.iter().cloned().collect())
    }

    fn read(&self, path: &str) -> Result<Option<String>> {
        if !self.paths.contains(path) {
            return Ok(None);
        }
        output(&self.root, &["show", &format!("{}:{path}", self.id)]).map(Some)
    }
}

/// The working tree: tracked files and untracked ones that are not ignored.
struct Working(PathBuf);

impl Tree for Working {
    fn paths(&self) -> Result<Vec<String>> {
        let listed = output(
            &self.0,
            &[
                "ls-files",
                "-z",
                "--cached",
                "--others",
                "--exclude-standard",
            ],
        )?;
        Ok(split(&listed)
            .filter(|path| self.0.join(path).is_file())
            .collect())
    }

    fn read(&self, path: &str) -> Result<Option<String>> {
        let path = self.0.join(path);
        if !path.is_file() {
            return Ok(None);
        }
        std::fs::read_to_string(&path)
            .map(Some)
            .with_context(|| format!("cannot read {}", path.display()))
    }
}

pub fn run(args: &ContractsArgs) -> Result<()> {
    let root = git::root()?;
    let merge_base = output(&root, &["merge-base", &args.base, "HEAD"])?;
    let base = Commit::new(&root, merge_base.trim().to_owned())?;
    let outcome = check(&base, &Working(root))?;
    for note in &outcome.notes {
        println!("note: {note}");
    }
    for fault in &outcome.faults {
        eprintln!("{fault}");
    }
    if !outcome.faults.is_empty() {
        bail!("contracts: {} faults", outcome.faults.len());
    }
    println!("contracts: ok, {} changed files compared", outcome.compared);
    Ok(())
}

#[cfg(test)]
#[path = "contracts/tests.rs"]
mod tests;
