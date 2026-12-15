// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: nvmod-rs/nvmod-stage
//! Incremental staging: change only the paths of the Staging tree that differ from the plan, instead of building
//! the whole tree again.
//!
//! The manifest records every file of the tree and the provider file it came from ([`Record`]). A run compares the
//! new plan with the records (and the tree with its records, so that a path a program changed is put right too)
//! and applies link, unlink and replace operations. The result is the tree a full build would make.
//!
//! A run is crash safe through a journal: `staging/<profile>.ops.json` lists the operations before the first one
//! runs, and a file that an operation removes or replaces is moved to `staging/<profile>.trash/<n>` first. While
//! the journal exists the tree may be half changed; the next run (or [`recover`]) puts every moved file back and
//! removes what the operations made, which is the old tree. Deleting the journal is the commit: after it the tree
//! is the new one, and a manifest that is still the old one only makes the next run repeat a few operations.

use crate::plan::Plan;
use crate::{Manifest, NvmodInstance, Record, Slot, stamp};
use nvmod_instance::links::{self, Placed};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

const KILL_AT: &str = "NVMOD_STAGE_KILL_AT";

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Op {
    /// `link`, `unlink` or `replace`.
    kind: String,
    /// The path in the tree as it is on disk now (for `link`: where the new file goes), `/` separated.
    path: String,
    /// Where the new file goes (`replace` and `link`), lowercased.
    key: String,
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct Journal {
    ops: Vec<Op>,
}

/// What an incremental run did.
#[derive(Debug)]
pub(crate) struct Applied {
    /// Link, unlink and replace operations done.
    pub(crate) operations: usize,
    /// The keys that are copies, not hard links.
    pub(crate) copied: BTreeSet<String>,
}

pub(crate) fn journal_path(instance: &NvmodInstance, profile: &str) -> PathBuf {
    instance.staging_dir(profile).with_extension("ops.json")
}

fn trash_path(instance: &NvmodInstance, profile: &str) -> PathBuf {
    instance.staging_dir(profile).with_extension("trash")
}

fn io(path: &Path, e: &std::io::Error) -> String {
    format!("{}: {e}", path.display())
}

/// Remove empty folders under `dir`, deepest first (a full build never makes one).
fn prune_empty(dir: &Path) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        if entry.file_type().is_ok_and(|t| t.is_dir()) {
            prune_empty(&entry.path());
            let _ = fs::remove_dir(entry.path());
        }
    }
}

/// Put the tree back as it was before an interrupted incremental run, when one left a journal.
///
/// # Errors
/// The reason, when a file cannot be moved back (run it again after fixing that).
pub(crate) fn recover(instance: &NvmodInstance, profile: &str) -> Result<bool, String> {
    let path = journal_path(instance, profile);
    let Ok(text) = fs::read_to_string(&path) else {
        return Ok(false);
    };
    let journal: Journal = serde_json::from_str(&text).unwrap_or_default();
    let data = instance.staging_dir(profile).join("data");
    let trash = trash_path(instance, profile);
    for (n, op) in journal.ops.iter().enumerate().rev() {
        let held = trash.join(n.to_string());
        if op.kind != "unlink" {
            let made = data.join(&op.key);
            if made.exists() && (held.exists() || op.kind == "link") {
                fs::remove_file(&made).map_err(|e| io(&made, &e))?;
            }
        }
        if held.exists() {
            let back = data.join(&op.path);
            if let Some(parent) = back.parent() {
                fs::create_dir_all(parent).map_err(|e| io(parent, &e))?;
            }
            fs::rename(&held, &back).map_err(|e| io(&back, &e))?;
        }
    }
    prune_empty(&data);
    fs::remove_file(&path).map_err(|e| io(&path, &e))?;
    let _ = fs::remove_dir_all(&trash);
    Ok(true)
}

