// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: ttwright-rs/ttwright-core
/// Operation types from the manifest.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpType {
    Copy = 0,
    New = 1,
    Patch = 2,
    OggEnc2 = 4,
    AudioEnc = 5,
}

impl OpType {
    pub fn from_i32(value: i32) -> Option<Self> {
        match value {
            0 => Some(Self::Copy),
            1 => Some(Self::New),
            2 => Some(Self::Patch),
            4 => Some(Self::OggEnc2),
            5 => Some(Self::AudioEnc),
            _ => None,
        }
    }
}
