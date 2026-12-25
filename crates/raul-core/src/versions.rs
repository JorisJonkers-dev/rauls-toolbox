// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-core
//! Saved versions of a profile (ADR-0025): a version is made only when the player saves it.
//!
//! A version points at a real snapshot of the profile's tracked files (`nvmod-backup`: modlist, plugins, load order,
//! `profile.json` and every INI), which stays on disk because the snapshot is pinned. The list of versions of a
//! profile, and which one the profile is on, is `<instance>/.raul/versions/<profile>.json`, written through a
//! temporary file and a rename. Whether the profile has *changed since* its version is read from disk: the SHA-256
//! of every tracked file against the version's manifest, so an undo back to the saved state needs no bookkeeping.
//!
//! Callers that write (`save`, `update`, `discard`, `revert`) hold the Instance lock (`instance_lock`); a restore
//! is refused while a game of the Instance runs. Nothing here prints or reads the clock: times are arguments.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

use nvmod_backup::Error as BackupError;
use nvmod_instance::{NvmodInstance, find_ci};
use nvmod_mo2::{EntryKind, ModState, Modlist};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::stability::{Setup, signature};
use crate::stable_point;

/// The schema version of the list file.
pub const SCHEMA: u32 = 1;
/// The folder, inside the Instance, that holds the list files.
pub const FOLDER: &str = ".raul/versions";
/// The longest name of a version, in characters.
pub const NAME_MAX: usize = 60;
/// The mod whose line in `modlist.txt` says the profile uses Tale of Two Wastelands.
const TTW_MOD: &str = "Tale of Two Wastelands";

/// One saved version.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Version {
    /// A stable id, the id of the snapshot it was first saved with.
    pub id: String,
    /// The name the player gave it; unique in the profile, case-insensitive.
    pub name: String,
    /// The id of the pinned snapshot it points at; an update points it at a new one.
    pub snapshot: String,
    /// Unix seconds when it was saved or last updated.
    pub saved_at: i64,
    /// `stability::signature` of the saved setup: what a test or a benchmark is matched with.
    pub signature: String,
}

/// The list file of one profile.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Store {
    /// [`SCHEMA`].
    pub schema_version: u32,
    /// The id of the version the profile is on, `None` before the first save.
    pub current: Option<String>,
    /// `path -> SHA-256` of the tracked files as the Toolbox first saw the profile, for a profile with no version.
    #[serde(default)]
    pub baseline: Option<BTreeMap<String, String>>,
    /// The versions, oldest first.
    pub versions: Vec<Version>,
}

impl Default for Store {
    fn default() -> Self {
        Self {
            schema_version: SCHEMA,
            current: None,
            baseline: None,
            versions: Vec::new(),
        }
    }
}

impl Store {
    /// The version the profile is on.
    #[must_use]
    pub fn current_version(&self) -> Option<&Version> {
        let id = self.current.as_deref()?;
        self.versions.iter().find(|v| v.id == id)
    }

    /// A version by id or by name (case-insensitive).
    #[must_use]
    pub fn find(&self, wanted: &str) -> Option<&Version> {
        self.versions
            .iter()
            .find(|v| v.id == wanted)
            .or_else(|| self.versions.iter().find(|v| same_name(&v.name, wanted)))
    }
}

/// Why something was not done. `summary` is plain words that never hold a command line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refusal {
    /// A stable code: `empty_name`, `name_too_long`, `bad_name`, `name_taken`, `no_version`, `unknown_version`,
    /// `would_replace_stable`, `is_current`, `game_running`, `unreadable`, `no_instance`, `no_profile`, `refused` (the
    /// snapshots refuse it, and nothing changed) or `failed`.
    pub code: &'static str,
    /// What went wrong and what to do.
    pub summary: String,
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.summary)
    }
}

impl std::error::Error for Refusal {}

fn refusal(code: &'static str, summary: impl Into<String>) -> Refusal {
    Refusal {
        code,
        summary: summary.into(),
    }
}

fn backup_refusal(e: BackupError) -> Refusal {
    match e {
        BackupError::Refused(why) => refusal("refused", why),
        BackupError::Failed(why) => refusal("failed", why),
        BackupError::Corrupt(why) => refusal(
            "unreadable",
            format!("the saved snapshot does not match its record: {why}"),
        ),
    }
}

fn same_name(a: &str, b: &str) -> bool {
    a.trim().to_lowercase() == b.trim().to_lowercase()
}

fn store_path(root: &Path, profile: &str) -> PathBuf {
    root.join(FOLDER).join(format!("{profile}.json"))
}

/// The list of `profile`; an empty one when the file is missing.
///
/// # Errors
/// `unreadable` when the file exists and cannot be read or is another schema.
pub fn load(root: &Path, profile: &str) -> Result<Store, Refusal> {
    let path = store_path(root, profile);
    let text = match fs::read_to_string(&path) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Store::default()),
        Err(e) => return Err(refusal("unreadable", format!("{}: {e}", path.display()))),
    };
    let store: Store = serde_json::from_str(&text)
        .map_err(|e| refusal("unreadable", format!("{}: {e}", path.display())))?;
    if store.schema_version != SCHEMA {
        return Err(refusal(
            "unreadable",
            format!(
                "{} is schema {}, this raul reads {SCHEMA}",
                path.display(),
                store.schema_version
            ),
        ));
    }
    Ok(store)
}

fn write(root: &Path, profile: &str, store: &Store) -> Result<(), Refusal> {
    let path = store_path(root, profile);
    let text = serde_json::to_string_pretty(store).map_err(|e| refusal("failed", e.to_string()))?;
    let io = |e: std::io::Error| refusal("failed", format!("{}: {e}", path.display()));
    fs::create_dir_all(path.parent().unwrap_or(root)).map_err(io)?;
    let temp = path.with_extension("json.tmp");
    fs::write(&temp, format!("{text}\n")).map_err(io)?;
    fs::rename(&temp, &path).map_err(io)
}

