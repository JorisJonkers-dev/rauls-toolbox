// SPDX-License-Identifier: GPL-3.0-only

//! When the scripts of the quests run, and the delay that play has set for them.
//!
//! A quest whose record names a script runs it while it runs, once in its delay: claims C16 and C17 of
//! `specs/script/language-script-types-and-blocks.md`. The delay lies in the record of the quest, and play can change
//! it. What play changed is kept here beside when each quest runs next, so that a save and the hash of the state have
//! it. The system [`crate::QuestScripts`] reads this store, and the functions that change how a quest runs write it.

use std::collections::{BTreeMap, BTreeSet};

use nvdata_resolve::FormId;
use nvsim_core::{Change, FormKinds, Forms, HashState, Refusal, Start, StateHash, Store, StoreKey};
use nvsim_script::quest_script;

use crate::forms::quest::{Quest, quest as quest_form};
use crate::stores::progress::{impossible, no_quest};
use crate::stores::waiting::HOME;
use crate::{Mark, QuestEvent};

/// The delay with which the script of a quest runs when neither its record nor play names one, in seconds: claim C17
/// of `specs/script/language-script-types-and-blocks.md`. The page of `SetQuestDelay` says that the number is based on
/// an INI setting whose name it does not give.
pub const DEFAULT_DELAY: f32 = 5.0;

/// When the scripts of the quests run: which quests began running and wait for their first run, what delay play set,
/// and when each quest runs next.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Scripts {
    /// The quests that began running and whose first run is not scheduled yet. The system takes them out and schedules
    /// them in the phase of the scripts. A quest that begins running later in the same tick, in the phase of the
    /// quests, stays here until the next tick, so its first run falls a tick later than one that began before the
    /// system; after a load the set is built again from what runs.
    pub starts: BTreeSet<FormId>,
    /// The delay in seconds that play set, by quest, as it was given. A quest without an entry has the delay of its
    /// record; an entry of 0 or less means the default, not the record.
    pub changed: BTreeMap<FormId, f32>,
    /// The tick in which each quest runs next.
    pub next: BTreeMap<FormId, u64>,
    /// The quests that are due, by tick and then by id. It indexes `next` and is built again after a load, so it is
    /// not part of the hash.
    pub due: BTreeSet<(u64, FormId)>,
}

impl HashState for Scripts {
    fn hash_state(&self, hash: &mut StateHash) {
        hash.len(self.starts.len());
        for quest in &self.starts {
            hash.put(quest);
        }
        hash.len(self.changed.len());
        for (quest, seconds) in &self.changed {
            hash.put(quest);
            hash.put(seconds);
        }
        hash.len(self.next.len());
        for (quest, at) in &self.next {
            hash.put(quest);
            hash.put(at);
        }
    }
}

/// What the scripts of the quests keep. It belongs to no quest alone, so the store has at most one value, under
/// [`HOME`].
pub const SCRIPTS: StoreKey<Scripts> = StoreKey::new("quests.scripts");

/// Adds the store of this file. The build calls it. A quest that runs from the start and has a script waits for its
/// first run, as one that begins running in play does.
pub fn register(start: &mut Start<'_>) {
    let forms = start.forms();
    let starts = forms.ids_of::<Quest>().filter_map(|id| {
        let form = quest_form(forms, id)?;
        let runs = form.marks.has(Mark::Running) && quest_script(forms, id).is_some();
        runs.then_some(id)
    });
    let scripts = Scripts {
        starts: starts.collect(),
        ..Scripts::default()
    };
    let kept = (scripts != Scripts::default()).then_some((HOME, scripts));
    start.store(SCRIPTS, kept);
}

/// Adds the forms of the scripts that the stores of this domain read, besides its own. Whoever registers the stores
/// of this domain calls this too: the script that a quest names is read through the forms of `nvsim_script`, and a
/// table without them faults when one is read.
pub fn register_script_forms(kinds: &mut FormKinds) {
    nvsim_script::forms::register(kinds);
}

/// What the scripts of the quests keep, when anything is kept.
pub(crate) fn scripts(store: &Store<Scripts>) -> Option<&Scripts> {
    store.get(HOME)
}

/// Changes what the scripts of the quests keep. Nothing is kept when nothing is left.
pub(crate) fn with_scripts<E, T>(
    change: &mut Change<'_, E>,
    does: impl FnOnce(&mut Scripts) -> T,
) -> T {
    let mut store = change.write(SCRIPTS);
    let mut scripts = store.remove(HOME).unwrap_or_default();
    let answer = does(&mut scripts);
    if scripts != Scripts::default() {
        store.insert(HOME, scripts);
    }
    answer
}

