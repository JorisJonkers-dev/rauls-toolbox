// SPDX-License-Identifier: GPL-3.0-only
//! Plugin bytes from the model: records and groups nested as a real plugin nests them (top groups for land
//! textures, texture sets, statics and trees; a world group with blocks, sub-blocks and cells whose temporary
//! children hold the land and the references; an interior group), written with the plugin builder of
//! `lodwright-testkit`.

use lodwright_testkit::land::{
    SIDE, encode_atxt, encode_btxt, encode_vclr, encode_vhgt, encode_vnml, encode_vtxt,
};
use lodwright_testkit::plugin::{Group, PluginBuilder, Record};
use lodwright_testkit::world::{ltex_record, record_group, txst_record};

use crate::model::{AbsId, BaseModel, CellModel, DELETED, PluginModel, RefModel, WorldModel};

fn zstring(text: &str) -> Vec<u8> {
    let mut bytes = text.as_bytes().to_vec();
    bytes.push(0);
    bytes
}

fn i16_pair(a: i32, b: i32) -> [u8; 4] {
    let a = i16::try_from(a).unwrap_or(0).to_le_bytes();
    let b = i16::try_from(b).unwrap_or(0).to_le_bytes();
    [a[0], a[1], b[0], b[1]]
}

/// The form id as this plugin stores it: the index of the master in its header, or its own index for a record it
/// defines.
#[must_use]
pub fn stored(plugin: &PluginModel, id: AbsId) -> u32 {
    let slot = if id.plugin == plugin.index {
        plugin.masters.len()
    } else {
        plugin
            .masters
            .iter()
            .position(|m| *m == id.plugin)
            .expect("a record of another plugin names that plugin as a master")
    };
    (u32::try_from(slot).unwrap_or(0xFF) << 24) | id.low
}

fn base_record(p: &PluginModel, b: &BaseModel) -> Record {
    let mut obnd = Vec::new();
    for v in b.bounds {
        obnd.extend_from_slice(&v.to_le_bytes());
    }
    let mut r = Record::new(
        if b.kind == crate::model::Kind::Tree {
            *b"TREE"
        } else {
            *b"STAT"
        },
        stored(p, b.id),
    )
    .with_subrecord(*b"EDID", zstring(&b.editor_id))
    .with_subrecord(*b"OBND", obnd)
    .with_subrecord(*b"MODL", zstring(&b.model));
    r.flags = b.flags;
    r
}

fn ref_record(p: &PluginModel, r: &RefModel) -> Record {
    let mut record = Record::new(*b"REFR", stored(p, r.id));
    record.flags = r.flags;
    if r.flags & DELETED != 0 {
        return record;
    }
    let mut data = Vec::new();
    for v in r.pos.into_iter().chain(r.rot) {
        data.extend_from_slice(&v.to_le_bytes());
    }
    record = record
        .with_subrecord(*b"NAME", stored(p, r.base).to_le_bytes().to_vec())
        .with_subrecord(*b"DATA", data);
    if (r.scale - 1.0).abs() > f32::EPSILON {
        record = record.with_subrecord(*b"XSCL", r.scale.to_le_bytes().to_vec());
    }
    record
}

fn land_record(p: &PluginModel, cell: &CellModel, ordinal: u32) -> Option<Record> {
    let heights = cell.heights.as_ref()?;
    let own = AbsId {
        plugin: p.index,
        low: 0x40_0000 + (cell.id.low & 0xF_FFFF),
    };
    let mut land = Record::new(*b"LAND", stored(p, own))
        .with_subrecord(*b"DATA", 1_u32.to_le_bytes().to_vec())
        .with_subrecord(*b"VHGT", encode_vhgt(heights))
        .with_subrecord(*b"VNML", encode_vnml(&vec![[0, 0, 127]; SIDE * SIDE]))
        .with_subrecord(*b"VCLR", encode_vclr(&vec![[255, 255, 255]; SIDE * SIDE]));
    if let Some((quadrants, layer)) = &cell.textures {
        for (q, t) in quadrants.iter().enumerate() {
            land = land.with_subrecord(
                *b"BTXT",
                encode_btxt(stored(p, *t), u8::try_from(q).unwrap_or(0), 0),
            );
        }
        land = land
            .with_subrecord(*b"ATXT", encode_atxt(stored(p, *layer), 0, 0))
            .with_subrecord(
                *b"VTXT",
                encode_vtxt(&[(0, 1.0), (1, 0.5), (17, 0.25), (18, 1.0)]),
            );
    }
    Some(if ordinal % 2 == 1 {
        land.compressed()
    } else {
        land
    })
}

fn cell_record(p: &PluginModel, cell: &CellModel) -> Record {
    let mut xclc = Vec::new();
    xclc.extend_from_slice(&cell.x.to_le_bytes());
    xclc.extend_from_slice(&cell.y.to_le_bytes());
    xclc.extend_from_slice(&0_u32.to_le_bytes());
    Record::new(*b"CELL", stored(p, cell.id))
        .with_subrecord(*b"DATA", vec![if cell.water { 0x02 } else { 0 }])
        .with_subrecord(*b"XCLC", xclc)
}