/// The name as it is kept: trimmed, 1 to [`NAME_MAX`] characters, no control character, and not the name of
/// another version of the profile (`except` is the version being renamed, if any).
///
/// # Errors
/// `empty_name`, `name_too_long`, `bad_name` or `name_taken`.
pub fn check_name(store: &Store, name: &str, except: Option<&str>) -> Result<String, Refusal> {
    let name = name.trim();
    if name.is_empty() {
        return Err(refusal("empty_name", "Give the version a name."));
    }
    if name.chars().count() > NAME_MAX {
        return Err(refusal(
            "name_too_long",
            format!("A name is at most {NAME_MAX} characters."),
        ));
    }
    if name.chars().any(char::is_control) {
        return Err(refusal(
            "bad_name",
            "A name cannot hold control characters.",
        ));
    }
    if store
        .versions
        .iter()
        .any(|v| Some(v.id.as_str()) != except && same_name(&v.name, name))
    {
        return Err(refusal(
            "name_taken",
            format!("A version called \"{name}\" exists already. Pick another name."),
        ));
    }
    Ok(name.to_owned())
}

/// `path -> SHA-256` of the tracked files of the profile folder, as they are now.
///
/// # Errors
/// `unreadable` when the folder or a tracked file cannot be read.
pub fn hash_profile(dir: &Path) -> Result<BTreeMap<String, String>, Refusal> {
    let mut out = BTreeMap::new();
    let entries =
        fs::read_dir(dir).map_err(|e| refusal("unreadable", format!("{}: {e}", dir.display())))?;
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if !nvmod_backup::tracked(&name) || !entry.path().is_file() {
            continue;
        }
        let bytes = fs::read(entry.path())
            .map_err(|e| refusal("unreadable", format!("{}: {e}", entry.path().display())))?;
        out.insert(name, hex(&Sha256::digest(&bytes)));
    }
    Ok(out)
}

fn hex(bytes: &[u8]) -> String {
    use std::fmt::Write as _;
    bytes.iter().fold(String::new(), |mut out, b| {
        let _ = write!(out, "{b:02x}");
        out
    })
}

/// How a tracked file differs from the saved version.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    /// The file is new.
    Added,
    /// The file differs.
    Changed,
    /// The file is gone.
    Removed,
}

/// One file that differs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Difference {
    /// The file, relative to the profile folder.
    pub path: String,
    /// How it differs.
    pub kind: Kind,
}

fn differences(
    saved: &BTreeMap<String, String>,
    now: &BTreeMap<String, String>,
) -> Vec<Difference> {
    let mut out = Vec::new();
    for (path, hash) in now {
        match saved.get(path) {
            None => out.push(Difference {
                path: path.clone(),
                kind: Kind::Added,
            }),
            Some(h) if h != hash => out.push(Difference {
                path: path.clone(),
                kind: Kind::Changed,
            }),
            Some(_) => {}
        }
    }
    for path in saved.keys().filter(|p| !now.contains_key(*p)) {
        out.push(Difference {
            path: path.clone(),
            kind: Kind::Removed,
        });
    }
    out
}

/// Where a profile stands against its saved version.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Status {
    /// The profile.
    pub profile: String,
    /// The versions, oldest first.
    pub versions: Vec<Version>,
    /// The version the profile is on.
    pub current: Option<Version>,
    /// `Some(true)` when tracked files differ from the current version (or, before the first save, from the
    /// baseline); `None` when there is nothing to compare with.
    pub changed: Option<bool>,
    /// The files that differ.
    pub differences: Vec<Difference>,
}

/// Compares the profile with its current version, or with its baseline before the first save. Reads only.
///
/// # Errors
/// `unreadable` for a list file or a snapshot that cannot be read, `no_profile` for an unknown profile.
pub fn status(instance: &NvmodInstance, profile: &str) -> Result<Status, Refusal> {
    let store = load(&instance.root, profile)?;
    let dir = instance.profile_dir(profile);
    if !dir.is_dir() {
        return Err(refusal(
            "no_profile",
            format!("the Instance has no profile `{profile}`"),
        ));
    }
    let now = hash_profile(&dir)?;
    let current = store.current_version().cloned();
    let saved = match &current {
        Some(v) => Some(manifest_hashes(instance, profile, &v.snapshot)?),
        None => store.baseline.clone(),
    };
    let differences = saved
        .as_ref()
        .map_or_else(Vec::new, |s| differences(s, &now));
    Ok(Status {
        profile: profile.to_owned(),
        versions: store.versions,
        current,
        changed: saved.map(|_| !differences.is_empty()),
        differences,
    })
}

fn manifest_hashes(
    instance: &NvmodInstance,
    profile: &str,
    snapshot: &str,
) -> Result<BTreeMap<String, String>, Refusal> {
    let manifest = nvmod_backup::verify(instance, profile, snapshot).map_err(backup_refusal)?;
    Ok(manifest
        .files
        .into_iter()
        .filter(|f| !f.path.contains('/'))
        .map(|f| (f.path, f.sha256))
        .collect())
}

/// Notes the profile as the Toolbox first saw it, for a profile with no version and no baseline yet. Nothing
/// is made a version.
///
/// # Errors
/// As [`status`].
pub fn record_baseline(instance: &NvmodInstance, profile: &str) -> Result<(), Refusal> {
    let mut store = load(&instance.root, profile)?;
    if store.baseline.is_some() || !store.versions.is_empty() {
        return Ok(());
    }
    store.baseline = Some(hash_profile(&instance.profile_dir(profile))?);
    write(&instance.root, profile, &store)
}