/// A quest began or stopped running. One that began and has a script waits for its first run, which the system
/// schedules; one that stopped is taken out of the schedule. The delay that play set stays: it belongs to the quest
/// and not to its running.
pub(crate) fn running_changed<E: From<QuestEvent>>(
    change: &mut Change<'_, E>,
    quest: FormId,
    on: bool,
) {
    if on {
        let has_script = quest_script(change.forms(), quest).is_some();
        if has_script {
            with_scripts(change, |scripts| {
                scripts.starts.insert(quest);
            });
        }
    } else {
        with_scripts(change, |scripts| {
            scripts.starts.remove(&quest);
            if let Some(at) = scripts.next.remove(&quest) {
                scripts.due.remove(&(at, quest));
            }
        });
    }
}

/// The delay of the script of a quest in seconds: the one that play set, or else the one of its record. A delay of 0
/// means the default, also when the record names one: claim C10 of `specs/quests/stages-and-objectives.md` and claim
/// C17 of `specs/script/language-script-types-and-blocks.md`. A negative delay does the same, which no page says: a
/// `[hypothesis]` with the request `observation:quest-script-delay`. One that is not a number means the default too.
pub(crate) fn delay_of(store: &Store<Scripts>, forms: Forms<'_>, quest: FormId) -> f32 {
    let changed = scripts(store).and_then(|scripts| scripts.changed.get(&quest));
    let record = quest_form(forms, quest).map_or(0.0, |form| form.delay);
    let seconds = changed.copied().unwrap_or(record);
    if seconds.is_finite() && seconds > 0.0 {
        seconds
    } else {
        DEFAULT_DELAY
    }
}

/// Schedules the next run of a quest for the tick `at`, and takes it out of the quests that wait for their first run.
/// A run that was scheduled already is replaced, so a quest stands in the schedule once.
pub(crate) fn schedule(scripts: &mut Scripts, quest: FormId, at: u64) {
    if let Some(was) = scripts.next.insert(quest, at) {
        scripts.due.remove(&(was, quest));
    }
    scripts.due.insert((at, quest));
    scripts.starts.remove(&quest);
}

/// The quest whose delay is over, if any: the first by tick and then by id, which is the same on every machine. It is
/// taken out of the schedule; whoever ran it schedules the next run.
pub(crate) fn pop_due(scripts: &mut Scripts, now: u64) -> Option<FormId> {
    let &(at, quest) = scripts.due.first()?;
    if at > now {
        return None;
    }
    scripts.due.remove(&(at, quest));
    scripts.next.remove(&quest);
    Some(quest)
}

