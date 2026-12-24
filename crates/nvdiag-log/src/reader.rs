// SPDX-License-Identifier: GPL-3.0-only
//! Reads the file of a run back, one line at a time.

use std::fs::File;
use std::io::{self, BufRead, BufReader, Read};
use std::path::Path;

use nvdiag_contract::log::{LineError, LogLine};

/// The most bytes of one line that are kept. The writer cuts a tool's output well below this, so a longer line is
/// not one of ours.
pub const MAX_LINE: usize = 4 * 1024 * 1024;

/// What one line of a file was.
#[derive(Debug, Clone, PartialEq)]
pub enum ReadItem {
    /// A line of a run log.
    Line(LogLine),
    /// Something else, such as the line that a crash cut off. Reading goes on after it.
    Malformed {
        /// The number of the line in the file, from 1.
        number: u64,
        /// What is wrong with it.
        reason: LineError,
    },
}

/// The lines of a run log, in the order of the file. Only one line is in memory at a time. After an error of the disk
/// the iterator ends.
pub struct LogReader<R> {
    input: R,
    number: u64,
    done: bool,
}

impl LogReader<BufReader<File>> {
    /// Opens the file of a run.
    ///
    /// # Errors
    ///
    /// Returns the error of the file system when the file cannot be opened.
    pub fn open(path: &Path) -> io::Result<Self> {
        File::open(path).map(|file| Self::new(BufReader::new(file)))
    }
}

impl<R: BufRead> LogReader<R> {
    /// Reads from `input`.
    pub fn new(input: R) -> Self {
        Self {
            input,
            number: 0,
            done: false,
        }
    }

    /// The next line without its line break, `None` at the end. A line over [`MAX_LINE`] comes back cut, and the rest
    /// of it is skipped.
    fn next_line(&mut self) -> io::Result<Option<Vec<u8>>> {
        let mut line = Vec::new();
        let limit = u64::try_from(MAX_LINE).unwrap_or(u64::MAX);
        if self
            .input
            .by_ref()
            .take(limit)
            .read_until(b'\n', &mut line)?
            == 0
        {
            return Ok(None);
        }
        if line.last() == Some(&b'\n') {
            line.pop();
        } else if line.len() == MAX_LINE {
            self.input.skip_until(b'\n')?;
        }
        Ok(Some(line))
    }
}

impl<R: BufRead> Iterator for LogReader<R> {
    type Item = io::Result<ReadItem>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.done {
            return None;
        }
        let line = match self.next_line() {
            Ok(Some(line)) => line,
            Ok(None) => {
                self.done = true;
                return None;
            }
            Err(error) => {
                self.done = true;
                return Some(Err(error));
            }
        };
        self.number += 1;
        let read = match std::str::from_utf8(&line) {
            Ok(text) => LogLine::parse(text),
            Err(error) => Err(LineError::NotAnObject(error.to_string())),
        };
        Some(Ok(match read {
            Ok(line) => ReadItem::Line(line),
            Err(reason) => ReadItem::Malformed {
                number: self.number,
                reason,
            },
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nvdiag_contract::log::{Level, LogRecord};
    use nvdiag_testkit::{covers, ids};

    fn record(msg: &str) -> LogLine {
        LogLine::Record(Box::new(LogRecord::new("t", Level::Info, "a", msg)))
    }

    fn read(bytes: &[u8]) -> Vec<ReadItem> {
        LogReader::new(bytes).map(Result::unwrap).collect()
    }

    #[test]
    fn a_line_that_was_cut_off_is_reported_and_the_rest_is_read() {
        covers(&[ids::log::run::RUN_LOG_READ_BACK]);
        let (one, two) = (record("one").to_json(), record("two").to_json());
        let mut bytes = format!("{one}\n{}\n", &one[..one.len() / 2]).into_bytes();
        bytes.extend(b"\xff\xfe\n");
        bytes.extend(format!("{two}\n{}", &two[..4]).as_bytes());
        let items = read(&bytes);
        assert_eq!(items.len(), 5);
        assert_eq!(items[0], ReadItem::Line(record("one")));
        assert_eq!(items[3], ReadItem::Line(record("two")));
        for (at, wanted) in [(1, 2), (2, 3), (4, 5)] {
            assert!(
                matches!(items[at], ReadItem::Malformed { number, .. } if number == wanted),
                "{:?}",
                items[at]
            );
        }
    }

    #[test]
    fn a_line_without_end_does_not_fill_the_memory() {
        let mut bytes = vec![b'x'; MAX_LINE * 2 + 5];
        bytes.push(b'\n');
        bytes.extend(record("after").to_json().bytes());
        let items = read(&bytes);
        assert_eq!(items.len(), 2);
        assert!(matches!(items[0], ReadItem::Malformed { number: 1, .. }));
        assert_eq!(items[1], ReadItem::Line(record("after")));

        let kept = LogReader::new(&bytes[..]).next_line().unwrap().unwrap();
        assert_eq!(kept.len(), MAX_LINE);
    }

    #[test]
    fn an_empty_file_has_no_lines() {
        assert_eq!(read(b""), []);
    }

    #[test]
    fn an_error_of_the_disk_ends_the_reading() {
        struct Broken;
        impl Read for Broken {
            fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
                Err(io::Error::other("broken"))
            }
        }
        let mut reader = LogReader::new(BufReader::new(Broken));
        assert!(reader.next().unwrap().is_err());
        assert!(reader.next().is_none());
    }
}
