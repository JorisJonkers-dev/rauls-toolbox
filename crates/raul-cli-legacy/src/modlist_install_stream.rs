// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-cli-legacy
//! The progress lines of `raul modlist install --json --progress`: one line when a Mod begins and one when it ends, each with
//! the counts so far, so a window can draw a bar that moves with each Mod. A line is one JSON object tagged
//! `"stream": "modlist-install"`; the run's own document follows them. A dry run, and a run without both flags,
//! print none.

use serde_json::json;
use std::io::Write;

/// The `stream` tag of the lines.
pub(crate) const STREAM: &str = "modlist-install";

/// How one Mod ended, as the counts take it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum End {
    Installed,
    /// It waits for the person's choices, or was not run.
    Skipped,
    Failed,
}

/// Writes the progress lines of one run.
pub(crate) struct Stream<'w> {
    out: Option<&'w mut dyn Write>,
    seq: u64,
    total: usize,
    index: usize,
    installed: usize,
    skipped: usize,
    failed: usize,
}

impl<'w> Stream<'w> {
    /// A stream of `total` Mods to `out`; `None` prints nothing.
    pub(crate) fn new(out: Option<&'w mut dyn Write>, total: usize) -> Self {
        Self {
            out,
            seq: 0,
            total,
            index: 0,
            installed: 0,
            skipped: 0,
            failed: 0,
        }
    }

    /// The Mod `name` begins.
    pub(crate) fn begin(&mut self, name: &str) {
        self.index += 1;
        self.line("mod", name, None);
    }

    /// The Mod `name` ended as `end`.
    pub(crate) fn end(&mut self, name: &str, end: End) {
        match end {
            End::Installed => self.installed += 1,
            End::Skipped => self.skipped += 1,
            End::Failed => self.failed += 1,
        }
        let result = match end {
            End::Installed => "installed",
            End::Skipped => "skipped",
            End::Failed => "failed",
        };
        self.line("done", name, Some(result));
    }

    fn line(&mut self, event: &str, name: &str, result: Option<&str>) {
        let Some(out) = self.out.as_deref_mut() else {
            return;
        };
        self.seq += 1;
        let mut v = json!({
            "stream": STREAM, "seq": self.seq, "event": event, "name": name,
            "index": self.index, "of": self.total,
            "installed": self.installed, "skipped": self.skipped, "failed": self.failed,
        });
        if let Some(r) = result {
            v["result"] = json!(r);
        }
        // A line that cannot be written costs the window its bar, never the install.
        let _ = writeln!(out, "{v}");
        let _ = out.flush();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lines(buf: &[u8]) -> Vec<serde_json::Value> {
        String::from_utf8_lossy(buf)
            .lines()
            .map(|l| serde_json::from_str(l).unwrap())
            .collect()
    }

    #[test]
    fn each_mod_has_a_line_when_it_begins_and_when_it_ends_with_the_counts_so_far() {
        let mut buf = Vec::new();
        {
            let mut s = Stream::new(Some(&mut buf), 3);
            s.begin("A");
            s.end("A", End::Installed);
            s.begin("B");
            s.end("B", End::Failed);
            s.begin("C");
            s.end("C", End::Skipped);
        }
        let l = lines(&buf);
        assert_eq!(l.len(), 6);
        assert_eq!(l[2]["event"], "mod");
        assert_eq!(l[2]["name"], "B");
        assert_eq!(l[2]["index"], 2);
        assert_eq!(l[2]["of"], 3);
        assert_eq!(l[2]["installed"], 1);
        assert_eq!(l[3]["result"], "failed");
        assert_eq!(l[5]["installed"], 1);
        assert_eq!(l[5]["failed"], 1);
        assert_eq!(l[5]["skipped"], 1);
        assert!(l.iter().all(|v| v["stream"] == STREAM));
        let seqs: Vec<u64> = l.iter().map(|v| v["seq"].as_u64().unwrap()).collect();
        assert_eq!(seqs, [1, 2, 3, 4, 5, 6]);
    }

    #[test]
    fn a_stream_without_a_place_to_write_prints_nothing() {
        let mut s = Stream::new(None, 1);
        s.begin("A");
        s.end("A", End::Installed);
    }
}