/// Sets the delay of the script of a quest in seconds, as `SetQuestDelay` does when its row is built. The scheduling
/// reads this one number, the record and this store together, and a changed delay is kept in the save: claim C17 of
/// `specs/script/language-script-types-and-blocks.md`. The number is kept as it is given, also 0 and a negative one: a
/// delay of 0 means the default, not the one of the record (claim C10 of `specs/quests/stages-and-objectives.md`), and
/// what a negative one does is a `[hypothesis]` with the request `observation:quest-script-delay`. A run that is
/// scheduled already stands; the new delay counts from it on.
///
/// # Errors
///
/// Returns [`Refusal::Impossible`] when there is no such quest or the number is not finite. Nothing is changed then.
pub fn set_delay<E: From<QuestEvent>>(
    change: &mut Change<'_, E>,
    quest: FormId,
    seconds: f32,
) -> Result<(), Refusal> {
    if quest_form(change.forms(), quest).is_none() {
        return Err(no_quest(quest));
    }
    if !seconds.is_finite() {
        return Err(impossible(format!("a delay of {seconds} is not a number")));
    }
    with_scripts(change, |scripts| {
        scripts.changed.insert(quest, seconds);
    });
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Mark;
    use crate::stores::progress::mark_quest;
    use crate::testing::{Game, bare, of};
    use nvsim_core::{EventLog, EventSeq, Origin, Stores, SystemId, Tick};
    use nvsim_script::vm::rules::GAME_MODE;
    use nvsim_testkit::script::{Script, count};

    const SCRIPT: u32 = 0x20;
    const QUEST: u32 = 0x10;
    const OTHER: u32 = 0x11;

    /// A script with the block `GameMode`, and a quest that names it, with this delay and these marks in its record.
    fn game(delay: f32, marks: u8) -> Game {
        let script = Script::new()
            .int("n")
            .block(GAME_MODE, [count("n")])
            .record(SCRIPT);
        let data: Vec<u8> = [marks, 0, 0, 0]
            .into_iter()
            .chain(delay.to_le_bytes())
            .collect();
        let quest = bare(*b"QUST", QUEST)
            .sub(b"SCRI", &SCRIPT.to_le_bytes())
            .sub(b"DATA", &data);
        Game::of(&[script, quest])
    }

    /// Does something in one tick over these stores.
    fn change<T>(stores: &mut Stores, does: impl FnOnce(&mut Change<'_, QuestEvent>) -> T) -> T {
        let mut events = EventLog::new(4, EventSeq(0));
        let origin = Origin::System(SystemId("test"));
        does(&mut Change::new(stores, &mut events, Tick(1), origin))
    }

    /// What the scripts of the quests keep.
    fn kept(stores: &Stores) -> Scripts {
        stores.get(SCRIPTS).get(HOME).cloned().unwrap_or_default()
    }

    #[test]
    fn a_delay_that_play_sets_is_the_one_the_scheduling_reads() {
        let made = game(1.0, 0);
        let mut stores = made.first_stores();
        let quest = of(QUEST);
        let delay = |stores: &Stores| delay_of(stores.get(SCRIPTS), stores.forms(), quest);
        assert_eq!(delay(&stores), 1.0, "the record says 1 second");
        change(&mut stores, |change| set_delay(change, quest, 2.5)).unwrap();
        assert_eq!(delay(&stores), 2.5);
        assert_eq!(kept(&stores).changed.get(&quest), Some(&2.5));
        // 0 means the default, and not the delay of the record: claims C10 and C17. The number is kept as it was given.
        change(&mut stores, |change| set_delay(change, quest, 0.0)).unwrap();
        assert_eq!(delay(&stores), DEFAULT_DELAY);
        assert_eq!(kept(&stores).changed.get(&quest), Some(&0.0));
        // A record without a delay has the default, and so has a changed delay of 0 or less.
        let game = game(0.0, 0);
        let mut stores = game.first_stores();
        assert_eq!(delay(&stores), DEFAULT_DELAY);
        change(&mut stores, |change| set_delay(change, quest, -1.0)).unwrap();
        assert_eq!(delay(&stores), DEFAULT_DELAY);
        assert_eq!(kept(&stores).changed.get(&quest), Some(&-1.0));
    }

    #[test]
    fn a_delay_that_cannot_be_is_refused_and_changes_nothing() {
        let game = game(1.0, 0);
        let mut stores = game.first_stores();
        let quest = of(QUEST);
        let refused = change(&mut stores, |change| set_delay(change, of(0x99), 1.0));
        assert!(refused.unwrap_err().to_string().contains("no quest"));
        let refused = change(&mut stores, |change| set_delay(change, quest, f32::NAN));
        assert!(refused.unwrap_err().to_string().contains("not a number"));
        let refused = change(&mut stores, |change| {
            set_delay(change, quest, f32::INFINITY)
        });
        assert!(refused.is_err());
        assert_eq!(kept(&stores), Scripts::default());
    }

    #[test]
    fn a_quest_that_begins_running_waits_for_its_first_run() {
        let game = game(1.0, 0);
        let mut stores = game.first_stores();
        let quest = of(QUEST);
        let (mark, on) = (Mark::Running, true);
        change(&mut stores, |change| {
            mark_quest(change, quest, mark, on).unwrap();
        });
        assert_eq!(kept(&stores).starts, [quest].into());
        // Stopped again, it is taken out of everything.
        change(&mut stores, |change| {
            with_scripts(change, |scripts| schedule(scripts, quest, 99));
        });
        let (mark, on) = (Mark::Running, false);
        change(&mut stores, |change| {
            mark_quest(change, quest, mark, on).unwrap();
        });
        assert_eq!(kept(&stores), Scripts::default());
    }

    #[test]
    fn a_quest_without_a_script_waits_for_no_run() {
        let script = Script::new()
            .int("n")
            .block(GAME_MODE, [count("n")])
            .record(SCRIPT);
        let quest = bare(*b"QUST", QUEST).sub(b"DATA", &[0, 0]);
        let game = Game::of(&[script, quest]);
        let mut stores = game.first_stores();
        let (mark, on) = (Mark::Running, true);
        change(&mut stores, |change| {
            mark_quest(change, of(QUEST), mark, on).unwrap();
        });
        assert_eq!(kept(&stores), Scripts::default());
    }

    #[test]
    fn a_quest_that_runs_from_the_start_waits_for_its_first_run() {
        // The mark Start Game Enabled is bit 0 of the flags.
        let game = game(1.0, 1);
        let stores = game.first_stores();
        assert_eq!(kept(&stores).starts, [of(QUEST)].into());
    }

    #[test]
    fn the_schedule_keeps_one_run_per_quest_in_the_order_of_the_ids() {
        let mut scripts = Scripts::default();
        let (one, other) = (of(QUEST), of(OTHER));
        schedule(&mut scripts, one, 10);
        schedule(&mut scripts, other, 10);
        // A run that is scheduled again replaces the one that stood.
        schedule(&mut scripts, one, 20);
        assert_eq!(scripts.next.get(&one), Some(&20));
        assert_eq!(scripts.due.len(), 2);
        assert_eq!(pop_due(&mut scripts, 9), None);
        assert_eq!(pop_due(&mut scripts, 10), Some(other));
        assert_eq!(pop_due(&mut scripts, 10), None);
        assert_eq!(pop_due(&mut scripts, 20), Some(one));
        assert_eq!(pop_due(&mut scripts, 20), None);
        assert_eq!(scripts, Scripts::default());
        // A quest that waits for its first run is taken out of that set by scheduling it.
        scripts.starts.insert(one);
        schedule(&mut scripts, one, 30);
        assert!(scripts.starts.is_empty());
    }
}
