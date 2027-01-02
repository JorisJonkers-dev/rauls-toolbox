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
use std::time::Duration;

use bevy::app::Update;
use bevy::camera::visibility::{NoAutoAabb, NoCpuCulling};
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
use bevy::render::camera::MipBias;
use bevy::transform::components::{GlobalTransform, Transform};
use nvdata_nif::model::{Alpha, AlphaTest, Model, ModelPart, Tangents, Transform as FileTransform};
use nvdata_nif::motion::{Channel, Curve, Key, Movement};
use nvdata_nif::surface::{
    AlphaRule, Billboard, BillboardKind, Changes, Edges, Fade, Lighting, Material, Shader,
    ShaderFlag, ShaderKind, Surface, SurfaceMotion, TextureChange, Timing,
};
use nvdata_testkit::dds::{Layout, mark_cube, masked_file, masked_header};
use nvdata_testkit::plugin_file::{GroupSpec, PluginFile, RecordSpec};
use nvengine_loop::MOST_TICKS_PER_FRAME;
use nvengine_render::place::{FogState, GlowState, LampState, Place};
use nvengine_render::{CameraState, InstanceId, LightState, Sky};
use nvengine_render_wgpu::Picture;
use nvengine_settings::{SettingValue, Settings};
use nvengine_wgpu_seam::{Beams, PartSystems, SceneCamera, ViewValues};
use nvengine_world::axes::to_plugin;
use nvsim_testkit::{CellSpec, id, inner_cells, object};
use nvsim_world::Space;

use super::light::{
    falls_to, hang, in_the_dark, in_the_fog, is_lit, light_at, of_number, place, shows, square,
    sunny,
};
use super::shapes::{LAMP, gives_back, lean};
use super::world::thing;
use super::{Shown, area, green};

/// The slot of the plugin, and what is in it.
const SLOT: u32 = 6;
const ROOM: u32 = 1;
/// A room with nothing but the tiles whose texture moves, which has a file of its own.
const NEXT_ROOM: u32 = 2;
const LEANING: u32 = 0x10;
const MATERIALS: u32 = 0x11;
const DECALS: u32 = 0x12;
const MOVING: u32 = 0x13;
const MIRRORS: u32 = 0x14;
const TURNING: u32 = 0x15;
const LEVELLED: u32 = 0x16;
const SHADOW: u32 = 0x17;
const NEXT: u32 = 0x18;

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
/// Where the tiles are whose texture moves with the time of the game.
const MOVING_AT: Vec3 = Vec3::new(40.0, 0.0, 40.0);
/// Where the tiles are that mirror their surroundings.
const MIRRORS_AT: Vec3 = Vec3::new(40.0, 0.0, -40.0);
/// Where the tiles are that turn with the camera.
const TURNING_AT: Vec3 = Vec3::new(-40.0, 0.0, -40.0);
/// Where the tile is that mirrors its surroundings at the level that is asked for.
const LEVELLED_AT: Vec3 = Vec3::new(0.0, 0.0, -40.0);
/// Where the sign is whose arm turns where only its shadow is seen.
const SHADOW_AT: Vec3 = Vec3::new(-20.0, 0.0, 20.0);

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

/// The motion of the tile whose texture moves: across the texture, from nothing to a whole width in four seconds of the
/// game, by a straight curve (claims C42 and C43 of `specs/nif/surfaces.md`).
fn drift() -> SurfaceMotion {
    SurfaceMotion {
        changes: Changes::Texture {
            of_shader: true,
            slot: 0,
            change: TextureChange::MoveAcross,
        },
        timing: Timing::default(),
        movement: Some(Movement::Number(Channel {
            rest: Some([0.0]),
            curve: Some(Curve::Linear(vec![
                Key {
                    time: 0.0,
                    value: [0.0],
                },
                Key {
                    time: 4.0,
                    value: [1.0],
                },
            ])),
        })),
        pictures: Vec::new(),
    }
}

/// Two tiles with the same texture of two colours: the first stays as it is, and the second has the motion of [`drift`] in
/// its file, so that the two can be compared in one picture.
fn moving() -> Vec<ModelPart> {
    [false, true]
        .into_iter()
        .enumerate()
        .map(|(column, drifts)| {
            #[allow(clippy::cast_precision_loss, reason = "there are two of them")]
            let at = Vec3::new(column as f32, 0.0, 0.0) * STEP * 2.0;
            let shader = Shader {
                kind: ShaderKind::NoLighting(Edges(3), ALIKE),
                ..Shader::default()
            };
            ModelPart {
                surface: Some(Surface {
                    shader: Some(shader),
                    motions: if drifts { vec![drift()] } else { Vec::new() },
                    ..Surface::default()
                }),
                unlit: true,
                ..ROWS[0].tile(at, &["halves"])
            }
        })
        .collect()
}

/// How far apart the tiles that mirror are, so that three of them fit into one picture.
const MIRROR_APART: f32 = 1.5;

/// The picture of the surroundings of [`mirror_tiles`]: six sides of one colour each, in the order +X, -X, +Y, -Y, +Z, -Z of
/// the axes of the game, where Z is up (claim C23 of `specs/nif/surfaces.md`).
fn sides() -> Vec<u8> {
    let colours: [u32; 6] = [
        0xffff_0000, // +X is red
        0xff00_ff00, // -X is green
        0xff00_00ff, // +Y is blue
        0xffff_ff00, // -Y is yellow
        0xffff_00ff, // +Z is magenta
        0xff00_ffff, // -Z is cyan
    ];
    let mut file = masked_header(4, 4, 1, &Layout::ARGB8888);
    mark_cube(&mut file);
    for colour in colours {
        for _ in 0..16 {
            file.extend_from_slice(&colour.to_le_bytes());
        }
    }
    file
}

