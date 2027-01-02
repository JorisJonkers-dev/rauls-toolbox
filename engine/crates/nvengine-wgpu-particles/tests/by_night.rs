// SPDX-License-Identifier: GPL-3.0-only

//! Fire and lamps in a night that takes nearly all colour out of the picture.
//!
//! Joins the backend that draws surfaces, this crate and the pass with the colours of a place, because each of them has a part of it:
//! what shines says so, and the pass reads it. It is one test, because most of its time goes to the shaders. A machine without a
//! graphics driver has another one, whose name says that nothing was drawn.

#![allow(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]

#[allow(dead_code, reason = "only a flame that stands still is needed here")]
#[path = "../../nvengine-particles/tests/effects/mod.rs"]
mod effects;
#[allow(dead_code, reason = "the time of the day changes nothing in a room")]
#[path = "../../nvengine-wgpu-screen/examples/two_looks/made_up.rs"]
mod made_up;

use std::process::ExitCode;
use std::time::Duration;

use bevy::app::Update;
use bevy::ecs::resource::Resource;
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::system::{Res, ResMut};
use bevy::math::{Quat, Vec3};
use made_up::{MadeUp, looks};
use nvdata_nif::model::{Alpha, Model, ModelPart};
use nvdata_nif::particles::{EmitterShape, SystemKind};
use nvdata_nif::surface::{AlphaRule, Edges, Fade, Material, Shader, ShaderKind, Surface};
use nvdata_resolve::FormId;
use nvdata_testkit::dds::{Layout, masked_file};
use nvdata_testkit::plugin_file::RecordSpec;
use nvengine_looks::{LOOK, Look};
use nvengine_render::place::{
    BloomState, CoverState, EmitterState, EyeState, LampState, Place as InPlace, ScreenState,
    SourceId,
};
use nvengine_render::{CameraState, LightState, light_of_number};
use nvengine_settings::SettingValue;
use nvengine_testkit::places::{Place, Records, Room, Size, Stand};
use nvengine_wgpu_particles::{Drawn, ParticlesPlugins};
use nvengine_wgpu_screen::image_space::LIGHTS_KEEP_COLOUR;
use nvengine_wgpu_seam::{PartSystems, ViewValues, alone};
use nvengine_world::axes::to_plugin;
use nvsim_world::Space;

fn main() -> ExitCode {
    let name = "drawn::fire_and_lamps_keep_their_colour_by_night_and_nothing_else_does";
    alone::main(name, by_night)
}

const SIZE: [u32; 2] = [480, 240];
const AWAY: f32 = 4.0;

/// The colour of what shines here, in the numbers of a file.
const ORANGE: [f32; 3] = [0.8, 0.45, 0.2];
/// Half of the side of a tile.
const HALF: f32 = 0.35;

/// Where the middle of each tile is, all in one plane before the camera.
const FLAME: Vec3 = Vec3::new(-2.0, 0.0, 0.0);
const LAMP: Vec3 = Vec3::new(-1.0, 0.0, 0.0);
const WALL: Vec3 = Vec3::ZERO;
const BEAM: Vec3 = Vec3::new(1.0, 0.0, 0.0);
/// The one that is no tile and has particles.
const SPARKS: Vec3 = Vec3::new(2.0, 0.0, 0.0);
/// A flame with a pale blue sky behind it, which is seen through the flame.
const BEFORE_A_SKY: Vec3 = Vec3::new(3.0, 0.0, 0.0);
const SKY: [f32; 3] = [0.6, 0.7, 0.8];

/// A grey floor that one looks at from above, 8 metres long, with a lamp over its left end.
const FLOOR: Vec3 = Vec3::new(0.0, -1.5, 0.0);
const FLOOR_HALF: [f32; 2] = [4.0, 0.4];
/// Where the lamp is, a metre and a half beside it, and where its light does not come.
const BESIDE: Vec3 = Vec3::new(-2.5, -1.5, 0.0);
const FARTHER: Vec3 = Vec3::new(-1.1, -1.5, 0.0);
const FAR: Vec3 = Vec3::new(2.0, -1.5, 0.0);
/// Thick smoke before the floor, as far from the lamp as the clear floor on its other side.
const SMOKE: Vec3 = Vec3::new(-3.0, -1.5, 0.0);
const AS_FAR: Vec3 = Vec3::new(-2.0, -1.5, 0.0);
/// The light of the lamp of a fire: the numbers 1, 0.63 and 0.25.
const OF_FIRE: Vec3 = Vec3::new(1.0, 0.36, 0.05);

