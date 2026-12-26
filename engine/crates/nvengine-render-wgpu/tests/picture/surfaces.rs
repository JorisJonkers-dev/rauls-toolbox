// SPDX-License-Identifier: GPL-3.0-only

//! The steps with the surfaces of things: a room of their own with one lamp and no other light.
//!
//! The first model is a sheet of tiles that lie flat. Each has one of the eight textures of [`shapes`](super::shapes) that lean
//! to one side, the same files as on the ground. So a tile and the ground agree on which way a bump goes when both of them
//! are lit as the texture says.

use std::f32::consts::{FRAC_PI_2, PI};

use bevy::math::{Quat, Vec3};
use nvdata_nif::model::{Model, ModelPart, Tangents};
use nvdata_testkit::plugin_file::{GroupSpec, PluginFile, RecordSpec};
use nvengine_render::CameraState;
use nvengine_render::place::LampState;
use nvengine_world::axes::to_plugin;
use nvsim_testkit::{CellSpec, id, inner_cells, object};
use nvsim_world::Space;

use super::Shown;
use super::light::{falls_to, hang, in_the_dark, is, light_at};
use super::shapes::lean;
use super::world::thing;

/// The slot of the plugin, and what is in it.
const SLOT: u32 = 6;
const ROOM: u32 = 1;
const LEANING: u32 = 0x10;

/// How far it is from one tile to the next in metres, and half of the side of one.
const STEP: f32 = 1.0;
const HALF: f32 = 0.45;

const LAMP: LampState = LampState {
    place: Vec3::new(40.0, 40.0, 10.0),
    colour: Vec3::splat(0.8),
    radius: 1000.0,
    exponent: 1.0,
    shadow: false,
    spot: None,
};

/// How a tile lies.
#[derive(Clone, Copy)]
struct Lies {
    /// Where the first and the second number of a place in its texture grow, and its front.
    ways: [Vec3; 3],
    /// Its file has the first two of these for each corner.
    has_ways: bool,
}

const EAST_AND_SOUTH: [Vec3; 3] = [Vec3::X, Vec3::Z, Vec3::Y];
const IN_A_MIRROR: [Vec3; 3] = [Vec3::NEG_X, Vec3::Z, Vec3::Y];
/// It is seen from behind.
const ON_ITS_FACE: [Vec3; 3] = [Vec3::X, Vec3::Z, Vec3::NEG_Y];

/// The rows of the sheet, from the north to the south.
const ROWS: [Lies; 6] = {
    const fn row(ways: [Vec3; 3], has_ways: bool) -> Lies {
        Lies { ways, has_ways }
    }
    [
        row(EAST_AND_SOUTH, true),
        row(EAST_AND_SOUTH, false),
        row(IN_A_MIRROR, true),
        row(IN_A_MIRROR, false),
        row(ON_ITS_FACE, true),
        row(ON_ITS_FACE, false),
    ]
};

/// Where the sheet is, and where another one of the same model is that is turned by half a turn.
const SHEET: Vec3 = Vec3::ZERO;
const TURNED: Vec3 = Vec3::new(40.0, 0.0, 0.0);

/// The middle of a tile, from where the sheet is.
fn middle(row: usize, column: usize) -> Vec3 {
    #[allow(clippy::cast_precision_loss, reason = "there are a few of them")]
    let [row, column] = [row as f32, column as f32];
    Vec3::new(column, 0.0, row) * STEP
}

impl Lies {
    /// Where the light finds a spot of the tile facing that leans so far to the first way, out and to the second one.
    fn faces(&self, lean: Vec3) -> Vec3 {
        let [first, second, front] = self.ways;
        let way = lean.x * first + lean.y * front + lean.z * second;
        // The back of a sheet faces where its front does not.
        if front.y < 0.0 { -way } else { way }
    }

