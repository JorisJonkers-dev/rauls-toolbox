// SPDX-License-Identifier: GPL-3.0-only

//! Another domain of the test, whose name has two words.

#[derive(Debug, Clone, PartialEq)]
pub struct Command {
    pub hours: u32,
}

impl Command {
    pub fn hours(&self) -> u32 {
        self.hours
    }

    pub fn taking(hours: u32) -> Option<Self> {
        (hours > 0).then_some(Self { hours })
    }
}
