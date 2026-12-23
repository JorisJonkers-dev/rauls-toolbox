// SPDX-License-Identifier: GPL-3.0-only
//! Reads all logs of a run as one, in the order of time.

use std::collections::VecDeque;
use std::fs::File;
use std::io::{self, BufReader};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use nvdiag_contract::log::LogLine;

use crate::reader::{LogReader, ReadItem};
use crate::state::Run;

/// A line of a run, and the file it is from.
#[derive(Debug)]
pub struct RunItem {
    /// The file.
    pub file: Arc<Path>,
    /// What was read, or why the file could not be read further.
    pub item: io::Result<ReadItem>,
}

/// The log of one program, from its first file to its last.
struct Stream {
    files: VecDeque<PathBuf>,
    open: Option<(Arc<Path>, LogReader<BufReader<File>>)>,
    /// The next line. It is read before it is asked for, because its time decides whose turn it is.
    next: Option<RunItem>,
    /// The time of the newest record so far. The writer gives every log the same form of time in UTC, so the text
    /// compares like the time.
    time: String,
}

impl Stream {
    fn new(files: Vec<PathBuf>) -> Self {
        let mut stream = Self {
            files: files.into(),
            open: None,
            next: None,
            time: String::new(),
        };
        stream.read();
        stream
    }

    fn read(&mut self) {
        self.next = self.line();
        // Records that were kept back are older than those before them. They stay in their place.
        if let Some(RunItem {
            item: Ok(ReadItem::Line(LogLine::Record(record))),
            ..
        }) = &self.next
            && record.ts > self.time
        {
            self.time.clone_from(&record.ts);
        }
    }

    fn line(&mut self) -> Option<RunItem> {
        loop {
            if let Some((file, reader)) = &mut self.open {
                if let Some(item) = reader.next() {
                    return Some(RunItem {
                        file: file.clone(),
                        item,
                    });
                }
                self.open = None;
            }
            let file: Arc<Path> = self.files.pop_front()?.into();
            match LogReader::open(&file) {
                Ok(reader) => self.open = Some((file, reader)),
                Err(error) => {
                    return Some(RunItem {
                        file,
                        item: Err(error),
                    });
                }
            }
        }
    }
}

/// The lines of all logs of a run. The lines of one program keep their order; those of several are joined by time.
/// Of each program one line is in memory. A file that cannot be read is reported, and reading goes on with the next.
pub struct RunReader {
    streams: Vec<Stream>,
}

impl RunReader {
    /// Reads `run` from its start.
    #[must_use]
    pub fn new(run: Run) -> Self {
        Self {
            streams: run
                .logs
                .into_iter()
                .map(|log| Stream::new(log.files))
                .collect(),
        }
    }
}

impl Iterator for RunReader {
    type Item = RunItem;

    fn next(&mut self) -> Option<RunItem> {
        let stream = self
            .streams
            .iter_mut()
            .filter(|stream| stream.next.is_some())
            .min_by(|a, b| a.time.cmp(&b.time))?;
        let item = stream.next.take();
        stream.read();
        item
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::runs;
    use nvdata_testkit::TempDir;
    use nvdiag_contract::log::{LateMark, Level, LogRecord};
    use nvdiag_testkit::{covers, ids};
    use std::fs;

    fn write(dir: &TempDir, name: &str, lines: &[LogLine]) {
        let text: Vec<String> = lines.iter().map(LogLine::to_json).collect();
        fs::write(dir.path().join(name), text.join("\n")).unwrap();
    }

    fn at(second: u32) -> LogLine {
        let ts = format!("2026-01-01T00:00:{second:02}.000Z");
        let record = LogRecord::new(&ts, Level::Info, "a", &second.to_string());
        LogLine::Record(Box::new(record))
    }

    fn read(dir: &TempDir) -> Vec<String> {
        RunReader::new(runs(dir.path()).remove(0))
            .map(|line| match line.item {
                Ok(ReadItem::Line(LogLine::Record(record))) => record.msg,
                Ok(ReadItem::Line(LogLine::Late(_))) => "late".to_owned(),
                Ok(_) => "other".to_owned(),
                Err(_) => "error".to_owned(),
            })
            .collect()
    }

    #[test]
    fn the_logs_of_several_programs_are_joined_by_time() {
        covers(&[ids::log::run::RUN_LOG_PROGRAMS]);
        let dir = TempDir::new("run-reader");
        write(&dir, "r.ndjson", &[at(1), at(4)]);
        write(&dir, "r.0001.ndjson", &[at(7)]);
        write(&dir, "r.game-7.ndjson", &[at(2), at(3), at(5), at(8)]);
        assert_eq!(read(&dir), ["1", "2", "3", "4", "5", "7", "8"]);
    }

    #[test]
    fn records_that_were_kept_back_stay_before_their_error() {
        let dir = TempDir::new("run-reader-late");
        let late = LogLine::Late(LateMark { records: 2 });
        write(&dir, "r.ndjson", &[at(1), at(6), late, at(3), at(5), at(7)]);
        write(&dir, "r.game-7.ndjson", &[at(2), at(4), at(8)]);
        assert_eq!(read(&dir), ["1", "2", "4", "6", "late", "3", "5", "7", "8"]);
    }

    #[test]
    fn a_file_that_cannot_be_read_does_not_end_the_reading() {
        let dir = TempDir::new("run-reader-error");
        write(&dir, "r.ndjson", &[at(1)]);
        fs::create_dir(dir.path().join("r.0001.ndjson")).unwrap();
        write(&dir, "r.0002.ndjson", &[at(2)]);
        assert_eq!(read(&dir), ["1", "error", "2"]);
    }
}