/// A dark room with nothing but these tiles.
#[derive(Debug)]
struct Tiles;

impl Place for Tiles {
    fn space(&self) -> Space {
        Room.space()
    }

    fn stands(&self) -> Vec<Stand> {
        Room.stands()
    }

    fn records(&self, size: Size) -> Records {
        let mut records = Room.records(size);
        let tiles = RecordSpec::new(b"STAT", 0x380).sub(b"MODL", b"made\\tiles.nif\0");
        records.top.push(tiles);
        let placed = RecordSpec::new(b"REFR", 0x381)
            .sub(b"NAME", &0x380_u32.to_le_bytes())
            .sub(b"DATA", &[0; 24]);
        records.rooms[0].temporary = vec![placed];
        records
    }

    fn files(&self, size: Size) -> Vec<(String, Vec<u8>)> {
        let mut files = Room.files(size);
        let model = Model {
            parts: vec![
                // Nothing is seen between them.
                ModelPart {
                    unlit: true,
                    ..tile(Vec3::NEG_Z * 0.2, 4.0, "black")
                },
                adds(FLAME, 1.0),
                lamp(),
                tile(WALL, HALF, "white"),
                adds(BEAM, 0.12),
                sky(),
                adds(BEFORE_A_SKY, 1.0),
                floor(),
                smoke(),
            ],
            left_out: Vec::new(),
        };
        let model = model.to_file().and_then(|file| file.write()).unwrap();
        files.push(("meshes/made/tiles.nif".to_owned(), model));
        files.push(("meshes/made/flame.nif".to_owned(), flame()));
        let textures = [
            ("white", u32::MAX),
            ("grey", 0xff80_8080),
            ("black", 0xff00_0000),
        ];
        for (name, colour) in textures {
            let file = masked_file(2, 2, 1, &Layout::ARGB8888, |_, _, _| colour);
            files.push((format!("textures/made/{name}.dds"), file));
        }
        files
    }
}

/// A square that faces the camera, which looks to the north.
fn tile(middle: Vec3, half: f32, texture: &str) -> ModelPart {
    let corners = [[-1.0, 1.0], [1.0, 1.0], [1.0, -1.0], [-1.0, -1.0]];
    let place = |[x, y]: [f32; 2]| to_plugin(middle + Vec3::new(x, y, 0.0) * half);
    ModelPart {
        positions: corners.map(place).into(),
        normals: Some(vec![[0.0, -1.0, 0.0]; 4]),
        uv: Some(corners.into()),
        triangles: vec![[0, 2, 1], [0, 3, 2]],
        textures: vec![format!("textures\\made\\{texture}.dds")],
        ..ModelPart::default()
    }
}

/// A flame, or a beam of light in the dust: both add their own light by its alpha to what is behind them.
fn adds(middle: Vec3, alpha: f32) -> ModelPart {
    let [red, green, blue] = ORANGE;
    let shader = Shader {
        kind: ShaderKind::NoLighting(Edges(3), Fade::default()),
        ..Shader::default()
    };
    ModelPart {
        surface: Some(Surface {
            shader: Some(shader),
            material: Some(Material {
                alpha,
                ..Material::default()
            }),
            alpha: Some(AlphaRule {
                flags: 1 | 6 << 1,
                threshold: 0,
            }),
            ..Surface::default()
        }),
        unlit: true,
        alpha: Alpha {
            blend: true,
            test: None,
        },
        colours: Some(vec![[red, green, blue, 1.0]; 4]),
        ..tile(middle, HALF, "white")
    }
}

