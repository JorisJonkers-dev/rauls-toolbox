// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: nvmod-rs/nvmod-backup
//! Which snapshots to keep: the newest few, and the newest of each recent day.

use crate::{Config, Error, backups_dir, clock, list};
use nvmod_instance::NvmodInstance;
use serde::Serialize;
use std::collections::BTreeSet;
use std::fs;

/// The ids to keep out of `snapshots` (`(id, created Unix seconds)`) at the time `now`: the `config.keep_newest`
/// newest, and the newest of each of the last `config.daily_days` UTC days (today counts as the first).
#[must_use]
pub fn select_keep(snapshots: &[(String, i64)], config: &Config, now: i64) -> BTreeSet<String> {
    let mut sorted: Vec<&(String, i64)> = snapshots.iter().collect();
    sorted.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| b.0.cmp(&a.0)));
    let mut keep = BTreeSet::new();
    let mut days = BTreeSet::new();
    let today = clock::day_of(now);
    for (i, (id, time)) in sorted.iter().enumerate() {
        if i < config.keep_newest {
            keep.insert(id.clone());
        }
        let day = clock::day_of(*time);
        if today - day < i64::from(config.daily_days) && days.insert(day) {
            keep.insert(id.clone());
        }
    }
    keep
}

/// What `prune` did (or would do).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PruneReport {
    /// True when nothing was removed.
    pub dry_run: bool,
    /// Ids kept, newest first.
    pub kept: Vec<String>,
    /// Ids removed (or that would be), newest first.
    pub removed: Vec<String>,
}

/// Remove the snapshots of `profile` that `config` does not keep. MO2's own backups, a snapshot whose time cannot
/// be told, a pinned snapshot and the two that an unfinished restore needs are never removed. A pinned one does not use up
/// one of the newest `keep_newest`, and neither does one whose manifest cannot be read, because it cannot be restored.
///
/// # Errors
/// `Refused` when the pins or the journal of the last restore cannot be read; `Failed` when a snapshot folder cannot be removed.
pub fn prune(
    instance: &NvmodInstance,
    profile: &str,
    config: &Config,
    now: i64,
    dry_run: bool,
) -> Result<PruneReport, Error> {
    // The list shows an unreadable pin file as no pins; here that would remove pinned snapshots.
    let mut pins = crate::pins::read_pins(instance, profile)?;
    pins.extend(crate::restore::needed(instance, profile)?);
    let listed: Vec<crate::Snapshot> = list(instance, profile)
        .into_iter()
        .filter(|s| s.source == "nvmod" && s.created_unix != 0)
        .collect();
    let of = |damaged_too: bool| -> Vec<(String, i64)> {
        listed
            .iter()
            .filter(|s| !pins.contains(&s.id) && (damaged_too || s.problem.is_none()))
            .map(|s| (s.id.clone(), s.created_unix))
            .collect()
    };
    let mut keep = select_keep(&of(false), config, now);
    // A damaged snapshot stays as long as a good one of its age would, so its files can still be looked at.
    keep.extend(select_keep(&of(true), config, now));
    let mut report = PruneReport {
        dry_run,
        kept: Vec::new(),
        removed: Vec::new(),
    };
    for snapshot in &listed {
        if pins.contains(&snapshot.id) || keep.contains(&snapshot.id) {
            report.kept.push(snapshot.id.clone());
        } else {
            if !dry_run {
                let dir = backups_dir(instance, profile).join(&snapshot.id);
                fs::remove_dir_all(&dir).map_err(|e| Error::Failed(crate::io(&dir, &e)))?;
            }
            report.removed.push(snapshot.id.clone());
        }
    }
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    use nvmod_testkit::{covers, ids};

    /// 40 snapshots twelve hours apart, the newest at 2026-11-14 12:00 UTC (the fake clock's "now"). With 12 hour
    /// spacing the snapshots are at 12:00 (even index) and 00:00 (odd index) of each day, so the newest of day
    /// `j` back is index `2j`.
    #[test]
    fn forty_snapshots_keep_the_newest_five_and_one_per_day_for_fourteen_days() {
        covers(&[ids::safety::backup::RETENTION]);
        let now = clock::parse_utc("20261114T120000Z").unwrap();
        let series: Vec<(String, i64)> = (0..40)
            .map(|k| {
                let t = now - k * 12 * 3600;
                (clock::format_utc(t), t)
            })
            .collect();
        let config = Config {
            interval_secs: 3600,
            keep_newest: 5,
            daily_days: 14,
        };
        let keep = select_keep(&series, &config, now);
        // Newest five: indexes 0..=4. One per day, today and 13 days back: the even indexes 0..=26.
        let mut expected: BTreeSet<usize> = (0..=4).collect();
        expected.extend((0..14).map(|j| 2 * j));
        let expected: BTreeSet<String> = expected.iter().map(|&k| series[k].0.clone()).collect();
        assert_eq!(keep, expected);
        assert_eq!(keep.len(), 16);
        // Nothing older than the 14th day back survives except through the newest-N rule (it does not here).
        assert!(!keep.contains(&series[39].0));
    }

    #[test]
    fn keep_newest_zero_and_no_days_keeps_nothing_and_a_short_series_keeps_all() {
        let now = 1_700_000_000;
        let series = vec![("a".to_owned(), now - 10), ("b".to_owned(), now - 20)];
        let none = Config {
            interval_secs: 0,
            keep_newest: 0,
            daily_days: 0,
        };
        assert!(select_keep(&series, &none, now).is_empty());
        assert_eq!(select_keep(&series, &Config::default(), now).len(), 2);
    }
}