    /// The tile, which is white, with the texture of directions of this name.
    fn tile(&self, at: Vec3, directions: Option<&str>) -> ModelPart {
        let [first, second, front] = self.ways;
        let corners = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
        let place = |[u, v]: [f32; 2]| {
            let from_middle = first * (2.0 * u - 1.0) + second * (2.0 * v - 1.0);
            to_plugin(at + from_middle * HALF)
        };
        let direction = |way: Vec3| vec![[way.x, -way.z, way.y]; 4];
        // From the front the corners go round against the clock.
        let is_other = first.cross(second).dot(front) < 0.0;
        let names = std::iter::once("bright").chain(directions);
        ModelPart {
            positions: corners.map(place).into(),
            normals: Some(direction(front)),
            tangents: self.has_ways.then(|| Tangents {
                across: direction(first),
                down: direction(second),
            }),
            uv: Some(corners.into()),
            triangles: if is_other {
                vec![[0, 2, 1], [0, 3, 2]]
            } else {
                vec![[0, 1, 2], [0, 2, 3]]
            },
            textures: names
                .map(|name| format!("textures\\made\\{name}.dds"))
                .collect(),
            double_sided: front.y < 0.0,
            ..ModelPart::default()
        }
    }
}

/// The plugin with the room.
pub fn plugin() -> PluginFile {
    let model = object(LEANING).sub(b"MODL", b"made\\leaning.nif\0");
    let things = vec![
        thing(0x100, LEANING, SHEET, [0.0; 3], 1.0),
        thing(0x101, LEANING, TURNED, [0.0, 0.0, 180.0], 1.0),
    ];
    let room = RecordSpec::new(b"CELL", ROOM).sub(b"DATA", &[1]);
    PluginFile::new()
        .group(GroupSpec::top(b"STAT").record(model))
        .group(inner_cells(vec![CellSpec::new(room, things)]))
}

/// The models, for the archive of the world.
pub fn files() -> Vec<(String, Vec<u8>)> {
    let rows = ROWS.iter().enumerate();
    let leaning = rows.flat_map(|(row, lies)| {
        (0..8).map(move |side| lies.tile(middle(row, side), Some(&format!("lean{side}"))))
    });
    // The last row has no texture of directions. The first of its tiles has the ways of one in its file, and the second too,
    // and is seen from behind.
    let smooth = [EAST_AND_SOUTH, ON_ITS_FACE].into_iter().enumerate();
    let smooth = smooth.map(|(column, ways)| {
        let has_ways = true;
        Lies { ways, has_ways }.tile(middle(ROWS.len(), column), None)
    });
    let file = Model {
        parts: leaning.chain(smooth).collect(),
        left_out: Vec::new(),
    };
    let file = file.to_file().and_then(|file| file.write());
    let bytes = file.expect("it is sound");
    vec![("meshes/made/leaning.nif".to_owned(), bytes)]
}

/// Goes above the middle of a sheet, where nothing but the lamp gives light.
fn above(shown: &mut Shown, sheet: Vec3, step: impl FnOnce(&mut Shown, &CameraState)) {
    let middle = Vec3::new(3.5, 0.0, 3.0) * STEP;
    let middle = if sheet == TURNED { -middle } else { middle };
    let camera = CameraState {
        place: sheet + middle + Vec3::Y * 12.0,
        rotation: Quat::from_rotation_x(-FRAC_PI_2),
        field_of_view: 0.7,
    };
    in_the_dark(shown, Space::Inside(id(SLOT, ROOM)), camera, |shown| {
        step(shown, &camera);
    });
}

/// Each tile is lit by the way its texture leans, whatever its file says of the ways of a texture, from behind, in a mirror
/// and when the thing is turned.
pub fn leaning(shown: &mut Shown) {
    for (sheet, turn) in [(SHEET, 0.0), (TURNED, PI)] {
        above(shown, sheet, |shown, camera| {
            hang(shown, [LAMP]);
            let picture = shown.picture();
            let turn = Quat::from_rotation_y(turn);
            let check = |row: usize, column: usize, way: Vec3| {
                let at = sheet + turn * middle(row, column);
                let to_lamp = (LAMP.place - at).normalize();
                let expected = (turn * way).dot(to_lamp).max(0.0) * falls_to(&LAMP, at);
                is(light_at(&picture, camera, at), expected);
            };
            for (row, lies) in ROWS.iter().enumerate() {
                for (column, side) in (0..8).enumerate() {
                    check(row, column, lies.faces(lean(side)));
                }
            }
            // Without a texture of directions the tile is flat, and its back is lit like its front.
            for column in 0..2 {
                check(ROWS.len(), column, Vec3::Y);
            }
        });
    }
}
