// SPDX-License-Identifier: GPL-3.0-only
//! Reads all logs of a run as one, in the order of time.

use std::collections::VecDeque;
use std::fs::File;
use std::io::{self, BufReader};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use nvdiag_contract::log::LogLine;

use crate::reader::{LogReader, ReadItem};
use crate::state::{ProgramLog, Run};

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
    name: String,
    /// The newest file that is known.
    newest: Option<PathBuf>,
    /// The program may still write.
    following: bool,
    files: VecDeque<PathBuf>,
    open: Option<(Arc<Path>, LogReader<BufReader<File>>)>,
    /// The next line. It is read before it is asked for, because its time decides whose turn it is.
    next: Option<RunItem>,
    /// The time of the newest record so far. The writer gives every log the same form of time in UTC, so the text
    /// compares like the time.
    time: String,
}

impl Stream {
    fn new(log: ProgramLog, following: bool) -> Self {
        let mut stream = Self {
            name: log.name,
            newest: log.files.last().cloned(),
            following,
            files: log.files.into(),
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
                // A file is finished when the next one is there.
                let more = self.following && self.files.is_empty();
                if let Some(item) = reader.read(more) {
                    return Some(RunItem {
                        file: file.clone(),
                        item,
                    });
                }
                if more && !reader.is_done() {
                    return None;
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
        Self::start(run, false)
    }

    /// Reads `run` from its start while programs may still write it. The end of the iterator then means that nothing
    /// more is there yet: ask again later. A line that is only half written waits for its rest.
    #[must_use]
    pub fn follow(run: Run) -> Self {
        Self::start(run, true)
    }

    fn start(run: Run, following: bool) -> Self {
        Self {
            streams: run
                .logs
                .into_iter()
                .map(|log| Stream::new(log, following))
                .collect(),
        }
    }

    /// Takes in the files and the programs that `run`, the same run listed again, has got since.
    pub fn update(&mut self, run: Run) {
        for log in run.logs {
            let Some(stream) = self.streams.iter_mut().find(|s| s.name == log.name) else {
                self.streams.push(Stream::new(log, true));
                continue;
            };
            // The same order as in a listing: by the name without its extension.
            let known = stream.newest.as_deref().and_then(Path::file_stem);
            let new: Vec<PathBuf> = log
                .files
                .into_iter()
                .filter(|file| file.file_stem() > known)
                .collect();
            if let Some(newest) = new.last() {
                stream.newest = Some(newest.clone());
            }
            stream.files.extend(new);
        }
    }
}

impl Iterator for RunReader {
    type Item = RunItem;

    fn next(&mut self) -> Option<RunItem> {
        for stream in &mut self.streams {
            if stream.following && stream.next.is_none() {
                stream.read();
            }
        }
        let stream = self
            .streams
            .iter_mut()
            .filter(|stream| stream.next.is_some())
            .min_by(|a, b| a.time.cmp(&b.time))?;
        let item = stream.next.take();
        // What is followed is read when it is asked for, so that nothing waits here unseen.
        if !stream.following {
            stream.read();
        }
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
    use std::io::Write as _;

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
        messages(&mut RunReader::new(runs(dir.path()).remove(0)))
    }

    fn messages(reader: &mut RunReader) -> Vec<String> {
        reader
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

    /// Appends to a file as the writer does.
    fn append(dir: &TempDir, name: &str, text: &str) {
        let path = dir.path().join(name);
        let mut file = fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
            .unwrap();
        file.write_all(text.as_bytes()).unwrap();
    }

    #[test]
    fn a_run_is_followed_through_half_lines_new_files_and_new_programs() {
        covers(&[ids::log::run::RUN_LOG_FOLLOWED]);
        let dir = TempDir::new("run-reader-follow");
        let line = |second| at(second).to_json() + "\n";
        append(&dir, "r.ndjson", &line(1));
        let list = || runs(dir.path()).remove(0);
        let mut reader = RunReader::follow(list());
        let mut new = || {
            reader.update(list());
            messages(&mut reader)
        };
        assert_eq!(new(), ["1"]);
        assert_eq!(new(), [""; 0]);

        let two = line(2);
        append(&dir, "r.ndjson", &two[..20]);
        assert_eq!(new(), [""; 0]);
        append(&dir, "r.ndjson", &two[20..]);
        append(&dir, "r.game-7.ndjson", &line(3));
        assert_eq!(new(), ["2", "3"]);

        // The end of one file and the start of the next can come at once.
        append(&dir, "r.ndjson", &line(4));
        append(&dir, "r.0001.ndjson", &line(5));
        append(&dir, "r.0002.ndjson", &line(6));
        append(&dir, "r.game-7.ndjson", &line(7));
        assert_eq!(new(), ["4", "5", "6", "7"]);
        // A file that is removed because the run is too long does not matter any more.
        fs::remove_file(dir.path().join("r.0001.ndjson")).unwrap();
        append(&dir, "r.0002.ndjson", &line(8));
        assert_eq!(new(), ["8"]);
    }
}
