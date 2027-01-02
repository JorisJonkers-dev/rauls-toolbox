// SPDX-License-Identifier: GPL-3.0-only

//! Records that say how made-up people look.

use nvdata_testkit::plugin_file::RecordSpec;

/// The numbers of a made-up face: 50 of the shape, 30 of the shape that differ by the side, and 50 of the colour.
#[derive(Debug, Clone, PartialEq)]
pub struct FaceSpec {
    /// The shape.
    pub shape: [f32; 50],
    /// The shape that is not the same on both sides.
    pub sides: [f32; 30],
    /// The colour.
    pub colour: [f32; 50],
}

impl Default for FaceSpec {
    /// The plain face.
    fn default() -> Self {
        Self {
            shape: [0.0; 50],
            sides: [0.0; 30],
            colour: [0.0; 50],
        }
    }
}

impl FaceSpec {
    fn on(&self, record: RecordSpec) -> RecordSpec {
        let bytes = |numbers: &[f32]| numbers.iter().flat_map(|one| one.to_le_bytes()).collect();
        let [shape, sides, colour]: [Vec<u8>; 3] =
            [bytes(&self.shape), bytes(&self.sides), bytes(&self.colour)];
        record
            .sub(b"FGGS", &shape)
            .sub(b"FGGA", &sides)
            .sub(b"FGTS", &colour)
    }
}

/// One sex of a made-up race. Every path counts from the folder of the models or the textures.
#[derive(Debug, Clone, PartialEq)]
pub struct SexSpec {
    /// The number of each part of the head, its model and its texture. An empty path is none.
    pub head: Vec<(u32, String, String)>,
    /// The same for the body.
    pub body: Vec<(u32, String, String)>,
    /// How tall they are.
    pub height: f32,
    /// The usual face.
    pub face: FaceSpec,
}

impl Default for SexSpec {
    fn default() -> Self {
        Self {
            head: Vec::new(),
            body: Vec::new(),
            height: 1.0,
            face: FaceSpec::default(),
        }
    }
}

fn text(record: RecordSpec, name: [u8; 4], text: &str) -> RecordSpec {
    if text.is_empty() {
        return record;
    }
    record.sub(&name, &[text.as_bytes(), &[0]].concat())
}

/// The record of a race whose people are children.
#[must_use]
pub fn children(local: u32, sexes: &[SexSpec; 2]) -> RecordSpec {
    let mut record = race(local, sexes);
    let data = record.subs.iter_mut().find(|sub| sub.sig == *b"DATA");
    if let Some(marks) = data.and_then(|sub| sub.data.get_mut(32)) {
        // Beside the one for people whom a player can be.
        *marks |= 4;
    }
    record
}

/// The record of a race with these men and women.
#[must_use]
pub fn race(local: u32, sexes: &[SexSpec; 2]) -> RecordSpec {
    let [men, women] = sexes;
    let heights = [men.height, women.height, 1.0, 1.0].map(f32::to_le_bytes);
    let data = [&[0; 16][..], heights.as_flattened(), &[1, 0, 0, 0]].concat();
    let mut record = RecordSpec::new(b"RACE", local).sub(b"DATA", &data);
    let parts = |sex: &SexSpec, heads: bool| {
        let parts = if heads { &sex.head } else { &sex.body };
        parts.clone()
    };
    for (marker, heads) in [(b"NAM0", true), (b"NAM1", false)] {
        record = record.sub(marker, &[]);
        for (sex, marker) in [(men, b"MNAM"), (women, b"FNAM")] {
            record = record.sub(marker, &[]);
            for (number, model, texture) in parts(sex, heads) {
                record = record.sub(b"INDX", &number.to_le_bytes());
                record = text(text(record, *b"MODL", &model), *b"ICON", &texture);
            }
        }
    }
    for (sex, marker) in [(men, b"MNAM"), (women, b"FNAM")] {
        record = sex.face.on(record.sub(marker, &[]));
    }
    record
}

/// The look of a made-up person.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct PersonSpec {
    /// Whether it is a woman.
    pub is_female: bool,
    /// The path of the skeleton.
    pub skeleton: String,
    /// The race, the hair and the eyes. 0 is none.
    pub race: u32,
    /// See [`PersonSpec::race`].
    pub hair: u32,
    /// See [`PersonSpec::race`].
    pub eyes: u32,
    /// Red, green and blue.
    pub hair_colour: [u8; 3],
    /// What else is on the head.
    pub head_parts: Vec<u32>,
    /// The face.
    pub face: FaceSpec,
    /// How tall they are, beside the race. 0 says nothing.
    pub height: f32,
    /// What they have, one of each.
    pub things: Vec<u32>,
    /// The template, and the marks of what comes from it.
    pub template: Option<(u32, u16)>,
}

/// The record of a person who looks like this.
#[must_use]
pub fn person(local: u32, of: &PersonSpec) -> RecordSpec {
    let (template, marks) = of.template.unwrap_or_default();
    let mut configuration = [0; 24];
    configuration[0] = u8::from(of.is_female);
    configuration[14..16].copy_from_slice(&100_u16.to_le_bytes());
    configuration[22..].copy_from_slice(&marks.to_le_bytes());
    let mut record = RecordSpec::new(b"NPC_", local).sub(b"ACBS", &configuration);
    record = text(record, *b"MODL", &of.skeleton);
    let one = |record: RecordSpec, name, id: u32| match id {
        0 => record,
        id => record.sub(name, &id.to_le_bytes()),
    };
    record = one(record, b"TPLT", template);
    record = one(record, b"RNAM", of.race);
    for thing in &of.things {
        record = record.sub(
            b"CNTO",
            &[thing.to_le_bytes(), 1_u32.to_le_bytes()].concat(),
        );
    }
    for part in &of.head_parts {
        record = one(record, b"PNAM", *part);
    }
    record = one(one(record, b"HNAM", of.hair), b"ENAM", of.eyes);
    let [red, green, blue] = of.hair_colour;
    record = record.sub(b"HCLR", &[red, green, blue, 0]);
    record = of.face.on(record);
    if of.height > 0.0 {
        record = record.sub(b"NAM6", &of.height.to_le_bytes());
    }
    record
}

