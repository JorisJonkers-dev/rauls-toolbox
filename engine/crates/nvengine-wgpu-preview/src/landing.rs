// SPDX-License-Identifier: GPL-3.0-only

//! Tern Landing: the small place beside the settings of the first screen, where no game runs.
//!
//! It is a made-up ferry landing at a lake of which a pond is left, with lime-washed walls, teal wood and tiled roofs between sand
//! and flat hills. All of it is made here by code: no file is read, and nothing is taken from a game. It has something for each
//! option: a road at a slant, thin wires and a fence, a barn with gaps in its wall, lamps beside the road that one sees from a
//! rise at its south end, a flat west for a low sun, grass and bushes beside the road, a camp fire that smokes, hills, and mountains
//! far away.
//!
//! [`Landing::make`] is the one place where a larger town can take over: it gives the things, the ground, the lamps, the plants
//! and the fire, and the views of [`crate::views`] say from where they are seen.

#![allow(
    clippy::many_single_char_names,
    reason = "corners, colours and places in a plane have the names that they have in a drawing"
)]

mod block;
mod far;
pub mod fire;
mod paint;
mod plants;
mod shape;
mod textures;
mod water;

use std::collections::BTreeMap;
use std::f32::consts::FRAC_PI_2;
use std::sync::{Arc, OnceLock};

use bevy::asset::{Assets, Handle};
use bevy::image::Image;
use bevy::math::{Quat, Vec3};
use bevy::mesh::Mesh;
use nvdata_resolve::FormId;
use nvengine_assets::material::{Gloss, MaterialTexture, TextureRole};
use nvengine_assets::{AlphaUse, AssetLoader, Look, Material, Model, Part, TextureKind};
use nvengine_render::place::{
    BloomState, CoverState, EmitterState, EyeState, LampState, ScreenState, SourceId, WallsState,
    WaterId, WaterState,
};
use nvengine_render::{
    CellId, GroundPoint, GroundState, InstanceId, LandDirections, LandTexture, LayerState,
    MeshState, QuarterState,
};
use nvengine_wgpu_particles::Effects;
use nvengine_world::axes::to_bevy;

use block::Block;
use far::Far;
use paint::between;
use plants::Meadow;
use shape::Shape;

use crate::views::Tint;

/// How long a side of a cell is, in the units of a plugin.
const CELL: f32 = 4096.0;
/// How many cells of ground there are around the middle, in each direction.
const CELLS: i32 = 8;
/// How far apart the posts beside the road are, in metres.
const BETWEEN_POSTS: f32 = 24.0;
/// How many posts there are, all on the way north.
const POSTS: u8 = 17;
/// How high the lamp of a post hangs.
const LAMP: f32 = 5.1;

/// The box of dust in the barn: its middle and its sides.
pub const DUST: (Vec3, Vec3) = (Vec3::new(-14.0, 2.2, 16.0), Vec3::new(7.8, 4.2, 9.8));
/// The same for the dust that the wind lifts over the road.
pub const DUST_ON_THE_ROAD: (Vec3, Vec3) =
    (Vec3::new(-18.0, 4.0, -4.0), Vec3::new(52.0, 9.0, 46.0));

/// A look of the screen as a game gives it to such a land, for the options that change something of it. The numbers are made up.
pub fn tint(tint: Tint) -> ScreenState {
    let cover = |colour, share| CoverState { colour, share };
    let (saturation, tint) = match tint {
        Tint::HotLand => (1.0, cover(Vec3::new(1.0, 0.75, 0.3), 0.5)),
        Tint::ColdNight => (0.5, cover(Vec3::new(0.45, 0.65, 0.6), 0.6)),
    };
    ScreenState {
        eye: EyeState {
            speed: 0.9,
            goal: 1.0,
            most: 1.0,
        },
        bloom: BloomState {
            radius: 7.0,
            from: 0.35,
            strength: 1.5,
        },
        saturation,
        contrast: 1.0,
        contrast_middle: 0.5,
        brightness: 1.0,
        tint,
        fade: cover(Vec3::ZERO, 0.0),
        blur: 0.0,
        double: 0.0,
        from_middle: None,
        focus: None,
    }
}

