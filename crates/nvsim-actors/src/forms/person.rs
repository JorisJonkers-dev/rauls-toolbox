// SPDX-License-Identifier: GPL-3.0-only

//! What a plugin says about a person.

use nvdata_records::Value;
use nvdata_resolve::FormId;
use nvsim_core::{Form, FormError, FormKind, FormKinds, FormRecord, Forms};
use nvsim_world::forms::reference::ReferenceForm;

use crate::ActorValue;
use crate::forms::placed::Placed;

const ACBS: [u8; 4] = *b"ACBS";
const DATA: [u8; 4] = *b"DATA";
const DNAM: [u8; 4] = *b"DNAM";
const AIDT: [u8; 4] = *b"AIDT";
const TEMPLATE: [u8; 4] = *b"TPLT";

/// Every value that has a field of its own in the record, with the subrecord and the path to it `[documented]`: the
/// layout `npc_` of `nvdata-records`, claims C1 and C2 for the attributes and the skills, and C13 for health.
const FIELDS: [(ActorValue, [u8; 4], &str); 31] = [
    (ActorValue::HEALTH, DATA, "base_health"),
    (ActorValue::STRENGTH, DATA, "attributes.strength"),
    (ActorValue::PERCEPTION, DATA, "attributes.perception"),
    (ActorValue::ENDURANCE, DATA, "attributes.endurance"),
    (ActorValue::CHARISMA, DATA, "attributes.charisma"),
    (ActorValue::INTELLIGENCE, DATA, "attributes.intelligence"),
    (ActorValue::AGILITY, DATA, "attributes.agility"),
    (ActorValue::LUCK, DATA, "attributes.luck"),
    (ActorValue::BARTER, DNAM, "skill_values.barter"),
    (ActorValue::BIG_GUNS, DNAM, "skill_values.big_guns"),
    (
        ActorValue::ENERGY_WEAPONS,
        DNAM,
        "skill_values.energy_weapons",
    ),
    (ActorValue::EXPLOSIVES, DNAM, "skill_values.explosives"),
    (ActorValue::LOCKPICK, DNAM, "skill_values.lockpick"),
    (ActorValue::MEDICINE, DNAM, "skill_values.medicine"),
    (
        ActorValue::MELEE_WEAPONS,
        DNAM,
        "skill_values.melee_weapons",
    ),
    (ActorValue::REPAIR, DNAM, "skill_values.repair"),
    (ActorValue::SCIENCE, DNAM, "skill_values.science"),
    (ActorValue::GUNS, DNAM, "skill_values.guns"),
    (ActorValue::SNEAK, DNAM, "skill_values.sneak"),
    (ActorValue::SPEECH, DNAM, "skill_values.speech"),
    (ActorValue::SURVIVAL, DNAM, "skill_values.survival"),
    (ActorValue::UNARMED, DNAM, "skill_values.unarmed"),
    (ActorValue::FATIGUE, ACBS, "fatigue"),
    (ActorValue::SPEED_MULTIPLIER, ACBS, "speed_multiplier"),
    (ActorValue::KARMA, ACBS, "karma"),
    (ActorValue::AGGRESSION, AIDT, "aggression"),
    (ActorValue::CONFIDENCE, AIDT, "confidence"),
    (ActorValue::ENERGY, AIDT, "energy_level"),
    (ActorValue::RESPONSIBILITY, AIDT, "responsibility"),
    (ActorValue::MOOD, AIDT, "mood"),
    (ActorValue::ASSISTANCE, AIDT, "assistance"),
];

/// The marks of a record that say what comes from the template `[documented]`: claim C17 of
/// `specs/script/jip-actors-1.md`, and the layout `npc_`.
const TAKES_STATS: u64 = 2;
const TAKES_AI: u64 = 16;

/// How many templates of templates are followed. A circle of them ends here.
const LONGEST_CHAIN: usize = 64;