/// Whether the manifest of the last run allows an incremental one: the same layout, the same way of building
/// (copies or links, protected paths) and a record for every file.
pub(crate) fn usable(
    instance: &NvmodInstance,
    profile: &str,
    old: Option<Manifest>,
    copy_only: bool,
    protect: &[String],
) -> Option<Manifest> {
    let old = old?;
    let data = instance.staging_dir(profile).join("data");
    (old.schema == crate::SCHEMA
        && old.profile == profile
        && old.copy_only == copy_only
        && old.protect == protect
        && old.records.len() == old.files
        && data.is_dir())
    .then_some(old)
}

/// Every path of the tree: the first spelling of each lowercased path in `out`, any further spelling of the same
/// lowercased path in `extra` (a program made `Meshes` beside `meshes`).
fn walk(
    dir: &Path,
    prefix: &str,
    out: &mut BTreeMap<String, String>,
    extra: &mut Vec<(String, String)>,
) {
    let mut entries: Vec<_> = fs::read_dir(dir).into_iter().flatten().flatten().collect();
    entries.sort_by_key(fs::DirEntry::file_name);
    for entry in entries {
        let name = format!("{prefix}{}", entry.file_name().to_string_lossy());
        let Ok(kind) = entry.file_type() else {
            continue;
        };
        if kind.is_dir() {
            walk(&entry.path(), &format!("{name}/"), out, extra);
        } else {
            // A file, or a link or special file a program left: it is not in the plan either way.
            match out.entry(name.to_lowercase()) {
                std::collections::btree_map::Entry::Occupied(taken) => {
                    extra.push((taken.key().clone(), name));
                }
                std::collections::btree_map::Entry::Vacant(free) => {
                    free.insert(name);
                }
            }
        }
    }
}

/// The operation a planned path needs, or `None` when the tree has it right. `record` says whether the last run
/// recorded the path, `there` is how the tree spells it now (when it holds it), `intact` tells (only when it matters)
/// whether the file there is still the one the record made, from the same provider's unchanged file.
fn needed(
    record: bool,
    there: Option<&str>,
    key: &str,
    intact: impl FnOnce() -> bool,
) -> Option<&'static str> {
    match (record, there) {
        (true, Some(real)) => (real != key || !intact()).then_some("replace"),
        (false, Some(_)) => Some("replace"),
        (_, None) => Some("link"),
    }
}

/// The operations that turn a tree holding `on_disk` (and `extra` second spellings) into the plan: the planned paths
/// in key order, then the unlinks of every path the plan does not hold, then of every extra spelling.
/// `intact(key, from, record, real)` says whether the tree file at `real` is what the record made from `from`.
fn operations(
    plan: &Plan,
    old: &Manifest,
    on_disk: &BTreeMap<String, String>,
    extra: Vec<(String, String)>,
    intact: impl Fn(&str, &Path, &Record, &str) -> bool,
) -> Vec<Op> {
    let mut ops = Vec::new();
    for (key, from) in &plan.files {
        let owner = plan.owners.get(key);
        let there = on_disk.get(key);
        let record = old.records.get(key);
        let kind = needed(record.is_some(), there.map(String::as_str), key, || {
            record.zip(there).is_some_and(|(record, real)| {
                owner.is_some_and(|(p, s)| *p == record.provider && *s == record.source)
                    && intact(key, from, record, real)
            })
        });
        if let Some(kind) = kind {
            ops.push(Op {
                kind: kind.to_owned(),
                path: there.cloned().unwrap_or_else(|| key.clone()),
                key: key.clone(),
            });
        }
    }
    for (key, real) in on_disk {
        if !plan.files.contains_key(key) {
            ops.push(Op {
                kind: "unlink".to_owned(),
                path: real.clone(),
                key: key.clone(),
            });
        }
    }
    for (key, real) in extra {
        ops.push(Op {
            kind: "unlink".to_owned(),
            path: real,
            key,
        });
    }
    ops
}

