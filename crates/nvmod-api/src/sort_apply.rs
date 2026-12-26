// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: nvmod-rs/nvmod-api
//! The write side of `raul sort`: `--keep-order` writes the Load order the profile already has, so only the plugin
//! file times of the Staging tree change (and the lists, when their bytes differ). nv-rs orders plugins by file
//! time until the fork has a `plugins.txt` switch (docs/DECISIONS.md), so an imported MO2 order needs this. The
//! `--apply` path of the masterlist sort is [`crate::loadorder::sort`]; [`write_order`] writes an order that an
//! earlier call proposed and a person has seen.
//!
//! Next to it the reading side that sorts nothing: [`check`] says what the masterlist finds in the order as it is,
//! and [`moved`] names the plugins that an order moves.

use crate::{CancelToken, ErrorKind, Event, JobError, Outcome, Progress};
use loot_api::api::{CheckOutput, Identity, PluginSlot, SortError, SortOptions};
use nvmod_instance::NvmodInstance;
use nvmod_sort::Error;
pub use nvmod_sort::{Applied, Slot};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

const KEEP_ORDER: &str = "sort.keep_order";
const WRITE_ORDER: &str = "sort.write_order";
const CHECK: &str = "sort.check";

/// What [`keep_order`] needs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KeepOrderRequest {
    /// The Instance folder.
    pub instance: PathBuf,
    /// The profile, `None` for the only one there is.
    pub profile: Option<String>,
}

/// What [`write_order`] needs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WriteOrderRequest {
    /// The Instance folder.
    pub instance: PathBuf,
    /// The profile, `None` for the only one there is.
    pub profile: Option<String>,
    /// The whole Load order to write: the plugins the profile has, each once.
    pub order: Vec<Slot>,
}

/// The result of [`keep_order`] and [`write_order`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeepOrderOutput {
    /// The profile.
    pub profile: String,
    /// How many plugins the Load order has.
    pub plugins: usize,
    /// What was written.
    pub applied: Applied,
}

fn failure(job: &'static str) -> impl Fn(Error) -> JobError {
    move |error| match error {
        Error::Refused(why) => JobError::new(ErrorKind::Refused, job, why),
        Error::Failed(why) => JobError::new(ErrorKind::Failed, job, why),
    }
}

/// Write the Load order of `request.profile` as it is: `plugins.txt` and `loadorder.txt` when their bytes differ,
/// then the plugin file times of the Staging tree, strictly increasing in Load order. The write is journaled, so
/// `raul instance undo` undoes it, and nothing is written when the lists and the times are already right.
///
/// # Errors
/// [`ErrorKind::Refused`] when the Instance, the profile, the Staging tree or the lists are missing or unreadable,
/// before anything was written; [`ErrorKind::Failed`] when a write failed and the profile was put back.
pub fn keep_order(
    request: &KeepOrderRequest,
    progress: &mut dyn Progress,
    cancel: &CancelToken,
) -> Result<Outcome<KeepOrderOutput>, JobError> {
    write(
        KEEP_ORDER,
        &request.instance,
        request.profile.as_deref(),
        &|found| Ok(found),
        progress,
        cancel,
    )
}

/// Write `request.order` as the Load order of the profile: the lists, then the plugin file times of the Staging tree,
/// journaled as [`keep_order`] does it. It is for an order that [`crate::loadorder::sort`] proposed and a person has
/// seen: the caller makes sure that nothing changed since.
///
/// # Errors
/// As [`keep_order`], and [`ErrorKind::Refused`] when the order does not hold exactly the plugins that the profile
/// has, with the same ones active: this moves plugins and does nothing else.
pub fn write_order(
    request: &WriteOrderRequest,
    progress: &mut dyn Progress,
    cancel: &CancelToken,
) -> Result<Outcome<KeepOrderOutput>, JobError> {
    write(
        WRITE_ORDER,
        &request.instance,
        request.profile.as_deref(),
        &|found| {
            in_order_of(found, &request.order).ok_or_else(|| {
                Error::Refused(
                    "the order does not hold the plugins that the profile has; nothing was written"
                        .to_owned(),
                )
            })
        },
        progress,
        cancel,
    )
}

