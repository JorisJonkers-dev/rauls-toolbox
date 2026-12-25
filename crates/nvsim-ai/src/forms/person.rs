// SPDX-License-Identifier: GPL-3.0-only

//! What a person or a creature does by himself, as a plugin has it.

use nvdata_records::Value;
use nvdata_resolve::FormId;
use nvsim_core::{Form, FormError, FormKind, FormKinds, FormRecord, Forms};

const TASK: [u8; 4] = *b"PKID";
const TEMPLATE: [u8; 4] = *b"TPLT";
const GENERAL: [u8; 4] = *b"ACBS";

/// The mark of a template for the list of tasks: `[documented]`, claim C2 of `specs/actors/tasks-of-a-person.md`.
const TASKS_OF_THE_TEMPLATE: u64 = 0x20;

/// How many templates of templates are followed. It ends a circle of them.
const TEMPLATES: usize = 16;

/// The tasks of everybody who is made from a record: `[documented]`, claims C1 and C2 of the same page. `KIND` is the
/// type of the record as a number, because Rust takes no text there.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Routine<const KIND: u32> {
    /// The tasks, in the order of the record.
    tasks: Vec<FormId>,
    /// Whose list counts in place of this one.
    template: Option<FormId>,
}

type Human = Routine<{ u32::from_be_bytes(*b"NPC_") }>;
type Creature = Routine<{ u32::from_be_bytes(*b"CREA") }>;

/// Adds the kinds of this file. The build calls it.
pub fn register(kinds: &mut FormKinds) {
    kinds.add::<Human>();
    kinds.add::<Creature>();
}

impl<const KIND: u32> Form for Routine<KIND> {
    const KIND: FormKind = FormKind::new(KIND.to_be_bytes());

    fn from_record(record: &FormRecord<'_>) -> Result<Self, FormError> {
        let named = record.subrecords().iter().filter(|sub| sub.sig == TASK);
        let tasks = named.map(|sub| record.form_id(TASK, &record.decode(sub)?));
        let tasks = tasks.collect::<Result<Vec<_>, _>>()?;
        let general = record.value(GENERAL)?;
        let marks = general.as_ref().and_then(|it| it.field("template_flags"));
        let takes_them =
            matches!(marks, Some(Value::Flags { value, .. }) if value & TASKS_OF_THE_TEMPLATE != 0);
        let template = record.value(TEMPLATE)?.filter(|_| takes_them);
        let template = template.map(|value| record.form_id(TEMPLATE, &value));
        Ok(Self {
            tasks: tasks.into_iter().flatten().collect(),
            template: template.transpose()?.flatten(),
        })
    }
}

/// The list of tasks of everybody whose record this is. Nobody has one whose record is not there.
///
/// A person whose template is no record of a person keeps his own list, because it is not decided yet whom a list of
/// levels gives.
#[must_use]
pub fn tasks(forms: Forms<'_>, base: FormId) -> &[FormId] {
    let routine = |id| {
        let human = forms.get::<Human>(id).map(|it| (&*it.tasks, it.template));
        human.or_else(|| {
            forms
                .get::<Creature>(id)
                .map(|it| (&*it.tasks, it.template))
        })
    };
    let mut found: &[FormId] = &[];
    let mut next = Some(base);
    for _ in 0..=TEMPLATES {
        let Some((tasks, template)) = next.and_then(routine) else {
            break;
        };
        found = tasks;
        next = template;
    }
    found
}

#[cfg(test)]
mod tests {
    use nvsim_testkit::id;

    use super::*;
    use crate::made::people::{person, with_template};
    use crate::testing::table;

    #[test]
    fn a_person_has_the_tasks_of_the_record_in_their_order() {
        let mut creature = person(0x11, &[0x21]);
        creature.sig = *b"CREA";
        let (table, problems) = table(&[person(0x10, &[0x22, 0x21, 0, 0x22]), creature]);
        assert_eq!(problems, [""; 0]);
        let of = |base| tasks(Forms::new(&table), id(0, base));
        assert_eq!(of(0x10), [0x22, 0x21, 0x22].map(|task| id(0, task)));
        assert_eq!(of(0x11), [id(0, 0x21)]);
        assert_eq!(of(0x12), []);
    }

    #[test]
    fn a_person_takes_the_tasks_of_the_template_when_the_mark_says_so() {
        let records = [
            person(0x10, &[0x21]),
            with_template(person(0x11, &[0x22]), 0x10, 0x20),
            with_template(person(0x12, &[0x23]), 0x11, 0x20),
            // All marks but this one.
            with_template(person(0x13, &[0x24]), 0x10, 0x3df),
            // Its template is no person.
            with_template(person(0x14, &[0x25]), 0x99, 0x20),
            // Two that are the template of each other.
            with_template(person(0x15, &[0x26]), 0x16, 0x20),
            with_template(person(0x16, &[0x27]), 0x15, 0x20),
        ];
        let (table, problems) = table(&records);
        assert_eq!(problems, [""; 0]);
        let of = |base| tasks(Forms::new(&table), id(0, base));
        let expected = [
            (0x11, 0x21),
            (0x12, 0x21),
            (0x13, 0x24),
            (0x14, 0x25),
            (0x15, 0x26),
        ];
        for (base, task) in expected {
            assert_eq!(of(base), [id(0, task)], "{base:x}");
        }
    }
}
