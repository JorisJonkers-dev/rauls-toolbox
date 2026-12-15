// SPDX-License-Identifier: GPL-3.0-only
//! The order in which the assets of a package may run, decided from the manifest alone.
//!
//! The assets of a package are listed in one array and carry no order of their own: the installer runs the ones
//! that do not depend on each other in parallel. Two assets depend on each other when one reads a file the other
//! makes: the target of one (its location and path) is the source of the other. Without that rule a package in
//! which one asset reads a file another creates succeeds or fails by chance, so the rule is part of the format.
//!
//! The rules, in full:
//!
//! 1. An asset **writes** `(target location, target path)`, where the target path is the source path when the
//!    manifest names none. It **reads** `(source location, source path)`, except for the operation that takes its
//!    bytes from the package itself (`1`, new file), which reads nothing a location holds.
//! 2. Paths are compared as the installer finds files: `\` and `/` are the same, runs of separators count as one,
//!    a leading `./` or `/` is ignored, and case is ignored.
//! 3. An asset that reads what another asset writes runs after it (read after write). Only assets of the same
//!    location can depend on each other, since the location is part of the key.
//! 4. Two assets that write the same file run in manifest order, the later one last (write after write): the
//!    later one wins, as the manifest says, and not by chance.
//! 5. An asset that reads and writes the same file (a patch in place) depends on the writer before it only.
//! 6. Where an asset reads a file that no other asset writes, it depends on nothing: the file is expected to be
//!    there already.
//! 7. Assets that depend on each other in a circle cannot run in any order: that is [`ScheduleError::Cycle`].
//!
//! [`waves`] groups the assets so that every asset comes after what it depends on and the assets of one wave are
//! independent, so each wave runs in parallel. Everything here is a pure function over the manifest's assets.

use std::borrow::Borrow;
use std::collections::HashMap;

use crate::models::{Asset, AssetOpType};

/// Why no order exists.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScheduleError {
    /// These assets (their `index` in the manifest, in the order of the circle, the first again at the end left
    /// out) each need a file that the next one makes.
    Cycle(Vec<usize>),
}

impl ScheduleError {
    /// The stable code of the error, as it appears in the install's error documents.
    #[must_use]
    pub const fn code(&self) -> &'static str {
        match self {
            Self::Cycle(_) => "asset_cycle",
        }
    }
}

impl std::fmt::Display for ScheduleError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Cycle(indices) => {
                write!(f, "assets that need each other's files, in a circle: ")?;
                for (at, index) in indices.iter().enumerate() {
                    if at > 0 {
                        f.write_str(" -> ")?;
                    }
                    write!(f, "#{index}")?;
                }
                if let Some(first) = indices.first() {
                    write!(f, " -> #{first}")?;
                }
                Ok(())
            }
        }
    }
}

impl std::error::Error for ScheduleError {}

/// A path as the installer compares it: separators unified and collapsed, the leading `./` or `/` dropped, case
/// folded.
#[must_use]
pub fn path_key(path: &str) -> String {
    let unified = path.replace('\\', "/");
    let mut parts: Vec<&str> = unified
        .split('/')
        .filter(|part| !part.is_empty() && *part != ".")
        .collect();
    if parts.is_empty() {
        parts.push("");
    }
    parts.join("/").to_lowercase()
}

/// What an asset reads from a location, or `None` when its bytes come from the package.
#[must_use]
pub fn reads(asset: &Asset) -> Option<(i32, String)> {
    if asset.op_type_enum() == Some(AssetOpType::New) {
        return None;
    }
    Some((asset.source_loc, path_key(&asset.source_path)))
}

/// What an asset writes: its target location and path.
#[must_use]
pub fn writes(asset: &Asset) -> (i32, String) {
    (asset.target_loc, path_key(asset.effective_target_path()))
}