/// The plugins of `found` in the order of `wanted`, with the names as `found` spells them. None when the two do not
/// hold the same plugins, each as active in the one as in the other.
fn in_order_of(mut found: Vec<Slot>, wanted: &[Slot]) -> Option<Vec<Slot>> {
    let mut ordered = Vec::with_capacity(found.len());
    for want in wanted {
        let at = found.iter().position(|slot| {
            slot.active == want.active && slot.name.eq_ignore_ascii_case(&want.name)
        })?;
        ordered.push(found.remove(at));
    }
    found.is_empty().then_some(ordered)
}

/// Writes the order that `order_of` makes of the one the profile has.
fn write(
    job: &'static str,
    instance: &Path,
    profile: Option<&str>,
    order_of: &dyn Fn(Vec<Slot>) -> Result<Vec<Slot>, Error>,
    progress: &mut dyn Progress,
    cancel: &CancelToken,
) -> Result<Outcome<KeepOrderOutput>, JobError> {
    let _scope = cancel.scope();
    if cancel.is_cancelled() {
        return Ok(Outcome::Cancelled);
    }
    progress.report(&Event::step("read-order", "sort.keep-order.reading-order"));
    let (read_only, profile, data, slots) = read(instance, profile, job)?;
    let order = order_of(slots).map_err(failure(job))?;
    if cancel.is_cancelled() {
        return Ok(Outcome::Cancelled);
    }
    progress.report(&Event::step("write-times", "sort.keep-order.writing-times"));
    if cancel.is_cancelled() {
        return Ok(Outcome::Cancelled);
    }
    // Opening it to write may bring an older Instance file up to date, so that comes after every refusal.
    let instance = crate::open(&read_only.root, true, job)?;
    let applied = nvmod_sort::write_order(
        &instance,
        &profile,
        Some(&data),
        &order,
        None,
        nvmod_journal::KIND_SORT,
    )
    .map_err(failure(job))?;
    Ok(Outcome::Done(KeepOrderOutput {
        profile,
        plugins: order.len(),
        applied,
    }))
}

/// The Load order of a profile, and whether the file times of its plugins follow it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Order {
    /// The profile.
    pub profile: String,
    /// The order.
    pub slots: Vec<Slot>,
    /// The file times of the plugins in the Staging tree do not follow the order.
    pub times_stale: bool,
}

/// The Load order of `request.profile` as it is. Reads only.
///
/// # Errors
/// [`ErrorKind::Refused`] as for [`keep_order`].
pub fn order(request: &KeepOrderRequest) -> Result<Order, JobError> {
    let (_, profile, data, slots) =
        read(&request.instance, request.profile.as_deref(), KEEP_ORDER)?;
    Ok(Order {
        times_stale: nvmod_sort::times_stale(&data, &slots),
        profile,
        slots,
    })
}

/// The Instance, the profile, the `Data` folder of its Staging tree and its Load order.
fn read(
    instance: &Path,
    profile: Option<&str>,
    job: &'static str,
) -> Result<(NvmodInstance, String, PathBuf, Vec<Slot>), JobError> {
    let instance = crate::open(instance, false, job)?;
    let profile = crate::profile(&instance, profile, job)?;
    let data = nvmod_sort::staging_data(&instance, &profile).map_err(failure(job))?;
    let slots = nvmod_sort::read_slots(&instance.profile_dir(&profile)).map_err(failure(job))?;
    Ok((instance, profile, data, slots))
}

/// What [`check`] needs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CheckRequest {
    /// The Instance folder.
    pub instance: PathBuf,
    /// The profile, `None` for the only one there is.
    pub profile: Option<String>,
    /// The masterlist file (the caller fetches and verifies it).
    pub masterlist: PathBuf,
    /// Count a violated group rule as a violation too.
    #[serde(default)]
    pub strict_groups: bool,
    /// Languages for the text of messages, most wanted first. Without one, English.
    #[serde(default)]
    pub languages: Vec<String>,
}

/// The result of [`check`].
#[derive(Debug, Clone)]
pub struct Checked {
    /// The profile.
    pub profile: String,
    /// What the masterlist says about the order as it is, with the requirement lines made to fit the target of the
    /// Instance (see [`crate::sort_requirements`]).
    pub output: CheckOutput,
    /// Which masterlist it was.
    pub masterlist: Identity,
}

