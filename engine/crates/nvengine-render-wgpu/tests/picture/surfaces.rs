// SPDX-License-Identifier: GPL-3.0-only

//! The steps with the surfaces of things: a room of their own with one lamp and no other light.
//!
//! The first model is a sheet of tiles that lie flat. Each has one of the eight textures of [`shapes`](super::shapes) that lean
//! to one side, the same files as on the ground. So a tile and the ground agree on which way a bump goes when both of them
//! are lit as the texture says.
//!
//! The second model has tiles whose material differs, in a row for each thing that a material can have.

use std::f32::consts::{FRAC_PI_2, PI};

use bevy::math::{Quat, Vec3};
use nvdata_nif::model::{Model, ModelPart, Tangents};
use nvdata_nif::surface::{Material, Shader, ShaderFlag, Surface};
use nvdata_testkit::dds::{Layout, masked_file};
use nvdata_testkit::plugin_file::{GroupSpec, PluginFile, RecordSpec};
use nvengine_render::CameraState;
use nvengine_render::place::LampState;
use nvengine_settings::SettingValue;
use nvengine_world::axes::to_plugin;
use nvsim_testkit::{CellSpec, id, inner_cells, object};
use nvsim_world::Space;

use super::Shown;
use super::light::{falls_to, hang, in_the_dark, is, light_at};
use super::shapes::{LAMP, gives_back, lean};
use super::world::thing;

/// The slot of the plugin, and what is in it.
const SLOT: u32 = 6;
const ROOM: u32 = 1;
const LEANING: u32 = 0x10;
const MATERIALS: u32 = 0x11;

/// How far it is from one tile to the next in metres, and half of the side of one.
const STEP: f32 = 1.0;
const HALF: f32 = 0.45;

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
/// Where the tiles are whose material differs.
const DIFFERENT: Vec3 = Vec3::new(-40.0, 0.0, 0.0);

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

    /// The tile with the textures of these names, one for each slot. An empty name is none.
    fn tile(&self, at: Vec3, textures: &[&str]) -> ModelPart {
        let [first, second, front] = self.ways;
        let corners = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
        let place = |[u, v]: [f32; 2]| {
            let from_middle = first * (2.0 * u - 1.0) + second * (2.0 * v - 1.0);
            to_plugin(at + from_middle * HALF)
        };
        let direction = |way: Vec3| vec![[way.x, -way.z, way.y]; 4];
        // From the front the corners go round against the clock.
        let is_other = first.cross(second).dot(front) < 0.0;
        let path = |name: &&str| match *name {
            "" => String::new(),
            name => format!("textures\\made\\{name}.dds"),
        };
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
            textures: textures.iter().map(path).collect(),
            double_sided: front.y < 0.0,
            ..ModelPart::default()
        }
    }
}

