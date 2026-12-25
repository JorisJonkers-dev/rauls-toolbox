// SPDX-License-Identifier: GPL-3.0-only

//! Lines for the developer.

/// Writes lines for the developer. The player never sees them. Every body has it.
pub trait Log {
    /// Writes a line.
    fn log(&mut self, line: &str);
}

/// Drops every line.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct NullLog;

impl Log for NullLog {
    fn log(&mut self, _: &str) {}
}

/// Keeps every line.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct RecordingLog {
    /// The lines, the oldest first.
    pub lines: Vec<String>,
}

impl Log for RecordingLog {
    fn log(&mut self, line: &str) {
        self.lines.push(line.to_owned());
    }
}