/// Check the Load order of a profile against a masterlist without sorting it. Reads only.
///
/// # Errors
/// [`ErrorKind::Refused`] when the Instance, the profile, the Staging tree, the lists or the masterlist are missing or
/// unreadable.
pub fn check(
    request: &CheckRequest,
    progress: &mut dyn Progress,
    cancel: &CancelToken,
) -> Result<Outcome<Checked>, JobError> {
    let _scope = cancel.scope();
    if cancel.is_cancelled() {
        return Ok(Outcome::Cancelled);
    }
    let (instance, profile, data, slots) =
        read(&request.instance, request.profile.as_deref(), CHECK)?;
    progress.report(&Event::step(
        "read-masterlist",
        "loadorder.sort.reading-masterlist",
    ));
    let masterlist = nvmod_sort::load_masterlist(&request.masterlist).map_err(failure(CHECK))?;
    let load_order: Vec<PluginSlot> = slots
        .iter()
        .map(|slot| PluginSlot::new(slot.name.clone(), slot.active))
        .collect();
    progress.report(&Event::step("check", "loadorder.sort.checking"));
    let options = SortOptions::default()
        .with_strict_groups(request.strict_groups)
        .with_languages(request.languages.iter().cloned())
        .with_early_loaders(instance.game().early_loaders())
        .with_cancel(crate::job::loot_token(cancel));
    let mut output = match loot_api::api::check(&load_order, &masterlist, None, &data, &options) {
        Ok(output) => output,
        Err(SortError::Cancelled) => return Ok(Outcome::Cancelled),
        Err(error) => {
            return Err(JobError::new(ErrorKind::Refused, CHECK, error.to_string()));
        }
    };
    // As in the sort: only the nv-rs target reads the file, and one that is missing is no coverage.
    let target = instance.config.target;
    let caps = (target == nvmod_core::Target::NvRs)
        .then(|| nvmod_tools::Capabilities::load(&instance.nv_rs_capabilities()).ok())
        .flatten();
    crate::sort_requirements::adjust_check(
        &mut output,
        &nvmod_catalog::Catalog::builtin(),
        target,
        caps.as_ref(),
    );
    Ok(Outcome::Done(Checked {
        profile,
        output,
        masterlist: masterlist.identity(),
    }))
}

/// A plugin that an order moves, with its place before and after, from 1.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Moved {
    /// The plugin.
    pub plugin: String,
    /// Its place in the order there was.
    pub from: usize,
    /// Its place in the new order.
    pub to: usize,
}

/// The fewest plugins that must move to turn `current` into `proposed`, in the new order. A plugin that only shifts
/// because another one passed it is not among them, so a person sees what the sort decided and not its side effects.
/// Names are compared without regard to case; a plugin that is in one of the lists only is left out.
#[must_use]
pub fn moved(current: &[Slot], proposed: &[Slot]) -> Vec<Moved> {
    let was: BTreeMap<String, usize> = current
        .iter()
        .enumerate()
        .map(|(index, slot)| (slot.name.to_ascii_lowercase(), index))
        .collect();
    let places: Vec<(usize, usize)> = proposed
        .iter()
        .enumerate()
        .filter_map(|(to, slot)| Some((*was.get(&slot.name.to_ascii_lowercase())?, to)))
        .collect();
    let stays = longest_rising(&places.iter().map(|(from, _)| *from).collect::<Vec<_>>());
    places
        .iter()
        .zip(stays)
        .filter(|(_, stays)| !stays)
        .map(|((from, to), _)| Moved {
            plugin: proposed[*to].name.clone(),
            from: from + 1,
            to: to + 1,
        })
        .collect()
}

/// For each value, whether it is part of one longest rising run of `values`.
fn longest_rising(values: &[usize]) -> Vec<bool> {
    // `ends[n]` is the index of the smallest value that ends a rising run of n + 1 values.
    let mut ends: Vec<usize> = Vec::new();
    let mut before: Vec<Option<usize>> = Vec::with_capacity(values.len());
    for (index, value) in values.iter().enumerate() {
        let length = ends.partition_point(|&end| values[end] < *value);
        before.push(length.checked_sub(1).map(|at| ends[at]));
        if length == ends.len() {
            ends.push(index);
        } else {
            ends[length] = index;
        }
    }
    let mut part = vec![false; values.len()];
    let mut next = ends.last().copied();
    while let Some(index) = next {
        part[index] = true;
        next = before[index];
    }
    part
}

