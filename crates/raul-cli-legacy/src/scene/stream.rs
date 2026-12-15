// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-cli-legacy
//! The live log of a stability sweep: the engine's `log.jsonl` read while it is written, and a curated set of its
//! lines kept, each with the engine's own time stamp. Per place the stream says where the player goes, how long the
//! place took to load, how the frames held and what the engine warned about; the frame-by-frame lines and every other
//! line of the firehose are left out.

use super::stability::{epoch_of, log_files};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt::Write as _;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

/// A place with this many hitches or more is a warning; fewer are told in its summary line and are Info.
pub const HITCH_COUNT: u32 = 10;
/// A place with a frame this slow (milliseconds) is a warning, whatever its count of hitches.
pub const HITCH_MS: f64 = 250.0;
/// A place that took longer than this many seconds to load is a warning.
pub const SLOW_LOAD_SECS: f64 = 10.0;
/// A place whose slowest 1 % of frames run below this many frames per second is a dip the stream warns about.
pub const DIP_FPS: f64 = 30.0;

/// How serious a line of the stream is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StreamLevel {
    /// What happened and went well.
    Info,
    /// Something to look at.
    Warn,
    /// The engine reported an error.
    Error,
}

/// One line of the stream.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StreamLine {
    /// When the engine wrote it: Unix seconds (UTC) of its `ts`; 0 when it has none.
    pub at_secs: u64,
    /// How serious it is.
    pub level: StreamLevel,
    /// What it says, as one readable line.
    pub text: String,
}

/// Reads the `log.jsonl` files under a sweep's folder as they grow.
#[derive(Debug, Default)]
pub struct Tailer {
    of: usize,
    sent: usize,
    read: HashMap<PathBuf, u64>,
    rest: HashMap<PathBuf, String>,
    screen: String,
    place: String,
    said: HashSet<(String, String)>,
    hitches: BTreeMap<String, u32>,
    /// The reason of each stop the engine logged, in order (the `stop` event of its log).
    stops: Vec<String>,
}

impl Tailer {
    /// A tailer for a sweep of `of` places.
    #[must_use]
    pub fn new(of: usize) -> Self {
        Self {
            of,
            ..Self::default()
        }
    }

    /// The reason of the last stop if the last `times` stops all had it: the game stops the same way in every place.
    #[must_use]
    pub fn repeated_stop(&self, times: usize) -> Option<&str> {
        let last = self.stops.last()?;
        (self.stops.len() >= times
            && self.stops[self.stops.len() - times..]
                .iter()
                .all(|s| s == last))
        .then_some(last.as_str())
    }

    /// The lines the logs under `out` gained since the last call, curated, in the order they were written.
    pub fn poll(&mut self, out: &Path) -> Vec<StreamLine> {
        let mut lines = Vec::new();
        for file in log_files(out) {
            for raw in self.new_lines(&file) {
                self.feed(&raw, &mut lines);
            }
        }
        lines
    }

    /// The complete lines `file` gained; a line still being written waits for its end.
    fn new_lines(&mut self, file: &Path) -> Vec<String> {
        let at = self.read.get(file).copied().unwrap_or(0);
        let Ok(mut f) = std::fs::File::open(file) else {
            return Vec::new();
        };
        if f.seek(SeekFrom::Start(at)).is_err() {
            return Vec::new();
        }
        let mut bytes = Vec::new();
        if f.read_to_end(&mut bytes).is_err() {
            return Vec::new();
        }
        self.read
            .insert(file.to_path_buf(), at + bytes.len() as u64);
        let mut text = self.rest.remove(file).unwrap_or_default();
        text.push_str(&String::from_utf8_lossy(&bytes));
        let mut lines: Vec<String> = text.split('\n').map(str::to_owned).collect();
        let rest = lines.pop().unwrap_or_default();
        if !rest.is_empty() {
            self.rest.insert(file.to_path_buf(), rest);
        }
        lines
    }

