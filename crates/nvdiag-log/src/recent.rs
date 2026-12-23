// SPDX-License-Identifier: GPL-3.0-only
//! The last seconds of detail, kept in memory and in a side file until it is clear whether they are needed.
//!
//! A side file `<run>.recent` holds them for a program that ends without running any code of its own. The file
//! `<run>.live` is locked while the program runs, so the next program can tell a run that crashed from one that is
//! still going. Both go when the run ends well.

use std::collections::{BTreeMap, VecDeque};
use std::fs::{self, File, OpenOptions, TryLockError};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use nvdiag_contract::log::{LateMark, LogLine, LogRecord};

use crate::reader::{LogReader, ReadItem};
use crate::state::runs;

/// How long a record is kept.
pub const KEEP_FOR: Duration = Duration::from_secs(30);
/// The most bytes of records that are kept.
pub const KEEP_BYTES: usize = 2 * 1024 * 1024;
/// How often the side file is written.
pub const SYNC_EVERY: Duration = Duration::from_secs(2);

/// Lines that are not in the log, the oldest first.
#[derive(Default)]
pub struct Recent {
    lines: VecDeque<(Instant, String)>,
    bytes: usize,
    changed: bool,
}

impl Recent {
    /// Keeps a line, and drops what is too old or too much.
    pub fn push(&mut self, now: Instant, line: String) {
        self.bytes += line.len();
        self.lines.push_back((now, line));
        self.changed = true;
        self.prune(now);
    }

    fn prune(&mut self, now: Instant) {
        while self.lines.front().is_some_and(|(at, _)| {
            self.bytes > KEEP_BYTES || now.saturating_duration_since(*at) > KEEP_FOR
        }) {
            if let Some((_, line)) = self.lines.pop_front() {
                self.bytes -= line.len();
                self.changed = true;
            }
        }
    }

    /// The lines as one block for the log, with its mark, and empties the memory. Empty when there are none.
    pub fn take_block(&mut self, now: Instant) -> String {
        self.prune(now);
        let block = block(self.lines.iter().map(|(_, line)| line.as_str()));
        self.changed |= !self.lines.is_empty();
        self.lines.clear();
        self.bytes = 0;
        block
    }

    /// The lines for the side file, when they changed since the last call.
    pub fn changed(&mut self, now: Instant) -> Option<String> {
        self.prune(now);
        std::mem::take(&mut self.changed).then(|| {
            let mut text = String::with_capacity(self.bytes + self.lines.len());
            for (_, line) in &self.lines {
                text.push_str(line);
                text.push('\n');
            }
            text
        })
    }
}

fn block<'a>(lines: impl ExactSizeIterator<Item = &'a str>) -> String {
    let Some(records) = u32::try_from(lines.len()).ok().filter(|n| *n > 0) else {
        return String::new();
    };
    let mut out = LogLine::Late(LateMark { records }).to_json();
    out.push('\n');
    for line in lines {
        out.push_str(line);
        out.push('\n');
    }
    out
}

/// The two files beside the log of a run that is going on.
pub struct SideFile {
    recent: PathBuf,
    live: PathBuf,
    lock: Option<File>,
}

impl SideFile {
    /// The side files of the log `log`. From now on other programs can see that this run goes on.
    pub fn of(log: &Path) -> Self {
        let mut side = Self {
            recent: log.with_extension("recent"),
            live: log.with_extension("live"),
            lock: None,
        };
        // A failing disk never fails the program. The next write tries again.
        let _ = side.lock();
        side
    }

    fn lock(&mut self) -> io::Result<()> {
        if self.lock.is_none() {
            // Nobody may see the file before it is locked, or they would take this run for a crashed one.
            let next = self.live.with_extension("live-new");
            let file = File::create(&next)?;
            file.try_lock().map_err(io::Error::from)?;
            fs::rename(&next, &self.live)?;
            self.lock = Some(file);
        }
        Ok(())
    }

    /// Writes `text` in place of what the file held.
    pub fn write(&mut self, text: &str) -> io::Result<()> {
        self.lock()?;
        // A crash in the middle of writing leaves the version before.
        let next = self.recent.with_extension("recent-new");
        fs::write(&next, text)?;
        fs::rename(&next, &self.recent)
    }
}

impl Drop for SideFile {
    fn drop(&mut self) {
        if let Some(lock) = self.lock.take() {
            // The lock goes last, so that nobody takes this run for a crashed one.
            let _ = fs::remove_file(&self.recent);
            drop(lock);
            let _ = fs::remove_file(&self.live);
        }
    }
}

