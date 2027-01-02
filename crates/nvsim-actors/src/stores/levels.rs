// SPDX-License-Identifier: GPL-3.0-only

//! The level and the experience of the characters, what play has changed.

use nvdata_resolve::FormId;
use nvsim_core::{Change, Refusal, Start, StoreKey};

use crate::ActorEvent;
use crate::events::level_reached;
use crate::levels::Progress;
use crate::stores::players::PLAYERS;
use crate::stores::rules::{self, LEVEL_RULES};

/// The level and the experience of every character that has them, by its body. A character that is as new has no
/// entry, so a world in which nobody gained experience costs nothing here, in a hash and in a save.
pub const LEVELS: StoreKey<Progress> = StoreKey::new("actors.levels");

/// Adds the store of this file. The build calls it.
pub fn register(start: &mut Start<'_>) {
    start.store(LEVELS, []);
}

/// Why somebody who is no character is refused.
fn no_character(person: FormId) -> Refusal {
    Refusal::Impossible {
        reason: format!("{person} is no character of this game"),
    }
}

/// The level and the experience of a character, as new when nobody changed them.
fn progress<E>(change: &Change<'_, E>, person: FormId) -> Progress {
    change.read(LEVELS).get(person).copied().unwrap_or_default()
}

/// Keeps what differs from a new character, and nothing else.
fn write<E>(change: &mut Change<'_, E>, person: FormId, progress: Progress) {
    let mut store = change.write(LEVELS);
    if progress == Progress::default() {
        store.remove(person);
    } else {
        store.insert(person, progress);
    }
}

/// Gives a character experience. The command `GiveExperience` uses this function, and nothing else gives experience
/// yet.
///
/// A gift of 0 changes nothing. At the highest level, when it is known, no level is taken, but the experience is still
/// counted: the setting alone is not the highest level, for each add-on raises it by a built-in 5, and what the game
/// does with experience given there is left open, claim C4 of `specs/actors/levels.md`, a `[hypothesis]`, which the
/// request `level-experience-curve` decides. No level is taken here; [`take_level`] does that.
///
/// # Errors
///
/// Returns [`Refusal::Impossible`] with the reason when this is no character of this game, when the amount is below 0
/// (no page says what the original does with one), and when the experience would overflow. Nothing is changed then.
pub fn give_experience<E>(
    change: &mut Change<'_, E>,
    person: FormId,
    amount: i64,
) -> Result<(), Refusal> {
    let refused = |reason: String| Refusal::Impossible { reason };
    if change.read(PLAYERS).get(person).is_none() {
        return Err(no_character(person));
    }
    let amount = u64::try_from(amount).map_err(|_| {
        refused(format!(
            "nobody gives {amount} experience: it has to be 0 or more"
        ))
    })?;
    let before = progress(change, person);
    let experience = before
        .experience
        .checked_add(amount)
        .ok_or_else(|| refused(format!("{amount} experience is too much for {person}")))?;
    let after = Progress {
        experience,
        ..before
    };
    if after != before {
        write(change, person, after);
    }
    Ok(())
}