/// The floor. It is half as bright as white.
fn floor() -> ModelPart {
    let [wide, high] = FLOOR_HALF;
    let corners = [[-wide, high], [wide, high], [wide, -high], [-wide, -high]];
    let place = |[x, y]: [f32; 2]| to_plugin(FLOOR + Vec3::new(x, y, 0.0));
    ModelPart {
        positions: corners.map(place).into(),
        ..tile(FLOOR, 1.0, "grey")
    }
}

/// Smoke that hides nine tenths of the floor, in a grey of its own.
fn smoke() -> ModelPart {
    let shader = Shader {
        kind: ShaderKind::NoLighting(Edges(3), Fade::default()),
        ..Shader::default()
    };
    ModelPart {
        surface: Some(Surface {
            shader: Some(shader),
            material: Some(Material {
                alpha: 0.9,
                ..Material::default()
            }),
            alpha: Some(AlphaRule {
                flags: 1 | 6 << 1 | 7 << 5,
                threshold: 0,
            }),
            ..Surface::default()
        }),
        unlit: true,
        alpha: Alpha {
            blend: true,
            test: None,
        },
        colours: Some(vec![[0.4, 0.4, 0.4, 1.0]; 4]),
        ..tile(SMOKE + Vec3::Z * 0.05, 0.2, "white")
    }
}

/// The sky behind the last flame.
fn sky() -> ModelPart {
    let [red, green, blue] = SKY;
    let shader = Shader {
        kind: ShaderKind::NoLighting(Edges(3), Fade::default()),
        ..Shader::default()
    };
    ModelPart {
        surface: Some(Surface {
            shader: Some(shader),
            ..Surface::default()
        }),
        unlit: true,
        colours: Some(vec![[red, green, blue, 1.0]; 4]),
        ..tile(BEFORE_A_SKY + Vec3::NEG_Z * 0.1, HALF, "white")
    }
}

/// The glass of a lamp, which glows. Its own colour is black, so nothing else is seen of it.
fn lamp() -> ModelPart {
    ModelPart {
        surface: Some(Surface {
            shader: Some(Shader::default()),
            material: Some(Material {
                glow: ORANGE,
                ..Material::default()
            }),
            ..Surface::default()
        }),
        textures: ["black", "", "white"]
            .map(|name| match name {
                "" => String::new(),
                name => format!("textures\\made\\{name}.dds"),
            })
            .into(),
        ..tile(LAMP, HALF, "black")
    }
}

/// A flame of particles that stands still.
fn flame() -> Vec<u8> {
    let mut emitter = effects::emitter(EmitterShape::Ball {
        object: None,
        radius: 0.0,
    });
    let [red, green, blue] = ORANGE;
    emitter.colour = [red, green, blue, 1.0];
    (emitter.radius, emitter.life) = (HALF * 70.0, 1.0);
    let made = effects::Made {
        name: "Flame",
        texture: "white",
        kind: SystemKind::Plain,
        most: 1,
        rate: 1.0,
        emitter,
        modifiers: Vec::new(),
        adds: true,
        is_lit: false,
        pictures: [1, 1],
    };
    let file = effects::file(&[(made, 0.0)]).to_file();
    file.and_then(|file| file.write()).unwrap()
}

/// The look of a night of Fallout 3 in numbers: a little over half of the colour, and a cold tint over nearly two thirds of the rest.
fn night() -> ScreenState {
    ScreenState {
        eye: EyeState {
            speed: 1.0,
            goal: 1.0,
            most: 1.0,
        },
        bloom: BloomState {
            radius: 1.0,
            from: 1.0,
            strength: 0.0,
        },
        saturation: 0.55,
        contrast: 1.0,
        contrast_middle: 0.5,
        brightness: 1.0,
        tint: CoverState {
            colour: Vec3::new(0.4, 0.6, 0.6),
            share: 0.63,
        },
        fade: CoverState {
            colour: Vec3::ZERO,
            share: 0.0,
        },
        blur: 0.0,
        double: 0.0,
        from_middle: None,
        focus: None,
    }
}

