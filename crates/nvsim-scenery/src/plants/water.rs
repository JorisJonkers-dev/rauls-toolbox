// SPDX-License-Identifier: GPL-3.0-only

//! How high the water of a cell is, as far as the grass asks for it.
//!
//! Where water is for a player who swims belongs to `nvsim-world`, which has none of it yet. When it has, this file goes.

use nvdata_records::Value;
use nvdata_resolve::FormId;
use nvsim_core::{Form, FormError, FormKind, FormKinds, FormRecord, Forms};
use nvsim_world::Space;
use nvsim_world::forms::cell::CellForm;
use nvsim_world::forms::worldspace::WorldspaceForm;

/// The bit of `DATA` for a cell with water, and that of `PNAM` for a worldspace that takes the water of its parent:
/// `[documented]`, claims C4 and C23 of `specs/records/cell-world-land.md`.
const HAS_WATER: u64 = 0x02;
const TAKES_WATER: u64 = 0x08;

/// What a plugin says about the water of a cell.
#[derive(Debug, Clone, Copy, PartialEq)]
struct CellWaterForm {
    has_water: bool,
    /// Its height. The largest number that there is means that the cell states none: claim C6 of the same page.
    height: Option<f32>,
}

/// What a plugin says about where a worldspace has the height of its water from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct WorldWaterForm {
    of_parent: bool,
}

pub(super) fn register(kinds: &mut FormKinds) {
    kinds.add::<CellWaterForm>();
    kinds.add::<WorldWaterForm>();
}

fn flags(record: &FormRecord<'_>, name: [u8; 4]) -> Result<u64, FormError> {
    Ok(match record.value(name)? {
        Some(Value::Flags { value, .. } | Value::Unsigned(value)) => value,
        _ => 0,
    })
}

impl Form for CellWaterForm {
    const KIND: FormKind = FormKind::new(*b"CELL");

    fn from_record(record: &FormRecord<'_>) -> Result<Self, FormError> {
        let height = match record.value(*b"XCLW")? {
            Some(Value::Float32(height)) if height.is_finite() && height < f32::MAX => Some(height),
            _ => None,
        };
        Ok(Self {
            has_water: flags(record, *b"DATA")? & HAS_WATER != 0,
            height,
        })
    }
}

impl Form for WorldWaterForm {
    const KIND: FormKind = FormKind::new(*b"WRLD");

    fn from_record(record: &FormRecord<'_>) -> Result<Self, FormError> {
        Ok(Self {
            of_parent: flags(record, *b"PNAM")? & TAKES_WATER != 0,
        })
    }
}

/// How high the water of a cell is, in units of a plugin. Nothing for a cell without water, for one that no plugin has, and
/// when neither it nor its worldspace states a height.
#[must_use]
pub fn water_of_cell(forms: Forms<'_>, cell: FormId) -> Option<f32> {
    let water = forms.get::<CellWaterForm>(cell)?;
    if !water.has_water {
        return None;
    }
    water.height.or_else(|| {
        let Space::World(world) = forms.get::<CellForm>(cell)?.space else {
            return None;
        };
        of_world(forms, world)
    })
}

/// The height of the water of a worldspace, or of the one above it when it takes it from there.
fn of_world(forms: Forms<'_>, mut world: FormId) -> Option<f32> {
    let mut passed = Vec::new();
    while !passed.contains(&world) {
        let form = forms.get::<WorldspaceForm>(world)?;
        let water = forms.get::<WorldWaterForm>(world);
        match form.parent.filter(|_| water.is_some_and(|w| w.of_parent)) {
            Some(parent) => {
                passed.push(world);
                world = parent;
            }
            None => return form.water_height.filter(|height| height.is_finite()),
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use nvdata_testkit::plugin_file::RecordSpec;
    use nvsim_testkit::{CellSpec, cell, id, worldspace};

    use super::*;
    use crate::plants::grow::testing::Land;

    fn wet(form_id: u32, x: i32, height: Option<f32>) -> CellSpec {
        let mut record = cell(form_id, Some([x, 0]));
        for part in record.subs.iter_mut().filter(|part| part.sig == *b"DATA") {
            part.data = vec![0x02];
        }
        if let Some(height) = height {
            record = record.sub(b"XCLW", &height.to_le_bytes());
        }
        CellSpec::new(record, Vec::new())
    }

    fn world(form_id: u32, water: f32, parent: Option<(u32, u16)>) -> RecordSpec {
        let heights = [0.0, water].map(f32::to_le_bytes).concat();
        let record = RecordSpec::new(b"WRLD", form_id).sub(b"DNAM", &heights);
        match parent {
            Some((parent, takes)) => record
                .sub(b"WNAM", &parent.to_le_bytes())
                .sub(b"PNAM", &takes.to_le_bytes()),
            None => record,
        }
    }

    #[test]
    fn a_cell_has_its_own_water_or_that_of_its_worldspace_or_none() {
        let stand_in = |id| CellSpec::new(RecordSpec::new(b"CELL", id), Vec::new());
        let dry = CellSpec::new(cell(0x12, Some([2, 0])), Vec::new());
        let game = Land::of_groups(vec![
            worldspace(
                world(1, 50.0, None),
                stand_in(2),
                vec![
                    wet(0x10, 0, Some(7.0)),
                    wet(0x11, 1, None),
                    dry,
                    wet(0x13, 3, Some(f32::MAX)),
                ],
            ),
            worldspace(
                world(3, 9.0, Some((1, 0x08))),
                stand_in(4),
                vec![wet(0x20, 0, None)],
            ),
            worldspace(
                world(5, 9.0, Some((1, 0x01))),
                stand_in(6),
                vec![wet(0x21, 0, None)],
            ),
        ]);
        assert_eq!(game.problems, []);
        let stores = game.stores();
        let water = |local| water_of_cell(stores.forms(), id(0, local));
        assert_eq!(
            [0x10, 0x11, 0x12, 0x13].map(water),
            [Some(7.0), Some(50.0), None, Some(50.0)]
        );
        assert_eq!([0x20, 0x21, 0x99].map(water), [Some(50.0), Some(9.0), None]);
    }
}
