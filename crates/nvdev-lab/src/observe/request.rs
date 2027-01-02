// SPDX-License-Identifier: GPL-3.0-only

//! The shape of one observation request as this module runs it: its starts, its rows and what
//! each row must show.

use nvdata_testkit::plugin_file::PluginFile;

use crate::observe::printout::{Check, KeyType, Value};

/// One observation request, as `observe write` and `observe read` run it.
pub struct Request {
    /// The id of the request: the file name of its page under `specs/observations/`.
    pub id: &'static str,
    /// The issue the request answers.
    pub issue: u32,
    /// One line say what the request asks.
    pub title: &'static str,
    /// The starts of the game the request needs, each with its own load order.
    pub starts: Vec<Start>,
    /// The rows of the request's table "Recorded values", with what the hypothesis expects.
    pub rows: Vec<RowSpec>,
    /// Notes for the person who runs it, beside the numbered steps.
    pub notes: &'static str,
}

/// One start of the game: the plugins in their load order, the script files and the steps.
pub struct Start {
    /// The name of the start, as the folder name under the output folder and as the name the
    /// end marker of its print-out carries (`done <request id> start=<name>`).
    pub name: &'static str,
    /// The plugins of the start, in load order. The base master `FalloutNV.esm` always loads
    /// first and is not listed; the first plugin here is at place 01.
    pub plugins: Vec<NamedPlugin>,
    /// Which of `plugins` are active in this start, by index. All of them when empty.
    pub active: Vec<usize>,
    /// The script sources, as pairs of the path below `nvse/user_defined_functions/` and the
    /// source text.
    pub scripts: Vec<ScriptFile>,
    /// Whether the start needs a world: a save loaded, a new game begun or the player moved to
    /// a cell before the console line, because the probe reads loaded references or runs a
    /// script block that only runs in play.
    pub needs_world: bool,
    /// The step that brings the world up, as one numbered line; empty when `needs_world` is
    /// false.
    pub world_step: String,
    /// The exact console line the person types for this start.
    pub console_line: String,
    /// The name of the console output file this start writes, as the last argument of the
    /// console line and as the file `observe read` is pointed at.
    pub output_file: String,
    /// Steps of this start beyond the shared ones, as numbered lines.
    pub extra_steps: String,
}

/// One plugin of a start, with the file name it is written under and that its masters name.
pub struct NamedPlugin {
    /// The file name, as it stands in the load order and in the `MAST` records of other plugins.
    pub name: String,
    /// The file, as the testkit writer builds it.
    pub file: PluginFile,
}

/// One script source of a start: a text file xNVSE compiles at run time.
pub struct ScriptFile {
    /// The path below `Data/nvse/user_defined_functions/`, with folders.
    pub path: &'static str,
    /// The source text, as it stands in the repository under `observe-scripts/`.
    pub source: &'static str,
}

/// One row of the table "Recorded values": the lines that carry it and what they must show.
pub struct RowSpec {
    /// The start of the game whose print-out file carries this row.
    pub start: &'static str,
    /// The step token of the lines of this row.
    pub step: &'static str,
    /// The keys of the line, with their types, in the order the table lists them.
    pub keys: Vec<(&'static str, KeyType)>,
    /// The keys that name the line that fulfills this row, with the value each must have. When
    /// no line matches, the row is missing and the run does not decide the request.
    pub name: Vec<(&'static str, Value)>,
    /// The checks on the remaining keys of the row, each with its kind.
    pub checks: Vec<(&'static str, Check, CheckKind)>,
    /// One line say what the row measures, for the table the reader prints.
    pub meaning: &'static str,
}

/// What a failed check means for the verdict.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CheckKind {
    /// The row is a calibration or a precondition: when it fails, the rows below it say nothing
    /// and the run does not decide the request.
    Guard,
    /// The row tests the hypothesis: when it fails, the hypothesis is refuted by that row.
    Hypothesis,
    /// The row calibrates the readout for the rows that share its name keys: when it fails,
    /// those rows are left out of the answer and reported as not decided, and the run goes on
    /// with the rows that remain.
    Calibration,
}

impl Request {
    /// The request with this id, when it exists.
    #[must_use]
    pub fn named(id: &str) -> Option<Request> {
        crate::observe::all()
            .into_iter()
            .find(|request| request.id == id)
    }

    /// The type of a key of a step, when some row of the step declares it. Rows of one step
    /// can declare different keys (the pair rows of the request #32 declare `base` only in
    /// one of their three forms), so every row of the step is asked.
    #[must_use]
    pub fn key_type(&self, step: &str, key: &str) -> Option<KeyType> {
        self.rows
            .iter()
            .filter(|row| row.step == step)
            .find_map(|row| {
                row.keys
                    .iter()
                    .find(|(name, _)| *name == key)
                    .map(|(_, ty)| *ty)
            })
    }

    /// The steps of the request, each once, in the order the rows declare them.
    #[must_use]
    pub fn steps(&self) -> Vec<&'static str> {
        let mut steps: Vec<&'static str> = Vec::new();
        for row in &self.rows {
            if !steps.contains(&row.step) {
                steps.push(row.step);
            }
        }
        steps
    }
}