/// The operations that turn the tree into the plan.
fn diff(plan: &Plan, old: &Manifest, data: &Path) -> Vec<Op> {
    let mut on_disk = BTreeMap::new();
    let mut extra = Vec::new();
    walk(data, "", &mut on_disk, &mut extra);
    operations(plan, old, &on_disk, extra, |_, from, record, real| {
        let path = data.join(real);
        record.source_unchanged(from)
            && fs::symlink_metadata(&path)
                .is_ok_and(|m| m.is_file() && record.tree_unchanged(&path, &m))
    })
}

fn link_or_copy(from: &Path, to: &Path, copy_only: bool, protected: bool) -> Result<bool, String> {
    if let Some(parent) = to.parent() {
        fs::create_dir_all(parent).map_err(|e| io(parent, &e))?;
    }
    // Never a copy onto a target that may be a link of the source (see `nvmod_instance::links`).
    links::link_or_copy(from, to, copy_only || protected)
        .map(|placed| placed == Placed::Linked)
        .map_err(|e| io(from, &e))
}

/// Bring the tree of `profile` to `plan`. On a failure the tree is put back as it was (unless the process was
/// "killed" by the test hook, which leaves the journal for the next run).
///
/// # Errors
/// The reason, with the old tree restored.
pub(crate) fn run(
    instance: &NvmodInstance,
    profile: &str,
    plan: &Plan,
    old: &Manifest,
    order: &[Slot],
    protect: &[String],
) -> Result<Applied, String> {
    let kill_at: Option<usize> = std::env::var(KILL_AT).ok().and_then(|v| v.parse().ok());
    run_with(instance, profile, plan, old, order, protect, kill_at)
}

/// [`run`] with the "kill" hook as a parameter: the run stops, journal left, after that many operations.
pub(crate) fn run_with(
    instance: &NvmodInstance,
    profile: &str,
    plan: &Plan,
    old: &Manifest,
    order: &[Slot],
    protect: &[String],
    kill_at: Option<usize>,
) -> Result<Applied, String> {
    let data = instance.staging_dir(profile).join("data");
    let ops = diff(plan, old, &data);
    let trash = trash_path(instance, profile);
    let journal = journal_path(instance, profile);
    let mut copied: BTreeSet<String> = old
        .records
        .iter()
        .filter(|(k, r)| !r.linked && plan.files.contains_key(*k))
        .map(|(k, _)| k.clone())
        .collect();
    if ops.is_empty() {
        // Nothing to change in the links; the file times may still need to follow the Load order.
        stamp_all(&data, order)?;
        return Ok(Applied {
            operations: 0,
            copied,
        });
    }
    let text = serde_json::to_string(&Journal { ops: ops.clone() }).map_err(|e| e.to_string())?;
    fs::create_dir_all(&trash).map_err(|e| io(&trash, &e))?;
    fs::write(&journal, text).map_err(|e| io(&journal, &e))?;
    let outcome = (|| -> Result<(), String> {
        if kill_at == Some(0) {
            return Err("killed".to_owned());
        }
        for (n, op) in ops.iter().enumerate() {
            nvmod_instance::cancel::step_point("stage-op")?;
            if op.kind != "link" {
                let held = trash.join(n.to_string());
                fs::rename(data.join(&op.path), &held).map_err(|e| io(&held, &e))?;
            }
            if op.kind == "unlink" {
                copied.remove(&op.key);
            } else {
                let from = plan
                    .files
                    .get(&op.key)
                    .ok_or_else(|| format!("{} is not in the plan", op.key))?;
                let protected = protect.iter().any(|g| crate::glob::selects(g, &op.key));
                let linked = link_or_copy(from, &data.join(&op.key), copy_only(old), protected)?;
                if linked {
                    copied.remove(&op.key);
                } else {
                    copied.insert(op.key.clone());
                }
            }
            if kill_at == Some(n + 1) {
                return Err("killed".to_owned());
            }
        }
        stamp_all(&data, order)
    })();
    match outcome {
        Err(why) if why == "killed" => Err(why),
        Err(why) => {
            recover(instance, profile)?;
            Err(why)
        }
        Ok(()) => {
            // The commit: the tree is the new one from here on.
            fs::remove_file(&journal).map_err(|e| io(&journal, &e))?;
            let _ = fs::remove_dir_all(&trash);
            prune_empty(&data);
            Ok(Applied {
                operations: ops.len(),
                copied,
            })
        }
    }
}

