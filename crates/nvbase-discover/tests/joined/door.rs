// SPDX-License-Identifier: GPL-3.0-only

//! One domain of the test.

#[derive(Debug, Clone, PartialEq)]
pub enum Command {
    Open,
}

impl Command {
    pub fn hours(&self) -> u32 {
        match self {
            Self::Open => 0,
        }
    }

    pub fn taking(hours: u32) -> Option<Self> {
        (hours == 0).then_some(Self::Open)
    }
}
