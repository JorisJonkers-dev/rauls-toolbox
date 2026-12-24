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
    /// The start of a line whose end was not there yet.
    begun: Vec<u8>,
    /// The end of a line that was cut is still to come.
    skipping: bool,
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
            begun: Vec::new(),
            skipping: false,
            done: false,
        }
    }

    /// Skips what is left of a line that was cut. Whether its end was found.
    fn skip_rest(&mut self) -> io::Result<bool> {
        loop {
            let bytes = self.input.fill_buf()?;
            if bytes.is_empty() {
                return Ok(false);
            }
            let end = bytes.iter().position(|&b| b == b'\n');
            let length = end.map_or(bytes.len(), |at| at + 1);
            self.input.consume(length);
            if end.is_some() {
                return Ok(true);
            }
        }
    }

    /// The next line without its line break, `None` at the end. A line over [`MAX_LINE`] comes back cut, and the rest
    /// of it is skipped. When `more` may come, a line without its end waits for the rest.
    fn next_line(&mut self, more: bool) -> io::Result<Option<Vec<u8>>> {
        if self.skipping {
            if !self.skip_rest()? {
                return Ok(None);
            }
            self.skipping = false;
        }
        let limit = u64::try_from(MAX_LINE - self.begun.len()).unwrap_or(u64::MAX);
        self.input
            .by_ref()
            .take(limit)
            .read_until(b'\n', &mut self.begun)?;
        if self.begun.last() == Some(&b'\n') {
            self.begun.pop();
        } else if self.begun.len() == MAX_LINE {
            self.skipping = true;
        } else if more || self.begun.is_empty() {
            return Ok(None);
        }
        Ok(Some(std::mem::take(&mut self.begun)))
    }

    /// The next line. When `more` may be written to the file later, `None` means that nothing more is there yet, and
    /// this can be asked again.
    pub(crate) fn read(&mut self, more: bool) -> Option<io::Result<ReadItem>> {
        if self.done {
            return None;
        }
        let line = match self.next_line(more) {
            Ok(Some(line)) => line,
            Ok(None) => {
                self.done = !more;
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

    /// Whether nothing comes any more, whatever is written to the file.
    pub(crate) const fn is_done(&self) -> bool {
        self.done
    }
}

impl<R: BufRead> Iterator for LogReader<R> {
    type Item = io::Result<ReadItem>;

    fn next(&mut self) -> Option<Self::Item> {
        self.read(false)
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

        let kept = LogReader::new(&bytes[..])
            .next_line(false)
            .unwrap()
            .unwrap();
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

    #[test]
    fn a_line_that_is_too_long_is_skipped_also_when_it_comes_in_parts() {
        /// Bytes that come in parts, with an end between them.
        struct Parts(Vec<Vec<u8>>);
        impl Read for Parts {
            fn read(&mut self, into: &mut [u8]) -> io::Result<usize> {
                let Some(part) = self.0.first_mut() else {
                    return Ok(0);
                };
                let length = part.len().min(into.len());
                into[..length].copy_from_slice(&part[..length]);
                part.drain(..length);
                if length == 0 {
                    self.0.remove(0);
                }
                Ok(length)
            }
        }
        let mut last = b"xxx\n".to_vec();
        last.extend(record("after").to_json().as_bytes());
        last.push(b'\n');
        let parts = Parts(vec![vec![b'x'; MAX_LINE - 1], vec![b'x'; 10], last]);
        let mut reader = LogReader::new(BufReader::new(parts));
        let mut items = Vec::new();
        for _ in 0..6 {
            items.extend(reader.read(true).map(Result::unwrap));
        }
        assert!(
            matches!(
                items[..],
                [ReadItem::Malformed { number: 1, .. }, ReadItem::Line(_)]
            ),
            "{}",
            items.len()
        );
    }
}
