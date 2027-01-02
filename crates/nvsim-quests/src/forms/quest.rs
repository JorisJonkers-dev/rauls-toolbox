// SPDX-License-Identifier: GPL-3.0-only

//! What a plugin says about a quest.

use std::collections::BTreeMap;

use nvdata_records::Value;
use nvdata_resolve::FormId;
use nvsim_conditions::Condition;
use nvsim_core::{Form, FormError, FormKind, FormKinds, FormRecord, Forms};

use crate::{Mark, Marks, Text};

const NAME: [u8; 4] = *b"FULL";
const DATA: [u8; 4] = *b"DATA";
const STAGE: [u8; 4] = *b"INDX";
const ENTRY: [u8; 4] = *b"QSDT";
const ENTRY_TEXT: [u8; 4] = *b"CNAM";
const SCRIPT: [u8; 4] = *b"SCHR";
const PROGRAM: [u8; 4] = *b"SCDA";
const OBJECTIVE: [u8; 4] = *b"QOBJ";
const OBJECTIVE_TEXT: [u8; 4] = *b"NNAM";
const TARGET: [u8; 4] = *b"QSTA";

/// The marks of the record: claim C3.
const STARTS: u64 = 1;
const REPEATS_TOPICS: u64 = 4;
const REPEATS_STAGES: u64 = 8;
/// The marks of an entry of a stage.
const COMPLETES: u64 = 1;
const FAILS: u64 = 2;
/// The mark of a target.
const IGNORES_LOCKS: u64 = 1;

/// A quest as its plugin has it. The claims are those of `specs/quests/stages-and-objectives.md`.
///
/// The next quest that an entry can name is not read, because no page says what it does.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Quest {
    /// Its name for the player.
    pub name: Option<Text>,
    /// The marks with which it is met.
    pub marks: Marks,
    /// From 0 to 255: whose lines are said first.
    pub priority: u8,
    /// The delay of its script in seconds. 0 means the default: claim C17 of
    /// `specs/script/language-script-types-and-blocks.md`.
    pub delay: f32,
    /// What has to hold for a line of the quest to be said: claim C28 of `specs/dialogue/conditions-and-topics.md`.
    pub conditions: Vec<Condition>,
    /// Its stages by number.
    pub stages: BTreeMap<i16, Vec<Entry>>,
    /// Its objectives by number.
    pub objectives: BTreeMap<i32, Goal>,
}

/// One item of a stage: claim C12.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Entry {
    /// What has to hold for it to count.
    pub conditions: Vec<Condition>,
    /// Its text. The original never shows it: claim C18.
    pub text: Option<Text>,
    /// The place of its script among those of the stage, when it has a program. `nvdata_script::unit::UnitOwner` counts
    /// in the same way.
    pub script: Option<u32>,
    /// Whether it completes the quest.
    pub completes: bool,
    /// Whether it fails the quest.
    pub fails: bool,
}

/// An objective: claim C21.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Goal {
    /// Its text.
    pub text: Option<Text>,
    /// Where it leads.
    pub targets: Vec<Target>,
}

/// A target of an objective: claim C26.
#[derive(Debug, Clone, PartialEq)]
pub struct Target {
    /// The placed object or person.
    pub reference: FormId,
    /// Whether the marker on the compass ignores locks.
    pub ignores_locks: bool,
    /// What has to hold for the marker to be there.
    pub conditions: Vec<Condition>,
}

/// What the subrecord before belongs to.
enum Part {
    Head,
    Stage(i16),
    Entry(i16),
    Objective(i32),
    Target(i32),
}

impl Form for Quest {
    const KIND: FormKind = FormKind::new(*b"QUST");

