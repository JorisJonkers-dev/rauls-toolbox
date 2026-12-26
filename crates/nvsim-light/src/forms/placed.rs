// SPDX-License-Identifier: GPL-3.0-only

//! What a placed thing says of light for itself alone.

use nvdata_resolve::FormId;
use nvsim_core::{Form, FormError, FormKind, FormKinds, FormRecord};

use crate::numbered::float;

const RADIUS: [u8; 4] = *b"XRDS";
const GLOW: [u8; 4] = *b"XEMI";

/// What a reference has of its own. Most of the many references have nothing, so what one has lies behind a pointer.
///
/// A reference that was made in play has none, because no record says anything of it.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct OwnLight(Option<Box<Own>>);

#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct Own {
    radius: Option<f32>,
    glow: Option<FormId>,
}

impl OwnLight {
    /// Its own radius, which takes the place of that of its lamp: claims C20 and C21.
    #[must_use]
    pub fn radius(&self) -> Option<f32> {
        self.0.as_ref()?.radius
    }

    /// The lamp or the region that gives what glows on it its colour and its brightness: claim C23. It is not checked
    /// that there is one.
    #[must_use]
    pub fn glow(&self) -> Option<FormId> {
        self.0.as_ref()?.glow
    }
}

impl Form for OwnLight {
    const KIND: FormKind = FormKind::new(*b"REFR");

    /// A source whose plugin is not there is none.
    fn from_record(record: &FormRecord<'_>) -> Result<Self, FormError> {
        let radius = record.value(RADIUS)?;
        let glow = record.value(GLOW)?;
        let own = Own {
            radius: radius.map(|radius| float(RADIUS, &radius)).transpose()?,
            glow: glow.and_then(|glow| record.form_id(GLOW, &glow).ok().flatten()),
        };
        let is_any = own != Own::default();
        Ok(Self(is_any.then(|| Box::new(own))))
    }
}

/// Adds the kinds of this file. The build calls it.
pub fn register(kinds: &mut FormKinds) {
    kinds.add::<OwnLight>();
}

#[cfg(test)]
mod tests {
    use nvsim_testkit::Plugins;

    use super::*;
    use crate::testing::{Game, id, placed};

    #[test]
    fn a_reference_has_the_radius_and_the_glow_that_its_record_states() {
        let at = |local| placed(local, 0x40, [0.0; 3]);
        let radius = |number: f32| number.to_le_bytes();
        // The top byte 01 is the plugin itself, and 02 one that it does not have.
        let records = [
            at(0x10),
            at(0x11).sub(b"XRDS", &radius(96.5)),
            at(0x12).sub(b"XEMI", &0x41_u32.to_le_bytes()),
            at(0x13).sub(b"XEMI", &0x0200_0041_u32.to_le_bytes()),
            at(0x14).sub(b"XRDS", &radius(f32::NAN)),
        ];
        let game = Game::new(&Plugins::new(&[("Base.esm", &[], &records)]));
        let said = |local| {
            let own = game.table.get::<OwnLight>(id(0, local));
            own.map(|own| (own.radius(), own.glow()))
        };
        assert_eq!(said(0x10), Some((None, None)));
        assert_eq!(said(0x11), Some((Some(96.5), None)));
        assert_eq!(said(0x12), Some((None, Some(id(0, 0x41)))));
        assert_eq!(said(0x13), Some((None, None)));
        assert_eq!(
            said(0x14),
            None,
            "it has none, and the reference itself is there"
        );
        assert_eq!(
            game.told(),
            ["Base.esm: REFR Base.esm:000014 is left out: XRDS has NaN where a number is"]
        );
    }
}
