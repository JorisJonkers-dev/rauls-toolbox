// SPDX-License-Identifier: GPL-3.0-only

//! How much of the memory of the graphics card the processor sees, and how much of that is taken.
//!
//! Whatever the processor writes for the card lies there. Without resizable BAR it is a window of 256 MiB for all programs
//! together, and when it is full the driver moves memory at every hand-over of a frame. The same program then drew 50 frames in a
//! second instead of 317.
//!
//! Only Linux says it, and only for some drivers.

use std::path::{Path, PathBuf};

use super::pace::{folder, own_place};

/// A window that is not larger than this is one without resizable BAR.
const SMALL: u64 = 256 << 20;

/// The memory of a card that the processor sees.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SeenMemory {
    /// The folder of the card.
    card: PathBuf,
    all: u64,
}

impl SeenMemory {
    /// That of every card of this machine whose driver says it. A program that has no card yet looks at all of them.
    #[must_use]
    pub fn of_every_card() -> Vec<Self> {
        let cards = std::fs::read_dir(folder("")).into_iter().flatten();
        cards
            .filter_map(|card| Self::of(card.ok()?.path()))
            .collect()
    }

    /// That of the card with which this program draws.
    #[must_use]
    pub fn of_this_program() -> Option<Self> {
        Self::of(folder(&own_place()?))
    }

    fn of(card: PathBuf) -> Option<Self> {
        let all = number(&card, "total")?;
        Some(Self { card, all })
    }

    /// All of it, in bytes. With resizable BAR it is all memory of the card.
    #[must_use]
    pub const fn all(&self) -> u64 {
        self.all
    }

    /// What all programs have of it now, in bytes.
    #[must_use]
    pub fn taken(&self) -> Option<u64> {
        number(&self.card, "used")
    }

    /// What the log says when there is little of it, and nothing when there is enough.
    fn advice(&self) -> Option<String> {
        (self.all <= SMALL).then(|| {
            format!(
                "The processor sees only {} MiB of the memory of the graphics card, and all programs share them. When they are \
                 full, the frame rate falls to a part of what it can be. `Resizable BAR` in the settings of the BIOS lifts that. \
                 Some call it `Smart Access Memory`, and it needs `Above 4G Decoding`.",
                self.all >> 20
            )
        })
    }
}

/// What the driver says about the memory that the processor sees.
fn number(card: &Path, what: &str) -> Option<u64> {
    let text = std::fs::read_to_string(card.join(format!("mem_info_vis_vram_{what}"))).ok()?;
    text.trim().parse().ok()
}

/// Writes into the log when the processor sees little of the card, so that whoever helps a player with slow frames knows it.
pub fn tell() {
    if let Some(advice) = SeenMemory::of_this_program().and_then(|seen| seen.advice()) {
        tracing::warn!("{advice}");
    }
}

#[cfg(test)]
mod tests {
    use nvdata_testkit::TempDir;

    use super::*;

    fn card(home: &TempDir, all: u64) -> SeenMemory {
        for (what, amount) in [("total", all), ("used", 87 << 20)] {
            let file = home.path().join(format!("mem_info_vis_vram_{what}"));
            std::fs::write(file, format!("{amount}\n")).unwrap();
        }
        SeenMemory::of(home.path().to_owned()).unwrap()
    }

    #[test]
    fn the_log_says_how_to_get_more_only_when_there_is_little() {
        let home = TempDir::new("seen");
        assert_eq!(SeenMemory::of(home.path().to_owned()), None);
        let small = card(&home, 256 << 20);
        assert_eq!((small.all(), small.taken()), (256 << 20, Some(87 << 20)));
        let advice = small.advice().unwrap();
        assert!(advice.contains("only 256 MiB") && advice.contains("Resizable BAR"));
        assert_eq!(card(&home, 24 << 30).advice(), None);
    }
}