/// A look that changes nothing. It is that of a place of a game all the same.
fn plain() -> ScreenState {
    let mut plain = ScreenState {
        saturation: 1.0,
        brightness: 1.0,
        contrast: 1.0,
        ..night()
    };
    plain.tint.share = 0.0;
    plain
}

/// The look of a room of New Vegas in numbers: nearly all of the colour, a warm tint, and more contrast.
fn warm_room() -> ScreenState {
    ScreenState {
        saturation: 0.9,
        contrast: 1.5,
        contrast_middle: 0.1,
        tint: CoverState {
            colour: Vec3::new(0.6, 0.6, 0.4),
            share: 0.65,
        },
        ..night()
    }
}

/// The look of a warm day in numbers: a yellow tint and more light. It takes the blue out of everything.
fn warm_day() -> ScreenState {
    ScreenState {
        saturation: 0.9,
        brightness: 1.2,
        tint: CoverState {
            colour: Vec3::new(1.0, 0.75, 0.05),
            share: 0.4,
        },
        ..night()
    }
}

/// The look of a night of New Vegas in numbers, with so much of a blue tint.
fn blue_night(share: f32) -> ScreenState {
    ScreenState {
        saturation: 0.9,
        brightness: 0.5,
        tint: CoverState {
            colour: Vec3::new(0.3, 0.6, 0.9),
            share,
        },
        ..night()
    }
}

type Picture = Vec<[u8; 4]>;

struct Shown(MadeUp);

/// Fire adds light also without the option. Then a difference between two pictures comes from the pass with the colours of a place
/// alone.
#[derive(Resource)]
struct AddsLight(bool);

fn add_light(adds: Res<'_, AddsLight>, mut values: ResMut<'_, ViewValues>) {
    values.adds_light |= adds.0;
}

impl Shown {
    fn new() -> Self {
        let mut made_up = MadeUp::new(SIZE, &Tiles, |app| {
            looks(app);
            app.add_plugins(ParticlesPlugins)
                .insert_resource(AddsLight(false))
                .add_systems(Update, add_light.after(PartSystems));
        });
        let original = SettingValue::Text(Look::Original.name().to_owned());
        made_up.set(LOOK.name(), original).unwrap();
        let world = made_up.app.world_mut();
        world.insert_resource(CameraState {
            place: Vec3::Z * AWAY,
            rotation: Quat::IDENTITY,
            ..CameraState::default()
        });
        let source = |number| SourceId {
            form: FormId::from_parts(0, 0x999).unwrap(),
            number,
        };
        let mut place = world.resource_mut::<InPlace>();
        place.time = Duration::from_secs_f32(10.5);
        place.light = Some(LightState {
            from: Vec3::Y,
            direct: Vec3::ZERO,
            around: Vec3::ZERO,
        });
        // Its light on the wall is warm and brighter than white, and does not reach what is beside it.
        let hangs = LampState {
            place: WALL + Vec3::Z * 0.5,
            colour: Vec3::new(9.0, 5.5, 3.0),
            radius: 1.0,
            exponent: 1.0,
            shadow: false,
            spot: None,
            walls: None,
        };
        place.lamps.insert(source(0), hangs);
        let flame = EmitterState {
            model: "meshes\\made\\flame.nif".into(),
            place: SPARKS,
            rotation: Quat::IDENTITY,
            size: 1.0,
            seed: 3,
            born: Duration::ZERO,
            limit: None,
            share: 1.0,
        };
        place.emitters.insert(source(1), flame);
        Self(made_up)
    }

    /// Hangs a lamp with this light over the left end of the floor, in a place with so much light of a night or a day.
    fn light_floor(&mut self, colour: Vec3, around: Vec3) {
        let mut place = self.0.app.world_mut().resource_mut::<InPlace>();
        if let Some(light) = &mut place.light {
            light.around = light_of_number(around) * LampState::WHITE;
        }
        let hangs = LampState {
            place: BESIDE + Vec3::Z * 0.5,
            colour,
            radius: 3.0,
            exponent: 1.0,
            shadow: false,
            spot: None,
            walls: None,
        };
        let source = SourceId {
            form: FormId::from_parts(0, 0x999).unwrap(),
            number: 2,
        };
        place.lamps.insert(source, hangs);
    }