fn world_group(p: &PluginModel, w: &WorldModel) -> Group {
    let world_stored = stored(p, w.id);
    let mut children = Group::new(1, world_stored.to_le_bytes());
    for (ordinal, cell) in w.cells.iter().enumerate() {
        let cell_stored = stored(p, cell.id);
        let mut temporary = Group::new(9, cell_stored.to_le_bytes());
        if let Some(land) = land_record(p, cell, u32::try_from(ordinal).unwrap_or(0)) {
            temporary = temporary.with(land);
        }
        for r in &cell.refs {
            temporary = temporary.with(ref_record(p, r));
        }
        let sub_block = Group::new(5, i16_pair(cell.y >> 2, cell.x >> 2))
            .with(cell_record(p, cell))
            .with(Group::new(6, cell_stored.to_le_bytes()).with(temporary));
        children = children.with(Group::new(4, i16_pair(cell.y >> 3, cell.x >> 3)).with(sub_block));
    }
    let mut top = Group::new(0, *b"WRLD");
    if w.defines {
        let size = crate::builder::CELL_UNITS;
        let (mut min_x, mut min_y, mut max_x, mut max_y) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
        for c in &w.cells {
            min_x = min_x.min(c.x as f32 * size);
            min_y = min_y.min(c.y as f32 * size);
            max_x = max_x.max((c.x + 1) as f32 * size);
            max_y = max_y.max((c.y + 1) as f32 * size);
        }
        let pair = |a: f32, b: f32| [a.to_le_bytes(), b.to_le_bytes()].concat();
        let mut dnam = w.heights.0.to_le_bytes().to_vec();
        dnam.extend_from_slice(&w.heights.1.to_le_bytes());
        top = top.with(
            Record::new(*b"WRLD", world_stored)
                .with_subrecord(*b"EDID", zstring(&w.name))
                .with_subrecord(*b"FULL", zstring(&w.name))
                .with_subrecord(*b"DNAM", dnam)
                .with_subrecord(*b"NAM0", pair(min_x, min_y))
                .with_subrecord(*b"NAM9", pair(max_x, max_y)),
        );
    }
    top.with(children)
}

/// The bytes of plugin `p` of the world.
#[must_use]
pub fn plugin_bytes(world: &crate::model::World, index: usize) -> Vec<u8> {
    let p = &world.install.plugins[index];
    let mut b = PluginBuilder::new();
    for m in &p.masters {
        b = b.master(&world.install.plugins[*m].name);
    }
    if !p.land_textures.is_empty() {
        b = b.group(record_group(
            *b"LTEX",
            p.land_textures
                .iter()
                .map(|t| {
                    ltex_record(
                        stored(p, t.ltex),
                        &t.editor_id,
                        None,
                        Some(stored(p, t.set)),
                    )
                })
                .collect(),
        ));
        b = b.group(record_group(
            *b"TXST",
            p.land_textures
                .iter()
                .map(|t| txst_record(stored(p, t.set), &t.editor_id, Some(&t.diffuse), None))
                .collect(),
        ));
    }
    let statics: Vec<Record> = p
        .bases
        .iter()
        .filter(|x| x.kind != crate::model::Kind::Tree)
        .map(|x| base_record(p, x))
        .collect();
    if !statics.is_empty() {
        b = b.group(record_group(*b"STAT", statics));
    }
    let trees: Vec<Record> = p
        .bases
        .iter()
        .filter(|x| x.kind == crate::model::Kind::Tree)
        .map(|x| base_record(p, x))
        .collect();
    if !trees.is_empty() {
        b = b.group(record_group(*b"TREE", trees));
    }
    for w in &p.worlds {
        b = b.group(world_group(p, w));
    }
    if !p.interiors.is_empty() {
        let mut top = Group::new(0, *b"CELL");
        for i in &p.interiors {
            let id = stored(p, i.id);
            let mut temporary = Group::new(9, id.to_le_bytes());
            for r in &i.refs {
                temporary = temporary.with(ref_record(p, r));
            }
            let cell = Record::new(*b"CELL", id)
                .with_subrecord(*b"EDID", zstring(&i.name))
                .with_subrecord(*b"DATA", vec![1]);
            let sub = Group::new(3, (id / 10 % 10).to_le_bytes())
                .with(cell)
                .with(Group::new(6, id.to_le_bytes()).with(temporary));
            top = top.with(Group::new(2, (id % 10).to_le_bytes()).with(sub));
        }
        b = b.group(top);
    }
    let mut bytes = b.build();
    if p.master_flag {
        bytes[8] |= 1;
    }
    bytes
}

#[cfg(test)]
mod tests {
    use super::plugin_bytes;
    use crate::builder::build;
    use crate::spec::{Game, Size, Spec};

    #[test]
    fn the_header_carries_the_master_flag_only_for_masters() {
        let w = build(Spec::new(Game::NewVegas, Size::Tiny, 1));
        for (i, p) in w.install.plugins.iter().enumerate() {
            let bytes = plugin_bytes(&w, i);
            assert_eq!(bytes[8] & 1 == 1, p.master_flag, "{}", p.name);
        }
    }
}