    /// Takes one line of a log: adds to `out` what the stream keeps of it.
    pub fn feed(&mut self, raw: &str, out: &mut Vec<StreamLine>) {
        let Ok(v) = serde_json::from_str::<serde_json::Value>(raw) else {
            return;
        };
        let at = v
            .get("ts")
            .and_then(serde_json::Value::as_str)
            .and_then(epoch_of)
            .unwrap_or(0);
        if v.get("event").and_then(serde_json::Value::as_str) == Some("stop")
            && let Some(reason) = v.get("reason").and_then(serde_json::Value::as_str)
        {
            self.stops.push(reason.to_owned());
        }
        let text = v
            .get("message")
            .and_then(serde_json::Value::as_str)
            .unwrap_or_default()
            .trim();
        let level = v.get("level").and_then(serde_json::Value::as_str);
        if text.is_empty() {
            return;
        }
        if let Some(rest) = text.strip_prefix("scene: ") {
            self.scene(at, rest, out);
            return;
        }
        let mut level = match level {
            Some("error" | "fatal") => StreamLevel::Error,
            Some("warn") => StreamLevel::Warn,
            _ => return,
        };
        // What the engine logs about itself and says every start, not a problem of the person's setup.
        if text.starts_with("Ignored (the removed viewer's arguments)") {
            return;
        }
        if level == StreamLevel::Warn && text.starts_with("NV_D3D9 wgpu:") {
            level = StreamLevel::Info;
        }
        let text = if self.place.is_empty() {
            text.to_owned()
        } else {
            format!("{}: {text}", self.place)
        };
        // The same warning again in the same place says nothing new.
        if self.said.insert((self.place.clone(), text.clone())) {
            out.push(StreamLine {
                at_secs: at,
                level,
                text,
            });
        }
    }

    fn push(out: &mut Vec<StreamLine>, at: u64, level: StreamLevel, text: String) {
        out.push(StreamLine {
            at_secs: at,
            level,
            text,
        });
    }

    fn scene(&mut self, at: u64, rest: &str, out: &mut Vec<StreamLine>) {
        use StreamLevel::{Info, Warn};
        if let Some(r) = rest.strip_prefix("sending the player to ") {
            let mut words = r.split_whitespace();
            let name = words.next().unwrap_or_default().to_owned();
            self.sent += 1;
            self.place.clone_from(&name);
            let screen = r
                .split(" from the ")
                .nth(1)
                .and_then(|s| s.split_whitespace().next())
                .unwrap_or_default()
                .to_owned();
            if !screen.is_empty() && screen != self.screen {
                let state = match screen.as_str() {
                    "Menu" | "MainMenu" => "main menu",
                    "Loading" | "LoadingScreen" => "loading screen",
                    _ => "in game",
                };
                Self::push(out, at, Info, format!("Game state: {state}"));
                self.screen = screen;
            }
            let text = format!("Going to {name} ({} of {})", self.sent, self.of);
            Self::push(out, at, Info, text);
        } else if let Some(r) = rest.strip_prefix("state ") {
            Self::push(out, at, Info, format!("Game state: {}", r.trim()));
        } else if let Some(r) = rest.strip_prefix("place ") {
            let Some((name, tail)) = r.split_once(' ') else {
                return;
            };
            if let Some(secs) = tail.strip_prefix("loaded in ") {
                let secs = secs.split_whitespace().next().unwrap_or_default();
                let mut text = format!("Loaded {name} in {secs} s ({} of {})", self.sent, self.of);
                let slow = secs.parse::<f64>().is_ok_and(|s| s > SLOW_LOAD_SECS);
                if slow {
                    let _ = write!(text, ", slow: over {SLOW_LOAD_SECS:.0} s");
                }
                Self::push(out, at, if slow { Warn } else { Info }, text);
            } else if let Some(why) = tail.strip_prefix("skipped: ") {
                Self::push(out, at, Warn, format!("Skipped {name}: {why}"));
            }
        } else if let Some(r) = rest.strip_prefix("soak ") {
            self.soak(at, r, out);
        } else if rest.starts_with("every place reached") {
            Self::push(out, at, Info, "Every place reached".to_owned());
        } else if let Some((name, cells)) = rest.split_once(": ")
            && name == self.place
            && !cells.is_empty()
            && !cells.starts_with("place ")
        {
            Self::push(out, at, Info, format!("{name}: {cells}"));
        }
    }