/// For each asset (by its position in `assets`), the positions of the assets that must finish before it, sorted
/// and without repeats. See the module documentation for the rules.
#[must_use]
pub fn dependencies<A: Borrow<Asset>>(assets: &[A]) -> Vec<Vec<usize>> {
    // The writers of each file, in manifest order (the position in `assets`, then the manifest index).
    let mut order: Vec<usize> = (0..assets.len()).collect();
    order.sort_by_key(|&at| (assets[at].borrow().index, at));
    let mut writers: HashMap<(i32, String), Vec<usize>> = HashMap::new();
    for &at in &order {
        writers
            .entry(writes(assets[at].borrow()))
            .or_default()
            .push(at);
    }
    let mut result: Vec<Vec<usize>> = vec![Vec::new(); assets.len()];
    // Write after write: each writer follows the writer before it. Chained, so the last writer finishes last.
    for chain in writers.values() {
        for pair in chain.windows(2) {
            result[pair[1]].push(pair[0]);
        }
    }
    // Read after write: a reader follows the last writer of the file it reads, unless it is a writer of it itself
    // (then the chain above orders it).
    for (at, depends) in result.iter_mut().enumerate() {
        let asset = assets[at].borrow();
        let Some(key) = reads(asset) else { continue };
        if writes(asset) == key {
            continue;
        }
        if let Some(&last) = writers.get(&key).and_then(|chain| chain.last()) {
            depends.push(last);
        }
    }
    for depends in &mut result {
        depends.sort_unstable();
        depends.dedup();
    }
    result
}

/// The assets in waves: every asset is in a later wave than all it depends on, and the assets of a wave are
/// independent of each other. A wave lists positions in `assets`, ascending; the waves are as few as the
/// dependencies allow (an asset runs in the first wave in which everything it needs is done).
///
/// # Errors
/// [`ScheduleError::Cycle`] when assets depend on each other in a circle.
pub fn waves<A: Borrow<Asset>>(assets: &[A]) -> Result<Vec<Vec<usize>>, ScheduleError> {
    let depends = dependencies(assets);
    let mut followers: Vec<Vec<usize>> = vec![Vec::new(); assets.len()];
    let mut waiting: Vec<usize> = depends.iter().map(Vec::len).collect();
    for (at, before) in depends.iter().enumerate() {
        for &earlier in before {
            followers[earlier].push(at);
        }
    }
    let mut waves = Vec::new();
    let mut current: Vec<usize> = (0..assets.len()).filter(|&at| waiting[at] == 0).collect();
    let mut placed = 0;
    while !current.is_empty() {
        placed += current.len();
        let mut next = Vec::new();
        for &at in &current {
            for &follower in &followers[at] {
                waiting[follower] -= 1;
                if waiting[follower] == 0 {
                    next.push(follower);
                }
            }
        }
        next.sort_unstable();
        waves.push(std::mem::replace(&mut current, next));
    }
    if placed < assets.len() {
        return Err(ScheduleError::Cycle(find_cycle(assets, &depends, &waiting)));
    }
    Ok(waves)
}

/// The assets as the installer runs them: batches of positions in `assets`, one batch after the other, the assets
/// of a batch in parallel. The loose files are in [`waves`]; the assets that go into an archive (their target
/// location is one of `archive_targets`) join the last batch, because an archive is built once all its files are
/// there and nothing reads from it before. Without any dependency there is one batch holding every asset, which
/// is how the installer ran before it looked at dependencies.
///
/// # Errors
/// [`ScheduleError::Cycle`] when loose assets depend on each other in a circle.
pub fn batches(
    assets: &[Asset],
    archive_targets: &[i32],
) -> Result<Vec<Vec<usize>>, ScheduleError> {
    let (archived, loose): (Vec<usize>, Vec<usize>) =
        (0..assets.len()).partition(|&at| archive_targets.contains(&assets[at].target_loc));
    let loose_assets: Vec<&Asset> = loose.iter().map(|&at| &assets[at]).collect();
    let mut result: Vec<Vec<usize>> = waves(&loose_assets)?
        .into_iter()
        .map(|wave| wave.into_iter().map(|at| loose[at]).collect())
        .collect();
    if !archived.is_empty() {
        match result.last_mut() {
            Some(last) => last.extend(archived),
            None => result.push(archived),
        }
    }
    Ok(result)
}