/// Three tiles that lie flat and are lit: one plain, one that mirrors its surroundings at half strength through a mask
/// that lets half of it through, and one that mirrors at full strength but fades in the dark. The two that mirror have
/// the picture of [`sides`] for their surroundings.
fn mirror_tiles() -> Vec<ModelPart> {
    let mirror = |flags: &[ShaderFlag], strength: f32| Shader {
        flags: flags
            .iter()
            .fold(Shader::default().flags, |flags, flag| flags.with(*flag)),
        environment_scale: strength,
        ..Shader::default()
    };
    let tiles = [
        (Shader::default(), &["grey"][..]),
        (
            mirror(&[ShaderFlag::ENVIRONMENT], 0.5),
            &["grey", "", "", "", "sides", "veiled"][..],
        ),
        (
            mirror(
                &[ShaderFlag::ENVIRONMENT, ShaderFlag::ENVIRONMENT_LIGHT_FADE],
                1.0,
            ),
            &["grey", "", "", "", "sides"][..],
        ),
    ];
    tiles
        .into_iter()
        .enumerate()
        .map(|(column, (shader, textures))| {
            #[allow(clippy::cast_precision_loss, reason = "there are three of them")]
            let at = Vec3::new(column as f32 * MIRROR_APART, 0.0, 0.0);
            ModelPart {
                surface: Some(Surface {
                    shader: Some(shader),
                    ..Surface::default()
                }),
                ..ROWS[0].tile(at, textures)
            }
        })
        .collect()
}

/// A tile that mirrors its surroundings at full strength and does not fade in the dark, with the picture of [`levels`] for
/// its surroundings.
fn levelled_tile() -> Vec<ModelPart> {
    let shader = Shader {
        flags: Shader::default().flags.with(ShaderFlag::ENVIRONMENT),
        environment_scale: 1.0,
        ..Shader::default()
    };
    vec![ModelPart {
        surface: Some(Surface {
            shader: Some(shader),
            ..Surface::default()
        }),
        ..ROWS[0].tile(Vec3::ZERO, &["grey", "", "", "", "levels"])
    }]
}

/// The picture of the surroundings of [`levelled_tile`]: six sides that all agree, each with three levels, of which the
/// finest is red, the middle one green and the coarsest blue, so that the level a sample comes from can be seen.
fn levels() -> Vec<u8> {
    let colours: [u32; 3] = [
        0xffff_0000, // the finest level is red
        0xff00_ff00, // the middle one is green
        0xff00_00ff, // the coarsest is blue
    ];
    let mut file = masked_header(4, 4, 3, &Layout::ARGB8888);
    mark_cube(&mut file);
    for _side in 0..6 {
        for (level, colour) in colours.iter().enumerate() {
            let width = 4_usize >> level;
            for _ in 0..width * width {
                file.extend_from_slice(&colour.to_le_bytes());
            }
        }
    }
    file
}

/// Four tiles that hang below nodes of their own, each centred on the origin of its node and red on one
/// side alone: one below a node that turns about the axis that is up, one below a node that turns in all
/// directions, one below a node that turns about its own Z axis, which its file lays against the world,
/// and one below a node whose way of turning is not known. The first, the third and the fourth are signs
/// that stand upright and face +Z here, which is -Y of the file; the second lies on its back and faces up.
fn turning_tiles() -> Vec<ModelPart> {
    let shader = Shader {
        kind: ShaderKind::NoLighting(Edges(3), ALIKE),
        ..Shader::default()
    };
    let sign = Lies {
        ways: [Vec3::X, Vec3::Y, Vec3::Z],
        has_ways: false,
    };
    let identity = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    // A quarter turn about the X of the file, which lays the third sign on its face.
    let tilted = [[1.0, 0.0, 0.0], [0.0, 0.0, -1.0], [0.0, 1.0, 0.0]];
    // Where each node stands in the model, in metres here, and how it turns.
    let nodes = [
        (BillboardKind::Node(1), Vec3::ZERO, identity, sign),
        (
            BillboardKind::Node(0),
            Vec3::new(2.0, 1.0, 0.0),
            identity,
            ROWS[0],
        ),
        (
            BillboardKind::Node(5),
            Vec3::new(4.0, 0.0, 0.0),
            tilted,
            sign,
        ),
        (
            BillboardKind::Node(10),
            Vec3::new(6.0, 0.0, 0.0),
            identity,
            sign,
        ),
    ];
    nodes
        .into_iter()
        .map(|(kind, at, rotation, lies)| {
            let place = FileTransform {
                rotation,
                scale: 1.0,
                translation: to_plugin(at),
            };
            let below = FileTransform::default();
            ModelPart {
                surface: Some(Surface {
                    shader: Some(shader.clone()),
                    ..Surface::default()
                }),
                unlit: true,
                transform: place.after(&below),
                billboard: Some(Billboard {
                    kind,
                    place,
                    part: below,
                }),
                ..lies.tile(Vec3::ZERO, &["red"])
            }
        })
        .collect()
}