/// How many messages a masterlist holds: its general messages and those of each plugin.
///
/// # Errors
/// [`ErrorKind::Refused`] when it cannot be read or is no masterlist.
pub fn masterlist_messages(masterlist: &Path) -> Result<u64, JobError> {
    loot_api::on_files::count_messages(masterlist)
        .map_err(|error| JobError::new(ErrorKind::Refused, CHECK, error.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn order(names: &[&str]) -> Vec<Slot> {
        names
            .iter()
            .map(|name| Slot {
                name: (*name).to_owned(),
                active: true,
            })
            .collect()
    }

    fn moves(current: &[&str], proposed: &[&str]) -> Vec<(String, usize, usize)> {
        moved(&order(current), &order(proposed))
            .into_iter()
            .map(|m| (m.plugin, m.from, m.to))
            .collect()
    }

    #[test]
    fn a_plugin_that_only_shifts_is_not_a_move() {
        assert_eq!(
            moves(&["a", "b", "c", "d", "e"], &["a", "e", "b", "c", "d"]),
            [("e".to_owned(), 5, 2)]
        );
        assert_eq!(moves(&["a", "b", "c"], &["A", "B", "C"]), []);
        assert_eq!(moves(&[], &[]), []);
    }

    #[test]
    fn the_fewest_plugins_move_when_several_do() {
        assert_eq!(
            moves(&["a", "b", "c", "d", "e"], &["d", "a", "b", "e", "c"]),
            [("d".to_owned(), 4, 1), ("e".to_owned(), 5, 4)]
        );
    }

    #[test]
    fn a_plugin_that_is_in_one_order_only_is_no_move() {
        assert_eq!(moves(&["a", "x", "b"], &["a", "b", "new"]), []);
    }

    #[test]
    fn the_moves_turn_the_one_order_into_the_other_and_no_smaller_set_does() {
        // Every order of five: the plugins that are not named keep their order among themselves.
        fn permutations(names: &[&'static str]) -> Vec<Vec<&'static str>> {
            if names.is_empty() {
                return vec![Vec::new()];
            }
            (0..names.len())
                .flat_map(|at| {
                    let mut rest = names.to_vec();
                    let first = rest.remove(at);
                    permutations(&rest).into_iter().map(move |mut tail| {
                        tail.insert(0, first);
                        tail
                    })
                })
                .collect()
        }
        let all = ["a", "b", "c", "d", "e"];
        for wanted in permutations(&all) {
            let moved: Vec<String> = moves(&all, &wanted).into_iter().map(|m| m.0).collect();
            let kept: Vec<&str> = wanted
                .iter()
                .copied()
                .filter(|name| !moved.iter().any(|m| m == name))
                .collect();
            assert!(kept.is_sorted(), "{wanted:?}: {kept:?}");
            let longest = (0..1u32 << all.len())
                .filter_map(|mask| {
                    let run: Vec<&str> = wanted
                        .iter()
                        .enumerate()
                        .filter(|(i, _)| mask & (1 << i) != 0)
                        .map(|(_, name)| *name)
                        .collect();
                    run.is_sorted().then_some(run.len())
                })
                .max();
            assert_eq!(Some(kept.len()), longest, "{wanted:?}");
        }
    }

    #[test]
    fn the_same_plugins_are_the_same_in_any_order_and_not_with_another_one_active() {
        let a = order(&["A.esm", "B.esp"]);
        let turned = in_order_of(a.clone(), &order(&["b.esp", "a.esm"])).unwrap();
        assert_eq!(
            turned,
            order(&["B.esp", "A.esm"]),
            "the names stay as they were"
        );
        assert!(in_order_of(a.clone(), &order(&["A.esm"])).is_none());
        assert!(in_order_of(a.clone(), &order(&["A.esm", "A.esm"])).is_none());
        let mut other = order(&["A.esm", "B.esp"]);
        other[1].active = false;
        assert!(in_order_of(a.clone(), &other).is_none());
    }
}
