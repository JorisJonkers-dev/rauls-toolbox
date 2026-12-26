// SPDX-License-Identifier: GPL-3.0-only

//! What a plugin says about a line of dialogue.

use nvdata_records::Value;
use nvdata_resolve::FormId;
use nvsim_conditions::Condition;
use nvsim_core::{Form, FormError, FormKind, FormKinds, FormRecord};
use nvsim_quests::Text;

const DATA: [u8; 4] = *b"DATA";
const QUEST: [u8; 4] = *b"QSTI";
const PREVIOUS: [u8; 4] = *b"PNAM";
const RESPONSE: [u8; 4] = *b"TRDT";
const RESPONSE_TEXT: [u8; 4] = *b"NAM1";
const CHOICE: [u8; 4] = *b"TCLT";
const PROMPT: [u8; 4] = *b"RNAM";
const DIFFICULTY: [u8; 4] = *b"DNAM";
const PROGRAM: [u8; 4] = *b"SCDA";
const END_SCRIPT: [u8; 4] = *b"NEXT";

/// The marks of a line that the rules here know: claim C22 of `specs/dialogue/conditions-and-topics.md`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u16)]
pub enum LineMark {
    /// The conversation ends after it.
    Goodbye = 0x1,
    /// One of the lines from here to the one with [`LineMark::RandomEnd`] is drawn.
    Random = 0x2,
    /// It is said once.
    SayOnce = 0x4,
    /// Its end script runs when it begins.
    RunImmediately = 0x8,
    /// The last of the lines from which one is drawn.
    RandomEnd = 0x20,
    /// It is said when the player succeeds in a challenge.
    SpeechChallenge = 0x80,
}

/// One answer to a topic.
#[derive(Debug, Clone, PartialEq)]
pub struct Line {
    /// The quest that it belongs to: claim C17.
    pub quest: FormId,
    /// The topic that it answers. Its record is a child of it: claim C11 of
    /// `specs/esm/group-hierarchy.md`.
    pub topic: Option<FormId>,
    /// The line before it in its topic, when its plugin names one.
    pub previous: Option<FormId>,
    marks: u16,
    /// What has to hold for it to be said.
    pub conditions: Vec<Condition>,
    /// What is said, one after the other, in the order of the numbers: claim C32.
    pub responses: Vec<Text>,
    /// The topics that the player can choose from after it: claim C23.
    pub choices: Vec<FormId>,
    /// What the player says to get it: claim C25.
    pub prompt: Option<Text>,
    /// How hard the challenge is, from 1 to 5: claim C33. A line without one has 0.
    pub difficulty: u8,
    /// Whether it has a script that runs when it begins: claim C30.
    pub has_begin_script: bool,
    /// Whether it has one that runs when it ends.
    pub has_end_script: bool,
}

impl Line {
    /// Whether it has this mark.
    #[must_use]
    pub const fn has(&self, mark: LineMark) -> bool {
        self.marks & mark as u16 != 0
    }
}

impl Form for Line {
    const KIND: FormKind = FormKind::new(*b"INFO");

    /// A line without a quest is left out, because nobody can say when it counts.
    fn from_record(record: &FormRecord<'_>) -> Result<Self, FormError> {
        let form = |name, value: &Value| record.form_id(name, value);
        let data = record.value(DATA)?;
        let flags = |name| match data.as_ref().and_then(|data| data.field(name)) {
            Some(Value::Flags { value, .. }) => u16::try_from(*value).unwrap_or_default(),
            _ => 0,
        };
        let mut responses: Vec<(u64, Text)> = Vec::new();
        let mut choices = Vec::new();
        let mut scripts = [false; 2];
        let mut ends = false;
        for subrecord in record.subrecords() {
            let name = subrecord.sig;
            match name {
                RESPONSE => {
                    let value = record.decode(subrecord)?;
                    let Some(Value::Unsigned(number)) = value.field("response_number") else {
                        return Err(wrong(name, "has no number"));
                    };
                    responses.push((*number, Text::default()));
                }
                RESPONSE_TEXT => {
                    let text = Text::read(name, &record.decode(subrecord)?)?;
                    let last = responses.last_mut();
                    last.ok_or_else(|| wrong(name, "belongs to no response"))?.1 = text;
                }
                CHOICE => choices.extend(form(name, &record.decode(subrecord)?)?),
                END_SCRIPT => ends = true,
                PROGRAM => scripts[usize::from(ends)] |= !subrecord.data.is_empty(),
                _ => {}
            }
        }
        responses.sort_by_key(|(number, _)| *number);
        let quest = form(QUEST, &record.need(QUEST)?)?;
        let previous = record.value(PREVIOUS)?;
        let previous = previous.map(|value| form(PREVIOUS, &value)).transpose()?;
        Ok(Self {
            quest: quest.ok_or_else(|| wrong(QUEST, "names no quest"))?,
            topic: record.topic(),
            previous: previous.flatten(),
            marks: flags("flags1") | flags("flags2") << 8,
            conditions: Condition::all(record)?,
            responses: responses.into_iter().map(|(_, text)| text).collect(),
            choices,
            prompt: Text::of(record, PROMPT)?,
            difficulty: match record.value(DIFFICULTY)? {
                Some(Value::Enum {
                    raw: raw @ 0..=5, ..
                }) => u8::try_from(raw).unwrap_or_default(),
                None => 0,
                Some(_) => return Err(wrong(DIFFICULTY, "is a difficulty that there is not")),
            },
            has_begin_script: scripts[0],
            has_end_script: scripts[1],
        })
    }
}