/// What the record of a person (`NPC_`) says that a rule needs: the values that have a field in it, and from whom they
/// come instead.
#[derive(Debug, Clone, PartialEq)]
pub struct Person {
    /// In the order of [`FIELDS`]. What the record lacks is 0.
    numbers: [f32; FIELDS.len()],
    template: Option<FormId>,
    takes: u64,
}

impl Form for Person {
    const KIND: FormKind = FormKind::new(*b"NPC_");

    fn from_record(record: &FormRecord<'_>) -> Result<Self, FormError> {
        let mut parts = Vec::new();
        for name in [ACBS, DATA, DNAM, AIDT] {
            if let Some(value) = record.value(name)? {
                parts.push((name, value));
            }
        }
        let field = |name: [u8; 4], path: &str| {
            let (_, whole) = parts.iter().find(|(of, _)| *of == name)?;
            path.split('.')
                .try_fold(whole, |value, name| value.field(name))
        };
        let numbers = FIELDS.map(|(_, name, path)| field(name, path).and_then(number));
        let template = record.value(TEMPLATE)?;
        let template = template.map(|value| record.form_id(TEMPLATE, &value));
        Ok(Self {
            numbers: numbers.map(Option::unwrap_or_default),
            template: template.transpose()?.flatten(),
            takes: match field(ACBS, "template_flags") {
                Some(Value::Flags { value, .. }) => *value,
                _ => 0,
            },
        })
    }
}

/// A number of a record. One that is infinite or no number at all counts as none.
fn number(value: &Value) -> Option<f32> {
    // Only a base health above 16,777,216 has more digits than an `f32` holds.
    #[allow(clippy::cast_precision_loss)]
    let number = match value {
        Value::Unsigned(number) => *number as f32,
        Value::Signed(number) | Value::Enum { raw: number, .. } => *number as f32,
        Value::Float32(number) => *number,
        _ => return None,
    };
    // Adding 0 makes 0 of -0.
    number.is_finite().then_some(number + 0.0)
}

/// Adds the kinds of this file. The build calls it.
pub fn register(kinds: &mut FormKinds) {
    kinds.add::<Person>();
    kinds.add::<Configuration>();
}

/// The mark of a creature that cannot open doors: bit 22 of the flags of its configuration, `[documented]` as claim C8
/// of `specs/world/doors-in-place.md` (and claim C29 of `specs/world/ground-for-paths.md`).
const CANNOT_OPEN_DOORS: u64 = 0x40_0000;

/// The configuration of the record of a creature (`CREA`), as far as this asks of it: whether it has the mark that says
/// that it cannot open doors. It is a form of its own, so that a damaged record leaves out the mark alone.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Configuration(bool);

impl Form for Configuration {
    const KIND: FormKind = FormKind::new(*b"CREA");

    fn from_record(record: &FormRecord<'_>) -> Result<Self, FormError> {
        let cannot = match record.value(ACBS)? {
            Some(value) => match value.field("flags") {
                Some(Value::Flags { value, .. }) => value & CANNOT_OPEN_DOORS != 0,
                _ => false,
            },
            None => false,
        };
        Ok(Self(cannot))
    }
}

/// Whether the record of who somebody is says that they open doors. A creature with the mark 0x400000 cannot
/// (`[documented]`, claim C8 of `specs/world/doors-in-place.md`); everybody else can, also a creature whose record is
/// damaged or not there, for want of a page that says the other thing of such a one.
#[must_use]
pub fn opens_doors(forms: Forms<'_>, base: FormId) -> bool {
    !forms
        .get::<Configuration>(base)
        .is_some_and(|Configuration(cannot)| *cannot)
}

/// Whether the record of a person has a field for this value.
pub(crate) fn has_field(value: ActorValue) -> bool {
    FIELDS.iter().any(|(of, ..)| *of == value)
}

/// The record of somebody in the world: that of the base form that a reference made in play has, as the body of a player
/// does, or that of a person whom a plugin put there. Everything else in the world is nobody.
pub(crate) fn record_of(forms: Forms<'_>, person: FormId) -> Option<&Person> {
    let made = forms.get::<ReferenceForm>(person).map(|form| form.base);
    let base = made.or_else(|| Some(forms.get::<Placed>(person)?.base));
    forms.get(base?)
}