/// The setup signature of the profile as it is now: its enabled mods in order, whether it uses TTW, and its
/// active plugins.
#[must_use]
pub fn profile_signature(dir: &Path) -> String {
    let text = |name: &str| {
        fs::read(dir.join(name)).map_or_else(|_| String::new(), |b| nvdata_text::decode(&b))
    };
    let modlist = Modlist::parse(&text("modlist.txt"));
    let mods: Vec<(String, bool)> = modlist
        .entries
        .iter()
        .filter(|e| e.kind == EntryKind::Mod && e.state != ModState::Foreign)
        .map(|e| (e.name.clone(), e.state == ModState::Enabled))
        .collect();
    let ttw = mods.iter().any(|(n, _)| n == TTW_MOD);
    let plugins = contents_of(dir)
        .plugins
        .into_iter()
        .filter_map(|(plugin, active)| active.then_some(plugin))
        .collect();
    signature(&Setup { mods, plugins, ttw })
}

fn game_check(instance: &NvmodInstance) -> Result<(), Refusal> {
    match nvmod_backup::game_running(&instance.root) {
        Some(who) => Err(refusal(
            "game_running",
            format!("The game is running ({who}); close it first."),
        )),
        None => Ok(()),
    }
}

/// Saves the profile as a new version called `name`, and makes it the current one.
///
/// # Errors
/// A refused name, or `failed` when the snapshot or the list could not be written; then nothing is changed.
pub fn save(
    instance: &NvmodInstance,
    profile: &str,
    name: &str,
    now: i64,
) -> Result<Version, Refusal> {
    let mut store = load(&instance.root, profile)?;
    let name = check_name(&store, name, None)?;
    let manifest = nvmod_backup::create(instance, profile, now, false).map_err(backup_refusal)?;
    let version = Version {
        id: manifest.id.clone(),
        name,
        snapshot: manifest.id.clone(),
        saved_at: manifest.created_unix,
        signature: profile_signature(&instance.profile_dir(profile)),
    };
    let done = nvmod_backup::pin(instance, profile, &manifest.id)
        .map_err(backup_refusal)
        .and_then(|()| {
            store.versions.push(version.clone());
            store.current = Some(version.id.clone());
            store.baseline = None;
            write(&instance.root, profile, &store)
        });
    if let Err(e) = done {
        drop_snapshot(instance, profile, &manifest.id);
        return Err(e);
    }
    Ok(version)
}

fn drop_snapshot(instance: &NvmodInstance, profile: &str, id: &str) {
    let _ = nvmod_backup::unpin(instance, profile, id);
    let _ = nvmod_backup::remove(instance, profile, id);
}

/// Updates the current version to the profile as it is now. The old snapshot is dropped, unless a known-stable
/// setup (`known_stable`, by signature) was saved on it: that one stays pinned.
///
/// Updating a version whose setup passed a stability test, to a setup that differs, is refused with
/// `would_replace_stable` unless `replace_stable`; the stable record is never changed by an update.
///
/// # Errors
/// `no_version` when the profile is on none, `would_replace_stable`, or `failed`; then nothing is changed.
pub fn update(
    instance: &NvmodInstance,
    profile: &str,
    now: i64,
    known_stable: &BTreeSet<String>,
    replace_stable: bool,
) -> Result<Version, Refusal> {
    let mut store = load(&instance.root, profile)?;
    let old = check_update(instance, profile, &store, known_stable, replace_stable)?;
    let signature = profile_signature(&instance.profile_dir(profile));
    let manifest = nvmod_backup::create(instance, profile, now, false).map_err(backup_refusal)?;
    let new = Version {
        snapshot: manifest.id.clone(),
        saved_at: manifest.created_unix,
        signature,
        ..old.clone()
    };
    let done = nvmod_backup::pin(instance, profile, &manifest.id)
        .map_err(backup_refusal)
        .and_then(|()| {
            if let Some(v) = store.versions.iter_mut().find(|v| v.id == old.id) {
                *v = new.clone();
            }
            write(&instance.root, profile, &store)
        });
    if let Err(e) = done {
        drop_snapshot(instance, profile, &manifest.id);
        return Err(e);
    }
    if !known_stable.contains(&old.signature) {
        drop_snapshot(instance, profile, &old.snapshot);
    }
    Ok(new)
}

/// The version that [`update`] would change.
fn check_update(
    instance: &NvmodInstance,
    profile: &str,
    store: &Store,
    known_stable: &BTreeSet<String>,
    replace_stable: bool,
) -> Result<Version, Refusal> {
    let Some(old) = store.current_version().cloned() else {
        return Err(refusal(
            "no_version",
            "The profile is not on a saved version yet. Save it as a new version first.",
        ));
    };
    // Read from the files and not from the record, which an older build may have made without the plugins.
    let differs = profile_signature(&instance.profile_dir(profile))
        != profile_signature(&snapshot_dir(instance, profile, &old.snapshot));
    if !replace_stable && differs && known_stable.contains(&old.signature) {
        return Err(refusal(
            "would_replace_stable",
            format!(
                "Updating \"{}\" replaces a setup that passed a stability test. Save as a new version to keep both.",
                old.name
            ),
        ));
    }
    Ok(old)
}

/// The folder of a snapshot of `profile`.
fn snapshot_dir(instance: &NvmodInstance, profile: &str, snapshot: &str) -> PathBuf {
    instance
        .root
        .join(".nvmod/backups")
        .join(profile)
        .join(snapshot)
}

/// What a revert to a version would do, read only: the mods that version lists that are no longer installed, and
/// whether unsaved changes would be dropped.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plan {
    /// The version.
    pub version: Version,
    /// Mods the version lists whose folder is gone from the Instance.
    pub missing_mods: Vec<String>,
    /// Tracked files differ from the current version (or the baseline), so a revert drops those changes.
    pub drops_changes: bool,
}