#[cfg(test)]
mod scratch_tests {
    use super::*;
    use crate::scratch::scratch;
    use crate::{create, pin};

    fn config(keep_newest: usize, daily_days: u32) -> Config {
        Config {
            interval_secs: 0,
            keep_newest,
            daily_days,
        }
    }

    #[test]
    fn of_equal_times_the_later_id_counts_as_newer() {
        let series = vec![("a".to_owned(), 100), ("b".to_owned(), 100)];
        let keep = select_keep(&series, &config(1, 0), 100);
        assert_eq!(keep.into_iter().collect::<Vec<_>>(), ["b"]);
    }

    #[test]
    fn a_day_older_than_the_window_keeps_nothing_by_itself() {
        let now = 20 * 86_400;
        let series = vec![("old".to_owned(), 5 * 86_400), ("new".to_owned(), now)];
        let keep = select_keep(&series, &config(0, 14), now);
        assert_eq!(keep.into_iter().collect::<Vec<_>>(), ["new"]);
    }

    #[test]
    fn the_newest_of_each_day_is_the_one_kept() {
        let now = 10 * 86_400 + 80_000;
        let series = vec![
            ("early".to_owned(), 10 * 86_400 + 100),
            ("late".to_owned(), 10 * 86_400 + 70_000),
        ];
        let keep = select_keep(&series, &config(0, 2), now);
        assert_eq!(keep.into_iter().collect::<Vec<_>>(), ["late"]);
    }

    fn five(s: &crate::scratch::Scratch) -> Vec<String> {
        (0..5)
            .map(|k| {
                create(
                    &s.instance,
                    "Default",
                    1_700_000_000 + k * 86_400 * 30,
                    false,
                )
                .unwrap()
                .id
            })
            .collect()
    }

    #[test]
    fn a_dry_run_names_what_would_go_and_removes_nothing() {
        let s = scratch();
        let ids = five(&s);
        let now = 1_700_000_000 + 4 * 86_400 * 30;
        let report = prune(&s.instance, "Default", &config(2, 0), now, true).unwrap();
        assert!(report.dry_run);
        assert_eq!(report.kept, [ids[4].clone(), ids[3].clone()]);
        assert_eq!(
            report.removed,
            [ids[2].clone(), ids[1].clone(), ids[0].clone()]
        );
        assert_eq!(crate::list(&s.instance, "Default").len(), 5);
    }

