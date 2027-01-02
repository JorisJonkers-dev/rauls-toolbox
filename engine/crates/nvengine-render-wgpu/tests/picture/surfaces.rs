// SPDX-License-Identifier: GPL-3.0-only

//! The steps with the surfaces of things: a room of their own with one lamp and no other light.
//!
//! The first model is a sheet of tiles that lie flat. Each has one of the eight textures of [`shapes`](super::shapes) that lean
//! to one side, the same files as on the ground. So a tile and the ground agree on which way a bump goes when both of them
//! are lit as the texture says.
//!
//! The second model has tiles whose material differs, in a row for each thing that a material can have. In its last row each
//! tile lies over a grey one, and the two are mixed.

use std::f32::consts::{FRAC_PI_2, PI};

use bevy::app::Update;
use bevy::camera::{Camera3d, Hdr};
use bevy::color::{ColorToComponents, LinearRgba, Srgba};
use bevy::core_pipeline::prepass::DepthPrepass;
use bevy::ecs::entity::Entity;
use bevy::ecs::query::With;
use bevy::ecs::resource::Resource;
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::system::{Res, ResMut};
use bevy::ecs::world::EntityWorldMut;
use bevy::math::{Quat, Vec3};
use bevy::transform::components::Transform;
use nvdata_nif::model::{Alpha, AlphaTest, Model, ModelPart, Tangents};
use nvdata_nif::surface::{
    AlphaRule, Edges, Fade, Lighting, Material, Shader, ShaderFlag, ShaderKind, Surface,
};
use nvdata_testkit::dds::{Layout, masked_file};
use nvdata_testkit::plugin_file::{GroupSpec, PluginFile, RecordSpec};
use nvengine_render::place::{FogState, GlowState, LampState};
use nvengine_render::{CameraState, InstanceId, Sky};
use nvengine_settings::SettingValue;
use nvengine_wgpu_seam::{Beams, PartSystems, ViewValues};
use nvengine_world::axes::to_plugin;
use nvsim_testkit::{CellSpec, id, inner_cells, object};
use nvsim_world::Space;

use super::Shown;
use super::light::{
    falls_to, hang, in_the_dark, in_the_fog, is_lit, light_at, of_number, place, shows, square,
    sunny,
};
use super::shapes::{LAMP, gives_back, lean};
use super::world::thing;

/// The slot of the plugin, and what is in it.
const SLOT: u32 = 6;
const ROOM: u32 = 1;
const LEANING: u32 = 0x10;
const MATERIALS: u32 = 0x11;
const DECALS: u32 = 0x12;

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
/// Where the marks are that lie on other things at the same place.
const MARKS: Vec3 = Vec3::new(-40.0, 0.0, 40.0);
/// Where the wall stands, on which a mark lies that must throw no shadow. It faces the south.
const WALL: Vec3 = Vec3::new(6.0, 1.0, 0.0);
/// How the mark on the wall lies: upright, facing south like the wall.
const STANDING: Lies = Lies {
    ways: [Vec3::Y, Vec3::X, Vec3::Z],
    has_ways: false,
};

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

