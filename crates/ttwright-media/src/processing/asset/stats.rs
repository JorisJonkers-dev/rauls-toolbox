// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: ttwright-rs/ttwright-core
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use ttwright_api::OpTimings;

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

    pub fn name(&self) -> &'static str {
        match self {
            Self::Copy => "Copy",
            Self::New => "New",
            Self::Patch => "Patch",
            Self::OggEnc2 => "OggEnc2",
            Self::AudioEnc => "AudioEnc",
        }
    }
}

/// Thread-safe atomic counters for operation timing.
pub(super) struct AtomicOpTimings {
    copy_ns: AtomicU64,
    new_ns: AtomicU64,
    patch_ns: AtomicU64,
    ogg_ns: AtomicU64,
    audio_ns: AtomicU64,
    decompress_ns: AtomicU64,
    copy_count: AtomicUsize,
    new_count: AtomicUsize,
    patch_count: AtomicUsize,
    ogg_count: AtomicUsize,
    audio_count: AtomicUsize,
    decompress_count: AtomicUsize,
}

impl AtomicOpTimings {
    pub(super) fn new() -> Self {
        Self {
            copy_ns: AtomicU64::new(0),
            new_ns: AtomicU64::new(0),
            patch_ns: AtomicU64::new(0),
            ogg_ns: AtomicU64::new(0),
            audio_ns: AtomicU64::new(0),
            decompress_ns: AtomicU64::new(0),
            copy_count: AtomicUsize::new(0),
            new_count: AtomicUsize::new(0),
            patch_count: AtomicUsize::new(0),
            ogg_count: AtomicUsize::new(0),
            audio_count: AtomicUsize::new(0),
            decompress_count: AtomicUsize::new(0),
        }
    }

    pub(super) fn record(&self, op: OpType, elapsed_ns: u64) {
        match op {
            OpType::Copy => {
                self.copy_ns.fetch_add(elapsed_ns, Ordering::Relaxed);
                self.copy_count.fetch_add(1, Ordering::Relaxed);
            }
            OpType::New => {
                self.new_ns.fetch_add(elapsed_ns, Ordering::Relaxed);
                self.new_count.fetch_add(1, Ordering::Relaxed);
            }
            OpType::Patch => {
                self.patch_ns.fetch_add(elapsed_ns, Ordering::Relaxed);
                self.patch_count.fetch_add(1, Ordering::Relaxed);
            }
            OpType::OggEnc2 => {
                self.ogg_ns.fetch_add(elapsed_ns, Ordering::Relaxed);
                self.ogg_count.fetch_add(1, Ordering::Relaxed);
            }
            OpType::AudioEnc => {
                self.audio_ns.fetch_add(elapsed_ns, Ordering::Relaxed);
                self.audio_count.fetch_add(1, Ordering::Relaxed);
            }
        }
    }

    pub(super) fn record_decompress(&self, elapsed_ns: u64) {
        self.decompress_ns.fetch_add(elapsed_ns, Ordering::Relaxed);
        self.decompress_count.fetch_add(1, Ordering::Relaxed);
    }

    pub(super) fn snapshot(&self) -> OpTimings {
        OpTimings {
            copy_ns: self.copy_ns.load(Ordering::Relaxed),
            new_ns: self.new_ns.load(Ordering::Relaxed),
            patch_ns: self.patch_ns.load(Ordering::Relaxed),
            ogg_ns: self.ogg_ns.load(Ordering::Relaxed),
            audio_ns: self.audio_ns.load(Ordering::Relaxed),
            decompress_ns: self.decompress_ns.load(Ordering::Relaxed),
            copy_count: self.copy_count.load(Ordering::Relaxed),
            new_count: self.new_count.load(Ordering::Relaxed),
            patch_count: self.patch_count.load(Ordering::Relaxed),
            ogg_count: self.ogg_count.load(Ordering::Relaxed),
            audio_count: self.audio_count.load(Ordering::Relaxed),
            decompress_count: self.decompress_count.load(Ordering::Relaxed),
        }
    }
}