/// What reverting to `wanted` (a version id or name) would do.
///
/// # Errors
/// `unknown_version`, or `unreadable` when a list or snapshot cannot be read.
pub fn plan(instance: &NvmodInstance, profile: &str, wanted: &str) -> Result<Plan, Refusal> {
    let store = load(&instance.root, profile)?;
    let version = store.find(wanted).cloned().ok_or_else(|| {
        refusal(
            "unknown_version",
            format!("There is no version \"{wanted}\"."),
        )
    })?;
    nvmod_backup::verify(instance, profile, &version.snapshot).map_err(backup_refusal)?;
    let snapshot = snapshot_dir(instance, profile, &version.snapshot);
    let modlist = fs::read(snapshot.join("modlist.txt"))
        .map_or_else(|_| String::new(), |b| nvdata_text::decode(&b));
    let mods = instance.root.join("mods");
    let missing_mods = Modlist::parse(&modlist)
        .entries
        .iter()
        .filter(|e| e.kind == EntryKind::Mod && e.state != ModState::Foreign)
        .filter(|e| find_ci(&mods, &e.name).is_none())
        .map(|e| e.name.clone())
        .collect();
    let drops_changes = status(instance, profile)?.changed == Some(true);
    Ok(Plan {
        version,
        missing_mods,
        drops_changes,
    })
}

/// Puts the profile back to `wanted` (a version id or name) and makes it the current one. The state before is
/// snapshotted by the restore itself, and a failed step puts it back.
///
/// # Errors
/// `unknown_version`, `game_running`, `unreadable` (the snapshot does not match its record, nothing changed) or
/// `failed`.
pub fn revert(
    instance: &NvmodInstance,
    profile: &str,
    wanted: &str,
    now: i64,
) -> Result<Plan, Refusal> {
    go_back(instance, profile, wanted, now).map(|back| back.plan)
}

/// What [`go_back`] did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WentBack {
    /// What [`plan`] said just before.
    pub plan: Plan,
    /// The snapshot of the state before: restoring it takes the revert back.
    pub before: String,
    /// The files in the Staging tree afterwards, `None` when the profile was not staged.
    pub staged_files: Option<usize>,
}

/// [`revert`], and what it left behind.
///
/// # Errors
/// As [`revert`].
pub fn go_back(
    instance: &NvmodInstance,
    profile: &str,
    wanted: &str,
    now: i64,
) -> Result<WentBack, Refusal> {
    game_check(instance)?;
    let plan = plan(instance, profile, wanted)?;
    let restored = nvmod_backup::restore(instance, profile, &plan.version.snapshot, now)
        .map_err(backup_refusal)?;
    let mut store = load(&instance.root, profile)?;
    store.current = Some(plan.version.id.clone());
    write(&instance.root, profile, &store)?;
    Ok(WentBack {
        plan,
        before: restored.pre_restore,
        staged_files: restored.staged_files,
    })
}

/// Drops the changes since the current version: the same as reverting to it.
///
/// # Errors
/// `no_version` when the profile is on none (there is nothing to restore), else as [`revert`].
pub fn discard(instance: &NvmodInstance, profile: &str, now: i64) -> Result<Plan, Refusal> {
    let store = load(&instance.root, profile)?;
    let Some(current) = store.current_version() else {
        return Err(refusal(
            "no_version",
            "The profile is not on a saved version, so there is nothing to go back to.",
        ));
    };
    revert(instance, profile, &current.id.clone(), now)
}

/// Deletes a saved version that is not the one the profile is on. Its snapshot is unpinned and removed; the files of
/// the profile stay as they are.
///
/// # Errors
/// `unknown_version`, `is_current` (the profile is on it: go to another version first), or `failed` when the list
/// could not be written; then nothing is changed.
pub fn delete(instance: &NvmodInstance, profile: &str, wanted: &str) -> Result<Version, Refusal> {
    let mut store = load(&instance.root, profile)?;
    let version = check_delete(&store, wanted)?;
    store.versions.retain(|v| v.id != version.id);
    write(&instance.root, profile, &store)?;
    drop_snapshot(instance, profile, &version.snapshot);
    Ok(version)
}

/// The version that [`delete`] would remove.
fn check_delete(store: &Store, wanted: &str) -> Result<Version, Refusal> {
    let version = store.find(wanted).cloned().ok_or_else(|| {
        refusal(
            "unknown_version",
            format!("There is no version \"{wanted}\"."),
        )
    })?;
    if store.current.as_deref() == Some(version.id.as_str()) {
        return Err(refusal(
            "is_current",
            format!(
                "\"{}\" is the version the profile is on. Go to another version first.",
                version.name
            ),
        ));
    }
    Ok(version)
}

/// The bytes a version's snapshot takes on disk, `0` when it cannot be read. Read only.
#[must_use]
pub fn snapshot_bytes(instance: &NvmodInstance, profile: &str, snapshot: &str) -> u64 {
    fn walk(path: &Path) -> u64 {
        let Ok(meta) = fs::symlink_metadata(path) else {
            return 0;
        };
        if meta.is_dir() {
            fs::read_dir(path).map_or(0, |entries| {
                entries
                    .filter_map(Result::ok)
                    .map(|e| walk(&e.path()))
                    .sum()
            })
        } else {
            meta.len()
        }
    }
    walk(&snapshot_dir(instance, profile, snapshot))
}

/// How many saved versions of `profile` list the mod `name` (case-insensitive), by reading each snapshot's
/// `modlist.txt`: what the delete dialog says.
#[must_use]
pub fn versions_holding(instance: &NvmodInstance, profile: &str, name: &str) -> usize {
    let Ok(store) = load(&instance.root, profile) else {
        return 0;
    };
    store
        .versions
        .iter()
        .filter(|v| {
            let path = snapshot_dir(instance, profile, &v.snapshot).join("modlist.txt");
            fs::read(path)
                .map(|b| Modlist::parse(&nvdata_text::decode(&b)))
                .is_ok_and(|m| {
                    m.entries
                        .iter()
                        .any(|e| e.kind == EntryKind::Mod && e.name.eq_ignore_ascii_case(name))
                })
        })
        .count()
}