    #[test]
    fn a_real_prune_removes_what_the_dry_run_named_and_never_a_pinned_snapshot() {
        let s = scratch();
        let ids = five(&s);
        pin(&s.instance, "Default", &ids[0]).unwrap();
        let now = 1_700_000_000 + 4 * 86_400 * 30;
        let report = prune(&s.instance, "Default", &config(2, 0), now, false).unwrap();
        assert!(!report.dry_run);
        assert!(report.kept.contains(&ids[0]));
        assert_eq!(report.removed, [ids[2].clone(), ids[1].clone()]);
        let left: Vec<String> = crate::list(&s.instance, "Default")
            .into_iter()
            .map(|x| x.id)
            .collect();
        assert_eq!(left, [ids[4].clone(), ids[3].clone(), ids[0].clone()]);
    }

    #[test]
    fn the_snapshots_of_a_restore_that_was_cut_off_are_kept() {
        let s = scratch();
        let ids = five(&s);
        let journal = crate::backups_dir(&s.instance, "Default").join("restore.journal.json");
        let state = |status: &str| {
            let text = serde_json::json!({
                "schema_version": 1, "status": status, "restoring": ids[0], "pre_restore": ids[1],
            });
            fs::write(&journal, text.to_string()).unwrap();
            let now = 1_700_000_000 + 4 * 86_400 * 30;
            prune(&s.instance, "Default", &config(1, 0), now, true)
        };
        let named = |found: Vec<String>| {
            let place = |id: &String| ids.iter().position(|other| other == id).unwrap();
            found.iter().map(place).collect::<Vec<_>>()
        };
        assert_eq!(named(state("in-progress").unwrap().kept), [4, 1, 0]);
        assert_eq!(named(state("failed").unwrap().removed), [3, 2]);
        assert_eq!(named(state("complete").unwrap().kept), [4]);
        fs::write(&journal, "{").unwrap();
        let refused = prune(&s.instance, "Default", &config(1, 0), 1_700_000_000, false);
        assert!(matches!(refused, Err(Error::Refused(_))));
        assert_eq!(crate::list(&s.instance, "Default").len(), 5);
    }

    #[test]
    fn a_pinned_snapshot_does_not_take_a_place_in_the_newest_few() {
        let s = scratch();
        let ids = five(&s);
        pin(&s.instance, "Default", &ids[4]).unwrap();
        let now = 1_700_000_000 + 4 * 86_400 * 30;
        let report = prune(&s.instance, "Default", &config(1, 0), now, true).unwrap();
        assert!(
            report.kept.contains(&ids[3]),
            "the newest unpinned is kept: {report:?}"
        );
    }

    #[test]
    fn a_damaged_snapshot_does_not_take_a_place_from_a_good_one() {
        let s = scratch();
        let ids = five(&s);
        for id in &ids[3..] {
            let dir = crate::backups_dir(&s.instance, "Default").join(id);
            fs::write(dir.join(crate::MANIFEST), "{ half").unwrap();
        }
        let now = 1_700_000_000 + 4 * 86_400 * 30;
        let report = prune(&s.instance, "Default", &config(2, 0), now, false).unwrap();
        assert_eq!(report.removed, [ids[0].clone()]);
        // The damaged ones stay as long as they would have: their files can still be looked at.
        assert_eq!(
            report.kept,
            [
                ids[4].clone(),
                ids[3].clone(),
                ids[2].clone(),
                ids[1].clone()
            ]
        );
    }

    #[test]
    fn mo2s_own_backups_and_snapshots_with_no_time_are_never_pruned() {
        let s = scratch();
        s.put("modlist.txt.2020_01_01_00_00_00", b"old");
        std::fs::create_dir_all(crate::backups_dir(&s.instance, "Default").join("odd")).unwrap();
        let report = prune(&s.instance, "Default", &config(0, 0), 1_700_000_000, false).unwrap();
        assert_eq!(report.removed, Vec::<String>::new());
        assert_eq!(report.kept, Vec::<String>::new());
        assert!(
            crate::backups_dir(&s.instance, "Default")
                .join("odd")
                .is_dir()
        );
    }
}