    fn picture(&mut self, screen: Option<ScreenState>, keeps: bool) -> Picture {
        let set = SettingValue::Bool(keeps);
        self.0.set(LIGHTS_KEEP_COLOUR.name(), set).unwrap();
        let world = self.0.app.world_mut();
        world.resource_mut::<InPlace>().screen = screen;
        let _ = self.0.picture();
        while self.0.app.world().resource::<Drawn>().waiting() > 0 {
            self.0.app.update();
        }
        self.0.picture().pixels().map(|(_, pixel)| pixel).collect()
    }
}

/// The pixel of a place in the plane of the tiles.
fn pixel(place: Vec3) -> usize {
    let [wide, high] = SIZE.map(|side| f32::from(u16::try_from(side).unwrap()));
    let half = high / 2.0;
    let metre = half / (CameraState::default().field_of_view / 2.0).tan() / AWAY;
    let [x, y] = [wide / 2.0 + place.x * metre, half - place.y * metre];
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "it is in the picture"
    )]
    let [x, y] = [x as usize, y as usize];
    y * SIZE[0] as usize + x
}

/// How bright a pixel is to an eye, in the numbers of a screen.
fn brightness([red, green, blue, _]: [u8; 4]) -> f32 {
    let [red, green, blue] = [red, green, blue].map(f32::from);
    0.2126 * red + 0.7152 * green + 0.0722 * blue
}

/// The hue in degrees and how much colour there is, from 0 to 1.
fn hue([red, green, blue, _]: [u8; 4]) -> [f32; 2] {
    let [red, green, blue] = [red, green, blue].map(f32::from);
    let across = (green - blue) * 3.0_f32.sqrt();
    let along = 2.0 * red - green - blue;
    let most = red.max(green).max(blue);
    let least = red.min(green).min(blue);
    [
        across.atan2(along).to_degrees(),
        (most - least) / most.max(1.0),
    ]
}

/// With the numbers of the game a flame before a sky is white, and with light it keeps its colour.
fn before_a_sky(shown: &mut Shown) {
    let [as_the_game, keeps] = [false, true].map(|keeps| shown.picture(Some(plain()), keeps));
    let at = pixel(BEFORE_A_SKY);
    println!(
        "before a sky: {:?} as in the game, {:?} kept",
        as_the_game[at], keeps[at]
    );
    // The number of the flame comes on top of that of the sky, and together they are white.
    assert!(as_the_game[at][..3].iter().all(|part| *part > 252));
    assert!(keeps[at][2] < 230, "{:?}", keeps[at]);
}