/// Everything of the place.
#[derive(Debug, Default)]
pub struct Landing {
    pub things: BTreeMap<InstanceId, MeshState>,
    pub ground: BTreeMap<CellId, Arc<GroundState>>,
    pub lamps: BTreeMap<SourceId, LampState>,
    /// The two in the barn. They burn for an option that counts in a room.
    pub lamps_inside: BTreeMap<SourceId, LampState>,
    pub waters: BTreeMap<WaterId, WaterState>,
    pub emitters: BTreeMap<SourceId, EmitterState>,
    /// The mist on the ground. It is there for an option that says how mist ends.
    pub mist: BTreeMap<SourceId, EmitterState>,
    pub meadow: Meadow,
    pub far: Far,
    /// What stops the light of the lamps, and where it does. Nobody works that out until it is wanted.
    blocks: Vec<Block>,
    walls: OnceLock<BTreeMap<SourceId, WallsState>>,
    /// They keep what was made here, because the loader forgets what nobody holds.
    kept: Kept,
}

#[derive(Debug, Default)]
#[allow(dead_code, reason = "nobody reads them; they are only held")]
struct Kept {
    models: Vec<Handle<Model>>,
    images: Vec<Handle<Image>>,
    effects: Vec<Handle<Effects>>,
}

/// Goes from 0 to 1 between two numbers, soft at both ends.
fn smooth(from: f32, to: f32, at: f32) -> f32 {
    let t = ((at - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The hills with a flat top: to the east and to the south, how far to the edge, and how high.
const HILLS: [[f32; 4]; 5] = [
    [74.0, -252.0, 58.0, 33.0],
    [-104.0, -300.0, 66.0, 25.0],
    [-262.0, 78.0, 50.0, 25.0],
    [236.0, -70.0, 70.0, 38.0],
    [-330.0, -190.0, 60.0, 30.0],
];

/// How much of a hill is below a place, from 0 to 1, and how high that one is.
fn hill(x: f32, z: f32) -> f32 {
    let of_one = |[east, south, wide, high]: [f32; 4]| {
        let [dx, dz] = [x - east, z - south];
        let turn = dz.atan2(dx);
        let edge = wide * (1.0 + 0.10 * (turn * 5.0).sin() + 0.06 * (turn * 11.0 + east).cos());
        let far = dx.hypot(dz);
        // Rubble below, and a steep wall above it.
        high * (0.34 * (1.0 - smooth(edge, edge + 30.0, far))
            + 0.66 * (1.0 - smooth(edge - 5.0, edge + 2.0, far)))
    };
    HILLS.map(of_one).into_iter().fold(0.0, f32::max)
}

/// How high the ground is. The road is level and climbs a rise at its south end. What was the lake is to the east.
pub fn height(x: f32, z: f32) -> f32 {
    let away = smooth(9.0, 60.0, x.abs());
    let dunes =
        (x * 0.043 + (z * 0.019).sin() * 1.7).sin() * 0.75 + (x * 0.017 - z * 0.026).cos() * 0.7;
    let lake = (x - 62.0).hypot(z + 20.0);
    away * dunes + hill(x, z) + 9.0 * smooth(26.0, 64.0, z) - 3.2 * (1.0 - smooth(16.0, 44.0, lake))
}

fn slope(x: f32, z: f32) -> Vec3 {
    let step = 0.5;
    let rise = |dx: f32, dz: f32| height(x + dx, z + dz) - height(x - dx, z - dz);
    Vec3::new(-rise(step, 0.0), 2.0 * step, -rise(0.0, step)).normalize()
}

/// The colour of the ground from far away: paler on the lake, redder and in layers on the hills, and never the same for long.
fn shade(x: f32, z: f32) -> [u8; 3] {
    let up = height(x, z);
    let slow = 0.5 + 0.25 * ((x * 0.011).sin() + (z * 0.013 + x * 0.004).cos());
    let sand = between([0.93, 0.88, 0.80], [1.0, 0.97, 0.90], slow);
    let layer = 0.5 + 0.5 * (up * 0.95 + 1.2 * (x * 0.05).sin()).sin();
    let red = between([0.80, 0.55, 0.42], [1.0, 0.80, 0.62], layer);
    let tone = between(sand, red, hill(x, z) * 0.25);
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a part is between 0 and 1"
    )]
    tone.map(|part| (part * 255.0) as u8)
}

/// How much of the ground is road there, from 0 to 1.
fn road(x: f32) -> f32 {
    ((3.9 - x.abs()) / 1.6).clamp(0.0, 1.0)
}

/// An id of this place. It is one of the highest, so that what a game begins with beside it has others.
fn id(number: u32) -> FormId {
    FormId::from_u64(0xFF_0000 + u64::from(number)).unwrap_or(FormId::MAX)
}

/// A place on the ground.
fn on(x: f32, z: f32) -> Vec3 {
    Vec3::new(x, height(x, z), z)
}

/// Where dry bushes stand, and how each is turned: thinner toward the road and not on it, and none where a house is.
fn dry_bushes() -> Vec<(Vec3, f32)> {
    let all = (0..230u8).map(|one| {
        let turn = f32::from(one) * 2.4;
        let x = turn.sin().signum() * (9.5 + 88.0 * turn.sin().powi(2));
        (on(x, 58.0 - 1.45 * f32::from(one)), turn)
    });
    let all = all.filter(|(place, _)| place.y > -1.4 && is_free(place.x, place.z));
    all.collect()
}

/// Whether neither a house nor the camp fire is there.
fn is_free(x: f32, z: f32) -> bool {
    let house = |east: f32, south: f32| (x - east).abs() < 7.0 && (z - south).abs() < 8.0;
    let [east, south] = fire::AT;
    let is_at_the_fire = (x - east).hypot(z - south) < 2.6;
    !is_at_the_fire && !house(-14.0, 16.0) && !house(-11.5, -17.0) && !house(11.0, -31.0)
}

/// Where the dead trees stand, and how they are turned.
fn snags() -> [(Vec3, f32); 7] {
    let snags = [
        (19.0, -14.0, 0.4),
        (-24.0, -2.0, 2.2),
        (15.0, -58.0, 1.1),
        (-19.0, -71.0, 3.0),
        (-31.0, 27.0, 0.9),
        (66.0, -17.0, 0.7),
        (74.0, -41.0, 2.6),
    ];
    snags.map(|(x, z, turn)| (on(x, z), turn))
}

/// A part of a model: its shape, its texture and how its alpha counts.
type Piece = (Shape, &'static str, Look);

/// The images of the textures of the models, by name.
fn textures(images: &mut AssetLoader<'_, Image>) -> BTreeMap<&'static str, Handle<Image>> {
    textures::all()
        .into_iter()
        .map(|(name, kind, image)| (name, images.put(&file(name), kind, image)))
        .collect()
}

impl Landing {
    /// Makes all of it, and gives the loader what has the names of its files.
    pub fn make(
        meshes: &mut Assets<Mesh>,
        images: &mut AssetLoader<'_, Image>,
        models: &mut AssetLoader<'_, Model>,
        effects: &mut AssetLoader<'_, Effects>,
    ) -> Self {
        let known = textures(images);
        let mut landing = Self::default();
        let mut number = 0;
        let mut add = |name: &str, pieces: Vec<Piece>, places: &[(Vec3, f32)]| {
            let mut model = Model::default();
            let blocks = block::large(&pieces);
            let parts = pieces.into_iter().map(|(shape, texture, look)| Part {
                mesh: meshes.add(shape.mesh()),
                colour: known.get(texture).cloned(),
                look,
                material: material(&known, texture),
            });
            model.parts.extend(parts);
            let path = self::model(name);
            landing.kept.models.push(models.put(&path, (), model));
            for &(place, turned) in places {
                number += 1;
                let state = MeshState {
                    model: Arc::clone(&path),
                    place,
                    rotation: Quat::from_rotation_y(turned),
                    size: 1.0,
                };
                landing
                    .blocks
                    .extend(blocks.iter().map(|it| it.stands(place, state.rotation)));
                landing.things.insert(InstanceId(id(number)), state);
            }
        };
        add(
            "ferry-house",
            ferry_house(),
            &[(on(-11.5, -17.0), FRAC_PI_2)],
        );
        add(
            "net-shed",
            net_shed(),
            &[(on(11.0, -31.0), -FRAC_PI_2 - 0.12)],
        );
        add("barn", barn(), &[(on(-14.0, 16.0), 0.0)]);
        add(
            "rack",
            rack(),
            &[
                (on(7.2, -9.0), 0.25),
                (on(8.4, -13.5), 0.1),
                // One stands in what is left of the lake.
                (on(53.0, -6.0), 0.9),
            ],
        );
        let fences: Vec<_> = (0..7u8)
            .map(|one| (on(-6.4, -28.0 - 4.0 * f32::from(one)), FRAC_PI_2))
            .collect();
        add("fence", fence(), &fences);
        let posts: Vec<_> = (0..POSTS)
            .map(|one| (on(5.0, 6.0 - BETWEEN_POSTS * f32::from(one)), 0.0))
            .collect();
        add("post", post(), &posts);
        add(
            "crates",
            crates(),
            &[(on(-6.6, -11.0), 0.4), (on(6.9, -22.0), 1.1)],
        );
        add("bush", bush(), &dry_bushes());
        add("snag", snag(), &snags());
        // The model of a tuft stands nowhere by itself: the grass has it.
        add(plants::TUFT, plants::tuft(), &[]);
        let [x, z] = fire::AT;
        let burns = on(x, z);
        add(fire::NAME, fire::hearth(), &[(burns, 0.0)]);
        let porch = on(-7.9, -17.0) + Vec3::Y * 2.35;
        landing.lamps = lamps(&posts, porch, fire::lamp(burns));
        landing.lamps_inside = lamps_inside(on(-14.0, 16.0));
        let source = |number| SourceId {
            form: id(0x1001),
            number,
        };
        let burning = fire::emitter(fire::NAME, burns);
        landing.emitters = BTreeMap::from([(source(0), burning)]);
        let [x, z] = fire::MIST_AT;
        let mist = fire::emitter(fire::MIST, on(x, z));
        landing.mist = BTreeMap::from([(source(1), mist)]);
        landing.meadow = Meadow::new();
        landing.far = Far::make(meshes, &known, |name, part| {
            let mut model = Model::default();
            model.parts.push(part);
            landing
                .kept
                .models
                .push(models.put(&self::model(name), (), model));
        });
        landing.ground = ground();
        let pond = WaterId::Placed(InstanceId(id(number + 1)));
        landing.waters = BTreeMap::from([(pond, water::pond())]);
        landing.kept.images = known.into_values().collect();
        for (name, particles) in [(fire::NAME, fire::burns()), (fire::MIST, fire::mist())] {
            let made = Effects::of(&particles, images);
            let made = effects.put(&model(name), (), made);
            landing.kept.effects.push(made);
        }
        landing
    }

    /// Where the light of a lamp of this place ends.
    pub fn walls(&self, lamp: SourceId) -> Option<WallsState> {
        let walls = self.walls.get_or_init(|| {
            let lamps = self.lamps.iter().chain(&self.lamps_inside);
            lamps
                .map(|(id, lamp)| (*id, block::walls(&self.blocks, lamp)))
                .collect()
        });
        walls.get(&lamp).cloned()
    }
}

/// The lamp of each post, the one in the porch, and the light of the fire. They are warm, and throw no shadow, because there are
/// many.
fn lamps(posts: &[(Vec3, f32)], porch: Vec3, fire: LampState) -> BTreeMap<SourceId, LampState> {
    let of_a_post = posts
        .iter()
        .map(|(place, _)| *place + Vec3::new(-1.35, LAMP - 0.35, 0.0));
    let lamps = of_a_post.chain([porch]).map(|place| LampState {
        place,
        colour: Vec3::new(1.9, 1.24, 0.6),
        radius: 15.0,
        exponent: 1.0,
        shadow: false,
        spot: None,
        walls: None,
    });
    let form = id(0x1000);
    let all = (1..).map(|number| SourceId { form, number });
    all.zip(lamps.chain([fire])).collect()
}

/// The lamps of the barn, one on each side of its middle. Each lights a part of the floor and of the walls.
fn lamps_inside(barn: Vec3) -> BTreeMap<SourceId, LampState> {
    let lamps = [-2.6, 2.6].map(|south| LampState {
        place: barn + Vec3::new(0.6, 2.5, south),
        colour: Vec3::new(1.4, 1.1, 0.75),
        radius: 5.5,
        exponent: 1.0,
        shadow: false,
        spot: None,
        walls: None,
    });
    let form = id(0x1002);
    let all = (0..).map(|number| SourceId { form, number });
    all.zip(lamps).collect()
}

/// What a thing with this texture has besides its colours. The glazed tiles and the painted wood have bumps, and shine.
fn material(known: &BTreeMap<&str, Handle<Image>>, texture: &str) -> Material {
    let way = format!("{texture}-way");
    let Some(image) = known.get(way.as_str()) else {
        return Material::default();
    };
    Material {
        textures: vec![MaterialTexture {
            role: TextureRole::Direction,
            path: file(&way),
            kind: TextureKind::Values,
            image: Some(image.clone()),
        }],
        gloss: Some(Gloss {
            colour: [1.0; 3],
            sharpness: 60.0,
        }),
        ..Material::default()
    }
}

fn model(name: &str) -> Arc<str> {
    format!("meshes/tern-landing/{name}.nif").into()
}

fn file(name: &str) -> String {
    format!("textures/tern-landing/{name}.dds")
}

/// The ground of every cell: sand, packed earth, the cracked floor of the lake, rock on the hills, and the road on it.
fn ground() -> BTreeMap<CellId, Arc<GroundState>> {
    let land = |name: &str, gloss| LandTexture {
        colours: file(name).into(),
        directions: Some(LandDirections {
            file: file(&format!("{name}-way")).into(),
            gloss,
        }),
    };
    let [sand, earth, cracked, rock] =
        ["sand", "earth", "cracked", "rock"].map(|name| land(name, None));
    let setts = land("setts", Some(40));
    let cells = (-CELLS..CELLS).flat_map(|y| (-CELLS..CELLS).map(move |x| [x, y]));
    let of_a_cell = |[east, north]: [i32; 2]| {
        #[allow(clippy::cast_precision_loss, reason = "there are few points")]
        let at = |x: usize, y: usize| {
            let step = CELL / (GroundState::SIDE - 1) as f32;
            let flat = to_bevy([
                east as f32 * CELL + x as f32 * step,
                north as f32 * CELL + y as f32 * step,
                0.0,
            ]);
            [flat.x, flat.z]
        };
        let points =
            (0..GroundState::SIDE).flat_map(|y| (0..GroundState::SIDE).map(move |x| at(x, y)));
        let points = points.map(|[x, z]| GroundPoint {
            place: Vec3::new(x, height(x, z), z),
            normal: slope(x, z),
            colour: shade(x, z),
        });
        let quarter = |quarter: usize| {
            let first =
                [quarter % 2, quarter / 2].map(|half| half * (GroundState::QUARTER_SIDE - 1));
            let covers = |share: &dyn Fn([f32; 2]) -> f32| {
                let side = 0..GroundState::QUARTER_SIDE;
                let all = side.clone().flat_map(|y| side.clone().map(move |x| [x, y]));
                all.map(|[x, y]| {
                    #[allow(
                        clippy::cast_possible_truncation,
                        clippy::cast_sign_loss,
                        reason = "a share of 255"
                    )]
                    let part =
                        (share(at(first[0] + x, first[1] + y)).clamp(0.0, 1.0) * 255.0) as u8;
                    part
                })
                .collect::<Box<[u8]>>()
            };
            // Packed earth beside the road, and in patches of some ten metres that keep the sand from looking like a floor.
            let patch = |x: f32, z: f32| {
                let waves = (x * 0.083 + (z * 0.05).sin() * 2.1).sin()
                    * (z * 0.071 + (x * 0.037).cos() * 1.9).sin();
                (waves - 0.18) * 2.4
            };
            let packed = |[x, z]: [f32; 2]| {
                ((9.5 - x.abs()) / 4.5)
                    .max(patch(x, z))
                    .min(1.0 - hill(x, z) * 0.2)
            };
            let layers = [
                (&earth, covers(&packed)),
                (&cracked, covers(&|[x, z]| (-height(x, z) - 0.9) * 1.3)),
                (&rock, covers(&|[x, z]| hill(x, z) * 0.22 - 0.3)),
                (&setts, covers(&|[x, _]| road(x))),
            ];
            let layers = layers
                .into_iter()
                .filter(|(_, opacity)| opacity.iter().any(|one| *one > 0));
            QuarterState {
                base: Some(sand.clone()),
                layers: layers
                    .map(|(texture, opacity)| LayerState {
                        texture: Some(texture.clone()),
                        opacity,
                    })
                    .collect(),
            }
        };
        GroundState {
            points: points.collect(),
            quarters: [0, 1, 2, 3].map(quarter),
        }
    };
    let all = cells
        .zip(1..)
        .map(|(cell, number)| (CellId(id(0x2000 + number)), Arc::new(of_a_cell(cell))));
    all.collect()
}

const PLAIN: Look = Look {
    unlit: false,
    double_sided: false,
    alpha: AlphaUse::Opaque,
};
const CUT: Look = Look {
    unlit: false,
    double_sided: true,
    alpha: AlphaUse::Cut(0.5),
};
const SHINES: Look = Look {
    unlit: true,
    double_sided: false,
    alpha: AlphaUse::Opaque,
};

/// Two sides of a roof over a house, along x, and the two triangles below it.
fn roof(roof: &mut Shape, ends: &mut Shape, [long, deep]: [f32; 2], from: f32, high: f32) {
    let (x, z, over) = (long / 2.0, deep / 2.0, 0.45);
    let rise = high / z;
    let (low, eaves) = (from - over * rise, z + over);
    for side in [1.0_f32, -1.0] {
        let at = |x: f32, down: bool, lift: f32| {
            let (y, z) = if down {
                (low, side * eaves)
            } else {
                (from + high, 0.0)
            };
            Vec3::new(x * side, y + lift, z)
        };
        let ends_at = x + over;
        let top = [
            at(-ends_at, true, 0.12),
            at(ends_at, true, 0.12),
            at(ends_at, false, 0.12),
            at(-ends_at, false, 0.12),
        ];
        roof.quad(top, 0.4);
        let [a, b, c, d] = top.map(|corner| corner - Vec3::Y * 0.12);
        ends.quad([b, a, d, c], 0.4);
        ends.quad([a, b, top[1], top[0]], 0.4);
        ends.quad([b, c, top[2], top[1]], 0.4)
            .quad([d, a, top[0], top[3]], 0.4);
        // The triangle: two corners of a piece with four are the same.
        let up = Vec3::new(side * x, from + high, 0.0);
        let left = Vec3::new(side * x, from, side * z);
        let right = Vec3::new(side * x, from, -side * z);
        ends.quad([left, right, up, up.lerp(left, 0.001)], 0.4);
    }
}

/// A house with a porch: the long side with the door looks along +z of its own.
fn ferry_house() -> Vec<Piece> {
    let (mut walls, mut wood, mut tiles, mut glass, mut stone) =
        <(Shape, Shape, Shape, Shape, Shape)>::default();
    let (x, z, high) = (4.6, 3.0, 3.1);
    stone.upright(
        [-x - 0.12, -0.6, -z - 0.12],
        [x + 0.12, 0.32, z + 0.12],
        0.5,
    );
    walls.upright([-x, 0.3, -z], [x, high, z], 0.33);
    roof(&mut tiles, &mut wood, [2.0 * x, 2.0 * z], high, 1.9);
    // The door, the windows with their frames and shutters, each a little before the wall.
    wood.upright([-0.55, 0.32, z], [0.55, 2.45, z + 0.07], 0.5);
    for middle in [-2.9_f32, 2.5] {
        glass.upright([middle - 0.5, 1.15, z], [middle + 0.5, 2.35, z + 0.03], 0.5);
        for bar in [-0.5_f32, 0.0, 0.5] {
            wood.upright(
                [middle + bar - 0.04, 1.1, z],
                [middle + bar + 0.04, 2.4, z + 0.08],
                0.5,
            );
        }
        for bar in [1.12_f32, 1.75, 2.36] {
            wood.upright(
                [middle - 0.54, bar - 0.04, z],
                [middle + 0.54, bar + 0.04, z + 0.08],
                0.5,
            );
        }
        for side in [-1.0_f32, 1.0] {
            let shutter = Vec3::new(middle + side * 0.86, 1.75, z + 0.05);
            wood.block(shutter, Vec3::new(0.56, 1.32, 0.06), Quat::IDENTITY, 0.5);
        }
    }
    // The porch.
    for post in [-2.0_f32, 2.0] {
        wood.upright(
            [post - 0.07, 0.0, z + 1.6],
            [post + 0.07, 2.55, z + 1.74],
            0.5,
        );
    }
    let lean = [
        Vec3::new(-2.4, 2.5, z + 2.0),
        Vec3::new(2.4, 2.5, z + 2.0),
        Vec3::new(2.4, 2.98, z),
        Vec3::new(-2.4, 2.98, z),
    ];
    tiles.quad(lean, 0.4);
    let [a, b, c, d] = lean.map(|corner| corner - Vec3::Y * 0.05);
    wood.quad([b, a, d, c], 0.4);
    stone.upright([-2.4, -0.5, z], [2.4, 0.2, z + 2.0], 0.5);
    stone.upright([2.6, high, -0.4], [3.3, high + 2.6, 0.4], 0.33);
    vec![
        (walls, "wall", PLAIN),
        (wood, "teal", PLAIN),
        (tiles, "tiles", PLAIN),
        (glass, "pane", PLAIN),
        (stone, "wall", PLAIN),
    ]
}

/// A shed of boards with a wide door.
fn net_shed() -> Vec<Piece> {
    let (mut walls, mut wood, mut tiles) = <(Shape, Shape, Shape)>::default();
    let (x, z, high) = (3.4, 2.4, 2.7);
    walls.upright([-x, -0.5, -z], [x, high, z], 0.42);
    roof(&mut tiles, &mut wood, [2.0 * x, 2.0 * z], high, 1.35);
    wood.upright([-1.5, 0.05, z], [1.5, 2.3, z + 0.08], 0.5);
    for corner in [-x, x] {
        wood.upright(
            [corner - 0.09, 0.0, z - 0.08],
            [corner + 0.09, high, z + 0.1],
            0.5,
        );
    }
    vec![
        (walls, "boards", PLAIN),
        (wood, "teal", PLAIN),
        (tiles, "tiles", PLAIN),
    ]
}

/// How far the gate of the barn goes to each side of its middle.
const GATE: f32 = 1.7;

/// A barn whose side to the west has gaps between its boards, so a low sun shines through it. One can stand in it, and look into it
/// from the road.
fn barn() -> Vec<Piece> {
    let (mut walls, mut wood, mut tiles) = <(Shape, Shape, Shape)>::default();
    let (x, z, high) = (4.0, 5.0, 3.6);
    for board in 0..18u8 {
        let from = -z + 0.555 * f32::from(board);
        walls.upright([-x - 0.05, 0.0, from], [-x + 0.03, high, from + 0.37], 0.42);
    }
    // The gate to the road stands open.
    for (from, to, below) in [(-z, -GATE, -0.4), (GATE, z, -0.4), (-GATE, GATE, 2.8)] {
        walls.upright([x - 0.05, below, from], [x + 0.05, high, to], 0.42);
    }
    walls.upright([-x, -0.4, -z - 0.05], [x, high, -z + 0.05], 0.42);
    walls.upright([-x, -0.4, z - 0.05], [x, high, z + 0.05], 0.42);
    let mut turned = Shape::default();
    roof(&mut tiles, &mut turned, [2.0 * x, 2.0 * z], high, 2.2);
    for beam in [-3.3_f32, 0.0, 3.3] {
        wood.upright([-x, high - 0.25, beam - 0.1], [x, high, beam + 0.1], 0.5);
        wood.upright([-0.1, 0.0, beam - 0.1], [0.1, high, beam + 0.1], 0.5);
    }
    let floor = [
        Vec3::new(-x, 0.04, z),
        Vec3::new(x, 0.04, z),
        Vec3::new(x, 0.04, -z),
        Vec3::new(-x, 0.04, -z),
    ];
    wood.quad(floor, 0.5);
    vec![
        (walls, "boards", PLAIN),
        (wood, "wood", PLAIN),
        (tiles, "tiles", PLAIN),
        (turned, "boards", PLAIN),
    ]
}

/// A rack for nets: thin bars, for the edges.
fn rack() -> Vec<Piece> {
    let mut bars = Shape::default();
    for end in [-1.6_f32, 1.6] {
        bars.bar(Vec3::new(end, 0.0, -0.5), Vec3::new(end, 2.1, 0.0), 0.06);
        bars.bar(Vec3::new(end, 0.0, 0.5), Vec3::new(end, 2.1, 0.0), 0.06);
    }
    for (high, thick) in [(2.1_f32, 0.06), (1.55, 0.025), (1.0, 0.025)] {
        bars.bar(Vec3::new(-1.9, high, 0.0), Vec3::new(1.9, high, 0.0), thick);
    }
    for line in 0..13u8 {
        let at = -1.5 + 0.25 * f32::from(line);
        bars.bar(
            Vec3::new(at, 2.1, 0.0),
            Vec3::new(at + 0.12, 0.7, 0.05),
            0.012,
        );
    }
    vec![(bars, "wood", PLAIN)]
}

/// Four metres of a fence out of wire.
fn fence() -> Vec<Piece> {
    let (mut frame, mut net) = <(Shape, Shape)>::default();
    frame.post(Vec3::new(-2.0, -0.2, 0.0), 2.0, [0.05, 0.05]);
    frame.bar(Vec3::new(-2.0, 1.75, 0.0), Vec3::new(2.0, 1.75, 0.0), 0.04);
    net.quad(
        [
            Vec3::new(-2.0, 0.05, 0.0),
            Vec3::new(2.0, 0.05, 0.0),
            Vec3::new(2.0, 1.75, 0.0),
            Vec3::new(-2.0, 1.75, 0.0),
        ],
        1.0,
    );
    vec![(frame, "iron", PLAIN), (net, "mesh", CUT)]
}

/// A post with a lamp on a curved arm, and the two wires to the next one.
fn post() -> Vec<Piece> {
    let (mut wood, mut iron, mut glass) = <(Shape, Shape, Shape)>::default();
    wood.post(Vec3::new(0.0, -0.4, 0.0), 6.9, [0.13, 0.09]);
    wood.bar(Vec3::new(-0.6, 6.1, 0.0), Vec3::new(0.6, 6.1, 0.0), 0.1);
    let arm = |step: u8| {
        let turn = f32::from(step) / 6.0 * FRAC_PI_2;
        Vec3::new(
            -1.35 * turn.sin(),
            LAMP - 0.6 + 0.75 * (1.0 - (1.0 - turn.sin()).powi(2)).sqrt(),
            0.0,
        )
    };
    for step in 0..6 {
        iron.bar(arm(step), arm(step + 1), 0.045);
    }
    let hangs = arm(6);
    iron.post(hangs - Vec3::Y * 0.24, 0.26, [0.27, 0.05]);
    glass.block(
        hangs - Vec3::Y * 0.29,
        Vec3::new(0.2, 0.14, 0.2),
        Quat::IDENTITY,
        1.0,
    );
    for side in [-0.5_f32, 0.5] {
        iron.post(Vec3::new(side, 6.12, 0.0), 0.14, [0.035, 0.035]);
        let hanging = |step: u8| {
            let t = f32::from(step) / 10.0;
            Vec3::new(side, 6.26 - 0.9 * 4.0 * t * (1.0 - t), -BETWEEN_POSTS * t)
        };
        for step in 0..10 {
            iron.bar(hanging(step), hanging(step + 1), 0.022);
        }
    }
    vec![
        (wood, "wood", PLAIN),
        (iron, "iron", PLAIN),
        (glass, "glass", SHINES),
    ]
}

fn crates() -> Vec<Piece> {
    let (mut boxes, mut edges) = <(Shape, Shape)>::default();
    let all = [
        ([0.0, 0.0, 0.0], 0.9, 0.0),
        ([1.05, 0.0, 0.15], 0.8, 0.3),
        ([0.35, 0.9, 0.05], 0.7, -0.2),
    ];
    for ([x, y, z], side, turned) in all {
        let turned = Quat::from_rotation_y(turned);
        let middle = Vec3::new(x, y + side / 2.0, z);
        boxes.block(middle, Vec3::splat(side), turned, 0.9);
        for corner in [[-1.0_f32, -1.0_f32], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]] {
            let off = turned * Vec3::new(corner[0], 0.0, corner[1]) * (side / 2.0 - 0.02);
            edges.block(
                middle + off,
                Vec3::new(0.09, side + 0.02, 0.09),
                turned,
                0.9,
            );
        }
    }
    vec![(boxes, "boards", PLAIN), (edges, "wood", PLAIN)]
}