fn copy_only(old: &Manifest) -> bool {
    old.copy_only
}

fn stamp_all(data: &Path, order: &[Slot]) -> Result<(), String> {
    stamp::apply(&stamp::plan(data, order)).map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scratch::{read, scratch};
    use crate::{Options, SCHEMA, stage};
    use nvdata_testkit::{TempDir, case_sensitive, write_file};

    fn record(provider: &str, source: &str) -> Record {
        Record {
            provider: provider.to_owned(),
            source: source.to_owned(),
            id: 1,
            size: 1,
            mtime_ns: 1,
            links: 2,
            linked: true,
            from_id: 1,
            from_size: 1,
            from_mtime_ns: 1,
        }
    }

    fn manifest(records: &[(&str, Record)]) -> Manifest {
        Manifest {
            schema: SCHEMA,
            profile: "P".to_owned(),
            files: records.len(),
            linked: records.len(),
            copied: 0,
            overridden: 0,
            records: records
                .iter()
                .map(|(k, r)| ((*k).to_owned(), r.clone()))
                .collect(),
            copy_only: false,
            protect: Vec::new(),
        }
    }

    fn plan_of(files: &[(&str, &str, &str)]) -> Plan {
        // (key, provider, source)
        let mut plan = Plan::default();
        for (key, provider, source) in files {
            plan.files
                .insert((*key).to_owned(), PathBuf::from("/src").join(key));
            plan.owners.insert(
                (*key).to_owned(),
                ((*provider).to_owned(), (*source).to_owned()),
            );
        }
        plan
    }

    fn on_disk(paths: &[&str]) -> BTreeMap<String, String> {
        paths
            .iter()
            .map(|p| (p.to_lowercase(), (*p).to_owned()))
            .collect()
    }

    fn kinds(ops: &[Op]) -> Vec<(&str, &str, &str)> {
        ops.iter()
            .map(|o| (o.kind.as_str(), o.path.as_str(), o.key.as_str()))
            .collect()
    }

    #[test]
    fn a_planned_path_the_tree_lacks_and_no_record_knows_is_linked() {
        assert_eq!(needed(false, None, "a", || true), Some("link"));
    }

    #[test]
    fn a_planned_path_with_a_record_but_missing_from_the_tree_is_linked_again() {
        assert_eq!(needed(true, None, "a", || true), Some("link"));
    }

    #[test]
    fn a_planned_path_the_tree_holds_without_a_record_is_replaced() {
        assert_eq!(needed(false, Some("a"), "a", || true), Some("replace"));
    }

    #[test]
    fn a_planned_path_spelled_another_way_in_the_tree_is_replaced_without_asking_whether_it_is_intact()
     {
        assert_eq!(
            needed(true, Some("A"), "a", || panic!("not asked")),
            Some("replace")
        );
    }

    #[test]
    fn a_recorded_path_is_left_alone_only_when_the_file_is_intact() {
        assert_eq!(needed(true, Some("a"), "a", || true), None);
        assert_eq!(needed(true, Some("a"), "a", || false), Some("replace"));
    }

    #[test]
    fn a_tree_that_is_already_the_plan_needs_no_operation() {
        let plan = plan_of(&[("a", "M", "a"), ("b/c", "N", "B/c")]);
        let old = manifest(&[("a", record("M", "a")), ("b/c", record("N", "B/c"))]);
        let ops = operations(
            &plan,
            &old,
            &on_disk(&["a", "b/c"]),
            Vec::new(),
            |_, _, _, _| true,
        );
        assert!(ops.is_empty(), "{ops:?}");
    }

    #[test]
    fn operations_link_what_is_new_replace_what_changed_and_unlink_what_the_plan_dropped() {
        let plan = plan_of(&[("a", "M", "a"), ("b", "M", "b"), ("c", "M", "c")]);
        let old = manifest(&[
            ("a", record("M", "a")),
            ("b", record("M", "b")),
            ("gone", record("M", "gone")),
        ]);
        let tree = on_disk(&["a", "b", "gone", "stray"]);
        let ops = operations(&plan, &old, &tree, Vec::new(), |_, _, _, _| true);
        assert_eq!(
            kinds(&ops),
            [
                ("link", "c", "c"),
                ("unlink", "gone", "gone"),
                ("unlink", "stray", "stray")
            ]
        );
    }

    #[test]
    fn a_file_whose_provider_changed_is_replaced_even_when_the_file_is_intact() {
        let plan = plan_of(&[("a", "New", "a")]);
        let old = manifest(&[("a", record("Old", "a"))]);
        let ops = operations(&plan, &old, &on_disk(&["a"]), Vec::new(), |_, _, _, _| true);
        assert_eq!(kinds(&ops), [("replace", "a", "a")]);
    }

    #[test]
    fn a_file_whose_source_path_changed_is_replaced() {
        let plan = plan_of(&[("a", "M", "A")]);
        let old = manifest(&[("a", record("M", "a"))]);
        let ops = operations(&plan, &old, &on_disk(&["a"]), Vec::new(), |_, _, _, _| true);
        assert_eq!(kinds(&ops), [("replace", "a", "a")]);
    }

    #[test]
    fn an_intact_check_that_fails_makes_the_file_a_replacement_at_its_spelling_on_disk() {
        let plan = plan_of(&[("a", "M", "a")]);
        let old = manifest(&[("a", record("M", "a"))]);
        let tree = BTreeMap::from([("a".to_owned(), "a".to_owned())]);
        let ops = operations(&plan, &old, &tree, Vec::new(), |_, _, _, _| false);
        assert_eq!(kinds(&ops), [("replace", "a", "a")]);
    }

    #[test]
    fn a_second_spelling_of_a_path_is_unlinked_after_everything_else() {
        let plan = plan_of(&[("a", "M", "a")]);
        let old = manifest(&[("a", record("M", "a"))]);
        let extra = vec![("a".to_owned(), "A".to_owned())];
        let ops = operations(&plan, &old, &on_disk(&["a"]), extra, |_, _, _, _| true);
        assert_eq!(kinds(&ops), [("unlink", "A", "a")]);
    }

    #[test]
    fn the_intact_check_is_given_the_key_the_source_and_the_spelling_on_disk() {
        let plan = plan_of(&[("a", "M", "a")]);
        let old = manifest(&[("a", record("M", "a"))]);
        let seen = std::cell::RefCell::new(Vec::new());
        operations(
            &plan,
            &old,
            &on_disk(&["a"]),
            Vec::new(),
            |key, from, record, real| {
                seen.borrow_mut().push((
                    key.to_owned(),
                    from.to_path_buf(),
                    record.provider.clone(),
                    real.to_owned(),
                ));
                true
            },
        );
        assert_eq!(
            seen.into_inner(),
            [(
                "a".to_owned(),
                PathBuf::from("/src/a"),
                "M".to_owned(),
                "a".to_owned()
            )]
        );
    }

    #[test]
    fn a_manifest_is_usable_when_layout_way_of_building_and_records_agree() {
        let s = scratch();
        stage(&s.instance, "Default", Options::default()).expect("stage");
        let m = crate::read_manifest(&s.instance, "Default").expect("manifest");
        let protect = m.protect.clone();
        assert!(usable(&s.instance, "Default", Some(m.clone()), false, &protect).is_some());
        assert!(usable(&s.instance, "Default", None, false, &protect).is_none());
        assert!(
            usable(&s.instance, "Default", Some(m.clone()), true, &protect).is_none(),
            "copy_only differs"
        );
        assert!(
            usable(
                &s.instance,
                "Default",
                Some(m.clone()),
                false,
                &["x".to_owned()]
            )
            .is_none(),
            "protect differs"
        );
        assert!(
            usable(&s.instance, "Other", Some(m.clone()), false, &protect).is_none(),
            "profile differs"
        );
        let mut old_schema = m.clone();
        old_schema.schema = 1;
        assert!(usable(&s.instance, "Default", Some(old_schema), false, &protect).is_none());
        let mut missing_record = m.clone();
        missing_record.records.pop_first();
        assert!(
            usable(
                &s.instance,
                "Default",
                Some(missing_record),
                false,
                &protect
            )
            .is_none()
        );
        fs::remove_dir_all(s.instance.staging_dir("Default").join("data")).expect("remove");
        assert!(
            usable(&s.instance, "Default", Some(m), false, &protect).is_none(),
            "no tree"
        );
    }

    #[test]
    fn walking_a_tree_lists_files_with_their_folders_and_skips_nothing_but_folders() {
        let dir = TempDir::new("inc-walk");
        write_file(dir.path(), "a.txt", b"x");
        write_file(dir.path(), "B/c.txt", b"x");
        fs::create_dir_all(dir.path().join("empty")).expect("folder");
        let (mut out, mut extra) = (BTreeMap::new(), Vec::new());
        walk(dir.path(), "", &mut out, &mut extra);
        assert_eq!(
            out,
            BTreeMap::from([
                ("a.txt".to_owned(), "a.txt".to_owned()),
                ("b/c.txt".to_owned(), "B/c.txt".to_owned())
            ])
        );
        assert_eq!(extra, []);
    }

    #[test]
    fn a_second_spelling_of_a_file_is_extra_where_the_file_system_tells_case_apart() {
        let dir = TempDir::new("inc-walk-case");
        if !case_sensitive(dir.path()) {
            return;
        }
        write_file(dir.path(), "Meshes/a.nif", b"x");
        write_file(dir.path(), "meshes/a.nif", b"y");
        let (mut out, mut extra) = (BTreeMap::new(), Vec::new());
        walk(dir.path(), "", &mut out, &mut extra);
        assert_eq!(
            out.get("meshes/a.nif").map(String::as_str),
            Some("Meshes/a.nif")
        );
        assert_eq!(
            extra,
            [("meshes/a.nif".to_owned(), "meshes/a.nif".to_owned())]
        );
    }

    #[test]
    fn empty_folders_are_pruned_deepest_first_and_folders_with_files_stay() {
        let dir = TempDir::new("inc-prune");
        fs::create_dir_all(dir.path().join("a/b/c")).expect("folders");
        write_file(dir.path(), "keep/x.txt", b"x");
        prune_empty(dir.path());
        assert!(!dir.path().join("a").exists());
        assert!(dir.path().join("keep/x.txt").is_file());
        prune_empty(&dir.path().join("missing"));
    }

    fn staged() -> crate::scratch::Scratch {
        let s = scratch();
        stage(&s.instance, "Default", Options::default()).expect("stage");
        s
    }

    fn rerun(s: &crate::scratch::Scratch, kill_at: Option<usize>) -> Result<Applied, String> {
        let plan = crate::plan_of(&s.instance, "Default").expect("plan");
        let old = crate::read_manifest(&s.instance, "Default").expect("manifest");
        run_with(&s.instance, "Default", &plan, &old, &[], &[], kill_at)
    }

    fn tree(s: &crate::scratch::Scratch) -> PathBuf {
        s.instance.staging_dir("Default").join("data")
    }

    #[test]
    fn a_run_with_nothing_to_change_does_no_operation_and_leaves_no_journal() {
        let s = staged();
        let applied = rerun(&s, None).expect("run");
        assert_eq!(applied.operations, 0);
        assert!(!journal_path(&s.instance, "Default").exists());
    }

    #[test]
    fn a_run_links_a_new_mod_file_and_unlinks_a_removed_one_then_commits() {
        let s = staged();
        s.put("mods/Rocks/new.nif", b"new");
        fs::remove_file(s.instance.root.join("mods/Rocks/meshes/pebble.nif")).expect("remove");
        let applied = rerun(&s, None).expect("run");
        assert_eq!(applied.operations, 2);
        assert_eq!(read(&tree(&s).join("new.nif")), b"new");
        assert!(!tree(&s).join("meshes/pebble.nif").exists());
        assert!(!journal_path(&s.instance, "Default").exists());
        assert!(!trash_path(&s.instance, "Default").exists());
    }

    #[test]
    fn a_run_replaces_a_file_that_a_mod_changed() {
        let s = staged();
        s.put("mods/Far/Far.esp", b"a longer plugin");
        let applied = rerun(&s, None).expect("run");
        assert_eq!(applied.operations, 1);
        assert_eq!(read(&tree(&s).join("far.esp")), b"a longer plugin");
    }

    #[test]
    fn a_run_killed_after_its_first_operation_leaves_the_journal_and_the_next_recovery_restores_the_old_tree()
     {
        let s = staged();
        s.put("mods/Far/Far.esp", b"changed");
        s.put("mods/Rocks/new.nif", b"new");
        assert_eq!(rerun(&s, Some(1)).err().as_deref(), Some("killed"));
        assert!(journal_path(&s.instance, "Default").is_file());
        assert_eq!(recover(&s.instance, "Default"), Ok(true));
        assert_eq!(read(&tree(&s).join("far.esp")), b"far plugin");
        assert!(!tree(&s).join("new.nif").exists());
        assert!(!journal_path(&s.instance, "Default").exists());
        assert_eq!(
            recover(&s.instance, "Default"),
            Ok(false),
            "nothing left to recover"
        );
    }

    #[test]
    fn a_run_killed_before_its_first_operation_is_recovered_to_the_same_tree() {
        let s = staged();
        s.put("mods/Rocks/new.nif", b"new");
        assert!(rerun(&s, Some(0)).is_err());
        assert!(journal_path(&s.instance, "Default").is_file());
        assert_eq!(recover(&s.instance, "Default"), Ok(true));
        assert!(!tree(&s).join("new.nif").exists());
        assert_eq!(read(&tree(&s).join("meshes/pebble.nif")), b"pebble");
    }

    #[test]
    fn a_run_that_fails_midway_puts_the_old_tree_back_and_reports_why() {
        let s = staged();
        // `a-first` links fine; `z-second` cannot be linked because its folder is a file in the tree.
        s.put("mods/Rocks/a-first.nif", b"1");
        s.put("mods/Rocks/z/second.nif", b"2");
        write_file(&s.instance.staging_dir("Default"), "data/z", b"in the way");
        let plan = crate::plan_of(&s.instance, "Default").expect("plan");
        let old = crate::read_manifest(&s.instance, "Default").expect("manifest");
        let error =
            run_with(&s.instance, "Default", &plan, &old, &[], &[], None).expect_err("fails");
        assert!(error.contains('z'), "{error}");
        assert!(
            !tree(&s).join("a-first.nif").exists(),
            "the first operation was undone"
        );
        assert!(!journal_path(&s.instance, "Default").exists());
        assert_eq!(read(&tree(&s).join("z")), b"in the way");
    }

    #[test]
    fn an_unreadable_journal_is_recovered_as_an_empty_one() {
        let s = staged();
        fs::write(journal_path(&s.instance, "Default"), "not json").expect("journal");
        assert_eq!(recover(&s.instance, "Default"), Ok(true));
        assert!(!journal_path(&s.instance, "Default").exists());
    }

    #[test]
    fn a_protected_path_is_copied_by_an_incremental_run_not_linked() {
        let s = staged();
        s.put("mods/Rocks/logs/run.txt", b"x");
        let plan = crate::plan_of(&s.instance, "Default").expect("plan");
        let old = crate::read_manifest(&s.instance, "Default").expect("manifest");
        let applied = run_with(
            &s.instance,
            "Default",
            &plan,
            &old,
            &[],
            &["logs".to_owned()],
            None,
        )
        .expect("run");
        assert!(applied.copied.contains("logs/run.txt"));
        assert_eq!(applied.operations, 1);
    }
}