    /// The subrecords of a stage, an entry, an objective and a target follow the one that begins it. That is how the
    /// public description of the record lists them.
    fn from_record(record: &FormRecord<'_>) -> Result<Self, FormError> {
        let (marks, priority, delay) = head(record)?;
        let mut quest = Self {
            name: Text::of(record, NAME)?,
            marks,
            priority,
            delay,
            ..Self::default()
        };
        let mut part = Part::Head;
        // How many scripts the stage has so far.
        let mut scripts = 0;
        for subrecord in record.subrecords() {
            let name = subrecord.sig;
            let value = || record.decode(subrecord);
            match name {
                STAGE => {
                    let stage = number(name, &value()?)?;
                    if quest.stages.insert(stage, Vec::new()).is_some() {
                        return Err(wrong(name, &format!("begins the stage {stage} again")));
                    }
                    scripts = 0;
                    part = Part::Stage(stage);
                }
                ENTRY => {
                    let (Part::Stage(stage) | Part::Entry(stage)) = part else {
                        return Err(astray(name));
                    };
                    let marks = flags(Some(&value()?));
                    let entries = quest.stages.entry(stage).or_default();
                    entries.push(Entry {
                        completes: marks & COMPLETES != 0,
                        fails: marks & FAILS != 0,
                        ..Entry::default()
                    });
                    part = Part::Entry(stage);
                }
                OBJECTIVE => {
                    let goal = number(name, &value()?)?;
                    if quest.objectives.insert(goal, Goal::default()).is_some() {
                        return Err(wrong(name, &format!("begins the objective {goal} again")));
                    }
                    part = Part::Objective(goal);
                }
                TARGET => {
                    let (Part::Objective(goal) | Part::Target(goal)) = part else {
                        return Err(astray(name));
                    };
                    let target = Target::read(record, &value()?)?;
                    quest
                        .objectives
                        .entry(goal)
                        .or_default()
                        .targets
                        .push(target);
                    part = Part::Target(goal);
                }
                Condition::SUBRECORD => {
                    let condition = Condition::read(record, &value()?)?;
                    let list = match part {
                        Part::Head => Some(&mut quest.conditions),
                        Part::Entry(_) => quest.entry(&part).map(|entry| &mut entry.conditions),
                        Part::Target(number) => {
                            let goal = quest.objectives.get_mut(&number);
                            let target = goal.and_then(|goal| goal.targets.last_mut());
                            target.map(|target| &mut target.conditions)
                        }
                        Part::Stage(_) | Part::Objective(_) => None,
                    };
                    list.ok_or_else(|| astray(name))?.push(condition);
                }
                ENTRY_TEXT => {
                    let text = Text::read(name, &value()?)?;
                    let entry = quest.entry(&part).ok_or_else(|| astray(name))?;
                    entry.text = Some(text);
                }
                OBJECTIVE_TEXT => {
                    let Part::Objective(number) = part else {
                        return Err(astray(name));
                    };
                    let text = Text::read(name, &value()?)?;
                    quest.objectives.entry(number).or_default().text = Some(text);
                }
                SCRIPT => scripts += 1,
                PROGRAM if !subrecord.data.is_empty() && scripts > 0 => {
                    let entry = quest.entry(&part).ok_or_else(|| astray(name))?;
                    entry.script = Some(scripts - 1);
                }
                _ => {}
            }
        }
        Ok(quest)
    }
}

impl Quest {
    fn entry(&mut self, part: &Part) -> Option<&mut Entry> {
        let Part::Entry(stage) = part else {
            return None;
        };
        self.stages.get_mut(stage)?.last_mut()
    }
}

impl Target {
    fn read(record: &FormRecord<'_>, value: &Value) -> Result<Self, FormError> {
        let reference = value.field("target");
        let reference = reference.map(|id| record.form_id(TARGET, id)).transpose()?;
        let reference = reference.flatten();
        Ok(Self {
            reference: reference.ok_or_else(|| wrong(TARGET, "names no object"))?,
            ignores_locks: flags(value.field("flags")) & IGNORES_LOCKS != 0,
            conditions: Vec::new(),
        })
    }
}

/// The number of a stage or of an objective.
fn number<T: TryFrom<i64>>(name: [u8; 4], value: &Value) -> Result<T, FormError> {
    let number = match value {
        Value::Signed(number) => T::try_from(*number).ok(),
        _ => None,
    };
    number.ok_or_else(|| wrong(name, "holds a number that is too large"))
}

/// The marks, the priority and the delay of the script that the subrecord DATA gives. A delay of 0 means the
/// default: claim C17 of `specs/script/language-script-types-and-blocks.md`.
fn head(record: &FormRecord<'_>) -> Result<(Marks, u8, f32), FormError> {
    let data = record.value(DATA)?;
    let marks = data.as_ref().map_or(0, |data| flags(data.field("flags")));
    let own = [
        (STARTS, Mark::Running),
        (STARTS, Mark::StartsAtReset),
        (REPEATS_TOPICS, Mark::RepeatsTopics),
        (REPEATS_STAGES, Mark::RepeatsStages),
    ];
    let own = own.into_iter().filter(|(bit, _)| marks & bit != 0);
    let priority = data
        .as_ref()
        .map_or(0, |data| flags(data.field("priority")));
    let delay = data
        .as_ref()
        .map_or(0.0, |data| seconds(data.field("quest_delay")));
    let marks = own.map(|(_, mark)| mark).collect();
    let priority = u8::try_from(priority).unwrap_or(u8::MAX);
    Ok((marks, priority, delay))
}

fn flags(value: Option<&Value>) -> u64 {
    match value {
        Some(Value::Flags { value, .. } | Value::Unsigned(value)) => *value,
        _ => 0,
    }
}

/// A number of seconds in a record. One that is not there or not a number is 0, which means the default.
fn seconds(value: Option<&Value>) -> f32 {
    match value {
        Some(Value::Float32(number)) => *number,
        _ => 0.0,
    }
}

fn wrong(subrecord: [u8; 4], reason: &str) -> FormError {
    FormError::Value {
        subrecord,
        reason: reason.to_owned(),
    }
}

fn astray(subrecord: [u8; 4]) -> FormError {
    wrong(subrecord, "stands where it belongs to nothing")
}