/// The textures of a tile, one for each slot, its flag for a spot of light or for a glow from outside, and its numbers.
type Different = ([&'static str; 3], Option<ShaderFlag>, Material);

const SPOT: Option<ShaderFlag> = Some(ShaderFlag::SPECULAR);
const OUTSIDE: Option<ShaderFlag> = Some(ShaderFlag::OUTSIDE_GLOW);

/// The tiles whose material differs.
fn different() -> [Vec<Different>; 2] {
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
    let too_bright = Material {
        glow: [1.0, 0.5, 0.5],
        ..glow(1.0, 8.0)
    };
    let white = [1.0; 3];
    [
        vec![
            (["black", "shiny", ""], SPOT, spot(200.0, white)),
            (["black", "shiny", ""], SPOT, spot(20.0, white)),
            (["black", "shiny", ""], SPOT, spot(200.0, [1.0, 0.0, 0.0])),
            (["black", "shiny", ""], None, spot(200.0, white)),
            (["black", "up", ""], SPOT, spot(200.0, white)),
            (["black", "", ""], SPOT, spot(200.0, white)),
            (["black", "shiny", ""], SPOT, spot(200.0, [0.0; 3])),
            (["black", "blocks", ""], SPOT, spot(200.0, white)),
            (["grey", "shiny", ""], SPOT, spot(20.0, white)),
        ],
        vec![
            (["bright", "up", "red"], None, glow(1.0, 1.0)),
            (["black", "up", "red"], None, glow(1.0, 0.5)),
            (["bright", "up", "red"], None, glow(0.0, 1.0)),
            (["bright", "", ""], None, glow(0.5, 1.0)),
            (["black", "", ""], None, glow(1.0, 1.0)),
            (["black", "up", "bright"], None, too_bright),
            (["black", "up", "red"], OUTSIDE, glow(0.5, 1.0)),
        ],
    ]
}

const SHINE: usize = 0;
const GLOW: usize = 1;
const MIXED: usize = 2;

/// The middle of a tile that is mixed. They lie in rows of eight, as more than ten beside each other are not in the picture.
fn mixed_at(number: usize) -> Vec3 {
    middle(MIXED + number / 8, number % 8)
}

/// What the tiles of the last rows have in their colours and in their alpha, and the grey of those under them.
const COLOUR: Vec3 = Vec3::new(1.0, HALF_STORED, 0.0);
const ALPHA: f32 = 128.0 / 255.0;
const GREY: Vec3 = Vec3::splat(HALF_STORED);
/// The light of 128 of 255 in a texture.
const HALF_STORED: f32 = 0.215_861;

/// A tile without light that is mixed with what is under it.
#[allow(
    clippy::struct_excessive_bools,
    reason = "each bool is one switch of a tile"
)]
struct Mixed {
    /// The number of what it is multiplied with, and that of what is behind it.
    factors: [u16; 2],
    /// It is left out where its alpha is not greater than this.
    cut: Option<u8>,
    texture: &'static str,
    /// Whether its corners have the colours, in place of a texture.
    corners: bool,
    alpha: f32,
    fade: Fade,
    /// Whether the numbers of its fade count.
    falls: bool,
    outside: bool,
    /// How far it is over the grey one, in metres. Without this there is no grey one.
    over: Option<f32>,
}

const ALIKE: Fade = Fade {
    start: 1.0,
    stop: 0.0,
    start_alpha: 1.0,
    stop_alpha: 1.0,
};

/// By its alpha, as most of what is mixed.
const USUAL: Mixed = Mixed {
    factors: [6, 7],
    cut: None,
    texture: "clear",
    corners: false,
    alpha: 1.0,
    fade: ALIKE,
    falls: false,
    outside: false,
    over: Some(0.1),
};

/// Seen from right above it has three quarters less.
const FALLS: Fade = Fade {
    start: 0.0,
    stop: 1.0,
    start_alpha: 1.0,
    stop_alpha: 0.25,
};

const MIXTURES: [Mixed; 12] = [
    USUAL,
    Mixed {
        factors: [6, 0],
        ..USUAL
    },
    Mixed {
        factors: [0, 0],
        ..USUAL
    },
    // A painted shadow of the games: it has no texture, and no flag that says that its colours count.
    Mixed {
        factors: [1, 2],
        texture: "",
        corners: true,
        ..USUAL
    },
    Mixed {
        cut: Some(100),
        ..USUAL
    },
    Mixed {
        cut: Some(128),
        ..USUAL
    },
    Mixed {
        alpha: 0.5,
        ..USUAL
    },
    // Smoke is soft over 0.3 metres, and this is half of that.
    Mixed {
        over: Some(0.15),
        fade: FALLS,
        falls: true,
        ..USUAL
    },
    Mixed {
        texture: "",
        ..USUAL
    },
    Mixed {
        outside: true,
        ..USUAL
    },
    // A sign: its file has the numbers of a fade, and no flag that says that they count.
    Mixed {
        over: Some(0.15),
        fade: FALLS,
        ..USUAL
    },
    // A sheet of a beam. The grey one shines by itself, and where that is before a flame it is not exact what comes on top of it.
    Mixed {
        factors: [6, 0],
        outside: true,
        over: None,
        ..USUAL
    },
];