impl Person {
    /// The number of a value that has a field in the record of a person, and nothing for any other value.
    ///
    /// A person whose record has a template and the mark for this kind of value takes it from there, and from the template
    /// of the template when that one has the mark too. That there is such a mark for the stats and one for the AI data is
    /// `[documented]`. That the first covers everything of `ACBS`, `DATA` and `DNAM` here, and the second everything of
    /// `AIDT`, is a `[hypothesis]`: reading the base values of a person with one of the two marks alone, whose template
    /// has another number in every field, would decide it.
    ///
    /// A template that is a list of people gives one who is drawn (claim C22 of `specs/inventory/leveled-lists.md`).
    /// Nobody draws yet, so such a person has the numbers of their own record.
    pub(crate) fn recorded(&self, forms: Forms<'_>, value: ActorValue) -> Option<f32> {
        let at = FIELDS.iter().position(|(of, ..)| *of == value)?;
        let is_ai = FIELDS[at].1 == AIDT;
        let mark = if is_ai { TAKES_AI } else { TAKES_STATS };
        let mut person = self;
        for _ in 0..LONGEST_CHAIN {
            let template = person.template.filter(|_| person.takes & mark != 0);
            match template.and_then(|template| forms.get::<Self>(template)) {
                Some(template) => person = template,
                None => return Some(person.numbers[at]),
            }
        }
        // The templates go in a circle.
        Some(self.numbers[at])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::values::testing::{Figure, World, id, placed};
    use nvdata_testkit::plugin_file::RecordSpec;

    /// The number of this value in the record with this id, with its templates.
    fn recorded(world: &World, local: u32, value: ActorValue) -> Option<f32> {
        let forms = world.stores.forms();
        let person = forms.get::<Person>(id(local)).unwrap();
        person.recorded(forms, value)
    }

    #[test]
    fn a_creature_with_the_mark_that_it_cannot_open_doors_says_so() {
        // The configuration of a creature: the flags, then the fields that follow them.
        let figure = |local: u32, mark: u32| {
            let mut bytes = mark.to_le_bytes().to_vec();
            bytes.extend([0; 20]);
            RecordSpec::new(b"CREA", local).sub(&ACBS, &bytes)
        };
        let world = World::of(&[figure(0x10, 0x40_0000), figure(0x11, 0)]);
        let forms = world.stores.forms();
        assert!(!opens_doors(forms, id(0x10)));
        assert!(opens_doors(forms, id(0x11)));
        // What nobody knows opens doors.
        assert!(opens_doors(forms, id(0x12)));
    }

    /// C1, C2 and C13: seven attributes and the skills have a byte each, and health has a field.
    #[test]
    fn c1_c2_c13_every_field_of_the_record_is_the_value_that_it_names() {
        let mut figure = Figure::new(0x10);
        figure.health = -70_000;
        figure.attributes = [1, 2, 3, 4, 5, 6, 7];
        figure.skills = std::array::from_fn(|at| 40 + u8::try_from(at).unwrap());
        (figure.fatigue, figure.speed, figure.karma) = (300, 125, -0.5);
        figure.ai = [1, 2, 60, 70, 7, 2];
        let world = World::of(&[figure.record()]);
        let codes = |codes: std::ops::Range<u8>| codes.map(|code| ActorValue::new(code).unwrap());
        let mut expected = vec![
            (ActorValue::HEALTH, -70_000.0),
            (ActorValue::FATIGUE, 300.0),
            (ActorValue::SPEED_MULTIPLIER, 125.0),
            (ActorValue::KARMA, -0.5),
            (ActorValue::AGGRESSION, 1.0),
            (ActorValue::CONFIDENCE, 2.0),
            (ActorValue::ENERGY, 60.0),
            (ActorValue::RESPONSIBILITY, 70.0),
            (ActorValue::MOOD, 7.0),
            (ActorValue::ASSISTANCE, 2.0),
        ];
        expected.extend(codes(5..12).zip([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0]));
        expected.extend(codes(32..46).zip((40_u8..).map(f32::from)));
        expected.sort_by_key(|(value, _)| *value);
        let read =
            ActorValue::all().filter_map(|value| Some((value, recorded(&world, 0x10, value)?)));
        assert_eq!(read.collect::<Vec<_>>(), expected);
        let named = |value| expected.iter().any(|(of, _)| *of == value);
        assert!(ActorValue::all().all(|value| has_field(value) == named(value)));
    }

    #[test]
    fn what_a_record_lacks_is_0_and_what_is_no_number_too() {
        let mut figure = Figure::new(0x11);
        figure.karma = f32::NAN;
        let world = World::of(&[RecordSpec::new(b"NPC_", 0x10), figure.record()]);
        assert_eq!(recorded(&world, 0x10, ActorValue::HEALTH), Some(0.0));
        assert_eq!(recorded(&world, 0x11, ActorValue::KARMA), Some(0.0));
    }

    #[test]
    fn a_template_gives_what_the_marks_say_through_a_chain_of_them() {
        let figure = |local: u32, number: u8, template: Option<(u32, u16)>| {
            let mut figure = Figure::new(local);
            (figure.health, figure.ai[0]) = (number.into(), number);
            figure.template = template;
            figure.record()
        };
        let world = World::of(&[
            figure(0x10, 1, None),
            // The stats of the first, the AI data of the first, both, and neither.
            figure(0x11, 2, Some((0x10, 2))),
            figure(0x12, 3, Some((0x10, 16))),
            figure(0x13, 4, Some((0x10, 18))),
            figure(0x14, 5, Some((0x10, !18))),
            // The stats of the one who has those of the first, and the AI data of that one, who has none of another.
            figure(0x15, 6, Some((0x11, 18))),
            // A list of people, and nothing at all.
            figure(0x16, 7, Some((0x20, 18))),
            figure(0x17, 8, Some((0, 18))),
            RecordSpec::new(b"LVLN", 0x20),
        ]);
        for (local, health, aggression) in [
            (0x10, 1.0, 1.0),
            (0x11, 1.0, 2.0),
            (0x12, 3.0, 1.0),
            (0x13, 1.0, 1.0),
            (0x14, 5.0, 5.0),
            (0x15, 1.0, 2.0),
            (0x16, 7.0, 7.0),
            (0x17, 8.0, 8.0),
        ] {
            let read = [ActorValue::HEALTH, ActorValue::AGGRESSION]
                .map(|value| recorded(&world, local, value));
            assert_eq!(read, [Some(health), Some(aggression)], "{local:x}");
        }
    }

    #[test]
    fn a_circle_of_templates_ends_with_the_record_where_it_began() {
        let figure = |local: u32, health: i32, template: u32| {
            let mut figure = Figure::new(local);
            (figure.health, figure.template) = (health, Some((template, 2)));
            figure.record()
        };
        let world = World::of(&[
            figure(0x10, 1, 0x11),
            figure(0x11, 2, 0x10),
            figure(0x12, 3, 0x12),
        ]);
        for (local, health) in [(0x10, 1.0), (0x11, 2.0), (0x12, 3.0)] {
            assert_eq!(recorded(&world, local, ActorValue::HEALTH), Some(health));
        }
    }

    #[test]
    fn who_is_in_the_world_has_the_record_of_the_one_they_are() {
        let mut figure = Figure::new(0x10);
        figure.health = 45;
        let world = World::of(&[
            figure.record(),
            nvsim_testkit::object(0x11),
            placed(0x20, 0x10),
            placed(0x21, 0x11),
            nvsim_testkit::placed(0x22, 0x10, [0.0; 3]),
        ]);
        let forms = world.stores.forms();
        let health = |local| record_of(forms, id(local))?.recorded(forms, ActorValue::HEALTH);
        assert_eq!([0x20, 0x22].map(health), [Some(45.0); 2]);
        // An object is nobody, wherever it is, and neither is a record itself.
        assert_eq!([0x21, 0x10, 0x11, 0x99].map(health), [None; 4]);
    }
}