/// A part that lies flat and faces up, `across` and `along` metres from its middle to each side, in
/// this colour. Its corners go round as those of a tile that faces up do.
fn flat(middle: Vec3, across: f32, along: f32, colour: [f32; 4]) -> ModelPart {
    let corners = [
        [-across, -along],
        [across, -along],
        [across, along],
        [-across, along],
    ];
    ModelPart {
        positions: corners
            .map(|[x, z]| to_plugin(middle + Vec3::new(x, 0.0, z)))
            .into(),
        // The up of the game is the third axis of a file.
        normals: Some(vec![[0.0, 0.0, 1.0]; 4]),
        colours: Some(vec![colour; 4]),
        triangles: vec![[0, 2, 1], [0, 3, 2]],
        ..ModelPart::default()
    }
}

/// A sheet that catches a shadow, and above it an arm that turns about the middle of the sheet: a
/// plate that lies flat three metres up, out to the east and one and a half wide, below a node that
/// turns about the up axis. The plate is unlit and green, so that a picture shows at once whether it
/// is in it, and it throws a shadow, because it is not mixed and not a decal.
fn shadow_sign() -> Vec<ModelPart> {
    let ground = flat(Vec3::ZERO, 16.0, 16.0, [1.0, 1.0, 1.0, 1.0]);
    let shader = Shader {
        kind: ShaderKind::NoLighting(Edges(3), ALIKE),
        ..Shader::default()
    };
    // The node stands in the middle of the sheet, and the plate hangs below it, out of its middle.
    let place = FileTransform::default();
    let below = FileTransform::default();
    let arm = ModelPart {
        surface: Some(Surface {
            shader: Some(shader),
            ..Surface::default()
        }),
        unlit: true,
        // A part without light has one texture, even when it is none, and the places in it.
        textures: vec![String::new()],
        uv: Some([[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]].into()),
        transform: place.after(&below),
        billboard: Some(Billboard {
            kind: BillboardKind::Node(1),
            place,
            part: below,
        }),
        ..flat(Vec3::new(0.6, 3.0, 0.0), 0.6, 0.6, [0.0, 1.0, 0.0, 1.0])
    };
    vec![ground, arm]
}