/// What a version holds of the profile that the Toolbox shows, read from its files (ADR-0025): the mods in priority
/// order with their enabled state, the groups (a separator closes the group of the mods above it, back to the
/// previous separator), which group each mod is in, the active plugins in load order and whether Tale of Two
/// Wastelands is on. A group is named by its separator, so a group that is renamed is a new group.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize)]
pub struct Contents {
    /// The mods, highest priority first, with whether each is enabled.
    pub mods: Vec<(String, bool)>,
    /// The groups in list order, as `(id, name)`; the id is the separator's name.
    pub groups: Vec<(String, String)>,
    /// Which group each mod is in, as `(mod, group id)`. A mod in no group has no entry.
    pub membership: Vec<(String, String)>,
    /// The plugins in load order, with whether each is active.
    pub plugins: Vec<(String, bool)>,
    /// Whether the profile enables Tale of Two Wastelands.
    pub tale: bool,
}

impl Contents {
    /// How many mods are enabled.
    #[must_use]
    pub fn enabled_mods(&self) -> usize {
        self.mods.iter().filter(|(_, on)| *on).count()
    }

    /// How many plugins are active.
    #[must_use]
    pub fn active_plugins(&self) -> usize {
        self.plugins.iter().filter(|(_, on)| *on).count()
    }
}

/// The contents of a profile folder, or of a snapshot of one. A file that cannot be read counts as empty.
#[must_use]
pub fn contents_of(dir: &Path) -> Contents {
    let text = |name: &str| {
        fs::read(dir.join(name)).map_or_else(|_| String::new(), |b| nvdata_text::decode(&b))
    };
    let modlist = Modlist::parse(&text("modlist.txt"));
    let mut contents = Contents::default();
    let mut pending: Vec<String> = Vec::new();
    for entry in &modlist.entries {
        if entry.state == ModState::Foreign {
            continue;
        }
        match entry.kind {
            EntryKind::Mod => {
                contents
                    .mods
                    .push((entry.name.clone(), entry.state == ModState::Enabled));
                pending.push(entry.name.clone());
            }
            EntryKind::Separator => {
                let id = entry.name.clone();
                let name = entry
                    .name
                    .strip_suffix("_separator")
                    .unwrap_or(&entry.name)
                    .to_owned();
                contents
                    .membership
                    .extend(pending.drain(..).map(|mod_name| (mod_name, id.clone())));
                contents.groups.push((id, name));
            }
        }
    }
    contents.tale = contents
        .mods
        .iter()
        .any(|(name, on)| *on && name == TTW_MOD);
    let names = |name: &str| {
        fs::read(dir.join(name)).map_or_else(
            |_| Vec::new(),
            |b| nvdata_loadorder::pluginlist::parse_plugin_list(&b),
        )
    };
    let active = names("plugins.txt");
    let order = names("loadorder.txt");
    contents.plugins = if order.is_empty() {
        active.iter().map(|p| (p.clone(), true)).collect()
    } else {
        order
            .iter()
            .map(|p| (p.clone(), active.contains(p)))
            .collect()
    };
    contents
}

/// What the files of a version hold, in numbers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Held {
    /// The size of its snapshot on the disk.
    pub bytes: u64,
    /// The mods it lists.
    pub mods: usize,
    /// How many of them are enabled.
    pub enabled: usize,
    /// Its active plugins.
    pub plugins: usize,
    /// Whether it is the setup that was recorded as stable.
    pub stable: bool,
}

/// The versions of one profile, opened by the folder of the Instance: for a caller that has no [`NvmodInstance`]. Each
/// change has a check beside it that answers the same refusals and changes nothing. What is stable comes from
/// [`stable_point`]. No method takes the Instance lock: who changes something holds it.
#[derive(Debug)]
pub struct ProfileVersions {
    instance: NvmodInstance,
    profile: String,
}

impl ProfileVersions {
    /// Opens `profile` of the Instance at `root`, or the profile that the Instance means without a name. `changes` says
    /// whether the caller will change something.
    ///
    /// # Errors
    /// `no_instance` or `no_profile`.
    pub fn open(root: &Path, profile: Option<&str>, changes: bool) -> Result<Self, Refusal> {
        let instance = if changes {
            NvmodInstance::open(root)
        } else {
            NvmodInstance::open_read_only(root)
        }
        .map_err(|e| refusal("no_instance", format!("{}: {e}", root.display())))?;
        let profile = instance
            .resolve_profile(profile)
            .map_err(|e| refusal("no_profile", e.to_string()))?;
        Ok(Self { instance, profile })
    }

    /// The name of the profile.
    #[must_use]
    pub fn profile(&self) -> &str {
        &self.profile
    }

    /// [`status`].
    ///
    /// # Errors
    /// As [`status`].
    pub fn status(&self) -> Result<Status, Refusal> {
        status(&self.instance, &self.profile)
    }

    /// A digest of the tracked files as they are now: another one after any of them changed.
    ///
    /// # Errors
    /// `unreadable` when a file cannot be read.
    pub fn state(&self) -> Result<String, Refusal> {
        let mut all = Sha256::new();
        for (path, hash) in hash_profile(&self.dir())? {
            all.update(format!("{hash} {path}\n"));
        }
        Ok(hex(&all.finalize()))
    }

    /// How the files of now differ from those of `version`.
    ///
    /// # Errors
    /// `unreadable` when the snapshot does not match its record.
    pub fn differences_from(&self, version: &Version) -> Result<Vec<Difference>, Refusal> {
        let saved = manifest_hashes(&self.instance, &self.profile, &version.snapshot)?;
        Ok(differences(&saved, &hash_profile(&self.dir())?))
    }

    /// What the files of `version` hold.
    ///
    /// # Errors
    /// `unreadable` when the stable points cannot be read.
    pub fn held(&self, version: &Version) -> Result<Held, Refusal> {
        let files = self.snapshot(version);
        let contents = contents_of(&files);
        Ok(Held {
            bytes: snapshot_bytes(&self.instance, &self.profile, &version.snapshot),
            mods: contents.mods.len(),
            enabled: contents.enabled_mods(),
            plugins: contents.active_plugins(),
            stable: self.stable_setup()?.as_ref() == Some(&profile_signature(&files)),
        })
    }

    /// The version the profile is on.
    ///
    /// # Errors
    /// `no_version` when it is on none.
    pub fn current(&self) -> Result<Version, Refusal> {
        self.store()?.current_version().cloned().ok_or_else(|| {
            refusal(
                "no_version",
                "The profile is not on a saved version, so there is nothing to go back to.",
            )
        })
    }