/// The look of a made-up creature.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct CreatureSpec {
    /// The path of the skeleton.
    pub skeleton: String,
    /// The names of the models, in the folder of the skeleton.
    pub models: Vec<String>,
    /// How large it is. 0 says nothing.
    pub size: f32,
    /// The template, and the marks of what comes from it.
    pub template: Option<(u32, u16)>,
}

/// The record of a creature that looks like this.
#[must_use]
pub fn creature(local: u32, of: &CreatureSpec) -> RecordSpec {
    let (template, marks) = of.template.unwrap_or_default();
    let mut configuration = [0; 24];
    configuration[22..].copy_from_slice(&marks.to_le_bytes());
    let mut record = text(RecordSpec::new(b"CREA", local), *b"MODL", &of.skeleton);
    if !of.models.is_empty() {
        let names = of.models.iter().map(|name| format!("{name}\0"));
        let names = names.chain(["\0".to_owned()]).collect::<String>();
        record = record.sub(b"NIFZ", names.as_bytes());
    }
    record = record.sub(b"ACBS", &configuration);
    if template != 0 {
        record = record.sub(b"TPLT", &template.to_le_bytes());
    }
    if of.size > 0.0 {
        record = record.sub(b"BNAM", &of.size.to_le_bytes());
    }
    record
}

/// The record of a hair, a beard or eyes with these files: `HAIR`, `HDPT` or `EYES`.
#[must_use]
pub fn on_the_head(kind: &[u8; 4], local: u32, model: &str, texture: &str) -> RecordSpec {
    let record = text(RecordSpec::new(kind, local), *b"MODL", model);
    text(record, *b"ICON", texture).sub(b"DATA", &[1])
}

/// Something to wear.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct GarmentSpec {
    /// One bit for each place that it covers.
    pub covers: u32,
    /// The models of a man and a woman.
    pub models: [String; 2],
    /// The threshold.
    pub threshold: f32,
    /// What it costs.
    pub value: i32,
    /// The list of the pieces that come with it. 0 is none.
    pub pieces: u32,
    /// The name of a shape, and the set of textures that it has instead of its own.
    pub other: Option<(String, u32)>,
}

/// The record of something to wear: `ARMO`, or `ARMA` for a piece of it.
#[must_use]
pub fn garment(kind: &[u8; 4], local: u32, of: &GarmentSpec) -> RecordSpec {
    let places = [of.covers.to_le_bytes(), [0; 4]].concat();
    let [man, woman] = &of.models;
    let mut record = RecordSpec::new(kind, local).sub(b"BMDT", &places);
    record = text(record, *b"MODL", man);
    if let Some((shape, set)) = &of.other {
        let long = u32::try_from(shape.len()).unwrap_or_default();
        let parts = [1, long].map(u32::to_le_bytes);
        let set = [set.to_le_bytes(), [0; 4]].concat();
        let other = [parts.as_flattened(), shape.as_bytes(), &set].concat();
        record = record.sub(b"MODS", &other);
    }
    record = text(record, *b"MOD3", woman);
    if of.pieces > 0 {
        record = record.sub(b"BIPL", &of.pieces.to_le_bytes());
    }
    let data = [of.value.to_le_bytes(), [0; 4], 1_f32.to_le_bytes()].concat();
    let guard = [&[0; 4][..], &of.threshold.to_le_bytes(), &[0; 4]].concat();
    record.sub(b"DATA", &data).sub(b"DNAM", &guard)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The data of the subrecord with this signature, if the record has one.
    fn sub(record: &RecordSpec, sig: [u8; 4]) -> Option<&[u8]> {
        record
            .subs
            .iter()
            .find(|sub| sub.sig == sig)
            .map(|sub| sub.data.as_slice())
    }

    #[test]
    fn a_creature_with_a_template_names_it_and_one_without_writes_no_tpl() {
        let made = creature(
            0x10,
            &CreatureSpec {
                skeleton: "made\\hound.nif".to_owned(),
                template: Some((7, 3)),
                ..CreatureSpec::default()
            },
        );
        // TPLT holds the template as four bytes, and the marks of what comes from it stand in the last two bytes of ACBS.
        assert_eq!(sub(&made, *b"TPLT"), Some(&7_u32.to_le_bytes()[..]));
        let mut configuration = vec![0; 22];
        configuration.extend_from_slice(&3_u16.to_le_bytes());
        assert_eq!(sub(&made, *b"ACBS"), Some(configuration.as_slice()));
        // A creature without a template writes no TPLT, and its ACBS is 24 bytes of nothing.
        let plain = creature(0x10, &CreatureSpec::default());
        assert_eq!(sub(&plain, *b"TPLT"), None);
        assert_eq!(sub(&plain, *b"ACBS"), Some(&[0_u8; 24][..]));
    }
}