/// The tiles whose material differs: their textures, one for each slot, whether they have the flag for a spot of light, and
/// their numbers.
fn different() -> [Vec<([&'static str; 3], bool, Material)>; 2] {
    let spot = |glossiness, specular| Material {
        glossiness,
        specular,
        ..Material::default()
    };
    let glow = |glow, glow_scale| Material {
        glow: [glow; 3],
        glow_scale,
        ..Material::default()
    };
    let white = [1.0; 3];
    [
        vec![
            (["black", "shiny", ""], true, spot(200.0, white)),
            (["black", "shiny", ""], true, spot(20.0, white)),
            (["black", "shiny", ""], true, spot(200.0, [1.0, 0.0, 0.0])),
            (["black", "shiny", ""], false, spot(200.0, white)),
            (["black", "up", ""], true, spot(200.0, white)),
            (["black", "", ""], true, spot(200.0, white)),
        ],
        vec![
            (["bright", "up", "red"], false, glow(1.0, 1.0)),
            (["black", "up", "red"], false, glow(1.0, 0.5)),
            (["bright", "up", "red"], false, glow(0.0, 1.0)),
            (["bright", "", ""], false, glow(0.5, 1.0)),
            (["black", "", ""], false, glow(1.0, 1.0)),
        ],
    ]
}

const SHINE: usize = 0;
const GLOW: usize = 1;

/// The plugin with the room.
pub fn plugin() -> PluginFile {
    let models = [
        object(LEANING).sub(b"MODL", b"made\\leaning.nif\0"),
        object(MATERIALS).sub(b"MODL", b"made\\materials.nif\0"),
    ];
    let things = vec![
        thing(0x100, LEANING, SHEET, [0.0; 3], 1.0),
        thing(0x101, LEANING, TURNED, [0.0, 0.0, 180.0], 1.0),
        thing(0x102, MATERIALS, DIFFERENT, [0.0; 3], 1.0),
    ];
    let room = RecordSpec::new(b"CELL", ROOM).sub(b"DATA", &[1]);
    PluginFile::new()
        .group(
            models
                .into_iter()
                .fold(GroupSpec::top(b"STAT"), GroupSpec::record),
        )
        .group(inner_cells(vec![CellSpec::new(room, things)]))
}

/// The models, for the archive of the world.
pub fn files() -> Vec<(String, Vec<u8>)> {
    let rows = ROWS.iter().enumerate();
    let leaning = rows.flat_map(|(row, lies)| {
        (0..8).map(move |side| {
            let directions = format!("lean{side}");
            lies.tile(middle(row, side), &["bright", &directions])
        })
    });
    // The last row has no texture of directions. The first of its tiles has the ways of one in its file, and the second too,
    // and is seen from behind.
    let smooth = [EAST_AND_SOUTH, ON_ITS_FACE].into_iter().enumerate();
    let smooth = smooth.map(|(column, ways)| {
        let has_ways = true;
        Lies { ways, has_ways }.tile(middle(ROWS.len(), column), &["bright"])
    });
    let different = different().into_iter().enumerate();
    let different = different.flat_map(|(row, tiles)| {
        let tiles = tiles.into_iter().enumerate();
        tiles.map(move |(column, (textures, has_spot, material))| {
            let shader = Shader::default();
            let flags = shader.flags;
            let shader = Shader {
                flags: if has_spot {
                    flags.with(ShaderFlag::SPECULAR)
                } else {
                    flags
                },
                ..shader
            };
            ModelPart {
                surface: Some(Surface {
                    shader: Some(shader),
                    material: Some(material),
                    ..Surface::default()
                }),
                ..ROWS[0].tile(middle(row, column), &textures)
            }
        })
    });
    let red = masked_file(4, 4, 1, &Layout::ARGB8888, |_, _, _| 0xffff_0000);
    let model = |name: &str, parts: Vec<ModelPart>| {
        let left_out = Vec::new();
        let file = Model { parts, left_out }.to_file();
        let bytes = file.and_then(|file| file.write()).expect("it is sound");
        (format!("meshes/made/{name}.nif"), bytes)
    };
    vec![
        model("leaning", leaning.chain(smooth).collect()),
        model("materials", different.collect()),
        ("textures/made/red.dds".to_owned(), red),
    ]
}

fn room() -> Space {
    Space::Inside(id(SLOT, ROOM))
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
    in_the_dark(shown, room(), camera, |shown| {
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

/// Things of the game shine by their texture, and here they do as soon as the setting is on. A higher exponent makes a spot that
/// is brighter in its middle and smaller, its colour is that of the material, and there is none without the flag, without a
/// gloss and without a texture that has one.
pub fn shining(shown: &mut Shown) {
    let specular = |shown: &mut Shown, on| {
        shown.set("graphics.specular", SettingValue::Bool(on));
    };
    in_the_dark(shown, room(), CameraState::default(), |shown| {
        let shine = |shown: &mut Shown, column: usize, aside, colour| {
            let colour = Vec3::splat(colour);
            let lamp = LampState { colour, ..LAMP };
            gives_back(
                shown,
                room(),
                DIFFERENT + middle(SHINE, column),
                aside,
                lamp,
            )
        };
        for column in 0..6 {
            assert_eq!(shine(shown, column, 0.0, 0.3), Vec3::ZERO, "{column}");
        }
        specular(shown, true);
        let [sharp, dull] = [0, 1].map(|column| shine(shown, column, 0.0, 0.3).x);
        assert!(sharp > 3.0 * dull && dull > 0.005, "{sharp} {dull}");
        // Seen flat, every surface mirrors white too, so the lamp is nearly above the tile whose spot is red.
        let at = DIFFERENT + middle(SHINE, 2);
        let place = at + Vec3::new(4.0, 40.0, 0.0);
        let red = gives_back(shown, room(), at, 0.0, LampState { place, ..LAMP });
        assert!(red.x > 0.05 && red.y.max(red.z) < 0.001, "{red}");
        for column in 3..6 {
            assert_eq!(shine(shown, column, 0.0, 0.3), Vec3::ZERO, "{column}");
        }
        let [sharp, dull] = [0, 1].map(|column| shine(shown, column, 1.2, 3.0).x);
        assert!(dull > 1.5 * sharp && sharp > 0.0, "{sharp} {dull}");
        specular(shown, false);
        assert_eq!(shine(shown, 0, 0.0, 0.3), Vec3::ZERO);
    });
}

/// In a room without any light, a thing is seen by its own light alone: by its texture for that, or by its colours when it
/// has none.
pub fn glowing(shown: &mut Shown) {
    above(shown, DIFFERENT, |shown, camera| {
        let picture = shown.picture();
        // A material stores its colour as a texture does.
        let half = ((0.5_f32 + 0.055) / 1.055).powf(2.4);
        let expected = [
            Vec3::X,
            Vec3::X * 0.5,
            Vec3::ZERO,
            Vec3::splat(half),
            Vec3::ZERO,
        ];
        for (column, expected) in expected.into_iter().enumerate() {
            let seen = light_at(&picture, camera, DIFFERENT + middle(GLOW, column));
            assert!(
                seen.abs_diff_eq(expected, 0.02),
                "{column}: {seen} for {expected}"
            );
        }
    });
}