fn by_night() {
    let mut shown = Shown::new();
    before_a_sky(&mut shown);
    shown.0.app.insert_resource(AddsLight(true));
    let own = shown.picture(None, false);
    let as_the_game = shown.picture(Some(night()), false);
    let keeps = shown.picture(Some(night()), true);

    // The numbers of the game leave a flame a sixth of its colour or less.
    for (name, place) in [("flame", FLAME), ("lamp", LAMP), ("particles", SPARKS)] {
        let at = pixel(place);
        let [[of_its_own, strong], [_, pale], [kept, as_strong]] =
            [own[at], as_the_game[at], keeps[at]].map(hue);
        println!(
            "{name}: {:?}, {:?} as in the game, {:?} kept",
            own[at], as_the_game[at], keeps[at]
        );
        assert!(strong > 0.7, "{name} shines orange: {strong}");
        assert!(pale < strong / 3.0, "{name}: {pale} of {strong}");
        assert!((kept - of_its_own).abs() < 2.0, "{name}: {kept} degrees");
        assert!((as_strong - strong).abs() < 0.03, "{name}: {as_strong}");
        // It is as bright as the game has it, so nothing that glows gets paler because it is brighter than white.
        let [game, ours] = [as_the_game[at], keeps[at]].map(brightness);
        assert!((game - ours).abs() < 2.0, "{name}: {game} and {ours}");
    }

    // More contrast is the same step for all three colours, so it changes no hue either. A warm tint does.
    let as_the_game_is = shown.picture(Some(warm_room()), false);
    let keeps_it = shown.picture(Some(warm_room()), true);
    for (name, place) in [("flame", FLAME), ("lamp", LAMP), ("particles", SPARKS)] {
        let at = pixel(place);
        let [[of_its_own, _], [tinted, _], [kept, _]] =
            [own[at], as_the_game_is[at], keeps_it[at]].map(hue);
        println!("{name}: {of_its_own} degrees, {tinted} in a warm room, {kept} kept");
        assert!((tinted - of_its_own).abs() > 3.0, "{name}: {tinted}");
        assert!((kept - of_its_own).abs() < 1.0, "{name}: {kept} degrees");
    }

    // By day the light that goes through a flame has more blue than the place shows, and with that the flame would be pink.
    let as_the_game_is = shown.picture(Some(warm_day()), false);
    let keeps_it = shown.picture(Some(warm_day()), true);
    let at = pixel(BEFORE_A_SKY);
    let [[without, _], [tinted, _], [kept, _]] =
        [own[at], as_the_game_is[at], keeps_it[at]].map(hue);
    println!("before a sky: {without} degrees, {tinted} on a warm day, {kept} kept");
    assert!(without < 10.0, "a flame before a sky is pink: {without}");
    assert!(tinted > 25.0, "{tinted}");
    assert!((kept - tinted).abs() < 1.0, "{kept} degrees");

    // Between the blue of a night and the pink of that flame is a grey, but no pixel gets less colour than the place leaves it.
    let mut hues = Vec::new();
    for share in [0.3, 0.33, 0.35, 0.36, 0.37, 0.38, 0.4, 0.5] {
        let as_the_game_is = shown.picture(Some(blue_night(share)), false);
        let keeps_it = shown.picture(Some(blue_night(share)), true);
        for (at, (one, other)) in as_the_game_is.iter().zip(&keeps_it).enumerate() {
            let [[_, left], [_, kept]] = [*one, *other].map(hue);
            let step = 2.0 / f32::from(one[..3].iter().copied().max().unwrap().max(1));
            assert!(
                kept > left - step,
                "{share}, pixel {at}: {one:?} and {other:?}"
            );
        }
        let at = pixel(BEFORE_A_SKY);
        let [tinted, kept] = [as_the_game_is[at], keeps_it[at]].map(hue);
        println!("before a sky: {tinted:?} with {share} of a blue tint, {kept:?} kept");
        hues.push((kept[0] - tinted[0]).abs() > 1.0);
    }
    assert_eq!(
        [hues[0], hues[7]],
        [true, false],
        "from its own to that of the place"
    );

    // A wall in the light of a warm lamp keeps a part of its hue, and a faint beam has nearly the colours of the place.
    for (name, place) in [("wall", WALL), ("beam", BEAM)] {
        let at = pixel(place);
        println!(
            "{name}: {:?}, {:?} as in the game, {:?} kept",
            own[at], as_the_game[at], keeps[at]
        );
        assert_ne!(own[at], as_the_game[at], "{name}");
        assert!(own[at][0] > 20, "{name} is seen");
    }
    assert_eq!(own[pixel(WALL)][0], 255, "the wall is as bright as white");
    let [[_, left], [_, kept]] = [as_the_game[pixel(WALL)], keeps[pixel(WALL)]].map(hue);
    assert!(kept > left + 0.05, "the wall: {left} and {kept}");
    // Only what shines or has the light of a lamp has other pixels, and all else is the same to the last bit, but for the beam. A sheet
    // of light and a flame have the same block, mixture and fade in the files of the games, so only how bright they are tells them
    // apart.
    let metre = pixel(Vec3::X) - pixel(Vec3::ZERO);
    let is_at = |at: usize, place: Vec3| {
        let middle = pixel(Vec3::X * place.x) % SIZE[0] as usize;
        (at % SIZE[0] as usize).abs_diff(middle) * 2 < metre
    };
    let mut others = 0;
    for (at, (one, other)) in as_the_game.iter().zip(&keeps).enumerate() {
        let lights = [FLAME, LAMP, SPARKS, BEFORE_A_SKY, WALL];
        let is_light = lights.iter().any(|place| is_at(at, *place));
        let bound = if is_at(at, BEAM) { 3 } else { 0 };
        let parts = one.iter().zip(other);
        let differs = parts.map(|(one, other)| one.abs_diff(*other)).max();
        let differs = differs.unwrap();
        assert!(
            is_light || differs <= bound,
            "pixel {at}: {one:?} and {other:?}"
        );
        others += usize::from(one != other);
    }
    assert!(others > 1000, "{others} pixels keep their colour");
    on_a_floor(&mut shown);
}