/// A circle among the assets that were never released (`waiting[at] > 0`), as manifest indices, starting at the
/// one with the lowest index.
fn find_cycle<A: Borrow<Asset>>(
    assets: &[A],
    depends: &[Vec<usize>],
    waiting: &[usize],
) -> Vec<usize> {
    // Every unreleased asset has an unreleased dependency, so walking "depends on" from any of them ends in a
    // circle. Start at the lowest manifest index to make the report stable.
    let start = (0..assets.len())
        .filter(|&at| waiting[at] > 0)
        .min_by_key(|&at| (assets[at].borrow().index, at))
        .unwrap_or(0);
    let mut seen_at: HashMap<usize, usize> = HashMap::new();
    let mut path: Vec<usize> = Vec::new();
    let mut current = start;
    loop {
        if let Some(&first) = seen_at.get(&current) {
            let circle: Vec<usize> = path[first..].to_vec();
            return rotate_to_lowest(assets, circle);
        }
        seen_at.insert(current, path.len());
        path.push(current);
        // The unreleased dependency with the lowest manifest index, so that the walk is the same every time.
        let Some(&next) = depends[current]
            .iter()
            .filter(|&&dependency| waiting[dependency] > 0)
            .min_by_key(|&&dependency| (assets[dependency].borrow().index, dependency))
        else {
            return Vec::new();
        };
        current = next;
    }
}

