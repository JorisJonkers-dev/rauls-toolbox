// SPDX-License-Identifier: GPL-3.0-only

//! What a placed thing says of light for itself alone.

use nvdata_resolve::FormId;
use nvsim_core::{Form, FormError, FormKind, FormKinds, FormRecord};
use nvsim_world::forms::reference::ReferenceForm;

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
    wider: Option<f32>,
    glow: Option<FormId>,
}

impl OwnLight {
    /// By how much its light goes farther than that of its lamp, in game units: claims C20 and C21. It is below 0 where it goes less
    /// far.
    #[must_use]
    pub fn wider(&self) -> Option<f32> {
        self.0.as_ref()?.wider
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

    /// A source whose plugin is not there is none. A reference that is not in the world has no light either, for the same
    /// reason, so the report of the start says that all of it is left out.
    fn from_record(record: &FormRecord<'_>) -> Result<Self, FormError> {
        ReferenceForm::from_record(record)?;
        let wider = record.value(RADIUS)?;
        let glow = record.value(GLOW)?;
        let own = Own {
            wider: wider.map(|wider| float(RADIUS, &wider)).transpose()?,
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
    use nvdata_testkit::plugin_file::RecordSpec;
    use nvsim_core::Forms;
    use nvsim_testkit::Plugins;
    use nvsim_world::forms::reference::find;

    use super::*;
    use crate::testing::{Game, id, placed};

    #[test]
    fn a_reference_has_the_radius_and_the_glow_that_its_record_states() {
        let at = |local| placed(local, 0x40, [0.0; 3]);
        let radius = |number: f32| number.to_le_bytes();
        // The top byte 01 is the plugin itself, and 02 one that it does not have.
        let records = [
            at(0x10),
            at(0x11).sub(b"XRDS", &radius(-96.5)),
            at(0x12).sub(b"XEMI", &0x41_u32.to_le_bytes()),
            at(0x13).sub(b"XEMI", &0x0200_0041_u32.to_le_bytes()),
            at(0x14).sub(b"XRDS", &radius(f32::NAN)),
            RecordSpec::new(b"REFR", 0x15).sub(b"XRDS", &radius(1.0)),
        ];
        let game = Game::new(&Plugins::new(&[("Base.esm", &[], &records)]));
        let said = |local| {
            let own = game.table.get::<OwnLight>(id(0, local));
            own.map(|own| (own.wider(), own.glow()))
        };
        assert_eq!(said(0x10), Some((None, None)));
        assert_eq!(said(0x11), Some((Some(-96.5), None)));
        assert_eq!(said(0x12), Some((None, Some(id(0, 0x41)))));
        assert_eq!(said(0x13), Some((None, None)));
        assert_eq!([said(0x14), said(0x15)], [None, None]);
        let there = find(Forms::new(&game.table), id(0, 0x14));
        assert!(there.is_some(), "it costs its own light alone");
        assert_eq!(
            game.told(),
            [
                "Base.esm: REFR Base.esm:000014 is left out in part: XRDS has NaN where a number is",
                "Base.esm: REFR Base.esm:000015 is left out: it has no NAME",
            ]
        );
    }
}