/// The light of a coloured lamp keeps its hue on what it falls on, as far as the light there is that of the lamp.
fn on_a_floor(shown: &mut Shown) {
    let mut pictures = |lamp: Vec3, around: Vec3, screen: &ScreenState| {
        shown.light_floor(lamp, around);
        let own = shown.picture(None, false);
        let [game, keeps] = [false, true].map(|keeps| shown.picture(Some(screen.clone()), keeps));
        // Nothing of the mark is left in the picture.
        assert!(
            keeps.iter().all(|pixel| pixel[3] == 255),
            "it is see-through"
        );
        [own, game, keeps]
    };
    let moon = Vec3::new(0.08, 0.1, 0.12);
    let [own, game, keeps] = pictures(OF_FIRE, moon, &night());
    let at = |place: Vec3| [&own, &game, &keeps].map(|picture| hue(picture[pixel(place)]));
    let share = |place: Vec3| {
        let [[of_its_own, strong], [_, pale], [kept, as_strong]] = at(place);
        println!("{place}: {strong}, {pale} as in the game, {as_strong} kept");
        assert!(strong > 0.3 && pale < strong / 3.0, "{strong} and {pale}");
        [
            (as_strong - pale) / (strong - pale),
            (kept - of_its_own).abs(),
        ]
    };
    let ([beside, degrees], [farther, _]) = (share(BESIDE), share(FARTHER));
    assert!(
        beside > 0.5 && degrees < 12.0,
        "{beside}, {degrees} degrees"
    );
    assert!(farther > 0.2 && farther < beside, "{farther}");
    // Smoke before the floor has the colours of the place.
    let differs = |place: Vec3| {
        let [game, keeps] = [&game, &keeps].map(|picture| hue(picture[pixel(place)])[1]);
        keeps - game
    };
    let (smoke, clear) = (differs(SMOKE), differs(AS_FAR));
    let [at_smoke, beside_it] = [SMOKE, AS_FAR].map(|at| [game[pixel(at)], keeps[pixel(at)]]);
    println!("{smoke} through the smoke {at_smoke:?} and {clear} without {beside_it:?}");
    assert!(smoke < clear * 0.2, "{smoke} and {clear}");
    // Past the light of the lamp no pixel is another one.
    let row = |picture: &Picture, from: f32| {
        let [from, to] = [from, 3.2].map(|x| pixel(Vec3::new(x, FLOOR.y, 0.0)));
        picture[from..to].to_vec()
    };
    assert_eq!(row(&game, 0.6), row(&keeps, 0.6));
    assert!(hue(game[pixel(FAR)])[1] > 0.0, "the floor is seen there");
    // A white lamp has no hue to keep.
    let [_, game, keeps] = pictures(Vec3::ONE, moon, &night());
    assert_eq!(row(&game, -3.2), row(&keeps, -3.2));
    // By day a fire is lost in the light of the sky.
    let [_, game, keeps] = pictures(OF_FIRE, Vec3::splat(0.9), &warm_day());
    let [game, keeps] = [row(&game, -3.2), row(&keeps, -3.2)];
    let parts = game.iter().flatten().zip(keeps.iter().flatten());
    let most = parts.map(|(one, other)| one.abs_diff(*other)).max();
    println!("by day at most {most:?} of 255");
    assert!(most < Some(9), "{most:?} of 255 by day");
}
