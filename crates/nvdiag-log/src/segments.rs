// SPDX-License-Identifier: GPL-3.0-only
//! The files of one run: a new one when the last is full, and the oldest go when there are too many.

use std::collections::VecDeque;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::PathBuf;

use nvdiag_contract::log::{LogHeader, LogLine};

/// How large the files of a run get.
#[derive(Debug, Clone, Copy)]
pub struct Limits {
    /// The most bytes of one file, unless a single write is larger.
    pub segment: u64,
    /// The most bytes of the whole run, unless the first and the last file are larger together.
    pub run: u64,
}

impl Limits {
    /// The first file and at least the last 16 MiB.
    pub const NORMAL: Self = Self {
        segment: 8 * 1024 * 1024,
        run: 32 * 1024 * 1024,
    };
}

/// The open file of a run, and the ones before it.
pub struct Segments {
    first: PathBuf,
    file: File,
    written: u64,
    /// The last write failed and may have left half a line.
    torn: bool,
    header: LogHeader,
    /// The files between the first and the open one, the oldest first.
    older: VecDeque<(PathBuf, u64)>,
    /// The bytes of the first file and of `older`.
    before: u64,
    limits: Limits,
}

impl Segments {
    /// Goes on in `file`, which is new and lies at `first`, and writes the header into it.
    pub fn start(first: PathBuf, file: File, header: LogHeader, limits: Limits) -> Self {
        let mut segments = Self {
            first,
            file,
            written: 0,
            torn: false,
            header,
            older: VecDeque::new(),
            before: 0,
            limits,
        };
        let header = segments.header_line();
        // A failing disk never fails the program.
        let _ = segments.put(&header);
        segments
    }

    fn header_line(&self) -> String {
        LogLine::Header(self.header.clone()).to_json() + "\n"
    }

    fn put(&mut self, text: &str) -> io::Result<()> {
        if self.torn {
            // Half a line costs one record and not the next one too.
            self.file.write_all(b"\n")?;
            self.torn = false;
        }
        let result = self.file.write_all(text.as_bytes());
        self.torn = result.is_err();
        self.written += text.len() as u64;
        result
    }

    fn path(&self, segment: u32) -> PathBuf {
        match segment {
            0 => self.first.clone(),
            n => self.first.with_extension(format!("{n:04}.ndjson")),
        }
    }

    /// Writes whole lines, all into the same file.
    pub fn write(&mut self, text: &str) -> io::Result<()> {
        if self.written + text.len() as u64 > self.limits.segment {
            // Without a new file the old one grows, which is better than losing the lines.
            let _ = self.roll();
        }
        self.put(text)
    }

    fn roll(&mut self) -> io::Result<()> {
        let segment = self.header.segment.saturating_add(1);
        let file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(self.path(segment))?;
        if self.header.segment > 0 {
            self.older
                .push_back((self.path(self.header.segment), self.written));
        }
        self.before += self.written;
        self.file = file;
        self.written = 0;
        self.torn = false;
        self.header.segment = segment;
        let header = self.header_line();
        let started = self.put(&header);
        // Also on a disk that is full, where it matters most.
        while self.before + self.limits.segment > self.limits.run
            && let Some((path, bytes)) = self.older.pop_front()
        {
            let _ = fs::remove_file(path);
            self.before -= bytes;
        }
        started
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::runs;
    use nvdata_testkit::TempDir;
    use nvdiag_testkit::{covers, ids};

    fn segments(dir: &TempDir, limits: Limits) -> Segments {
        let path = dir.path().join("run.ndjson");
        let header = LogHeader {
            log_schema: 2,
            run_id: "run".to_owned(),
            program: "p".to_owned(),
            version: "1".to_owned(),
            ts: "t".to_owned(),
            os: "o".to_owned(),
            arch: "a".to_owned(),
            gpu: None,
            segment: 0,
        };
        Segments::start(path.clone(), File::create(path).unwrap(), header, limits)
    }

    #[test]
    fn a_full_file_is_followed_by_the_next_and_the_first_stays() {
        covers(&[ids::log::run::RUN_LOG_SEGMENTS]);
        let dir = TempDir::new("segments");
        let limits = Limits {
            segment: 400,
            run: 1_300,
        };
        let mut out = segments(&dir, limits);
        for n in 0..12 {
            out.write(&format!("{n:0>199}\n")).unwrap();
        }
        let runs = runs(dir.path());
        assert_eq!(runs.len(), 1);
        let names: Vec<_> = runs[0].logs[0]
            .files
            .iter()
            .map(|path| path.file_name().unwrap().to_string_lossy().into_owned())
            .collect();
        assert_eq!(names.first().map(String::as_str), Some("run.ndjson"));
        assert_eq!(names.last().map(String::as_str), Some("run.0011.ndjson"));
        let mut total = 0;
        for (path, name) in runs[0].logs[0].files.iter().zip(&names) {
            let text = fs::read_to_string(path).unwrap();
            let Ok(LogLine::Header(header)) = LogLine::parse(text.lines().next().unwrap()) else {
                panic!("{name} starts without a header");
            };
            let number = name
                .trim_end_matches("ndjson")
                .trim_matches(|c| c != '.' && !char::is_numeric(c));
            assert_eq!(
                number.trim_matches('.').parse().unwrap_or(0),
                header.segment
            );
            assert!(text.len() as u64 <= limits.segment);
            total += text.len() as u64;
        }
        assert!(total <= limits.run && names.len() > 2, "{names:?}");
    }

    #[test]
    fn a_line_that_was_written_by_half_does_not_spoil_the_next() {
        let dir = TempDir::new("segments-torn");
        let mut out = segments(&dir, Limits::NORMAL);
        out.file.write_all(b"half a li").unwrap();
        out.torn = true;
        out.write("whole\n").unwrap();
        out.write("and on\n").unwrap();
        let text = fs::read_to_string(dir.path().join("run.ndjson")).unwrap();
        assert!(text.ends_with("\nhalf a li\nwhole\nand on\n"), "{text}");
    }

    #[test]
    fn a_text_larger_than_a_file_stays_in_one_piece() {
        let dir = TempDir::new("segments-large");
        let mut out = segments(
            &dir,
            Limits {
                segment: 10,
                run: 20,
            },
        );
        out.write("one line that is longer than ten bytes\nand its second line\n")
            .unwrap();
        let last = fs::read_to_string(dir.path().join("run.0001.ndjson")).unwrap();
        assert_eq!(last.lines().count(), 3);
    }
}