fn wrong(subrecord: [u8; 4], reason: &str) -> FormError {
    FormError::Value {
        subrecord,
        reason: reason.to_owned(),
    }
}

/// Adds the kinds of this file. The build calls it.
pub fn register(kinds: &mut FormKinds) {
    kinds.add::<Line>();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{Acts, GREETING, Game, line, of, scripts, topic};
    use nvdata_testkit::plugin_file::{GroupSpec, PluginFile, RecordSpec};
    use nvsim_core::{FormTable, Forms};
    use nvsim_testkit::{Plugins, schema};

    fn response(line: RecordSpec, number: u8, text: &str) -> RecordSpec {
        let mut data = [0; 20];
        data[12] = number;
        line.sub(b"TRDT", &data).sub(b"NAM1", text.as_bytes())
    }

    #[test]
    fn a_line_has_its_texts_in_order_and_its_scripts() {
        let first = response(response(line(GREETING + 1, 0x2001), 2, "two\0"), 1, "one\0");
        let long = format!("{}\0", "x".repeat(10_000));
        let second = response(line(GREETING + 2, 0), 1, &long);
        let third = line(GREETING + 3, 0)
            .sub(b"SCHR", &[0; 20])
            .sub(b"NEXT", &[]);
        let third = third.sub(b"SCHR", &[0; 20]).sub(b"SCDA", &[1]);
        let game = Game::of(&[scripts(first), second, third], Acts::new());
        let form = |place| {
            game.stores()
                .forms()
                .get::<Line>(of(GREETING + place))
                .unwrap()
        };
        let texts: Vec<_> = form(1).responses.iter().map(Text::as_str).collect();
        assert_eq!(texts, ["one", "two"]);
        assert!(form(1).has(LineMark::Goodbye) && !form(1).has(LineMark::Random));
        assert_eq!(
            (form(1).has_begin_script, form(1).has_end_script),
            (true, true)
        );
        assert_eq!(
            (form(3).has_begin_script, form(3).has_end_script),
            (false, true)
        );
        assert_eq!(form(2).responses[0].as_str().len(), Text::LONGEST);
        assert!(form(2).responses[0].is_cut());
    }

    #[test]
    fn a_line_has_the_topic_whose_child_its_record_is() {
        let children = GroupSpec::new(7, GREETING.to_le_bytes());
        let topics = GroupSpec::top(b"DIAL").record(topic(GREETING, false, 0.0));
        let topics = topics.group(children.record(line(GREETING + 1, 0)));
        let nowhere = GroupSpec::top(b"INFO").record(line(GREETING + 2, 0));
        let file = PluginFile::new().group(topics).group(nowhere);
        let plugins = Plugins::from_files(&[("Base.esm", file)]);
        let mut kinds = FormKinds::new();
        crate::forms::register(&mut kinds);
        let (order, records) = (plugins.order(), plugins.records());
        let open = |plugin: &_| plugins.open(plugin);
        let table = FormTable::build(&kinds, order, records, schema(), open);
        let (table, _) = table.unwrap();
        let topic = |local| Forms::new(&table).get::<Line>(of(local)).unwrap().topic;
        let found = [1, 2].map(|place| topic(GREETING + place));
        assert_eq!(found, [Some(of(GREETING)), None]);
    }

    #[test]
    fn a_damaged_line_is_left_out_and_the_others_are_there() {
        let bare = RecordSpec::new(b"INFO", GREETING + 1);
        let records = [
            bare.clone(),
            bare.clone().sub(b"QSTI", &[0; 4]),
            line(GREETING + 2, 0).sub(b"NAM1", b"text\0"),
            line(GREETING + 3, 0).sub(b"TRDT", &[1, 2]),
            line(GREETING + 4, 0).sub(b"CTDA", &[0; 7]),
            line(GREETING + 5, 0).sub(b"TCLT", &[1]),
            line(GREETING + 5, 0).sub(b"DNAM", &6_u32.to_le_bytes()),
            topic(0x500, false, 0.0).sub(b"PNAM", &[1]),
            line(GREETING + 6, 0),
        ];
        for damaged in 0..records.len() - 1 {
            let records = [records[damaged].clone(), line(GREETING + 6, 0)];
            let mut game = Game::of(&records, Acts::new());
            let expected = usize::from(damaged != 7);
            assert_eq!(game.problems, expected, "record {damaged}");
            game.starts(Some(1), crate::testing::SMITH).unwrap();
            assert_eq!(game.line(crate::testing::SMITH), Some(GREETING + 6));
        }
    }
}