    /// The name that [`Self::save`] would keep.
    ///
    /// # Errors
    /// As [`check_name`].
    pub fn check_save(&self, name: &str) -> Result<String, Refusal> {
        check_name(&self.store()?, name, None)
    }

    /// [`save`].
    ///
    /// # Errors
    /// As [`save`].
    pub fn save(&self, name: &str, now: i64) -> Result<Version, Refusal> {
        save(&self.instance, &self.profile, name, now)
    }

    /// The version that [`Self::update`] would change.
    ///
    /// # Errors
    /// `no_version` or `would_replace_stable`.
    pub fn check_update(&self, replace_stable: bool) -> Result<Version, Refusal> {
        let store = self.store()?;
        let stable = self.known_stable(&store)?;
        check_update(
            &self.instance,
            &self.profile,
            &store,
            &stable,
            replace_stable,
        )
    }

    /// [`update`], with the setup of the stable point as the known stable one.
    ///
    /// # Errors
    /// As [`update`].
    pub fn update(&self, replace_stable: bool, now: i64) -> Result<Version, Refusal> {
        let stable = self.known_stable(&self.store()?)?;
        update(&self.instance, &self.profile, now, &stable, replace_stable)
    }

    /// [`plan`].
    ///
    /// # Errors
    /// As [`plan`].
    pub fn plan(&self, wanted: &str) -> Result<Plan, Refusal> {
        plan(&self.instance, &self.profile, wanted)
    }

    /// [`go_back`].
    ///
    /// # Errors
    /// As [`go_back`].
    pub fn go_back(&self, wanted: &str, now: i64) -> Result<WentBack, Refusal> {
        go_back(&self.instance, &self.profile, wanted, now)
    }

    /// The version that [`Self::delete`] would remove.
    ///
    /// # Errors
    /// `unknown_version` or `is_current`.
    pub fn check_delete(&self, wanted: &str) -> Result<Version, Refusal> {
        check_delete(&self.store()?, wanted)
    }

    /// [`delete`].
    ///
    /// # Errors
    /// As [`delete`].
    pub fn delete(&self, wanted: &str) -> Result<Version, Refusal> {
        delete(&self.instance, &self.profile, wanted)
    }

    fn dir(&self) -> PathBuf {
        self.instance.profile_dir(&self.profile)
    }

    fn snapshot(&self, version: &Version) -> PathBuf {
        snapshot_dir(&self.instance, &self.profile, &version.snapshot)
    }

    fn store(&self) -> Result<Store, Refusal> {
        load(&self.instance.root, &self.profile)
    }

    fn stable_setup(&self) -> Result<Option<String>, Refusal> {
        stable_point::setup(&self.instance.root, &self.profile)
            .map_err(|e| refusal(e.code, e.summary))
    }

