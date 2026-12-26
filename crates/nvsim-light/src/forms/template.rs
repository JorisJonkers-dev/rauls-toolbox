// SPDX-License-Identifier: GPL-3.0-only

//! A template of light: ten values that many rooms share.

use nvsim_core::{Form, FormError, FormKind, FormKinds, FormRecord};

use crate::RoomLight;

const DATA: [u8; 4] = *b"DATA";

/// A template: claim C8.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Template(pub RoomLight);

impl Form for Template {
    const KIND: FormKind = FormKind::new(*b"LGTM");

    fn from_record(record: &FormRecord<'_>) -> Result<Self, FormError> {
        RoomLight::of(DATA, &record.need(DATA)?).map(Self)
    }
}

/// Adds the kinds of this file. The build calls it.
pub fn register(kinds: &mut FormKinds) {
    kinds.add::<Template>();
}

#[cfg(test)]
mod tests {
    use nvdata_records::Game as Layouts;
    use nvdata_testkit::plugin_file::RecordSpec;
    use nvsim_testkit::Plugins;

    use super::*;
    use crate::testing::{Game, id, light, template};

    #[test]
    fn a_template_has_the_ten_values_in_both_games_and_a_damaged_one_is_named() {
        let broken = RoomLight {
            fog_far: f32::NAN,
            ..light(1)
        };
        let records = [
            template(0x50, &light(100)),
            template(0x51, &broken),
            RecordSpec::new(b"LGTM", 0x52),
        ];
        for layouts in [Layouts::FalloutNewVegas, Layouts::Fallout3] {
            let game = Game::of(&Plugins::new(&[("Base.esm", &[], &records)]), layouts);
            let said = |local| game.table.get::<Template>(id(0, local)).copied();
            assert_eq!(said(0x50), Some(Template(light(100))));
            assert_eq!([said(0x51), said(0x52)], [None; 2]);
            let left_out = "is left out:";
            assert_eq!(
                game.told(),
                [
                    format!(
                        "Base.esm: LGTM Base.esm:000051 {left_out} DATA has NaN where a number is"
                    ),
                    format!("Base.esm: LGTM Base.esm:000052 {left_out} it has no DATA"),
                ]
            );
        }
    }
}
