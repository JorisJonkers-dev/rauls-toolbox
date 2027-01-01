// SPDX-License-Identifier: GPL-3.0-only

//! The look in the record of a creature.

use std::sync::Arc;

use nvdata_records::Value;
use nvdata_resolve::FormId;
use nvsim_core::{Form, FormError, FormKind, FormKinds, FormRecord, Forms};

use super::read::{form, marks, model, number};
use super::whole::{Creatures, FromTemplate, TAKES_MODEL, TAKES_STATS, source};

const MARKS: [u8; 4] = *b"ACBS";
const MODEL: [u8; 4] = *b"MODL";
const MODELS: [u8; 4] = *b"NIFZ";
const SIZE: [u8; 4] = *b"BNAM";
const TEMPLATE: [u8; 4] = *b"TPLT";

/// What a creature consists of. Which subrecord holds what is `[documented]`: claim C1 of
/// `specs/actors/looks-of-a-creature.md`.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct CreatureLook {
    /// The skeleton.
    pub skeleton: Option<Arc<str>>,
    /// The models that it consists of, in the order of the record. They lie in the folder of the skeleton: claim C2.
    pub models: Vec<Arc<str>>,
    /// How large it is, where 1 is as large as its files: claim C3.
    pub size: Option<f32>,
}

impl CreatureLook {
    /// The look of the creature with this record and what comes from its templates, or nothing when it is no creature.
    ///
    /// The mark for the model gives the skeleton with its models, and the mark for the numbers the size: claim C4. `luck`
    /// says which one a list gives, as for a person.
    #[must_use]
    pub fn of(forms: Forms<'_>, base: FormId, luck: u64) -> Option<Self> {
        let part = |mark| source::<Creature>(forms, base, mark, luck);
        let (_, body) = part(TAKES_MODEL)?;
        let (_, numbers) = part(TAKES_STATS)?;
        Some(Self {
            size: numbers.look.size,
            ..body.look.clone()
        })
    }

    /// The creatures of the plugins.
    pub fn all(forms: Forms<'_>) -> impl Iterator<Item = FormId> {
        forms.ids_of::<Creature>()
    }

    /// Whether this is the record of a creature.
    #[must_use]
    pub fn is_of(forms: Forms<'_>, base: FormId) -> bool {
        forms.get::<Creature>(base).is_some()
    }
}

/// The record of a creature (`CREA`).
#[derive(Debug, Clone, PartialEq, Default)]
struct Creature {
    look: CreatureLook,
    /// Whose look it has instead, by the marks beside it.
    template: Option<FormId>,
    takes: u64,
}

impl FromTemplate for Creature {
    type List = Creatures;

    fn template(&self, mark: u64) -> Option<FormId> {
        self.template.filter(|_| self.takes & mark != 0)
    }
}

impl Form for Creature {
    const KIND: FormKind = FormKind::new(*b"CREA");

    fn from_record(record: &FormRecord<'_>) -> Result<Self, FormError> {
        let configuration = record.value(MARKS)?;
        let takes = configuration.as_ref();
        let takes = marks(takes.and_then(|value| value.field("template_flags")));
        let skeleton = model(record, MODEL)?;
        let models = match (&skeleton, record.value(MODELS)?) {
            (Some(skeleton), Some(Value::TextList(names))) => beside(skeleton, &names),
            _ => Vec::new(),
        };
        let size = number(record.value(SIZE)?.as_ref());
        Ok(Self {
            look: CreatureLook {
                skeleton,
                models,
                size: size.filter(|size| *size > 0.0),
            },
            template: form(record, TEMPLATE)?,
            takes,
        })
    }
}

/// The paths of files with these names in the folder of another one.
fn beside(path: &str, names: &[String]) -> Vec<Arc<str>> {
    let folder = path.rsplit_once(['\\', '/']);
    let folder = folder.map_or("", |(folder, _)| folder);
    let names = names.iter().filter(|name| !name.is_empty());
    names
        .map(|name| format!("{folder}\\{name}").into())
        .collect()
}

pub fn register(kinds: &mut FormKinds) {
    kinds.add::<Creature>();
}

#[cfg(test)]
mod tests {
    use nvdata_testkit::plugin_file::RecordSpec;
    use nvsim_testkit::looks::{CreatureSpec, PersonSpec, creature, person};