/// Takes the level of a character as far as its experience reaches, and says with one event how many levels it
/// reached.
///
/// One gift can be enough for several levels; each step costs what [`LevelRules::needed`](crate::levels::LevelRules::needed)
/// says for the level it starts from, and what is left counts towards the next. At the highest level, when it is
/// known, no level is taken, and the experience stays counted: claim C4 of `specs/actors/levels.md`, a `[hypothesis]`.
/// When no level is due, nothing changes and nothing is said. Until a screen for a new level exists, the command
/// `TakeLevel` calls this.
///
/// # Errors
///
/// Returns [`Refusal::Impossible`] with the reason when this is no character of this game, and when it is not known
/// how much experience a level needs (one of the settings [`LevelRules::BASE`](crate::levels::LevelRules::BASE) and
/// [`LevelRules::BUMP`](crate::levels::LevelRules::BUMP) is unknown). Nothing is changed then.
pub fn take_level<E: From<ActorEvent>>(
    change: &mut Change<'_, E>,
    person: FormId,
) -> Result<(), Refusal> {
    let refused = |reason: String| Refusal::Impossible { reason };
    if change.read(PLAYERS).get(person).is_none() {
        return Err(no_character(person));
    }
    let rules = rules::of_levels(change.read(LEVEL_RULES));
    let mut progress = progress(change, person);
    if rules
        .highest
        .is_some_and(|highest| progress.level >= highest)
    {
        return Ok(());
    }
    if rules.base.is_none() || rules.bump.is_none() {
        return Err(refused(
            "it is not known how much experience a level needs".to_owned(),
        ));
    }
    // The number of levels is worked out in a bounded number of steps, by bisection, so that a gift near the
    // largest number with no highest level known does not loop for ever. Each step costs at least the base, which
    // is at least 1, so the experience bounds the number; the highest level bounds it too when it is known.
    let first = rules.needed(progress.level);
    let Some(first) = first else {
        return Ok(());
    };
    let bump = rules.bump.unwrap_or(0);
    let max_by_experience = progress.experience / first.max(1);
    let max_by_level = u64::from(u32::MAX - progress.level);
    let max_n = match rules.highest {
        Some(highest) => {
            let by_highest = u64::from(highest.saturating_sub(progress.level));
            by_highest.min(max_by_experience).min(max_by_level)
        }
        None => max_by_experience.min(max_by_level),
    };
    // The total cost of `n` levels from the present one: `n` times the first step, plus the bump for each step
    // after it, which grows by the bump each time. In `u128`, so that nothing overflows.
    let cost = |n: u64| -> Option<u128> {
        if n == 0 {
            return Some(0);
        }
        let n = u128::from(n);
        let linear = n.checked_mul(u128::from(first))?;
        let steps = n - 1;
        let quadratic = u128::from(bump).checked_mul(n)?.checked_mul(steps)? / 2;
        linear.checked_add(quadratic)
    };
    let experience = u128::from(progress.experience);
    let (mut low, mut high) = (0_u64, max_n);
    while low < high {
        let diff = high - low;
        let mid = low + diff / 2 + diff % 2;
        match cost(mid) {
            Some(c) if c <= experience => low = mid,
            _ => high = mid - 1,
        }
    }
    let Ok(taken) = u32::try_from(low) else {
        return Ok(());
    };
    if taken == 0 {
        return Ok(());
    }
    let Some(spent) = cost(u64::from(taken)) else {
        return Ok(());
    };
    let Ok(spent) = u64::try_from(spent) else {
        return Ok(());
    };
    progress.experience -= spent;
    progress.level += taken;
    write(change, person, progress);
    let event = level_reached::Event {
        person,
        levels: taken,
    };
    change.emit(ActorEvent::from(event).into());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::levels::made_up_rules;
    use crate::stores::rules::hand_in_levels;
    use crate::values::testing::{Figure, HUMAN, World, id, placed};
    use crate::{ActorEvent, Character, CharacterId, CharacterState};
    use nvsim_core::PeerId;

    const PERSON: u32 = 0x20;
    const OTHER: u32 = 0x21;

    /// Two characters of two players, with the made-up table of levels handed in.
    fn two() -> World {
        let figure = Figure::new(HUMAN).record();
        let mut world = World::of(&[figure, placed(PERSON, HUMAN), placed(OTHER, HUMAN)]);
        hand_in_levels(&mut world.stores, made_up_rules());
        world
    }

    /// Makes the person with this local id the body of a character that this player plays.
    fn plays(world: &mut World, local: u32, player: PeerId, character: u64) {
        let plays = Character {
            id: CharacterId(character),
            state: CharacterState::Played(player),
        };
        world.tick(|change| {
            change.write(PLAYERS).insert(id(local), plays);
        });
    }

    /// The level and the experience of the person with this local id.
    fn progress_of(world: &World, local: u32) -> Progress {
        world
            .stores
            .get(LEVELS)
            .get(id(local))
            .copied()
            .unwrap_or_default()
    }

    fn give(world: &mut World, local: u32, amount: i64) -> Result<(), String> {
        world
            .tick(|change| give_experience(change, id(local), amount))
            .map_err(|refusal: Refusal| refusal.to_string())
    }

    fn take(world: &mut World, local: u32) -> Result<(), String> {
        world
            .tick(|change| take_level(change, id(local)))
            .map_err(|refusal: Refusal| refusal.to_string())
    }

    /// The events of the last tick, as the levels that were reached.
    fn reached(world: &World) -> Vec<(FormId, u32)> {
        world
            .said()
            .into_iter()
            .filter_map(|event| match event {
                ActorEvent::LevelReached(reached) => Some((reached.person, reached.levels)),
                _ => None,
            })
            .collect()
    }

    /// A gift that is enough for two levels raises two, and one event says so.
    #[test]
    fn a_gift_enough_for_two_levels_raises_two() {
        let mut world = two();
        plays(&mut world, PERSON, PeerId(0), 71);
        // The made-up table: 100 for the first step, 150 for the second, 200 for the third.
        assert_eq!(give(&mut world, PERSON, 250), Ok(()));
        assert_eq!(progress_of(&world, PERSON).experience, 250);
        assert_eq!(reached(&world), []);
        assert_eq!(take(&mut world, PERSON), Ok(()));
        assert_eq!(
            progress_of(&world, PERSON),
            Progress {
                level: 3,
                experience: 0
            }
        );
        assert_eq!(reached(&world), [(id(PERSON), 2)]);
        // What is left counts towards the next level.
        assert_eq!(give(&mut world, PERSON, 200), Ok(()));
        assert_eq!(take(&mut world, PERSON), Ok(()));
        assert_eq!(progress_of(&world, PERSON).level, 4);
        assert_eq!(reached(&world), [(id(PERSON), 1)]);
    }

    /// A gift exactly at the border raises the level, and one less does not.
    #[test]
    fn a_gift_exactly_at_the_border() {
        let mut world = two();
        plays(&mut world, PERSON, PeerId(0), 71);
        plays(&mut world, OTHER, PeerId(1), 72);
        assert_eq!(give(&mut world, PERSON, 99), Ok(()));
        assert_eq!(take(&mut world, PERSON), Ok(()));
        assert_eq!(progress_of(&world, PERSON).level, 1);
        assert_eq!(reached(&world), []);
        assert_eq!(give(&mut world, PERSON, 1), Ok(()));
        assert_eq!(take(&mut world, PERSON), Ok(()));
        assert_eq!(
            progress_of(&world, PERSON),
            Progress {
                level: 2,
                experience: 0
            }
        );
        assert_eq!(reached(&world), [(id(PERSON), 1)]);
        // A gift of 0 changes nothing, and a character that is as new has no entry.
        let before = world.digest();
        assert_eq!(give(&mut world, OTHER, 0), Ok(()));
        assert_eq!(world.digest(), before);
        assert!(world.stores.get(LEVELS).get(id(OTHER)).is_none());
    }

    /// At the highest level no level is taken, but experience is still counted.
    #[test]
    fn at_the_highest_level_experience_is_counted_and_no_level_is_taken() {
        let mut world = two();
        plays(&mut world, PERSON, PeerId(0), 71);
        // Level 4 is the highest of the made-up table: 100, 150 and 200 for the three steps.
        assert_eq!(give(&mut world, PERSON, 450), Ok(()));
        assert_eq!(take(&mut world, PERSON), Ok(()));
        assert_eq!(progress_of(&world, PERSON).level, 4);
        assert_eq!(reached(&world), [(id(PERSON), 3)]);
        // A gift at the highest level is counted, and no level is taken from it.
        assert_eq!(give(&mut world, PERSON, 1000), Ok(()));
        assert_eq!(
            progress_of(&world, PERSON),
            Progress {
                level: 4,
                experience: 1000
            }
        );
        assert_eq!(take(&mut world, PERSON), Ok(()));
        assert_eq!(
            progress_of(&world, PERSON),
            Progress {
                level: 4,
                experience: 1000
            }
        );
        assert_eq!(reached(&world), []);
        // Experience counted before the highest level was reached stays counted.
        let mut world = two();
        plays(&mut world, PERSON, PeerId(0), 71);
        assert_eq!(give(&mut world, PERSON, 1000), Ok(()));
        assert_eq!(take(&mut world, PERSON), Ok(()));
        assert_eq!(
            progress_of(&world, PERSON),
            Progress {
                level: 4,
                experience: 550
            }
        );
        assert_eq!(reached(&world), [(id(PERSON), 3)]);
    }

    /// Two players have their own level and experience.
    #[test]
    fn two_players_have_their_own() {
        let mut world = two();
        plays(&mut world, PERSON, PeerId(0), 71);
        plays(&mut world, OTHER, PeerId(1), 72);
        assert_eq!(give(&mut world, PERSON, 250), Ok(()));
        assert_eq!(take(&mut world, PERSON), Ok(()));
        assert_eq!(progress_of(&world, PERSON).level, 3);
        assert_eq!(progress_of(&world, OTHER), Progress::default());
        assert_eq!(reached(&world), [(id(PERSON), 2)]);
        assert_eq!(give(&mut world, OTHER, 100), Ok(()));
        assert_eq!(take(&mut world, OTHER), Ok(()));
        assert_eq!(progress_of(&world, OTHER).level, 2);
        assert_eq!(progress_of(&world, PERSON).level, 3);
        assert_eq!(reached(&world), [(id(OTHER), 1)]);
    }

    /// What is no character, a negative gift and an unknown curve are refused, and nothing changes.
    #[test]
    fn what_cannot_be_is_refused_and_nothing_changes() {
        let mut world = two();
        plays(&mut world, PERSON, PeerId(0), 71);
        let before = world.digest();
        // Nobody with this id is a character, though a plugin places a person there.
        assert_eq!(
            give(&mut world, 0x99, 100).unwrap_err(),
            format!("{} is no character of this game", id(0x99))
        );
        assert_eq!(
            take(&mut world, 0x99).unwrap_err(),
            format!("{} is no character of this game", id(0x99))
        );
        assert_eq!(
            give(&mut world, PERSON, -1).unwrap_err(),
            "nobody gives -1 experience: it has to be 0 or more"
        );
        assert_eq!(world.digest(), before);
        // Without the settings of the made-up table no level can be taken, and a gift still counts.
        let figure = Figure::new(HUMAN).record();
        let mut world = World::of(&[figure, placed(PERSON, HUMAN)]);
        plays(&mut world, PERSON, PeerId(0), 71);
        assert_eq!(give(&mut world, PERSON, 100), Ok(()));
        assert_eq!(
            take(&mut world, PERSON).unwrap_err(),
            "it is not known how much experience a level needs"
        );
        assert_eq!(progress_of(&world, PERSON).experience, 100);
        assert_eq!(progress_of(&world, PERSON).level, 1);
    }

    /// A world in which nobody gained experience has no entry, and giving and taking nothing changes no hash.
    #[test]
    fn a_world_without_experience_has_no_entry() {
        let mut world = two();
        plays(&mut world, PERSON, PeerId(0), 71);
        let before = world.digest();
        assert!(world.stores.get(LEVELS).is_empty());
        assert_eq!(take(&mut world, PERSON), Ok(()));
        assert_eq!(world.digest(), before);
        assert_eq!(reached(&world), []);
    }

    /// A gift near the largest number with no highest level known takes a bounded number of steps, and the level
    /// stops at the largest number a `u32` holds.
    #[test]
    fn a_huge_gift_without_a_highest_level_stops_at_the_largest_level() {
        let figure = Figure::new(HUMAN).record();
        let mut world = World::of(&[figure, placed(PERSON, HUMAN)]);
        // A flat curve: every step costs 1, and no highest level is known.
        let rules = crate::levels::LevelRules::new(|name| match name {
            crate::levels::LevelRules::BASE => Some(1),
            crate::levels::LevelRules::BUMP => Some(0),
            _ => None,
        });
        hand_in_levels(&mut world.stores, rules);
        plays(&mut world, PERSON, PeerId(0), 71);
        assert_eq!(give(&mut world, PERSON, i64::MAX), Ok(()));
        assert_eq!(take(&mut world, PERSON), Ok(()));
        // The level stops at the largest number a u32 holds, and the experience beyond it stays counted.
        let progress = progress_of(&world, PERSON);
        assert_eq!(progress.level, u32::MAX);
        assert!(progress.experience > 0);
        assert_eq!(reached(&world), [(id(PERSON), u32::MAX - 1)]);
    }
}