/// Puts what crashed runs left in side files into their logs.
pub fn recover(logs: &Path) {
    let Ok(entries) = fs::read_dir(logs) else {
        return;
    };
    for live in entries.filter_map(Result::ok).map(|e| e.path()) {
        match live.extension().and_then(|x| x.to_str()) {
            Some("live") => {}
            Some("recent" | "recent-new") => {
                // A run makes its live file first, so without one it has ended and could not clean up.
                if !live.with_extension("live").exists() {
                    let _ = fs::remove_file(&live);
                }
                continue;
            }
            _ => continue,
        }
        let Ok(lock) = File::open(&live) else {
            continue;
        };
        match lock.try_lock() {
            Ok(()) => {}
            // The run is still going, or another program is doing this very work.
            Err(TryLockError::WouldBlock | TryLockError::Error(_)) => continue,
        }
        let recent = live.with_extension("recent");
        let log = runs(logs).into_iter().flat_map(|run| run.logs).find(|log| {
            live.file_stem()
                .is_some_and(|stem| stem == log.name.as_str())
        });
        // Without a log there is nothing to add to.
        if log.is_none_or(|log| join(&log.files, &recent).is_ok()) {
            let _ = fs::remove_file(&recent);
            let _ = fs::remove_file(live.with_extension("recent-new"));
            drop(lock);
            let _ = fs::remove_file(&live);
        }
    }
}

/// Gives every numbered record of a file to `each`.
fn records(path: &Path, mut each: impl FnMut(u64, Box<LogRecord>)) -> io::Result<()> {
    for item in LogReader::open(path)? {
        if let ReadItem::Line(LogLine::Record(record)) = item?
            && let Some(seq) = record.seq
        {
            each(seq, record);
        }
    }
    Ok(())
}