    use super::*;
    use crate::values::testing::{World, id};

    fn spec(folder: &str, models: &[&str], size: f32) -> CreatureSpec {
        CreatureSpec {
            skeleton: format!("made\\{folder}\\bones.nif"),
            models: models.iter().map(|name| (*name).to_owned()).collect(),
            size,
            template: None,
        }
    }

    fn look(folder: &str, models: &[&str], size: Option<f32>) -> CreatureLook {
        let path = |name: &str| format!("meshes\\made\\{folder}\\{name}").into();
        CreatureLook {
            skeleton: Some(path("bones.nif")),
            models: models.iter().map(|name| path(name)).collect(),
            size,
        }
    }

    #[test]
    fn a_creature_consists_of_the_models_beside_its_skeleton_and_a_damaged_one_is_named() {
        let damaged = RecordSpec::new(b"CREA", 0x12).sub(b"BNAM", &[1]);
        let records = [
            creature(0x10, &spec("hound", &["body.nif", "more\\ears.nif"], 1.5)),
            creature(0x11, &CreatureSpec::default()),
            damaged,
            person(0x13, &PersonSpec::default()),
        ];
        let (world, problems) = World::with_problems(&[("Base.esm", &[], &records)]);
        let [problem] = &problems[..] else {
            panic!("{problems:?}")
        };
        assert!(
            problem.contains("000012") && problem.contains("BNAM"),
            "{problem}"
        );
        let forms = world.stores.forms();
        let of = |local| CreatureLook::of(forms, id(local), 0);
        let hound = look("hound", &["body.nif", "more\\ears.nif"], Some(1.5));
        assert_eq!(of(0x10), Some(hound));
        assert_eq!(of(0x11), Some(CreatureLook::default()));
        assert_eq!([of(0x12), of(0x13), of(0x99)], [None, None, None]);
        let is = [0x10, 0x12, 0x13].map(|local| CreatureLook::is_of(forms, id(local)));
        assert_eq!(is, [true, false, false]);
    }

    /// C4: the body comes from one template and the size from another.
    #[test]
    fn c4_a_template_gives_what_the_marks_say() {
        let with = |local, spec: CreatureSpec, template| {
            let template = Some(template);
            creature(local, &CreatureSpec { template, ..spec })
        };
        let entry =
            |level: u32, one: u32| [level.to_le_bytes(), one.to_le_bytes(), [1, 0, 0, 0]].concat();
        let list = RecordSpec::new(b"LVLC", 0x20);
        let list = list
            .sub(b"LVLO", &entry(1, 0x10))
            .sub(b"LVLO", &entry(1, 0x11));
        let world = World::of(&[
            creature(0x10, &spec("hound", &["a.nif"], 1.5)),
            creature(0x11, &spec("beetle", &["b.nif"], 0.5)),
            with(0x12, spec("other", &["c.nif"], 3.0), (0x10, 64)),
            with(0x13, spec("other", &["c.nif"], 3.0), (0x10, 2)),
            with(0x14, spec("other", &["c.nif"], 3.0), (0x20, 2 | 64)),
            with(0x15, spec("other", &["c.nif"], 3.0), (0x10, 1 | 4 | 256)),
            list.sub(b"LVLO", &entry(9, 0x15)),
        ]);
        let forms = world.stores.forms();
        let of = |local, luck| CreatureLook::of(forms, id(local), luck).unwrap();
        let hound = |size| look("hound", &["a.nif"], Some(size));
        let own = |size| look("other", &["c.nif"], Some(size));
        assert_eq!(
            [of(0x12, 0), of(0x13, 0), of(0x15, 0)],
            [hound(3.0), own(1.5), own(3.0)]
        );
        // A list gives one of its creatures, and all of it is of that one.
        let both = [hound(1.5), look("beetle", &["b.nif"], Some(0.5))];
        let mut times = [0; 2];
        for luck in 0..40 {
            let is = of(0x14, luck);
            assert_eq!(is, of(0x14, luck));
            times[both.iter().position(|one| *one == is).unwrap()] += 1;
        }
        assert!(times.iter().all(|times| *times > 5), "{times:?}");
    }
}