impl Mixed {
    fn part(&self, at: Vec3) -> ModelPart {
        let [own, behind] = self.factors;
        let test = self.cut.map_or(0, |_| 1 << 9 | 4 << 10);
        let shader = Shader::default();
        let mut flags = shader.flags;
        if self.falls {
            // As mist in the games, it leaves no depth. All that the second number has here is the flag for that.
            flags.second = 0;
            flags = flags.with(ShaderFlag::FADES_BY_ANGLE);
        }
        let shader = Shader {
            kind: ShaderKind::NoLighting(Edges(3), self.fade),
            flags: if self.outside {
                flags.with(ShaderFlag::OUTSIDE_GLOW)
            } else {
                flags
            },
            ..shader
        };
        ModelPart {
            surface: Some(Surface {
                shader: Some(shader),
                material: Some(Material {
                    alpha: self.alpha,
                    ..Material::default()
                }),
                alpha: Some(AlphaRule {
                    flags: 1 | own << 1 | behind << 5 | test,
                    threshold: self.cut.unwrap_or(0),
                }),
                ..Surface::default()
            }),
            unlit: true,
            alpha: Alpha {
                blend: true,
                test: self.cut.map(|threshold| AlphaTest {
                    function: 4,
                    threshold,
                }),
            },
            colours: self.corners.then(|| vec![[1.0, ALPHA, 0.0, 1.0]; 4]),
            ..ROWS[0].tile(at, &[self.texture])
        }
    }

    /// The grey one under it, which has no light either.
    fn under(&self, at: Vec3) -> Option<ModelPart> {
        let over = self.over?;
        let kind = ShaderKind::NoLighting(Edges(3), ALIKE);
        let shader = Shader {
            kind,
            ..Shader::default()
        };
        Some(ModelPart {
            surface: Some(Surface {
                shader: Some(shader),
                ..Surface::default()
            }),
            unlit: true,
            ..ROWS[0].tile(at - Vec3::Y * over, &["grey"])
        })
    }
}

/// A tile without light at this place, with this colour on its corners and these flags of its shader. A mark goes over the
/// other diagonal than the tile under it, with the same side up, so that the two do not have the same depth in one pixel.
fn mark(lies: Lies, at: Vec3, colour: [f32; 4], flags: &[ShaderFlag], is_decal: bool) -> ModelPart {
    let mut part = lies.tile(at, &[""]);
    let shader = Shader::default();
    let flags = flags.iter().fold(shader.flags, |all, flag| all.with(*flag));
    let shader = Shader {
        flags,
        kind: ShaderKind::NoLighting(Edges(3), ALIKE),
        ..shader
    };
    if is_decal {
        part.triangles = vec![[0, 3, 1], [1, 3, 2]];
    }
    ModelPart {
        surface: Some(Surface {
            shader: Some(shader),
            ..Surface::default()
        }),
        unlit: true,
        colours: Some(vec![colour; 4]),
        ..part
    }
}

/// A mark that takes light and shadows, as the marks of the game do: a decal over a tile of the wall.
fn lit_mark(lies: Lies, at: Vec3, colour: [f32; 4]) -> ModelPart {
    let mut part = mark(lies, at, colour, &[ShaderFlag::DECAL], true);
    part.unlit = false;
    if let Some(surface) = &mut part.surface
        && let Some(shader) = &mut surface.shader
    {
        shader.kind = ShaderKind::Lighting(Lighting::default());
    }
    part
}

/// The colours of the marks and of the tiles under them, as a file stores them.
const MARK_COLOUR: [f32; 4] = [1.0, 0.0, 0.0, 1.0];
const UNDER_COLOUR: [f32; 4] = [0.0, 0.0, 1.0, 1.0];

/// Where the pairs of a tile and a mark over it are, from the place of their model.
fn mark_at(column: usize) -> Vec3 {
    #[allow(clippy::cast_precision_loss, reason = "there are a few of them")]
    let column = column as f32;
    Vec3::new(column, 0.0, 0.0) * STEP * 2.0
}