    /// The signatures, as the list has them, of the versions with the setup of the stable point.
    fn known_stable(&self, store: &Store) -> Result<BTreeSet<String>, Refusal> {
        let Some(stable) = self.stable_setup()? else {
            return Ok(BTreeSet::new());
        };
        Ok(store
            .versions
            .iter()
            .filter(|version| profile_signature(&self.snapshot(version)) == stable)
            .map(|version| version.signature.clone())
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nvdata_testkit::plugin_builder::PluginBuilder;
    use nvdata_testkit::{TempDir, write_file};
    use nvmod_testkit::BaseBuilder;

    const T0: i64 = 1_794_657_600;

    struct Fixture {
        _base: TempDir,
        inst: TempDir,
    }

    impl Fixture {
        fn new() -> Fixture {
            let base = TempDir::new("ver-base");
            BaseBuilder::steam().write(base.path());
            let inst = TempDir::new("ver-inst");
            let root = inst.path().join("fnv");
            let instance = NvmodInstance::create(&root, base.path()).unwrap();
            if !instance.profile_dir("Default").is_dir() {
                instance.create_profile("Default").unwrap();
            }
            for name in ["Alpha", "Beta"] {
                write_file(
                    &root,
                    &format!("mods/{name}/{name}.esp"),
                    &PluginBuilder::new().build(),
                );
            }
            let f = Fixture { _base: base, inst };
            f.modlist("+Alpha\n+Beta\n");
            f
        }

        fn root(&self) -> PathBuf {
            self.inst.path().join("fnv")
        }

        fn instance(&self) -> NvmodInstance {
            NvmodInstance::open(&self.root()).unwrap()
        }

        fn modlist(&self, text: &str) {
            write_file(
                &self.root(),
                "profiles/Default/modlist.txt",
                text.as_bytes(),
            );
        }

        fn read_modlist(&self) -> String {
            fs::read_to_string(self.root().join("profiles/Default/modlist.txt")).unwrap()
        }
    }

    fn none() -> BTreeSet<String> {
        BTreeSet::new()
    }

    #[test]
    fn contents_read_the_mods_groups_membership_plugins_and_tale_of_a_folder() {
        let dir = TempDir::new("contents");
        write_file(
            dir.path(),
            "modlist.txt",
            b"+Alpha\r\n-Beta\r\nGameplay_separator\r\n*Foreign\r\n+Tale of Two Wastelands\r\nFixes_separator\r\nLoose\r\n",
        );
        write_file(dir.path(), "plugins.txt", b"Alpha.esp\r\n");
        write_file(
            dir.path(),
            "loadorder.txt",
            b"FalloutNV.esm\r\nAlpha.esp\r\nBeta.esp\r\n",
        );
        let c = contents_of(dir.path());
        assert_eq!(
            c.mods,
            [
                ("Alpha".to_owned(), true),
                ("Beta".to_owned(), false),
                ("Tale of Two Wastelands".to_owned(), true),
                ("Loose".to_owned(), true),
            ]
        );
        assert_eq!(
            c.groups,
            [
                ("Gameplay_separator".to_owned(), "Gameplay".to_owned()),
                ("Fixes_separator".to_owned(), "Fixes".to_owned()),
            ]
        );
        assert_eq!(
            c.membership,
            [
                ("Alpha".to_owned(), "Gameplay_separator".to_owned()),
                ("Beta".to_owned(), "Gameplay_separator".to_owned()),
                (
                    "Tale of Two Wastelands".to_owned(),
                    "Fixes_separator".to_owned()
                ),
            ]
        );
        assert_eq!(
            c.plugins,
            [
                ("FalloutNV.esm".to_owned(), false),
                ("Alpha.esp".to_owned(), true),
                ("Beta.esp".to_owned(), false),
            ]
        );
        assert!(c.tale);
        assert_eq!((c.enabled_mods(), c.active_plugins()), (3, 1));
    }

    #[test]
    fn a_folder_with_no_lists_holds_nothing_and_plugins_without_a_load_order_are_active() {
        let dir = TempDir::new("contents-empty");
        assert_eq!(contents_of(dir.path()), Contents::default());
        write_file(dir.path(), "plugins.txt", b"Only.esp\r\n");
        let c = contents_of(dir.path());
        assert_eq!(c.plugins, [("Only.esp".to_owned(), true)]);
        assert!(!c.tale);
    }

    #[test]
    fn a_saved_version_is_unchanged_until_a_file_differs_and_undoing_the_edit_clears_it() {
        let f = Fixture::new();
        let i = f.instance();
        assert_eq!(status(&i, "Default").unwrap().changed, None, "no baseline");
        let v = save(&i, "Default", "  First setup ", T0).unwrap();
        assert_eq!(v.name, "First setup");
        let s = status(&i, "Default").unwrap();
        assert_eq!(s.current.as_ref().unwrap().id, v.id);
        assert_eq!(s.changed, Some(false));
        let saved = f.read_modlist();
        f.modlist("+Alpha\n-Beta\n");
        let s = status(&i, "Default").unwrap();
        assert_eq!(s.changed, Some(true));
        assert_eq!(
            s.differences,
            [Difference {
                path: "modlist.txt".into(),
                kind: Kind::Changed
            }]
        );
        f.modlist(&saved);
        assert_eq!(status(&i, "Default").unwrap().changed, Some(false));
        assert!(
            nvmod_backup::pinned(&i, "Default").contains(&v.snapshot),
            "the snapshot survives prune"
        );
    }

    #[test]
    fn names_are_trimmed_and_must_be_new_short_and_plain() {
        let f = Fixture::new();
        let i = f.instance();
        save(&i, "Default", "Hardcore", T0).unwrap();
        let store = load(&f.root(), "Default").unwrap();
        for (name, code) in [
            ("   ", "empty_name"),
            ("hardCORE", "name_taken"),
            ("a\u{7}b", "bad_name"),
            (&"x".repeat(NAME_MAX + 1), "name_too_long"),
        ] {
            assert_eq!(check_name(&store, name, None).unwrap_err().code, code);
        }
        assert!(check_name(&store, &"x".repeat(NAME_MAX), None).is_ok());
        let id = store.versions[0].id.clone();
        assert!(
            check_name(&store, "HARDCORE", Some(&id)).is_ok(),
            "its own name"
        );
        let again = save(&i, "Default", "hardcore", T0 + 5).unwrap_err();
        assert_eq!(again.code, "name_taken");
        assert_eq!(
            load(&f.root(), "Default").unwrap().versions.len(),
            1,
            "a refused save changes nothing"
        );
    }

    #[test]
    fn a_save_for_a_profile_that_is_not_there_changes_nothing() {
        let f = Fixture::new();
        let i = f.instance();
        assert!(save(&i, "Nope", "x", T0).is_err());
        assert!(!store_path(&f.root(), "Nope").exists());
    }

    #[test]
    fn update_moves_the_version_to_a_new_snapshot_and_drops_the_old_one() {
        let f = Fixture::new();
        let i = f.instance();
        assert_eq!(
            update(&i, "Default", T0, &none(), false).unwrap_err().code,
            "no_version"
        );
        let v = save(&i, "Default", "One", T0).unwrap();
        f.modlist("+Alpha\n-Beta\n");
        let u = update(&i, "Default", T0 + 60, &none(), false).unwrap();
        assert_eq!((u.id.as_str(), u.name.as_str()), (v.id.as_str(), "One"));
        assert_ne!(u.snapshot, v.snapshot);
        assert_ne!(u.signature, v.signature);
        assert_eq!(status(&i, "Default").unwrap().changed, Some(false));
        let ids: Vec<String> = nvmod_backup::list(&i, "Default")
            .into_iter()
            .map(|s| s.id)
            .collect();
        assert!(ids.contains(&u.snapshot) && !ids.contains(&v.snapshot));
    }

    #[test]
    fn the_signature_of_a_setup_has_its_plugins_as_the_game_lists_them() {
        let f = Fixture::new();
        let dir = f.root().join("profiles/Default");
        write_file(&dir, "loadorder.txt", b"Alpha.esp\r\nBeta.esp\r\n");
        write_file(&dir, "plugins.txt", b"Alpha.esp\r\nBeta.esp\r\n");
        let both = profile_signature(&dir);
        write_file(&dir, "plugins.txt", b"Alpha.esp\r\n");
        assert_ne!(profile_signature(&dir), both);
    }

    #[test]
    fn a_snapshot_that_is_refused_is_a_refusal_and_not_a_failure() {
        let f = Fixture::new();
        fs::create_dir(f.root().join("profiles/Default/custom.ini")).unwrap();
        let refused = save(&f.instance(), "Default", "One", T0).unwrap_err();
        assert_eq!(refused.code, "refused", "{refused}");
        assert_eq!(load(&f.root(), "Default").unwrap().versions.len(), 0);
    }

    #[test]
    fn update_never_quietly_replaces_a_setup_that_passed_a_test() {
        let f = Fixture::new();
        let i = f.instance();
        let v = save(&i, "Default", "Tested", T0).unwrap();
        let stable: BTreeSet<String> = [v.signature.clone()].into();
        f.modlist("+Alpha\n-Beta\n");
        let refused = update(&i, "Default", T0 + 60, &stable, false).unwrap_err();
        assert_eq!(refused.code, "would_replace_stable");
        assert_eq!(
            load(&f.root(), "Default").unwrap().versions[0].snapshot,
            v.snapshot,
            "nothing changed"
        );
        let u = update(&i, "Default", T0 + 60, &stable, true).unwrap();
        assert_ne!(u.snapshot, v.snapshot);
        assert!(
            nvmod_backup::pinned(&i, "Default").contains(&v.snapshot),
            "the tested snapshot stays for Revert to last stable"
        );
        // An update that changes nothing about the setup is not a replacement.
        let same = update(&i, "Default", T0 + 120, &stable, false);
        assert!(same.is_ok(), "{same:?}");
    }

    #[test]
    fn discard_and_revert_put_the_files_back_and_name_what_is_gone() {
        let f = Fixture::new();
        let i = f.instance();
        let one = save(&i, "Default", "One", T0).unwrap();
        let first = f.read_modlist();
        f.modlist("+Alpha\n+Beta\n+Gamma\n");
        let two = save(&i, "Default", "Two", T0 + 60).unwrap();
        f.modlist("+Gamma\n");
        assert_eq!(discard(&i, "Default", T0 + 120).unwrap().version.id, two.id);
        assert_eq!(f.read_modlist(), "+Alpha\n+Beta\n+Gamma\n");
        assert_eq!(status(&i, "Default").unwrap().changed, Some(false));
        let plan = plan(&i, "Default", "one").unwrap();
        assert_eq!(plan.version.id, one.id);
        assert!(plan.missing_mods.is_empty() && !plan.drops_changes);
        fs::remove_dir_all(f.root().join("mods/Beta")).unwrap();
        f.modlist("+Alpha\n");
        let plan = plan_for(&i, "Two");
        assert_eq!(plan.missing_mods, ["Beta", "Gamma"]);
        assert!(plan.drops_changes);
        let done = revert(&i, "Default", "ONE", T0 + 180).unwrap();
        assert_eq!(done.missing_mods, ["Beta"]);
        assert_eq!(f.read_modlist(), first);
        assert_eq!(
            load(&f.root(), "Default").unwrap().current.as_deref(),
            Some(one.id.as_str())
        );
        assert_eq!(
            revert(&i, "Default", "Nope", T0).unwrap_err().code,
            "unknown_version"
        );
    }

    fn plan_for(i: &NvmodInstance, wanted: &str) -> Plan {
        plan(i, "Default", wanted).unwrap()
    }

    #[test]
    fn discard_before_any_save_has_nothing_to_go_back_to() {
        let f = Fixture::new();
        let i = f.instance();
        assert_eq!(discard(&i, "Default", T0).unwrap_err().code, "no_version");
    }

    #[test]
    fn a_baseline_lets_the_first_change_show_before_any_version_exists() {
        let f = Fixture::new();
        let i = f.instance();
        record_baseline(&i, "Default").unwrap();
        assert_eq!(status(&i, "Default").unwrap().changed, Some(false));
        f.modlist("+Beta\n");
        assert_eq!(status(&i, "Default").unwrap().changed, Some(true));
        record_baseline(&i, "Default").unwrap();
        assert_eq!(
            status(&i, "Default").unwrap().changed,
            Some(true),
            "a second look does not move the baseline"
        );
        save(&i, "Default", "First", T0).unwrap();
        assert!(load(&f.root(), "Default").unwrap().baseline.is_none());
    }

    #[test]
    fn the_versions_that_list_a_mod_are_counted_from_their_snapshots() {
        let f = Fixture::new();
        let i = f.instance();
        save(&i, "Default", "One", T0).unwrap();
        f.modlist("+Alpha\n");
        save(&i, "Default", "Two", T0 + 60).unwrap();
        assert_eq!(versions_holding(&i, "Default", "alpha"), 2);
        assert_eq!(versions_holding(&i, "Default", "Beta"), 1);
        assert_eq!(versions_holding(&i, "Default", "Gamma"), 0);
    }

    #[test]
    fn a_version_is_deleted_unless_the_profile_is_on_it() {
        let f = Fixture::new();
        let i = f.instance();
        save(&i, "Default", "One", T0).unwrap();
        f.modlist("+Alpha\n");
        let two = save(&i, "Default", "Two", T0 + 60).unwrap();
        let one = load(&f.root(), "Default")
            .unwrap()
            .find("One")
            .unwrap()
            .clone();
        assert_eq!(delete(&i, "Default", "Two").unwrap_err().code, "is_current");
        assert_eq!(
            delete(&i, "Default", "Nope").unwrap_err().code,
            "unknown_version"
        );
        assert!(snapshot_bytes(&i, "Default", &one.snapshot) > 0);
        assert_eq!(delete(&i, "Default", "One").unwrap().name, "One");
        let store = load(&f.root(), "Default").unwrap();
        assert_eq!(store.versions.len(), 1);
        assert_eq!(store.current.as_deref(), Some(two.id.as_str()));
        assert_eq!(snapshot_bytes(&i, "Default", &one.snapshot), 0);
    }

    #[test]
    fn a_list_file_that_cannot_be_read_is_reported_not_replaced() {
        let f = Fixture::new();
        let i = f.instance();
        let path = store_path(&f.root(), "Default");
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, "{ not json").unwrap();
        assert_eq!(load(&f.root(), "Default").unwrap_err().code, "unreadable");
        assert_eq!(save(&i, "Default", "x", T0).unwrap_err().code, "unreadable");
        fs::write(
            &path,
            r#"{"schema_version":9,"current":null,"versions":[]}"#,
        )
        .unwrap();
        assert!(
            load(&f.root(), "Default")
                .unwrap_err()
                .summary
                .contains("schema 9")
        );
    }
}