/// A dry bush out of three crossed pictures.
fn bush() -> Vec<Piece> {
    let mut twigs = Shape::default();
    for turn in 0..3u8 {
        let turned = Quat::from_rotation_y(f32::from(turn) * std::f32::consts::FRAC_PI_3);
        let corner = |x: f32, y: f32| turned * Vec3::new(x, y, 0.0);
        twigs.whole([
            corner(-0.8, -0.06),
            corner(0.8, -0.06),
            corner(0.8, 0.86),
            corner(-0.8, 0.86),
        ]);
    }
    vec![(twigs, "scrub", CUT)]
}

/// A tree that died long ago: a trunk with bare branches, for the edges against the sky.
fn snag() -> Vec<Piece> {
    let mut wood = Shape::default();
    let trunk = [
        [0.0, -0.3, 0.0],
        [0.15, 1.5, 0.05],
        [-0.05, 3.0, 0.2],
        [0.2, 4.3, 0.1],
        [0.1, 5.4, 0.3],
    ]
    .map(Vec3::from);
    for (part, ends) in (0..4u8).zip(trunk.windows(2)) {
        wood.bar(ends[0], ends[1], 0.24 - 0.05 * f32::from(part));
    }
    for branch in 0..9u8 {
        let number = f32::from(branch);
        let from = trunk[1 + usize::from(branch) / 3];
        let way = Quat::from_rotation_y(number * 2.4) * Vec3::new(1.0, 0.45 + 0.08 * number, 0.0);
        let long = 1.7 - 0.12 * number;
        let bend = from + way * long;
        wood.bar(from, bend, 0.075);
        wood.bar(bend, bend + Vec3::new(way.x * 0.5, 0.75, way.z * 0.4), 0.04);
        wood.bar(
            bend,
            bend + Vec3::new(way.z * 0.6, 0.35, -way.x * 0.5),
            0.03,
        );
    }
    vec![(wood, "dry-wood", PLAIN)]
}