fn rotate_to_lowest<A: Borrow<Asset>>(assets: &[A], mut circle: Vec<usize>) -> Vec<usize> {
    // The walk follows "depends on"; the report reads "needs the file the next one makes", which is the same
    // direction reversed, so reverse it.
    circle.reverse();
    if let Some(lowest) = (0..circle.len()).min_by_key(|&at| assets[circle[at]].borrow().index) {
        circle.rotate_left(lowest);
    }
    circle
        .into_iter()
        .map(|at| assets[at].borrow().index)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn asset(index: usize, op: i32, from: (i32, &str), to: (i32, &str)) -> Asset {
        Asset {
            index,
            tags: 0,
            op_type: op,
            params: String::new(),
            status: 0,
            source_loc: from.0,
            target_loc: to.0,
            source_path: from.1.to_owned(),
            target_path: Some(to.1.to_owned()),
        }
    }

    fn copy(index: usize, from: (i32, &str), to: (i32, &str)) -> Asset {
        asset(index, 0, from, to)
    }

    #[test]
    fn paths_are_compared_without_case_and_with_one_kind_of_separator() {
        assert_eq!(path_key("Textures\\Sand.DDS"), "textures/sand.dds");
        assert_eq!(path_key("./a//b\\\\c"), "a/b/c");
        assert_eq!(path_key("/a/b"), "a/b");
        assert_eq!(path_key(""), "");
        assert_eq!(path_key("./"), "");
    }

    #[test]
    fn what_an_asset_reads_and_writes() {
        let a = copy(0, (1, "In\\X.txt"), (2, "Out\\X.txt"));
        assert_eq!(reads(&a), Some((1, "in/x.txt".to_owned())));
        assert_eq!(writes(&a), (2, "out/x.txt".to_owned()));
        // no target path: the source path
        let mut b = a.clone();
        b.target_path = None;
        assert_eq!(writes(&b), (2, "in/x.txt".to_owned()));
        // a new file reads nothing a location holds
        let new = asset(0, 1, (2, "pkg.txt"), (2, "pkg.txt"));
        assert_eq!(reads(&new), None);
        // an operation this build does not know is treated as a reader: the safe reading
        let odd = asset(0, 3, (1, "a"), (2, "b"));
        assert_eq!(reads(&odd), Some((1, "a".to_owned())));
    }

    #[test]
    fn assets_that_share_nothing_are_one_wave_in_manifest_order() {
        let assets = vec![
            copy(0, (0, "a"), (1, "a")),
            copy(1, (0, "b"), (1, "b")),
            copy(2, (0, "c"), (1, "c")),
        ];
        assert_eq!(dependencies(&assets), vec![Vec::<usize>::new(); 3]);
        assert_eq!(waves(&assets), Ok(vec![vec![0, 1, 2]]));
        assert_eq!(waves::<Asset>(&[]), Ok(vec![]));
    }

    #[test]
    fn a_reader_runs_after_the_writer_also_when_the_manifest_lists_it_first() {
        // the fault of the synthetic world: #0 reads out/new.txt, which #1 makes
        let assets = vec![
            copy(0, (1, "new.txt"), (1, "early.txt")),
            asset(1, 1, (1, "new.txt"), (1, "new.txt")),
        ];
        assert_eq!(dependencies(&assets), vec![vec![1], vec![]]);
        assert_eq!(waves(&assets), Ok(vec![vec![1], vec![0]]));
    }

    #[test]
    fn a_chain_runs_in_as_many_waves_as_it_is_long() {
        let assets = vec![
            copy(0, (1, "c"), (1, "d")),
            copy(1, (1, "b"), (1, "c")),
            copy(2, (1, "a"), (1, "b")),
            copy(3, (0, "src"), (1, "a")),
        ];
        assert_eq!(waves(&assets), Ok(vec![vec![3], vec![2], vec![1], vec![0]]));
    }

    #[test]
    fn many_readers_of_one_file_run_together_after_its_writer() {
        let assets = vec![
            copy(0, (1, "hub"), (1, "x")),
            copy(1, (1, "hub"), (1, "y")),
            copy(2, (1, "hub"), (1, "z")),
            copy(3, (0, "src"), (1, "hub")),
        ];
        assert_eq!(dependencies(&assets)[0], vec![3]);
        assert_eq!(waves(&assets), Ok(vec![vec![3], vec![0, 1, 2]]));
    }

    #[test]
    fn writers_of_one_file_run_in_manifest_order_and_a_reader_waits_for_the_last() {
        let assets = vec![
            copy(0, (1, "hub"), (1, "out")),
            copy(1, (0, "first"), (1, "hub")),
            copy(2, (0, "second"), (1, "hub")),
        ];
        assert_eq!(dependencies(&assets), vec![vec![2], vec![], vec![1]]);
        assert_eq!(waves(&assets), Ok(vec![vec![1], vec![2], vec![0]]));
    }

    #[test]
    fn a_patch_in_place_follows_the_writer_before_it_and_does_not_wait_for_itself() {
        let assets = vec![
            copy(0, (0, "base"), (1, "f")),
            copy(1, (1, "f"), (1, "f")),
            copy(2, (1, "f"), (1, "f")),
        ];
        assert_eq!(dependencies(&assets), vec![vec![], vec![0], vec![1]]);
        assert_eq!(waves(&assets), Ok(vec![vec![0], vec![1], vec![2]]));
    }

    #[test]
    fn only_assets_of_the_same_location_depend_on_each_other() {
        let assets = vec![copy(0, (2, "f"), (2, "g")), copy(1, (0, "src"), (1, "f"))];
        assert_eq!(dependencies(&assets), vec![Vec::<usize>::new(); 2]);
    }

    #[test]
    fn paths_match_without_case_and_across_separator_kinds() {
        let assets = vec![
            copy(0, (1, "Textures\\SAND.dds"), (1, "out.dds")),
            copy(1, (0, "src"), (1, "textures/sand.DDS")),
        ];
        assert_eq!(dependencies(&assets), vec![vec![1], vec![]]);
    }

    #[test]
    fn a_new_file_reads_no_location_so_it_waits_for_nothing() {
        // op 1 names a package file whose name equals another asset's target: still no dependency
        let assets = vec![
            asset(0, 1, (1, "made.txt"), (1, "made2.txt")),
            copy(1, (0, "src"), (1, "made.txt")),
        ];
        assert_eq!(dependencies(&assets), vec![Vec::<usize>::new(); 2]);
    }

    #[test]
    fn positions_and_manifest_indices_may_differ_after_a_resume() {
        // a resumed install passes only the assets still to do: positions are not indices
        let assets = vec![copy(7, (1, "m"), (1, "n")), copy(4, (0, "src"), (1, "m"))];
        assert_eq!(dependencies(&assets), vec![vec![1], vec![]]);
        assert_eq!(waves(&assets), Ok(vec![vec![1], vec![0]]));
    }

    #[test]
    fn two_assets_that_need_each_other_are_a_cycle() {
        let assets = vec![copy(0, (1, "a"), (1, "b")), copy(1, (1, "b"), (1, "a"))];
        let error = waves(&assets).unwrap_err();
        assert_eq!(error, ScheduleError::Cycle(vec![0, 1]));
        assert_eq!(error.code(), "asset_cycle");
        assert_eq!(
            error.to_string(),
            "assets that need each other's files, in a circle: #0 -> #1 -> #0"
        );
    }

    #[test]
    fn a_longer_cycle_names_only_its_members_not_the_assets_that_wait_on_it() {
        let assets = vec![
            copy(0, (0, "src"), (1, "free")),
            copy(1, (1, "c"), (1, "a")),
            copy(2, (1, "a"), (1, "b")),
            copy(3, (1, "b"), (1, "c")),
            copy(4, (1, "a"), (1, "after-cycle")),
        ];
        let error = waves(&assets).unwrap_err();
        let ScheduleError::Cycle(members) = error;
        let mut sorted = members.clone();
        sorted.sort_unstable();
        assert_eq!(sorted, vec![1, 2, 3]);
        assert_eq!(members[0], 1, "starts at the lowest manifest index");
    }

    #[test]
    fn a_cycle_is_found_whatever_the_order_of_the_manifest() {
        let assets = vec![copy(9, (1, "b"), (1, "a")), copy(3, (1, "a"), (1, "b"))];
        assert_eq!(waves(&assets), Err(ScheduleError::Cycle(vec![3, 9])));
    }

    #[test]
    fn a_diamond_runs_in_three_waves_with_the_two_middle_assets_together() {
        // fan-out from #3 to #1 and #2, fan-in of both into #0
        let assets = vec![
            asset(0, 0, (1, "left"), (1, "result")),
            asset(1, 0, (1, "base"), (1, "left")),
            asset(2, 0, (1, "base"), (1, "right")),
            asset(3, 0, (0, "src"), (1, "base")),
        ];
        assert_eq!(waves(&assets), Ok(vec![vec![3], vec![1, 2], vec![0]]));
    }

    #[test]
    fn two_writers_of_one_file_run_in_manifest_order_before_its_readers() {
        let assets = vec![
            copy(0, (1, "w"), (1, "r0")),
            copy(1, (1, "w"), (1, "r1")),
            copy(2, (0, "s1"), (1, "w")),
            copy(3, (0, "s2"), (1, "w")),
        ];
        // two writers of w run in manifest order, both readers wait for the last writer only
        assert_eq!(
            dependencies(&assets),
            vec![vec![3], vec![3], vec![], vec![2]]
        );
        assert_eq!(waves(&assets), Ok(vec![vec![2], vec![3], vec![0, 1]]));
    }

    #[test]
    fn without_dependencies_there_is_one_batch_of_everything_as_before() {
        let assets = vec![
            copy(0, (0, "a"), (1, "a")),
            copy(1, (0, "b"), (7, "b")),
            copy(2, (0, "c"), (1, "c")),
        ];
        assert_eq!(batches(&assets, &[7]), Ok(vec![vec![0, 2, 1]]));
        assert_eq!(batches(&assets, &[]), Ok(vec![vec![0, 1, 2]]));
        assert_eq!(batches(&[], &[7]), Ok(vec![]));
    }

    #[test]
    fn the_assets_of_an_archive_join_the_last_batch_and_make_one_when_alone() {
        let assets = vec![
            copy(0, (1, "x"), (1, "y")),
            copy(1, (0, "src"), (1, "x")),
            copy(2, (0, "src"), (7, "in-archive")),
        ];
        assert_eq!(batches(&assets, &[7]), Ok(vec![vec![1], vec![0, 2]]));
        let only = vec![copy(0, (0, "src"), (7, "in-archive"))];
        assert_eq!(batches(&only, &[7]), Ok(vec![vec![0]]));
    }

    #[test]
    fn a_cycle_among_loose_assets_is_an_error_of_batches_too() {
        let assets = vec![copy(0, (1, "a"), (1, "b")), copy(1, (1, "b"), (1, "a"))];
        assert_eq!(batches(&assets, &[]), Err(ScheduleError::Cycle(vec![0, 1])));
    }

    #[test]
    fn the_cycle_error_of_no_assets_reads_as_empty() {
        assert_eq!(
            ScheduleError::Cycle(vec![]).to_string(),
            "assets that need each other's files, in a circle: "
        );
    }
}