/// The plugin with the room.
pub fn plugin() -> PluginFile {
    let models = [
        object(LEANING).sub(b"MODL", b"made\\leaning.nif\0"),
        object(MATERIALS).sub(b"MODL", b"made\\materials.nif\0"),
        object(DECALS).sub(b"MODL", b"made\\decals.nif\0"),
        object(MOVING).sub(b"MODL", b"made\\moving.nif\0"),
        object(MIRRORS).sub(b"MODL", b"made\\mirrors.nif\0"),
        object(TURNING).sub(b"MODL", b"made\\turning.nif\0"),
        object(LEVELLED).sub(b"MODL", b"made\\levelled.nif\0"),
        object(SHADOW).sub(b"MODL", b"made\\shadow.nif\0"),
        object(NEXT).sub(b"MODL", b"made\\next.nif\0"),
    ];
    let things = vec![
        thing(0x100, LEANING, SHEET, [0.0; 3], 1.0),
        thing(0x101, LEANING, TURNED, [0.0, 0.0, 180.0], 1.0),
        thing(0x102, MATERIALS, DIFFERENT, [0.0; 3], 1.0),
        thing(0x103, DECALS, MARKS, [0.0; 3], 1.0),
        thing(0x104, MOVING, MOVING_AT, [0.0; 3], 1.0),
        thing(0x105, MIRRORS, MIRRORS_AT, [0.0; 3], 1.0),
        thing(0x106, TURNING, TURNING_AT, [0.0; 3], 1.0),
        thing(0x107, LEVELLED, LEVELLED_AT, [0.0; 3], 1.0),
        thing(0x108, SHADOW, SHADOW_AT, [0.0; 3], 1.0),
    ];
    let next = vec![thing(0x109, NEXT, MOVING_AT, [0.0; 3], 1.0)];
    let cells = [(ROOM, things), (NEXT_ROOM, next)].map(|(room, things)| {
        let room = RecordSpec::new(b"CELL", room).sub(b"DATA", &[1]);
        CellSpec::new(room, things)
    });
    PluginFile::new()
        .group(
            models
                .into_iter()
                .fold(GroupSpec::top(b"STAT"), GroupSpec::record),
        )
        .group(inner_cells(cells.into()))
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
        model("moving", moving()),
        model("next", moving()),
        model("mirrors", mirror_tiles()),
        model("turning", turning_tiles()),
        model("levelled", levelled_tile()),
        model("shadow", shadow_sign()),
        texture("red", 0xffff_0000),
        texture("grey", 0xff80_8080),
        texture("clear", 0x80ff_8000),
        texture("veiled", 0xff80_0000),
        ("textures/made/sides.dds".to_string(), sides()),
        ("textures/made/levels.dds".to_string(), levels()),
        (
            "textures/made/halves.dds".to_string(),
            masked_file(4, 4, 1, &Layout::ARGB8888, |_, x, _| {
                if x < 2 { 0xffff_0000 } else { 0xff00_00ff }
            }),
        ),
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

/// A texture whose file moves it is drawn where the time of the game says (claims C42 and C43 of `specs/nif/surfaces.md`, a
/// `[hypothesis]`). Two tiles have the same texture, red on one half and blue on the other, and only the second has the motion
/// of [`drift`] in its file. While the game rests the two agree everywhere; after it has run, the second shows at each place
/// what the first shows so much further along as its curve gives for the time that has passed, and where that crosses the
/// middle of the texture the two disagree. Without the motion the second would still agree with the first everywhere.
pub fn moving_textures(shown: &mut Shown) {
    let camera = CameraState {
        place: MOVING_AT + Vec3::new(1.0, 3.5, 0.0),
        rotation: Quat::from_rotation_x(-FRAC_PI_2),
        field_of_view: 0.7,
    };
    in_the_dark(shown, room(), camera, |shown| {
        // Where a place across the texture of a tile is in the world, in the middle of the tile the other way.
        let at = |column: usize, across: f32| {
            #[allow(clippy::cast_precision_loss, reason = "there are two of them")]
            let column = column as f32;
            MOVING_AT + Vec3::new(column * STEP * 2.0 + (2.0 * across - 1.0) * HALF, 0.0, 0.0)
        };
        // The number that the curve of [`drift`] gives after this many seconds of the game.
        let drifted = |seconds: f32| (seconds / 4.0).clamp(0.0, 1.0);
        let seconds = |shown: &Shown| {
            shown
                .app
                .world()
                .resource::<ViewValues>()
                .time
                .as_secs_f32()
        };
        let acrosses = [0.15, 0.2, 0.25, 0.3, 0.35, 0.65, 0.7, 0.75, 0.8, 0.85];

        // While the game rests, the two tiles agree everywhere.
        let picture = shown.picture();
        assert!(
            drifted(seconds(shown)) < 0.05,
            "{}s have passed before the first picture",
            seconds(shown)
        );
        for across in acrosses {
            let still = light_at(&picture, &camera, at(0, across));
            let moved = light_at(&picture, &camera, at(1, across));
            assert!(
                still.abs_diff_eq(moved, 0.02),
                "{across} at rest: {still} for {moved}"
            );
        }

        // Let the game run until the motion is far enough along to cross the middle of the texture.
        // One frame makes only a few ticks of the game and discards the rest of its wall time, so
        // this takes several frames; more ticks at once let the time of the game pass faster here.
        let mut settings = shown.app.world_mut().resource_mut::<Settings>();
        let most = settings.get(MOST_TICKS_PER_FRAME);
        settings
            .set(MOST_TICKS_PER_FRAME.name(), SettingValue::Integer(60))
            .unwrap();
        let mut passed = seconds(shown);
        for _ in 0..48 {
            if drifted(passed) >= 0.35 {
                break;
            }
            shown.pass(Duration::from_millis(100));
            passed = seconds(shown);
        }
        shown
            .app
            .world_mut()
            .resource_mut::<Settings>()
            .set(MOST_TICKS_PER_FRAME.name(), SettingValue::Integer(most))
            .unwrap();
        let along = drifted(passed);
        assert!((0.3..=0.7).contains(&along), "after {passed}s");

        let picture = shown.picture();
        let mut crossed = 0;
        for across in acrosses {
            let shifted = across + along;
            if shifted > 0.9 {
                continue;
            }
            let still = light_at(&picture, &camera, at(0, across));
            let moved = light_at(&picture, &camera, at(1, across));
            let reference = light_at(&picture, &camera, at(0, shifted));
            // The tile with the motion shows what the other shows further along.
            assert!(
                moved.abs_diff_eq(reference, 0.1),
                "{across} after {passed}s: {moved} for {reference}"
            );
            // Where the shift crosses the middle, the two tiles disagree: red here, blue there.
            if across < 0.37 && shifted > 0.63 {
                crossed += 1;
                assert!(
                    still.x > still.z && moved.z > moved.x,
                    "{across} after {passed}s: {still} and {moved}"
                );
            }
        }
        assert!(crossed >= 2, "only {crossed} places cross the middle");
    });
}

/// Somebody goes from a room into the next and back, and both have textures that move. What was in the room that is left goes
/// from the card after the things of the next one are there, so its place in the lists of the card stands empty, and the
/// second time that is the last place of them. The card finds only the small buffer there that stands in for what is gone.
pub fn to_the_next_room_and_back(shown: &mut Shown) {
    let camera = CameraState {
        place: MOVING_AT + Vec3::new(1.0, 3.5, 0.0),
        rotation: Quat::from_rotation_x(-FRAC_PI_2),
        field_of_view: 0.7,
    };
    let at = MOVING_AT + Vec3::X * (0.2 * 2.0 - 1.0) * HALF;
    for way in 0..3 {
        for space in [room(), Space::Inside(id(SLOT, NEXT_ROOM))] {
            in_the_dark(shown, space, camera, |shown| {
                // What was left is gone some frames later.
                for _ in 0..8 {
                    shown.app.update();
                }
                let light = light_at(&shown.picture(), &camera, at);
                assert!(light.x > light.z + 0.1, "{space:?} the time {way}: {light}");
            });
        }
    }
}

/// A part that mirrors its surroundings shows their picture in the way that its surface reflects the eye, by the strength
/// of its file and through its mask (claims C23 and C24 of `specs/nif/surfaces.md`; the way inside a side and the red of the
/// mask are a `[hypothesis]`). Three tiles lie flat: one plain, one that mirrors at half strength through a mask that lets
/// half of it through, and one that mirrors at full strength but fades in the dark. Every side of the picture of the
/// surroundings is one colour, so from five places around the tiles the second shows the colour of the side that its
/// reflection points at, added to what the first shows, and the third shows nothing in the dark. Without the mirror the
/// second would agree with the first everywhere.
pub fn mirrors(shown: &mut Shown) {
    // The middle of the three tiles, which every camera looks at.
    let middle = MIRRORS_AT + Vec3::new(MIRROR_APART, 0.0, 0.0);
    // Where a place across the texture of a tile is in the world, in the middle of the tile the other way.
    let at = |column: usize, across: f32| {
        #[allow(clippy::cast_precision_loss, reason = "there are three of them")]
        let column = column as f32;
        MIRRORS_AT
            + Vec3::new(
                column * MIRROR_APART + (2.0 * across - 1.0) * HALF,
                0.0,
                0.0,
            )
    };
    // Where each camera stands, and the colour of the side that the reflection points at from there, as [`sides`] has it.
    let cameras = [
        (Vec3::new(0.0, 4.5, 0.0), Vec3::new(1.0, 0.0, 1.0)), // above: +Z, magenta
        (Vec3::new(0.0, 1.5, 4.0), Vec3::new(0.0, 0.0, 1.0)), // from +Z: +Y, blue
        (Vec3::new(0.0, 1.5, -4.0), Vec3::new(1.0, 1.0, 0.0)), // from -Z: -Y, yellow
        (Vec3::new(4.0, 1.5, 0.0), Vec3::new(0.0, 1.0, 0.0)), // from +X: -X, green
        (Vec3::new(-4.0, 1.5, 0.0), Vec3::new(1.0, 0.0, 0.0)), // from -X: +X, red
    ];
    for (offset, face) in cameras {
        let rotation = if offset.x == 0.0 && offset.z == 0.0 {
            Quat::from_rotation_x(-FRAC_PI_2)
        } else {
            Transform::default()
                .looking_to(-offset.normalize(), Vec3::Y)
                .rotation
        };
        let camera = CameraState {
            place: middle + offset,
            rotation,
            field_of_view: 0.7,
        };
        in_the_dark(shown, room(), camera, |shown| {
            let picture = shown.picture();
            // Half the strength of the file, and half through the mask, whose red is 128 of 255.
            let expected = face * 0.5 * (128.0 / 255.0);
            for across in [0.3, 0.5, 0.7] {
                let plain = light_at(&picture, &camera, at(0, across));
                let mirrored = light_at(&picture, &camera, at(1, across));
                let fades = light_at(&picture, &camera, at(2, across));
                assert!(
                    mirrored.abs_diff_eq(plain + expected, 0.03),
                    "{across} from {offset}: {mirrored} for {plain} and {expected}"
                );
                // In the dark the tile that fades gives nothing of its surroundings back.
                assert!(
                    fades.abs_diff_eq(plain, 0.03),
                    "{across} from {offset}: {fades} for {plain}"
                );
            }
        });
    }
}

/// A mirror whose file says that it fades in the dark gives back so much of its surroundings as the light of the room is of
/// the light that is seen as white ([`LampState::WHITE`]), in the same unit (a `[hypothesis]`). The tile that fades and the
/// plain tile beside it are seen in three rooms: one dark, one with a tenth of that white all around, and one with a fifth.
/// The difference between the two tiles is nothing in the dark, a tenth of the side that the reflection points at in the
/// second room, and a fifth in the third. Without the unit of the white the two lit rooms would give the same difference,
/// because any light at all would already count as full.
pub fn mirrors_fade_with_the_light_of_the_room(shown: &mut Shown) {
    // The middle of the three tiles, which the camera looks at, and where the middle of each tile is.
    let middle = MIRRORS_AT + Vec3::new(MIRROR_APART, 0.0, 0.0);
    let at = |column: usize| {
        #[allow(clippy::cast_precision_loss, reason = "there are three of them")]
        let column = column as f32;
        MIRRORS_AT + Vec3::new(column * MIRROR_APART, 0.0, 0.0)
    };
    // From +Z the reflection points at the +Y side, which is blue in [`sides`].
    let offset = Vec3::new(0.0, 1.5, 4.0);
    let camera = CameraState {
        place: middle + offset,
        rotation: Transform::default()
            .looking_to(-offset.normalize(), Vec3::Y)
            .rotation,
        field_of_view: 0.7,
    };
    let face = Vec3::new(0.0, 0.0, 1.0);
    shown.go(room(), camera);
    shown.app.update();
    let mut differences = Vec::new();
    for share in [0.0, 0.1, 0.2] {
        let around = Vec3::splat(LampState::WHITE * share);
        place(shown).light = Some(LightState {
            from: Vec3::Y,
            direct: Vec3::ZERO,
            around,
        });
        let picture = shown.picture();
        let plain = light_at(&picture, &camera, at(0));
        let fades = light_at(&picture, &camera, at(2));
        differences.push(fades - plain);
    }
    *place(shown) = Place::default();
    let (dark, tenth, fifth) = (differences[0], differences[1], differences[2]);
    assert!(
        dark.abs_diff_eq(Vec3::ZERO, 0.02),
        "in the dark the tile that fades gives nothing back: {dark}"
    );
    assert!(
        tenth.abs_diff_eq(face * 0.1, 0.03),
        "in a tenth of the white: {tenth} for {}",
        face * 0.1
    );
    assert!(
        fifth.abs_diff_eq(face * 0.2, 0.03),
        "in a fifth of the white: {fifth} for {}",
        face * 0.2
    );
    assert!(
        fifth.abs_diff_eq(tenth * 2.0, 0.03),
        "twice the light gives twice the surroundings: {fifth} for {tenth}"
    );
}

/// A mirror reads its surroundings at the level that is asked for, and not always at the finest one. The tile of
/// [`levelled_tile`] mirrors a picture whose levels are red, green and blue from the finest to the coarsest. Seen from above
/// it is red when the camera asks for the finest levels and blue when it asks for the coarsest ones. Without heeding what is
/// asked, both would be red.
pub fn mirrors_read_the_level_that_is_asked(shown: &mut Shown) {
    let offset = Vec3::new(0.0, 4.5, 0.0);
    let camera = CameraState {
        place: LEVELLED_AT + offset,
        rotation: Quat::from_rotation_x(-FRAC_PI_2),
        field_of_view: 0.7,
    };
    in_the_dark(shown, room(), camera, |shown| {
        // The camera that sees the scene, which the bias of the levels is put on.
        let world = shown.app.world_mut();
        let mut cameras = world.query_filtered::<Entity, With<SceneCamera>>();
        let eye = cameras.single(world).unwrap();
        let seen = |shown: &mut Shown, bias: f32| {
            shown.app.world_mut().entity_mut(eye).insert(MipBias(bias));
            light_at(&shown.picture(), &camera, LEVELLED_AT)
        };
        let finest = seen(shown, -10.0);
        let coarsest = seen(shown, 10.0);
        shown.app.world_mut().entity_mut(eye).remove::<MipBias>();
        assert!(
            finest.abs_diff_eq(Vec3::X, 0.03),
            "at the finest level: {finest} for red"
        );
        assert!(
            coarsest.abs_diff_eq(Vec3::Z, 0.03),
            "at the coarsest level: {coarsest} for blue"
        );
    });
}

/// A mirror reads its surroundings at one level on both sides of an edge of the cube, and draws no line
/// along the edge. The tile of [`levelled_tile`] is seen from low and near and a little to the side, so
/// that the way the eye is reflected crosses from one side of the [`levels`] picture to the next along a
/// slanted line through the middle of the tile. Every pixel of the tile must then read the finest level,
/// which is red: a level taken from how the place in a side changes from pixel to pixel jumps where two
/// pixels side by side take different sides, and the blocks of two by two along the line would read green
/// or blue.
pub fn mirrors_read_one_level_across_an_edge_of_the_cube(shown: &mut Shown) {
    // Low and near, and a little to the side: the edge of the cube, where the reflected way points
    // equally at two sides, lies along the middle of the tile and crosses the picture as a slanted line,
    // so that no block of two by two pixels lies along it.
    let offset = Vec3::new(0.13, 0.6, 0.6);
    let camera = CameraState {
        place: LEVELLED_AT + offset,
        rotation: Transform::default()
            .looking_to(-offset.normalize(), Vec3::Y)
            .rotation,
        field_of_view: 0.7,
    };
    in_the_dark(shown, room(), camera, |shown| {
        let picture = shown.picture();
        // Every pixel is the dark of the room around the tile, or the tile itself, which reads the
        // finest level, which is red, on both sides of the edge and along it.
        let mut tile = 0;
        for ([x, y], [r, g, b, _]) in picture.pixels() {
            let (r, g, b) = (f32::from(r), f32::from(g), f32::from(b));
            if r.max(g).max(b) < 30.0 {
                continue;
            }
            tile += 1;
            assert!(
                r > 2.0 * g && r > 2.0 * b,
                "the pixel at {x},{y} reads ({r}, {g}, {b}), not the finest level, which is red"
            );
        }
        assert!(
            tile > 5000,
            "the tile covers only {tile} pixels of the picture"
        );
    });
}

/// A part whose file turns it with the camera shows its front from the side that the eye is on (claims
/// C44 to C46 of `specs/nif/surfaces.md`; which side is the front and that it turns about its own origin
/// are a `[hypothesis]`). Four tiles hang below nodes of their own, each red on one side alone and
/// centred on the origin of its node, which turning does not move. From the north the first shows its
/// red face, turned round about the axis that is up, the second shows its face, tipped down to the eye,
/// and the last shows nothing: its way of turning is not known, so it is not turned and its back is
/// towards the eye. From below the second shows its face, and from the east the third shows its face,
/// turned about its own Z axis, which its file lays against the world. Without the turning the first
/// three would show nothing from those sides.
pub fn turning(shown: &mut Shown) {
    // The colour of the tiles as light, and the nothing that is behind a back that is not drawn.
    let (red, black) = (Vec3::X, Vec3::ZERO);
    // The middle of each tile in the world: the origin of its node.
    let (a, b, c, d) = (
        TURNING_AT,
        TURNING_AT + Vec3::new(2.0, 1.0, 0.0),
        TURNING_AT + Vec3::new(4.0, 0.0, 0.0),
        TURNING_AT + Vec3::new(6.0, 0.0, 0.0),
    );
    let camera = |from: Vec3, to: Vec3| CameraState {
        place: from,
        rotation: Transform::default()
            .looking_to((to - from).normalize(), Vec3::Y)
            .rotation,
        field_of_view: 0.7,
    };
    // From the north, where the backs of the first and the last are.
    let north = camera(
        TURNING_AT + Vec3::new(3.0, 0.5, -8.0),
        TURNING_AT + Vec3::new(3.0, 0.5, 0.0),
    );
    in_the_dark(shown, room(), north, |shown| {
        let picture = shown.picture();
        for (at, expected, name) in [
            (a, red, "the first"),
            (b, red, "the second"),
            (d, black, "the last"),
        ] {
            let seen = light_at(&picture, &north, at);
            assert!(
                seen.abs_diff_eq(expected, 0.02),
                "{name} from the north: {seen} for {expected}"
            );
        }
    });
    // From below the second, which lies on its back with its face up.
    let below = camera(b + Vec3::new(0.0, -0.8, 3.0), b);
    in_the_dark(shown, room(), below, |shown| {
        let picture = shown.picture();
        let seen = light_at(&picture, &below, b);
        assert!(
            seen.abs_diff_eq(red, 0.02),
            "the second from below: {seen} for {red}"
        );
    });
    // From the east the third, which its file lays on its face.
    let east = camera(c + Vec3::new(3.0, 1.0, 0.5), c);
    in_the_dark(shown, room(), east, |shown| {
        let picture = shown.picture();
        let seen = light_at(&picture, &east, c);
        assert!(
            seen.abs_diff_eq(red, 0.02),
            "the third from the east: {seen} for {red}"
        );
    });
}

/// Takes the mark off everything that the card culls by itself, so that the processor culls it.
/// What these steps prove must hold on a card that culls by itself and on one that does not; with
/// the mark on, the processor cannot know what is out of the picture, and the steps would prove
/// nothing about it. Two passes, because a part may be spawned by the frame between them.
fn on_the_processor(shown: &mut Shown) {
    for _ in 0..2 {
        shown.app.update();
        let world = shown.app.world_mut();
        let mut marked = world.query_filtered::<Entity, With<NoCpuCulling>>();
        let entities: Vec<Entity> = marked.iter(world).collect();
        for entity in entities {
            let _ = world.entity_mut(entity).remove::<NoCpuCulling>();
        }
    }
}

/// A texture that moves with the time of the game is current in the first frame in which its part
/// is seen, and not the numbers of when it was last seen. The two tiles of [`moving`] are seen in a
/// first picture, while the game rests; then the game runs while no picture is wanted, so that no
/// camera is on and nothing is written, and the card keeps the numbers of the first picture; then
/// the camera looks away for one picture, and comes back for exactly one frame. In that frame the
/// tile with the motion must show what the other shows further along by the time of that very
/// frame, and where the shift crosses the middle of the texture it must be blue, where the numbers
/// of the first picture would leave it red.
pub fn moving_textures_in_the_first_frame_they_are_seen(shown: &mut Shown) {
    let camera = CameraState {
        place: MOVING_AT + Vec3::new(1.0, 3.5, 0.0),
        rotation: Quat::from_rotation_x(-FRAC_PI_2),
        field_of_view: 0.7,
    };
    in_the_dark(shown, room(), camera, |shown| {
        // Where a place across the texture of a tile is in the world, as in [`moving_textures`].
        let at = |column: usize, across: f32| {
            #[allow(clippy::cast_precision_loss, reason = "there are two of them")]
            let column = column as f32;
            MOVING_AT + Vec3::new(column * STEP * 2.0 + (2.0 * across - 1.0) * HALF, 0.0, 0.0)
        };
        let drifted = |seconds: f32| (seconds / 4.0).clamp(0.0, 1.0);
        let seconds = |shown: &Shown| {
            shown
                .app
                .world()
                .resource::<ViewValues>()
                .time
                .as_secs_f32()
        };

        // The first picture, while the game rests: the two tiles agree, and both are red here.
        let picture = shown.picture();
        assert!(
            drifted(seconds(shown)) < 0.05,
            "{}s have passed before the first picture",
            seconds(shown)
        );
        let still = light_at(&picture, &camera, at(0, 0.15));
        let moved = light_at(&picture, &camera, at(1, 0.15));
        assert!(
            still.abs_diff_eq(moved, 0.02) && moved.x > moved.z,
            "at rest: {still} and {moved}"
        );

        // The processor culls from here on.
        on_the_processor(shown);

        // Let the game run while no picture is wanted. No camera is on in those frames, so nothing
        // is written, and the card keeps the numbers of the first picture.
        let mut settings = shown.app.world_mut().resource_mut::<Settings>();
        let most = settings.get(MOST_TICKS_PER_FRAME);
        settings
            .set(MOST_TICKS_PER_FRAME.name(), SettingValue::Integer(60))
            .unwrap();
        let mut passed = seconds(shown);
        for _ in 0..48 {
            if (0.45..=0.65).contains(&drifted(passed)) {
                break;
            }
            shown.pass(Duration::from_millis(100));
            passed = seconds(shown);
        }
        shown
            .app
            .world_mut()
            .resource_mut::<Settings>()
            .set(MOST_TICKS_PER_FRAME.name(), SettingValue::Integer(most))
            .unwrap();
        assert!(
            (0.45..=0.65).contains(&drifted(passed)),
            "after {passed}s the motion is not far enough along"
        );

        // The camera looks away for one picture: the tiles are out of its frustum, so nothing is
        // written then either.
        shown.go(
            room(),
            CameraState {
                rotation: Quat::from_rotation_x(FRAC_PI_2),
                ..camera
            },
        );
        shown.picture();

        // The camera comes back, and exactly one frame is drawn: the first in which the tiles are
        // seen again.
        shown.go(room(), camera);
        let before = seconds(shown);
        let picture = Picture::at_once(&mut shown.app);
        let after = seconds(shown);
        assert!(
            after - before < 1.0 / 60.0,
            "the one frame took {}s of the game",
            after - before
        );

        // The tile with the motion shows what the other shows further along by the time of this
        // frame, not by the time of the first picture.
        let along = drifted(after);
        for across in [0.1, 0.2, 0.3] {
            let moved = light_at(&picture, &camera, at(1, across));
            let reference = light_at(&picture, &camera, at(0, across + along));
            assert!(
                moved.abs_diff_eq(reference, 0.1),
                "{across} in the first frame back: {moved} for {reference}"
            );
        }
        // Where the shift crosses the middle of the texture the tile is blue now, and the numbers
        // of the first picture would leave it red.
        for across in [0.1, 0.2] {
            let moved = light_at(&picture, &camera, at(1, across));
            assert!(
                moved.z > moved.x,
                "{across} shows the numbers of an earlier frame: {moved}"
            );
        }
        let still = light_at(&picture, &camera, at(0, 0.1));
        assert!(
            still.x > still.z,
            "the tile without the motion moved: {still}"
        );
    });
}

/// A turning part outside the picture is turned in the first frame in which only its shadow is
/// seen. The plate hangs over a sheet under a lamp, and the camera looks at the sheet from the
/// south, so the plate is above the picture and only its shadow falls in it. With the culling on
/// the processor, the plate is put back in the pose its file gives it and one frame is run: in
/// that frame it must be turned towards the eye, and its shadow must lie in the picture.
pub fn a_turning_part_where_only_its_shadow_is_seen(shown: &mut Shown) {
    let camera = CameraState {
        place: SHADOW_AT + Vec3::new(-8.0, 0.4, 6.0),
        rotation: Transform::default()
            .looking_to(Vec3::new(0.0, -0.4, -6.0).normalize(), Vec3::Y)
            .rotation,
        field_of_view: 0.5,
    };
    let lamp = LampState {
        place: SHADOW_AT + Vec3::new(6.0, 5.0, 0.0),
        colour: Vec3::splat(2.0),
        radius: 20.0,
        exponent: 1.0,
        shadow: true,
        spot: None,
        walls: None,
    };
    in_the_dark(shown, room(), camera, |shown| {
        hang(shown, [lamp]);
        let _ = shown.picture();
        // The culling is on the processor: no part may skip the check of the processor.
        let arm = {
            let world = shown.app.world_mut();
            let mut marked = world.query_filtered::<Entity, With<NoCpuCulling>>();
            let entities: Vec<Entity> = marked.iter(world).collect();
            for entity in entities {
                let _ = world.entity_mut(entity).remove::<NoCpuCulling>();
            }
            let mut parts = world.query_filtered::<Entity, With<NoAutoAabb>>();
            let mut arm = None;
            for entity in parts.iter(world) {
                if (world.get::<GlobalTransform>(entity).unwrap().translation() - SHADOW_AT)
                    .length()
                    < 0.01
                {
                    arm = Some(entity);
                }
            }
            arm.expect("the plate is there")
        };
        assert!(
            shown.app.world().get::<NoCpuCulling>(arm).is_none(),
            "the plate still skips the check of the processor"
        );
        // The plate is put back in the pose its file gives it, so the frame below is the first in
        // which it can be turned.
        {
            let world = shown.app.world_mut();
            *world.get_mut::<GlobalTransform>(arm).unwrap() =
                GlobalTransform::from(Transform::from_translation(SHADOW_AT));
        }
        let picture = Picture::at_once(&mut shown.app);
        // The plate itself is not in the picture.
        assert!(
            area(&picture, green).is_none(),
            "the plate is in the picture"
        );
        // Its shadow is: these places of the sheet lie in it, and these lie in the light.
        for (x, z) in [
            (-8.5, 1.5),
            (-8.25, 2.5),
            (-8.0, 1.0),
            (-8.0, 2.5),
            (-7.5, 1.5),
        ] {
            let seen = light_at(&picture, &camera, SHADOW_AT + Vec3::new(x, 0.0, z));
            assert!(seen.x < 0.004, "no shadow at ({x}, {z}): {seen:?}");
        }
        for (x, z) in [(-7.0, -1.0), (-7.5, 3.5), (-7.25, -1.5)] {
            let seen = light_at(&picture, &camera, SHADOW_AT + Vec3::new(x, 0.0, z));
            assert!(
                seen.x > 0.012,
                "the sheet is dark at ({x}, {z}) though no shadow falls there: {seen:?}"
            );
        }
        // The plate is turned towards the eye in this very frame, not a frame later.
        let place = *shown.app.world().get::<GlobalTransform>(arm).unwrap();
        let (_, rotation, _) = place.to_scale_rotation_translation();
        // The front of a part that turns about the up axis is its positive Z.
        let front = rotation * Vec3::Z;
        let to_eye = camera.place - SHADOW_AT;
        let flat = |way: Vec3| (way - Vec3::Y * way.dot(Vec3::Y)).normalize();
        let agree = flat(front).dot(flat(to_eye));
        assert!(
            agree > 0.99,
            "the plate is not turned towards the eye in the first frame: {agree}"
        );
    });
}