    /// The summary of a place: average frame rate, worst frame, memory when the engine says it, and the warnings the
    /// frames earn: hitches ([`HITCH_COUNT`]) or a slow frame ([`HITCH_MS`]) and a dip of the slowest frames.
    fn soak(&mut self, at: u64, row: &str, out: &mut Vec<StreamLine>) {
        use StreamLevel::{Info, Warn};
        let words: Vec<&str> = row.split_whitespace().collect();
        let Some(name) = words.first() else {
            return;
        };
        let value = |key: &str| -> Option<f64> {
            words
                .iter()
                .position(|w| *w == key)
                .and_then(|i| words.get(i + 1))
                .and_then(|n| n.parse().ok())
        };
        let (Some(avg), Some(max)) = (value("avg_ms"), value("max_ms")) else {
            return;
        };
        let fps = 1000.0 / avg.max(0.001);
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let hitches = value("hitches").map_or(0, |h| h as u32);
        let mut text = format!("{name}: average {fps:.0} fps, worst frame {max:.0} ms");
        if hitches > 0 {
            let plural = if hitches == 1 { "hitch" } else { "hitches" };
            let _ = write!(text, ", {hitches} {plural}");
        }
        if let Some(mb) = value("mem_mb").or_else(|| value("rss_mb")) {
            let _ = write!(text, ", memory {mb:.0} MB");
        }
        Self::push(out, at, Info, text);
        // A few small hitches are told above and are Info; the warning says which bar was passed.
        if hitches >= HITCH_COUNT {
            self.hitches.insert((*name).to_owned(), hitches);
            let text = format!("{hitches} hitches at {name}: {HITCH_COUNT} or more is a warning");
            Self::push(out, at, Warn, text);
        }
        if max >= HITCH_MS {
            let text =
                format!("A frame took {max:.0} ms at {name}: over {HITCH_MS:.0} ms is a warning");
            Self::push(out, at, Warn, text);
        }
        if let Some(low) = value("low1_fps")
            && low < DIP_FPS
        {
            Self::push(
                out,
                at,
                Warn,
                format!("{name}: frame rate dipped to {low:.0} fps"),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const T0: u64 = 1_794_822_000;

    fn row(ts: &str, level: &str, msg: &str) -> String {
        format!("{{\"ts\":\"{ts}\",\"level\":\"{level}\",\"message\":\"{msg}\"}}\n")
    }

    /// A canned `log.jsonl` of two places, with noise, a warning twice, a skipped place and a slow place.
    fn canned() -> String {
        let t = |s: &str| format!("2026-11-16T09:40:{s}Z");
        [
            row(&t("00.000"), "info", "engine: starting"),
            row(&t("01.000"), "info", "scene: sending the player to goodsprings from the Menu screen"),
            row(&t("02.000"), "debug", "scene: settling at 1.00 2.00 3.00, 4 steady frames"),
            row(&t("03.000"), "info", "scene: goodsprings resolved to 1.0 2.0 3.0, heading 0.0, pitch 0.0"),
            row(&t("04.000"), "info", "scene: place goodsprings loaded in 3.2 s"),
            row(&t("04.500"), "warn", "Missing texture textures\\\\a.dds"),
            row(&t("04.600"), "warn", "Missing texture textures\\\\a.dds"),
            row(&t("05.000"), "info", "scene: place goodsprings: turning"),
            row(&t("06.000"), "info", "scene: soak goodsprings frames 600 avg_ms 16.667 p99_ms 30.00 max_ms 40.00 low1_fps 40.0 passes 1 spread_pct 1.00 p50_ms 16.0 low01_fps 30.0 hitches 0"),
            row(&t("07.000"), "info", "scene: goodsprings: Mojave Wasteland (-3, 2)"),
            row(&t("08.000"), "info", "scene: place big-mt skipped: its plugin OldWorldBlues.esm is not in the load order"),
            row(&t("09.000"), "info", "scene: sending the player to freeside from the Game screen"),
            row(&t("12.000"), "info", "scene: place freeside loaded in 9.0 s"),
            row(&t("13.000"), "hitch", "hitch: frame 12 took 150 ms"),
            row(&t("14.000"), "info", "scene: soak freeside frames 600 avg_ms 25.000 p99_ms 120.00 max_ms 350.00 low1_fps 12.0 passes 1 spread_pct 1.00 p50_ms 24.0 low01_fps 8.0 hitches 3 mem_mb 2100"),
            row(&t("15.000"), "error", "Script error in Foo.esp line 9"),
            row(&t("15.500"), "warn", "Ignored (the removed viewer's arguments): --play-mode"),
            row(&t("15.600"), "warn", "NV_D3D9 wgpu: a 640x360 depth stand-in for a render target"),
            row(&t("15.700"), "info", "scene: soak bigtown frames 600 avg_ms 16.667 p99_ms 30.00 max_ms 60.00 low1_fps 40.0 passes 1 spread_pct 1.00 p50_ms 16.0 low01_fps 30.0 hitches 12"),
            row(&t("15.800"), "info", "scene: place slowtown loaded in 12.5 s"),
            row(&t("16.000"), "info", "scene: every place reached; exit status 0"),
        ]
        .concat()
    }

    fn lines(of: usize, log: &str) -> Vec<(u64, StreamLevel, String)> {
        let mut t = Tailer::new(of);
        let mut out = Vec::new();
        for raw in log.lines() {
            t.feed(raw, &mut out);
        }
        out.into_iter()
            .map(|l| (l.at_secs, l.level, l.text))
            .collect()
    }

    #[test]
    fn the_stream_keeps_the_curated_events_with_the_engine_time_and_a_level() {
        use StreamLevel::{Error, Info, Warn};
        let got = lines(80, &canned());
        let at = |s: u64| T0 + s;
        let want = vec![
            (at(1), Info, "Game state: main menu"),
            (at(1), Info, "Going to goodsprings (1 of 80)"),
            (at(4), Info, "Loaded goodsprings in 3.2 s (1 of 80)"),
            (at(4), Warn, "goodsprings: Missing texture textures\\a.dds"),
            (
                at(6),
                Info,
                "goodsprings: average 60 fps, worst frame 40 ms",
            ),
            (at(7), Info, "goodsprings: Mojave Wasteland (-3, 2)"),
            (
                at(8),
                Warn,
                "Skipped big-mt: its plugin OldWorldBlues.esm is not in the load order",
            ),
            (at(9), Info, "Game state: in game"),
            (at(9), Info, "Going to freeside (2 of 80)"),
            (at(12), Info, "Loaded freeside in 9.0 s (2 of 80)"),
            (
                at(14),
                Info,
                "freeside: average 40 fps, worst frame 350 ms, 3 hitches, memory 2100 MB",
            ),
            (
                at(14),
                Warn,
                "A frame took 350 ms at freeside: over 250 ms is a warning",
            ),
            (at(14), Warn, "freeside: frame rate dipped to 12 fps"),
            (at(15), Error, "freeside: Script error in Foo.esp line 9"),
            (
                at(15),
                Info,
                "freeside: NV_D3D9 wgpu: a 640x360 depth stand-in for a render target",
            ),
            (
                at(15),
                Info,
                "bigtown: average 60 fps, worst frame 60 ms, 12 hitches",
            ),
            (
                at(15),
                Warn,
                "12 hitches at bigtown: 10 or more is a warning",
            ),
            (
                at(15),
                Warn,
                "Loaded slowtown in 12.5 s (2 of 80), slow: over 10 s",
            ),
            (at(16), Info, "Every place reached"),
        ];
        let want: Vec<(u64, StreamLevel, String)> = want
            .into_iter()
            .map(|(a, l, t)| (a, l, t.to_owned()))
            .collect();
        for (g, w) in got.iter().zip(&want) {
            assert_eq!(g, w);
        }
        assert_eq!(got.len(), want.len());
    }

    #[test]
    fn the_same_stop_three_times_in_a_row_is_found() {
        let stop = |r: &str| {
            format!(
                "{{\"ts\":\"2026-11-16T09:40:01.000Z\",\"level\":\"error\",\"event\":\"stop\",\"reason\":\"{r}\",\"message\":\"Game's main stopped: {r}\"}}"
            )
        };
        let mut t = Tailer::new(80);
        let mut out = Vec::new();
        for r in ["a", "b", "b", "b"] {
            assert_eq!(t.repeated_stop(3), None);
            t.feed(&stop(r), &mut out);
        }
        assert_eq!(t.repeated_stop(3), Some("b"));
        t.feed(&stop("c"), &mut out);
        assert_eq!(t.repeated_stop(3), None);
    }

    #[test]
    fn noise_is_left_out() {
        let got = lines(80, &canned());
        for noise in [
            "engine: starting",
            "settling",
            "resolved to",
            "turning",
            "frame 12 took",
        ] {
            assert!(
                !got.iter().any(|l| l.2.contains(noise)),
                "{noise} must not show"
            );
        }
        let missing = got
            .iter()
            .filter(|l| l.2.contains("Missing texture"))
            .count();
        assert_eq!(missing, 1, "the same warning twice in one place shows once");
    }

    #[test]
    fn a_log_is_read_while_it_grows_and_a_half_written_line_waits() {
        let dir = nvdata_testkit::TempDir::new("stream-tail");
        let run = dir.path().join("start-1").join("soak");
        std::fs::create_dir_all(&run).unwrap();
        let file = run.join("log.jsonl");
        let log = canned();
        let (first, second) =
            log.split_at(log.find("scene: place goodsprings loaded").unwrap() + 10);
        std::fs::write(&file, first).unwrap();
        let mut t = Tailer::new(80);
        let a = t.poll(dir.path());
        assert!(a.iter().any(|l| l.text == "Going to goodsprings (1 of 80)"));
        assert!(
            !a.iter().any(|l| l.text.starts_with("Loaded")),
            "the half line waits"
        );
        std::fs::write(&file, format!("{first}{second}")).unwrap();
        let b = t.poll(dir.path());
        assert!(
            b.iter()
                .any(|l| l.text == "Loaded goodsprings in 3.2 s (1 of 80)")
        );
        assert!(b.iter().any(|l| l.text == "Every place reached"));
        assert!(t.poll(dir.path()).is_empty(), "nothing is said twice");
    }
}