/// Adds the records of `recent` that no file of the log has to the end of the last one.
fn join(files: &[PathBuf], recent: &Path) -> io::Result<()> {
    // A crash may have come before the newer version got the name of the older one.
    let mut kept = BTreeMap::new();
    for path in [recent, &recent.with_extension("recent-new")] {
        match records(path, |seq, record| {
            kept.insert(seq, LogLine::Record(record).to_json());
        }) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            read => read?,
        }
    }
    for file in files {
        records(file, |seq, _| {
            kept.remove(&seq);
        })?;
    }
    let block = block(kept.values().map(String::as_str));
    let (false, Some(last)) = (block.is_empty(), files.last()) else {
        return Ok(());
    };
    let mut file = OpenOptions::new().read(true).append(true).open(last)?;
    let mut end = *b"\n";
    if file.seek(SeekFrom::End(0))? > 0 {
        file.seek(SeekFrom::End(-1))?;
        file.read_exact(&mut end)?;
    }
    // The crash may have cut the last line off.
    let start = if end == *b"\n" { "" } else { "\n" };
    file.write_all(format!("{start}{block}").as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;
    use nvdata_testkit::TempDir;
    use nvdiag_contract::log::Level;
    use nvdiag_testkit::{covers, ids};

    fn line(seq: u64) -> String {
        let mut record = LogRecord::new("t", Level::Debug, "a", "m");
        record.seq = Some(seq);
        LogLine::Record(Box::new(record)).to_json()
    }

    /// The numbers of the records in a log, with a late mark as None.
    fn numbers(log: &Path) -> Vec<Option<u64>> {
        LogReader::open(log)
            .unwrap()
            .filter_map(|item| match item.unwrap() {
                ReadItem::Line(LogLine::Record(record)) => Some(record.seq),
                ReadItem::Line(LogLine::Late(_)) => Some(None),
                _ => None,
            })
            .collect()
    }

    fn names(dir: &Path) -> Vec<String> {
        let mut names: Vec<String> = fs::read_dir(dir)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        names
    }

    #[test]
    fn what_is_old_or_too_much_is_dropped() {
        let start = Instant::now();
        let mut recent = Recent::default();
        recent.push(start, "old".to_owned());
        recent.push(start + KEEP_FOR + Duration::from_secs(1), "new".to_owned());
        assert_eq!(recent.changed(start + KEEP_FOR).as_deref(), Some("new\n"));
        assert_eq!(recent.changed(start), None);
        let half = "x".repeat(KEEP_BYTES / 2);
        recent.push(start + KEEP_FOR, half.clone());
        recent.push(start + KEEP_FOR, half);
        assert!(recent.bytes <= KEEP_BYTES && recent.lines.len() == 2);
    }

    #[test]
    fn a_block_starts_with_its_size_and_empties_the_memory() {
        let start = Instant::now();
        let mut recent = Recent::default();
        assert_eq!(recent.take_block(start), "");
        assert_eq!(recent.changed(start), None);
        recent.push(start, "a".to_owned());
        recent.push(start, "b".to_owned());
        assert_eq!(
            recent.take_block(start),
            "{\"kind\":\"late\",\"records\":2}\na\nb\n"
        );
        // The side file has to be emptied too.
        assert_eq!(recent.changed(start + KEEP_FOR).as_deref(), Some(""));
        assert_eq!(recent.take_block(start), "");
    }

    #[test]
    fn the_records_of_a_crashed_run_are_added_to_its_log_once() {
        covers(&[ids::log::run::RUN_LOG_CRASH]);
        let dir = TempDir::new("recent-crash");
        let log = dir.path().join("run.ndjson");
        fs::write(&log, format!("{}\n{}", line(3), &line(4)[..9])).unwrap();
        fs::write(
            log.with_extension("recent"),
            format!("{}\n{}\n", line(1), line(3)),
        )
        .unwrap();
        fs::write(
            log.with_extension("recent-new"),
            format!("{}\n{}", line(2), &line(5)[..9]),
        )
        .unwrap();
        fs::write(log.with_extension("live"), "").unwrap();
        recover(dir.path());
        assert_eq!(numbers(&log), [Some(3), None, Some(1), Some(2)]);
        assert_eq!(names(dir.path()), ["run.ndjson"]);
        recover(dir.path());
        assert_eq!(numbers(&log).len(), 4);
    }

    #[test]
    fn records_are_added_to_the_last_file_of_a_run() {
        let dir = TempDir::new("recent-segments");
        let first = dir.path().join("run.ndjson");
        let last = dir.path().join("run.0001.ndjson");
        fs::write(&first, line(1) + "\n").unwrap();
        fs::write(&last, line(3) + "\n").unwrap();
        fs::write(
            first.with_extension("recent"),
            format!("{}\n{}\n", line(1), line(2)),
        )
        .unwrap();
        fs::write(first.with_extension("live"), "").unwrap();
        recover(dir.path());
        assert_eq!(numbers(&first), [Some(1)]);
        assert_eq!(numbers(&last), [Some(3), None, Some(2)]);
    }

    #[test]
    fn a_run_that_is_still_going_is_left_alone_and_cleans_up_itself() {
        let dir = TempDir::new("recent-live");
        let log = dir.path().join("run.ndjson");
        fs::write(&log, "").unwrap();
        let mut side = SideFile::of(&log);
        side.write(&(line(1) + "\n")).unwrap();
        side.write(&(line(2) + "\n")).unwrap();
        recover(dir.path());
        assert_eq!(names(dir.path()), ["run.live", "run.ndjson", "run.recent"]);
        assert_eq!(fs::read_to_string(&log).unwrap(), "");
        drop(side);
        assert_eq!(names(dir.path()), ["run.ndjson"]);
    }

    #[test]
    fn a_quiet_time_makes_records_old_too() {
        let start = Instant::now();
        let late = start + KEEP_FOR + Duration::from_secs(1);
        let mut recent = Recent::default();
        recent.push(start, "old".to_owned());
        assert_eq!(recent.changed(late).as_deref(), Some(""));
        assert_eq!(recent.take_block(late), "");
    }

    #[test]
    fn what_a_finished_run_could_not_remove_goes_at_the_next_start() {
        let dir = TempDir::new("recent-left");
        let log = dir.path().join("run.ndjson");
        fs::write(&log, "").unwrap();
        fs::write(log.with_extension("recent"), line(1)).unwrap();
        fs::write(log.with_extension("recent-new"), line(1)).unwrap();
        recover(dir.path());
        assert_eq!(names(dir.path()), ["run.ndjson"]);
        assert_eq!(fs::read_to_string(&log).unwrap(), "");
    }

    #[test]
    fn a_short_run_leaves_no_file_beside_its_log() {
        let dir = TempDir::new("recent-short");
        drop(SideFile::of(&dir.path().join("run.ndjson")));
        assert_eq!(names(dir.path()), Vec::<String>::new());
    }
}
