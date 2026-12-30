// SPDX-License-Identifier: GPL-3.0-only

//! Made-up records of grass and of the land, for the tests of this folder.

use nvdata_testkit::plugin_file::RecordSpec;

/// The numbers of a grass. It grows everywhere on ground that is not steep.
#[derive(Debug, Clone, Copy)]
pub struct Data {
    pub density: u8,
    pub slopes: [u8; 2],
    /// How far from water, and the number of the rule.
    pub water: (u16, u32),
    /// Of the place, of the height and of the colour.
    pub ranges: [f32; 3],
    pub period: f32,
    pub flags: u8,
}

impl Default for Data {
    fn default() -> Self {
        Self {
            density: 100,
            slopes: [0, 90],
            water: (0, 7),
            ranges: [0.0; 3],
            period: 3.0,
            flags: 0,
        }
    }
}

/// The record of a grass.
pub fn grass(form_id: u32, data: Data) -> RecordSpec {
    let [least, most] = data.slopes;
    let mut bytes = vec![data.density, least, most, 0];
    bytes.extend(data.water.0.to_le_bytes());
    bytes.extend([0; 2]);
    bytes.extend(data.water.1.to_le_bytes());
    for number in data.ranges.into_iter().chain([data.period]) {
        bytes.extend(number.to_le_bytes());
    }
    bytes.extend([data.flags, 0, 0, 0]);
    RecordSpec::new(b"GRAS", form_id)
        .sub(b"MODL", b"made\\tuft.nif\0")
        .sub(b"DATA", &bytes)
}

/// The record of a texture of the land with these grasses.
pub fn texture(form_id: u32, grasses: &[u32]) -> RecordSpec {
    let record = RecordSpec::new(b"LTEX", form_id);
    let add = |record: RecordSpec, grass: &u32| record.sub(b"GNAM", &grass.to_le_bytes());
    grasses.iter().fold(record, add)
}
