// SPDX-License-Identifier: GPL-3.0-only

//! Whether the graphics card had room for what the processor writes for it. See [`SeenMemory`].

use nvengine_app::frames::SeenMemory;

use crate::trip::Measured;

const MIB: f64 = 1_048_576.0;
/// A run that begins with more than this part taken by others does not say how fast the engine is.
const MUCH: f64 = 0.5;
/// From this part on it is full: the driver has begun to move memory away.
const FULL: f64 = 0.98;

/// The memory of the card that the processor sees, in MiB.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Room {
    all: f64,
    /// What others had of it before the engine began.
    before: f64,
}

/// What is taken on every card. The engine has none yet, so nobody knows which one it will be.
pub fn of_every_card() -> Vec<(SeenMemory, u64)> {
    let cards = SeenMemory::of_every_card().into_iter();
    cards
        .filter_map(|card| Some((card.clone(), card.taken()?)))
        .collect()
}

impl Room {
    /// That of the card with which the engine draws now, from what was taken on every card before.
    pub fn of_this_program(before: &[(SeenMemory, u64)]) -> Option<Self> {
        let own = SeenMemory::of_this_program()?;
        let (_, taken) = before.iter().find(|(card, _)| *card == own)?;
        Some(Self::new(own.all(), *taken))
    }

    #[expect(clippy::cast_precision_loss, reason = "a memory in megabytes")]
    fn new(all: u64, before: u64) -> Self {
        Self {
            all: all as f64 / MIB,
            before: before as f64 / MIB,
        }
    }

    /// How much of it was taken, for the text below the first table.
    pub fn says(&self, all: &[Measured]) -> String {
        let begins = format!(
            "The processor sees {:.0} MiB of the memory of the card. {:.0} of them were taken before the engine began",
            self.all, self.before
        );
        most(all).map_or_else(
            || format!("{begins}."),
            |(most, place)| format!("{begins}, and {most:.0} at most, at {place}."),
        )
    }

    /// Why this run does not say how fast the engine is, if the card had no room.
    pub fn is_full(&self, all: &[Measured]) -> Option<String> {
        if self.before > MUCH * self.all {
            return Some(format!(
                "CARD FULL: others had {:.0} of the {:.0} MiB that the processor sees before the engine began",
                self.before, self.all
            ));
        }
        let (most, place) = most(all).filter(|(most, _)| *most >= FULL * self.all)?;
        Some(format!(
            "CARD FULL: {most:.0} of the {:.0} MiB that the processor sees were taken at {place}",
            self.all
        ))
    }
}

/// Where most of it was taken, and how much.
fn most(all: &[Measured]) -> Option<(f64, &str)> {
    let places = all
        .iter()
        .filter_map(|place| Some((place.seen?, place.name.as_str())));
    let (most, place) = places.max_by_key(|(seen, _)| *seen)?;
    #[expect(clippy::cast_precision_loss, reason = "a memory in megabytes")]
    Some((most as f64 / MIB, place))
}

#[cfg(test)]
mod tests {
    use crate::table::tests::place;

    use super::*;

    #[test]
    fn a_run_without_room_on_the_card_is_marked() {
        let mut all = [place("hill", &[3.0; 9]), place("door", &[3.0; 9])];
        let room = |before: u64| Room::new(256 << 20, before << 20);
        // The driver does not say it at every place.
        assert_eq!(room(87).is_full(&all), None);
        assert!(
            room(87)
                .says(&all)
                .ends_with("87 of them were taken before the engine began.")
        );
        all[1].seen = Some(118 << 20);
        assert_eq!(room(87).is_full(&all), None);
        let text = room(87).says(&all);
        assert!(text.ends_with("began, and 118 at most, at door."), "{text}");

        let before = room(140).is_full(&all).unwrap();
        assert_eq!(
            before,
            "CARD FULL: others had 140 of the 256 MiB that the processor sees before the engine began"
        );
        all[0].seen = Some(256 << 20);
        let meanwhile = room(87).is_full(&all).unwrap();
        assert_eq!(
            meanwhile,
            "CARD FULL: 256 of the 256 MiB that the processor sees were taken at hill"
        );
    }
}