/// Adds the kinds of this file. The build calls it.
pub fn register(kinds: &mut FormKinds) {
    kinds.add::<Quest>();
}

/// The quest with this id.
pub(crate) fn quest(forms: Forms<'_>, id: FormId) -> Option<&Quest> {
    forms.get::<Quest>(id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{Game, asks, bare, of, says, target};
    use nvdata_testkit::plugin_file::RecordSpec;

    const QUEST: u32 = 0x10;

    fn script(record: RecordSpec, bytes: &[u8]) -> RecordSpec {
        record.sub(b"SCHR", &[0; 20]).sub(b"SCDA", bytes)
    }

    #[test]
    fn a_record_gives_its_stages_entries_objectives_and_targets() {
        let record = bare(*b"QUST", QUEST)
            .sub(b"FULL", b"made up\0")
            // The delay of 2.5 seconds follows the flags, the priority and two unused bytes.
            .sub(b"DATA", &[1 | 8, 60, 0, 0, 0, 0, 0x20, 0x40])
            .sub(b"CTDA", &says(true))
            .sub(b"INDX", &10_i16.to_le_bytes())
            .sub(b"QSDT", &[0]);
        let record = script(record, &[])
            .sub(b"QSDT", &[1])
            .sub(b"CTDA", &says(false))
            .sub(b"CNAM", b"one\0");
        let record = script(record, &[1, 2])
            .sub(b"INDX", &(-1_i16).to_le_bytes())
            .sub(b"QSDT", &[2]);
        let record = script(record, &[1])
            .sub(b"QOBJ", &300_i32.to_le_bytes())
            .sub(b"NNAM", b"go\0")
            .sub(b"QSTA", &target(0x20, 1))
            .sub(b"CTDA", &asks(2, 5.0))
            .sub(b"QSTA", &target(0x21, 0));
        let game = Game::of(&[record]);
        assert!(game.problems.is_empty(), "{:?}", game.problems);
        let quest = quest(game.stores().forms(), of(QUEST)).unwrap();
        assert_eq!(quest.name.as_ref().unwrap().as_str(), "made up");
        let marks = [Mark::Running, Mark::StartsAtReset, Mark::RepeatsStages];
        assert_eq!(quest.marks, marks.into_iter().collect());
        assert_eq!((quest.priority, quest.conditions.len()), (60, 1));
        assert_eq!(quest.delay, 2.5);
        let [first, second] = &quest.stages[&10][..] else {
            panic!("two entries");
        };
        assert_eq!(
            first,
            &Entry::default(),
            "a script without a program is none"
        );
        assert_eq!(second.text.as_ref().unwrap().as_str(), "one");
        assert_eq!((second.script, second.completes), (Some(1), true));
        assert_eq!((second.conditions.len(), second.fails), (1, false));
        let last = &quest.stages[&-1][0];
        assert_eq!((last.script, last.fails), (Some(0), true));
        let goal = &quest.objectives[&300];
        assert_eq!(goal.text.as_ref().unwrap().as_str(), "go");
        let of_target = |target: &Target| (target.reference, target.conditions.len());
        let targets: Vec<_> = goal.targets.iter().map(of_target).collect();
        assert_eq!(targets, [(of(0x20), 1), (of(0x21), 0)]);
        assert!(goal.targets[0].ignores_locks && !goal.targets[1].ignores_locks);
    }

    #[test]
    fn a_damaged_quest_is_left_out_with_the_reason_and_the_others_are_there() {
        let quest = |local| bare(*b"QUST", local);
        let stage = 1_i16.to_le_bytes();
        let goal = 1_i32.to_le_bytes();
        let damaged = [
            (quest(1).sub(b"QSDT", &[0]), "QSDT stands where"),
            (
                quest(2).sub(b"INDX", &stage).sub(b"CTDA", &says(true)),
                "CTDA stands",
            ),
            (
                quest(3).sub(b"INDX", &stage).sub(b"INDX", &stage),
                "begins the stage 1 again",
            ),
            (
                quest(4).sub(b"QOBJ", &goal).sub(b"QOBJ", &goal),
                "the objective 1 again",
            ),
            (quest(5).sub(b"QSTA", &target(0x20, 0)), "QSTA stands where"),
            (
                quest(6).sub(b"QOBJ", &goal).sub(b"QSTA", &target(0, 0)),
                "names no object",
            ),
            (quest(7).sub(b"INDX", &[1]), "INDX"),
            (quest(8).sub(b"NNAM", b"a\0"), "NNAM stands where"),
            (quest(9).sub(b"CNAM", b"a\0"), "CNAM stands where"),
        ];
        let (mut records, told): (Vec<_>, Vec<_>) = damaged.into_iter().unzip();
        records.push(quest(QUEST));
        let game = Game::of(&records);
        assert_eq!(game.problems.len(), told.len());
        for (problem, told) in game.problems.iter().zip(told) {
            assert!(problem.to_string().contains(told), "{problem}");
        }
        assert!(super::quest(game.stores().forms(), of(QUEST)).is_some());
    }
}
