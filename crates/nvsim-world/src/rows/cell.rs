// SPDX-License-Identifier: GPL-3.0-only

//! What readers outside the simulation get of a cell.

use std::collections::BTreeMap;
use std::sync::Arc;

use nvdata_resolve::FormId;
use nvsim_core::Forms;

use crate::Space;
use crate::forms::cell::CellForm;
use crate::forms::land::LandForm;
use crate::forms::land_texture::{self, LandTexture};
use crate::ground::Ground;

/// A cell, for whoever shows it.
#[derive(Debug, Clone, PartialEq)]
pub struct CellRow {
    /// What the positions in it count in.
    pub space: Space,
    /// Its place on the grid of its worldspace, to the east and to the north.
    pub grid: Option<[i32; 2]>,
    /// Its land. There is none when no plugin has one, and when the one that counts cannot be read: then the problems of
    /// the start of the game name it.
    pub land: Option<LandRow>,
}

/// The land of a cell, for whoever shows it.
#[derive(Debug, Clone, PartialEq)]
pub struct LandRow {
    /// The surface. It is shared and not copied, because it is large.
    pub ground: Arc<Ground>,
    /// The files of each land texture that the ground names. A texture that is not here has none.
    pub textures: Vec<(FormId, LandTexture)>,
}

impl LandRow {
    /// The files of a land texture.
    #[must_use]
    pub fn files(&self, texture: FormId) -> Option<&LandTexture> {
        let mut textures = self.textures.iter();
        textures.find_map(|(id, files)| (*id == texture).then_some(files))
    }
}

/// A row for every cell, in the order of the ids.
///
/// Nothing in play changes a cell or its land, so they are no state and in no store, and a reader asks once: when a game
/// starts and after a load. When several records are the land of one cell, the one with the highest id counts. That is a
/// `[hypothesis]`, and no sound plugin has two.
#[must_use]
pub fn cells(forms: Forms<'_>) -> Vec<(FormId, CellRow)> {
    let lands = forms.ids_of::<LandForm>();
    let lands = lands.filter_map(|id| {
        let form = forms.get::<LandForm>(id)?;
        Some((form.cell?, &form.ground))
    });
    let lands: BTreeMap<_, _> = lands.collect();
    let cells = forms.ids_of::<CellForm>().filter_map(|id| {
        let CellForm { space, grid } = *forms.get(id)?;
        let land = lands.get(&id).map(|ground| {
            let textures = ground.textures().into_iter();
            let files = |id| Some((id, land_texture::files(forms, id)?));
            LandRow {
                textures: textures.filter_map(files).collect(),
                ground: Arc::clone(ground),
            }
        });
        Some((id, CellRow { space, grid, land }))
    });
    cells.collect()
}

#[cfg(test)]
mod tests {
    use nvdata_land::write::{Heights, encode_atxt, encode_btxt, encode_vhgt};
    use nvdata_testkit::plugin_file::RecordSpec;

    use super::*;
    use crate::testing::{cell, id, small_world};

    #[test]
    fn a_row_has_the_place_of_the_cell_its_land_and_the_files_of_its_textures() {
        let land = RecordSpec::new(b"LAND", 0x30)
            .sub(b"VHGT", &encode_vhgt(&Heights::flat(80.0)))
            .sub(b"BTXT", &encode_btxt(0x50, 0, 0))
            // Nobody has this one.
            .sub(b"ATXT", &encode_atxt(0x59, 0, 0));
        let game = small_world(vec![
            (cell(0x20, Some([2, -1])), vec![land]),
            (cell(0x21, Some([3, -1])), Vec::new()),
        ]);
        let stores = game.stores();
        let rows: BTreeMap<_, _> = cells(stores.forms()).into_iter().collect();
        let row = |local| rows[&id(0, local)].clone();
        let first = row(0x20);
        assert_eq!(
            (first.space, first.grid),
            (Space::World(id(0, 1)), Some([2, -1]))
        );
        let land = first.land.unwrap();
        assert_eq!(land.ground.height(3, 4), 80.0);
        let sand = LandTexture {
            colours: "textures\\made\\sand.dds".into(),
            directions: None,
        };
        assert_eq!(land.textures, [(id(0, 0x50), sand)]);
        assert_eq!(land.files(id(0, 0x59)), None);
        assert_eq!((row(0x21).grid, row(0x21).land), (Some([3, -1]), None));
        assert_eq!(row(3).space, Space::Inside(id(0, 3)));
        // Every cell has a row, also the one that stands for the whole worldspace.
        assert_eq!(rows.len(), 4);
    }
}