/// The tiles under the marks, the marks themselves — one with the flag of a decal, and one with the flag of a dynamic
/// decal — and a wall in the light of a lamp, with a mark on it.
fn marks() -> Vec<ModelPart> {
    let pairs: [&[ShaderFlag]; 2] = [&[ShaderFlag::DECAL], &[ShaderFlag::DYNAMIC_DECAL]];
    let on_the_ground = pairs.into_iter().enumerate().flat_map(|(column, flags)| {
        let at = mark_at(column);
        [
            mark(ROWS[0], at, UNDER_COLOUR, &[], false),
            mark(ROWS[0], at, MARK_COLOUR, flags, true),
        ]
    });
    let wall = square(Vec3::Z, WALL, 2.0, [1.0, 1.0, 1.0]);
    // A decal stands a little off its host where the host leans, as this one does: its shape would
    // fall beside it on the wall.
    let on_the_wall = lit_mark(STANDING, WALL + Vec3::new(0.0, 0.0, 0.2), MARK_COLOUR);
    on_the_ground.chain([wall, on_the_wall]).collect()
}

/// The plugin with the room.
pub fn plugin() -> PluginFile {
    let models = [
        object(LEANING).sub(b"MODL", b"made\\leaning.nif\0"),
        object(MATERIALS).sub(b"MODL", b"made\\materials.nif\0"),
        object(DECALS).sub(b"MODL", b"made\\decals.nif\0"),
    ];
    let things = vec![
        thing(0x100, LEANING, SHEET, [0.0; 3], 1.0),
        thing(0x101, LEANING, TURNED, [0.0, 0.0, 180.0], 1.0),
        thing(0x102, MATERIALS, DIFFERENT, [0.0; 3], 1.0),
        thing(0x103, DECALS, MARKS, [0.0; 3], 1.0),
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
    // Two that are equally grey: one by its texture, and one by its corners.
    let grey = [("grey", 255_u8), ("bright", 128)].into_iter().enumerate();
    let grey = grey.map(|(column, (texture, corner))| {
        let corner = f32::from(corner) / 255.0;
        ModelPart {
            colours: Some(vec![[corner, corner, corner, 1.0]; 4]),
            ..ROWS[0].tile(middle(ROWS.len(), 2 + column), &[texture])
        }
    });
    let different = different().into_iter().enumerate();
    let different = different.flat_map(|(row, tiles)| {
        let tiles = tiles.into_iter().enumerate();
        tiles.map(move |(column, (textures, flag, material))| {
            let shader = Shader::default();
            let flags = shader.flags;
            let shader = Shader {
                flags: flag.map_or(flags, |flag| flags.with(flag)),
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
    let mixed = MIXTURES.iter().enumerate().flat_map(|(column, mixed)| {
        let at = mixed_at(column);
        let under = mixed.under(at);
        under.into_iter().chain([mixed.part(at)])
    });
    let texture = |name: &str, pixel: u32| {
        let file = masked_file(4, 4, 1, &Layout::ARGB8888, |_, _, _| pixel);
        (format!("textures/made/{name}.dds"), file)
    };
    let model = |name: &str, parts: Vec<ModelPart>| {
        let left_out = Vec::new();
        let file = Model { parts, left_out }.to_file();
        let bytes = file.and_then(|file| file.write()).expect("it is sound");
        (format!("meshes/made/{name}.nif"), bytes)
    };
    vec![
        model("leaning", leaning.chain(smooth).chain(grey).collect()),
        model("materials", different.chain(mixed).collect()),
        model("decals", marks()),
        texture("red", 0xffff_0000),
        texture("grey", 0xff80_8080),
        texture("clear", 0x80ff_8000),
    ]
}

fn room() -> Space {
    Space::Inside(id(SLOT, ROOM))
}

/// The room, and where a white tile lies in it and a black one, both without gloss.
pub fn white_and_black() -> (Space, [Vec3; 2]) {
    let white = SHEET + middle(ROWS.len(), 0);
    (room(), [white, DIFFERENT + middle(SHINE, 4)])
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

/// Goes above both sheets under the lamp, one after the other. The step gets where each tile is that leans, and to where it faces.
pub fn on_sheets(
    shown: &mut Shown,
    mut step: impl FnMut(&mut Shown, &CameraState, Vec<(Vec3, Vec3)>),
) {
    for (sheet, turn) in [(SHEET, 0.0), (TURNED, PI)] {
        let turn = Quat::from_rotation_y(turn);
        let rows = ROWS.iter().enumerate();
        let tiles = rows.flat_map(|(row, lies)| {
            (0..8).zip(0..8).map(move |(column, side)| {
                let at = sheet + turn * middle(row, column);
                (at, turn * lies.faces(lean(side)))
            })
        });
        let tiles = tiles.collect();
        above(shown, sheet, |shown, camera| {
            hang(shown, [LAMP]);
            step(shown, camera, tiles);
        });
    }
}

/// Each tile is lit by the way its texture leans, whatever its file says of the ways of a texture, from behind, in a mirror
/// and when the thing is turned.
pub fn leaning(shown: &mut Shown) {
    for (sheet, turn) in [(SHEET, 0.0), (TURNED, PI)] {
        above(shown, sheet, |shown, camera| {
            hang(shown, [LAMP]);
            let picture = shown.picture();
            let turn = Quat::from_rotation_y(turn);
            let coloured = |row: usize, column: usize, way: Vec3, colour: f32| {
                let at = sheet + turn * middle(row, column);
                let expected = falls_to(&LAMP, at, turn * way) * colour;
                shows(light_at(&picture, camera, at), expected);
            };
            let check = |row, column, way| coloured(row, column, way, 1.0);
            for (row, lies) in ROWS.iter().enumerate() {
                for (column, side) in (0..8).enumerate() {
                    check(row, column, lies.faces(lean(side)));
                }
            }
            // Without a texture of directions the tile is flat, and its back is lit like its front.
            for column in 0..2 {
                check(ROWS.len(), column, Vec3::Y);
            }
            // The colour of a corner is stored as that of a texture, and counts once.
            for column in 2..4 {
                coloured(ROWS.len(), column, Vec3::Y, 128.0 / 255.0);
            }
        });
    }
}

/// Things of the game shine by their texture, and here they do as soon as the setting is on. A higher exponent makes a spot that
/// is brighter in its middle and smaller, its colour is that of the material or white when that is black, and there is none
/// without the flag, without a gloss and without a texture that has one.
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
        for column in 0..8 {
            assert_eq!(shine(shown, column, 0.0, 0.3), Vec3::ZERO, "{column}");
        }
        specular(shown, true);
        let [sharp, dull] = [0, 1].map(|column| shine(shown, column, 0.0, 0.3).x);
        assert!(sharp > 3.0 * dull && dull > 0.005, "{sharp} {dull}");
        assert_eq!(shine(shown, 6, 0.0, 0.3), Vec3::splat(sharp));
        // Seen flat, every surface mirrors white too, so the lamp is nearly above the tile whose spot is red.
        let at = DIFFERENT + middle(SHINE, 2);
        let place = at + Vec3::new(4.0, 40.0, 0.0);
        let red = gives_back(shown, room(), at, 0.0, LampState { place, ..LAMP });
        assert!(red.x > 0.05 && red.y.max(red.z) < 0.001, "{red}");
        // The last one has its directions in a file that has no room for a gloss.
        for column in [3, 4, 5, 7] {
            assert_eq!(shine(shown, column, 0.0, 0.3), Vec3::ZERO, "{column}");
        }
        let [sharp, dull] = [0, 1].map(|column| shine(shown, column, 1.2, 3.0).x);
        assert!(dull > 1.5 * sharp && sharp > 0.0, "{sharp} {dull}");
        specular(shown, false);
        assert_eq!(shine(shown, 0, 0.0, 0.3), Vec3::ZERO);
    });
}

/// In the light of a weather a thing is as bright from every side, and its gloss is light on top: it takes nothing away.
pub fn in_a_weather(shown: &mut Shown) {
    in_the_dark(shown, room(), CameraState::default(), |shown| {
        place(shown).light = None;
        // Half of the light of this sun falls on the tile.
        let from = Vec3::new(3_f32.sqrt(), 1.0, 0.0);
        shown.app.insert_resource(sunny(from, true));
        let at = DIFFERENT + middle(SHINE, 8);
        let mut seen = |height: f32, specular: bool| {
            shown.set("graphics.specular", SettingValue::Bool(specular));
            let to_camera = Vec3::new(0.0, height, 1.0).normalize();
            let camera = CameraState {
                place: at + to_camera * 20.0,
                rotation: Transform::default()
                    .looking_to(-to_camera, Vec3::Y)
                    .rotation,
                field_of_view: 0.5,
            };
            shown.go(room(), camera);
            light_at(&shown.picture(), &camera, at)
        };
        for height in [4.0, 1.0, 0.25] {
            let dull = seen(height, false);
            is_lit(dull, of_number(0.5) * of_number(128.0 / 255.0));
            let glossy = seen(height, true);
            assert!(glossy.cmpge(dull).all(), "{glossy} {dull} from {height}");
        }
        shown.set("graphics.specular", SettingValue::Bool(false));
        shown.app.insert_resource(Sky(None));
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
            // It is brought down to twice as bright as white, with each of its colours.
            Vec3::new(1.0, 2.0 * half, 2.0 * half),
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

/// What asks for the light of its place has the one that the place says: something without a light on it in its colours, and a glow
/// in those of its texture. Until one is there, the first is white and the second glows as its file says.
pub fn from_outside(shown: &mut Shown) {
    let thing = InstanceId(id(SLOT, 0x102));
    // A material stores its colour as a texture does.
    let own = LinearRgba::from(Srgba::rgb(0.5, 0.5, 0.5)).red;
    let red = Vec3::X;
    let light = Vec3::new(0.5, 0.25, 1.0);
    above(shown, DIFFERENT, |shown, camera| {
        for (light, unlit, glows) in [
            (None, Vec3::ONE, own * red),
            (Some(light), light, light * red),
            (Some(light * 0.5), light * 0.5, light * 0.5 * red),
            (None, Vec3::ONE, own * red),
        ] {
            let glows_of = light.map(|colour| (thing, GlowState { colour }));
            place(shown).glows = glows_of.into_iter().collect();
            let picture = shown.picture();
            let mixed = number(GREY).lerp(number(COLOUR * unlit), ALPHA);
            for (at, expected) in [(mixed_at(9), mixed), (middle(GLOW, 6), number(glows))] {
                let seen = number(light_at(&picture, camera, DIFFERENT + at));
                assert!(
                    seen.abs_diff_eq(expected, 0.012),
                    "{light:?} at {at}: {seen} for {expected}"
                );
            }
        }
    });
}

/// The numbers of a screen for a light.
fn number(light: Vec3) -> Vec3 {
    Srgba::from(LinearRgba::from_vec3(light)).to_vec3()
}

/// Whether what shines adds its light, as in the enhanced look.
#[derive(Resource)]
struct AddsLight(bool);

#[allow(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]
fn add_light(adds: Res<'_, AddsLight>, mut values: ResMut<'_, ViewValues>) {
    values.adds_light = adds.0;
}

/// The light in the air is that of its place too. One sheet of it adds no more than white, and its number also where a flame adds its
/// light. Weaker ones have their part of the number, and there is none right before the eye.
pub fn beams(shown: &mut Shown) {
    let thing = InstanceId(id(SLOT, 0x102));
    let at = DIFFERENT + mixed_at(11);
    shown
        .app
        .insert_resource(AddsLight(true))
        .add_systems(Update, add_light.in_set(PartSystems));
    above(shown, DIFFERENT, |shown, camera| {
        shown.app.insert_resource(Beams::Weaker(0.0));
        let ground = number(light_at(&shown.picture(), camera, at));
        shown.app.insert_resource(Beams::OfTheFiles);
        let adds = |shown: &mut Shown, camera: &CameraState, light: Vec3, part: f32| {
            place(shown).glows = [(thing, GlowState { colour: light })].into();
            let sheet = (COLOUR * light).min(Vec3::ONE);
            let expected = ground + number(sheet) * ALPHA * part;
            let seen = number(light_at(&shown.picture(), camera, at));
            assert!(
                seen.abs_diff_eq(expected.min(Vec3::ONE), 0.012),
                "{light} {part}: {seen} for {expected}"
            );
        };
        let light = Vec3::new(0.5, 1.0, 0.0);
        adds(shown, camera, light, 1.0);
        adds(shown, camera, light * 4.0, 1.0);
        shown.app.insert_resource(Beams::Weaker(0.4));
        adds(shown, camera, light, 0.4);
        // Brighter than white is white.
        let [bright, white] = [light * 4.0, light].map(|light| {
            place(shown).glows = [(thing, GlowState { colour: light })].into();
            light_at(&shown.picture(), camera, at)
        });
        assert!(bright.abs_diff_eq(white, 0.012), "{bright} for {white}");
        shown.app.insert_resource(Beams::Weaker(0.0));
        adds(shown, camera, light, 0.0);
        // From near by: a sheet at half of the way between where there is none of it and where it is whole.
        shown.app.insert_resource(Beams::Weaker(1.0));
        for (away, part) in [(0.25, 0.0), (1.15, 0.5), (2.5, 1.0)] {
            let near = CameraState {
                place: at + Vec3::Y * away,
                ..*camera
            };
            shown.app.insert_resource(near);
            adds(shown, &near, light, part);
        }
        shown.app.insert_resource(Beams::default());
    });
    shown.app.insert_resource(AddsLight(false));
}

/// Whether smoke ends softly, for a step that has no setting for it.
#[derive(Resource)]
struct Soft(bool);

fn soften(soft: Option<Res<'_, Soft>>, mut values: ResMut<'_, ViewValues>) {
    values.soft = soft.is_some_and(|soft| soft.0);
}

/// Changes something of the camera.
fn change_eye(shown: &mut Shown, change: impl FnOnce(&mut EntityWorldMut<'_>)) {
    let world = shown.app.world_mut();
    let mut eyes = world.query_filtered::<Entity, With<Camera3d>>();
    let eye = eyes.single(world).unwrap();
    change(&mut world.entity_mut(eye));
}

/// Looks at each tile of the last rows over its grey one, from right above. The numbers of a screen are mixed when the camera keeps
/// what is brighter than white, as the camera of the scene does, and light with another one. So much is left of the tile that fades by
/// the angle, because that is what mist does.
fn mixes(shown: &mut Shown, camera: &CameraState, by_numbers: bool, left: f32) {
    let at = |column| DIFFERENT + mixed_at(column);
    let angle = (camera.place - at(7)).normalize().y;
    let counts = |light: Vec3| {
        if by_numbers { number(light) } else { light }
    };
    let [grey, colour] = [GREY, COLOUR].map(counts);
    let over = |alpha: f32| grey.lerp(colour, alpha);
    let expected = [
        over(ALPHA),
        grey + colour * ALPHA,
        grey + colour,
        grey * colour,
        over(ALPHA),
        grey,
        over(ALPHA * 0.5),
        over(ALPHA * (1.0 - 0.75 * angle) * left),
        grey,
        // Nothing says a light for this one, so it is white.
        over(ALPHA),
        over(ALPHA),
    ];
    let picture = shown.picture();
    for (column, expected) in expected.into_iter().enumerate() {
        let seen = counts(light_at(&picture, camera, at(column)));
        let expected = expected.min(Vec3::ONE);
        assert!(
            seen.abs_diff_eq(expected, 0.012),
            "{column}, by numbers {by_numbers}, {left} left: {seen} for {expected}"
        );
    }
}

/// What is mixed comes together with what is under it as its file says: by the alpha of its texture, of the whole part and of
/// the angle, added, multiplied, or left out where it is too clear. What cannot be drawn right is not there. In a fog a part
/// that is added fades away and never brings the fog a second time.
pub fn mixing(shown: &mut Shown) {
    shown
        .app
        .add_systems(Update, soften.in_set(PartSystems))
        .insert_resource(Soft(false));
    above(shown, DIFFERENT, |shown, camera| {
        mixes(shown, camera, true, 1.0);
        change_eye(shown, |eye| {
            eye.insert(DepthPrepass);
        });
        shown.app.insert_resource(Soft(true));
        mixes(shown, camera, true, 0.5);
        shown.app.insert_resource(Soft(false));
        change_eye(shown, |eye| {
            eye.remove::<(Hdr, DepthPrepass)>();
        });
        mixes(shown, camera, false, 1.0);

        let at = |column| DIFFERENT + mixed_at(column);
        // Half of the way through this fog.
        let colour = Vec3::new(0.0, 0.0, 0.5);
        place(shown).fog = Some(FogState {
            colour,
            near: 0.0,
            far: 24.0,
            power: 1.0,
            end: None,
        });
        let picture = shown.picture();
        for column in 1..4 {
            let away = camera.place.distance(at(column)) / 24.0;
            // What is multiplied goes to white with the fog, and what is added to nothing, so both leave the fog before them
            // alone. They cannot know how bright the ground was, and take it to be as bright as the fog.
            let ground = in_the_fog(GREY, colour, away);
            let added = in_the_fog(colour + COLOUR, colour, away) - colour;
            let expected = match column {
                3 => ground * in_the_fog(COLOUR, Vec3::ONE, away),
                1 => ground + added * ALPHA,
                _ => ground + added,
            };
            let expected = expected.min(Vec3::ONE);
            let seen = light_at(&picture, camera, at(column));
            assert!(
                seen.abs_diff_eq(expected, 0.02),
                "{column} in the fog: {seen} for {expected}"
            );
        }
        place(shown).fog = None;
        change_eye(shown, |eye| {
            eye.insert(Hdr);
        });
    });
}

/// A mark lies on what is under it at the same place and is seen there without flicker, by the flag of its file: claim C48 of
/// `specs/nif/surfaces.md`, a `[hypothesis]`. The mark is red and the tile under it is blue, so the colour says which of the
/// two won in a pixel. The two go over different diagonals, and the points are beside those, where their depths differ; from
/// the side, where the difference grows, a mark without its bias would lose some of them.
///
/// A mark throws no shadow, also not its own shape. The bias that pulls it towards the eye pulls it towards the lamp in
/// the map of the shadows, so a mark that threw one would lie as its own shadow over the wall it lies on. A lamp east of
/// the wall lights it and draws what is around it, and the mark stands a little off the wall as one does on a slope, so
/// that shape falls on the wall beside the mark.
pub fn decals(shown: &mut Shown) {
    let target = MARKS + Vec3::new(1.0, 0.0, 0.0);
    let spots = [
        Vec3::new(0.2, 0.0, 0.0),
        Vec3::new(-0.2, 0.0, 0.0),
        Vec3::new(0.0, 0.0, 0.2),
        Vec3::new(0.0, 0.0, -0.2),
    ];
    for offset in [Vec3::new(0.0, 2.0, 6.0), Vec3::new(0.0, 6.0, 2.0)] {
        let camera = CameraState {
            place: target + offset,
            rotation: Transform::default()
                .looking_to(-offset.normalize(), Vec3::Y)
                .rotation,
            field_of_view: 0.7,
        };
        in_the_dark(shown, room(), camera, |shown| {
            let picture = shown.picture();
            for column in 0..2 {
                for spot in spots {
                    let at = MARKS + mark_at(column) + spot;
                    let seen = light_at(&picture, &camera, at);
                    assert!(
                        seen.x > 0.3 && seen.x > 3.0 * seen.z,
                        "{column} at {spot} from {offset}: {seen}"
                    );
                }
            }
        });
    }
    let lamp = LampState {
        place: MARKS + WALL + Vec3::new(3.0, 1.0, 1.5),
        colour: Vec3::splat(0.8),
        radius: 12.0,
        exponent: 1.0,
        shadow: true,
        spot: None,
        walls: None,
    };
    let away = Vec3::new(0.0, 0.0, 5.0);
    let camera = CameraState {
        place: MARKS + WALL + away,
        rotation: Transform::default()
            .looking_to(-away.normalize(), Vec3::Y)
            .rotation,
        field_of_view: 0.7,
    };
    in_the_dark(shown, room(), camera, |shown| {
        hang(shown, [lamp.clone()]);
        let picture = shown.picture();
        // The wall beside the mark is as bright as the lamp alone makes it, on the west where the
        // shape of the mark would fall and on the east where it would not: the mark lies on it
        // without a shadow of its own.
        let beside = [-0.9, -0.8, -0.7, -0.6, -0.55, -0.5, 1.0];
        for side in beside {
            for up in [-0.35, 0.0, 0.35] {
                let at = MARKS + WALL + Vec3::new(side, up, 0.0);
                let seen = light_at(&picture, &camera, at);
                shows(seen, falls_to(&lamp, at, Vec3::Z));
            }
        }
        // The mark itself is as bright as the lamp alone makes it too. The bias that pulls it
        // towards the eye pulls it towards the lamp in the map of the shadows, so a mark that
        // threw one would darken its own place.
        let red = Vec3::new(1.0, 0.0, 0.0);
        for side in [-0.25, 0.0, 0.25] {
            let at = MARKS + WALL + Vec3::new(side, 0.0, 0.2);
            let seen = light_at(&picture, &camera, at);
            shows(seen, falls_to(&lamp, at, Vec3::Z) * red);
        }
    });
}
