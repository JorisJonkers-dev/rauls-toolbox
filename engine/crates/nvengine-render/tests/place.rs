// SPDX-License-Identifier: GPL-3.0-only

//! A made-up place goes from [`Place`] into the frame, and each number of it counts for the digest.
//!
//! It is here and not beside the code for the same reason as `scene.rs`.

use std::sync::Arc;
use std::time::Duration;

use bevy::app::App;
use bevy::math::{Quat, Rect, Vec2, Vec3};
use nvdata_resolve::FormId;
use nvengine_loop::LoopPlugins;
use nvengine_mirror::MirrorPlugins;
use nvengine_render::place::*;
use nvengine_render::{CellId, InstanceId, LightState, RenderPlugins, Renderer, Scene};
use nvengine_testkit::{DigestBackend, Digests};
use nvengine_world::WorldPlugins;

fn id(local: u32) -> FormId {
    FormId::from_parts(0, local).unwrap()
}

const THING: u32 = 1;
const CELL: u32 = 2;

fn source() -> SourceId {
    SourceId {
        form: id(THING),
        number: 0,
    }
}

fn grass() -> GrassId {
    GrassId {
        cell: CellId(id(CELL)),
        kind: id(3),
    }
}

fn stand() -> TreesId {
    TreesId {
        cell: CellId(id(CELL)),
        kind: id(3),
    }
}

const FAR: FarId = FarId {
    side: 4,
    grid: [-8, 4],
};

fn block() -> FarBlockState {
    FarBlockState {
        model: "meshes\\made\\far.nif".into(),
        place: Vec3::new(1.0, 2.0, 3.0),
        pictures: Some(FarPictures {
            colours: "textures\\made\\far.dds".into(),
            normals: "textures\\made\\far_n.dds".into(),
        }),
    }
}

fn trees() -> TreesState {
    let tree = TreeState {
        place: Vec3::new(1.0, 2.0, 3.0),
        size: Vec2::new(4.0, 6.0),
        part: Rect::new(0.0, 0.25, 0.5, 0.75),
    };
    TreesState {
        bright: 1.0,
        picture: "textures\\made\\trees.dds".into(),
        trees: vec![tree].into(),
    }
}

/// One thing of each kind. Every number is far from the edge of its step.
#[allow(
    clippy::too_many_lines,
    reason = "it is a list of what there is, without any rule"
)]
fn made_up() -> Place {
    let fog = WaterFog {
        near: 1.0,
        far: 8.0,
        amount: 0.5,
    };
    let wave = WaveState {
        direction: Vec2::X,
        speed: 0.5,
        scale: 2.0,
        height: 0.25,
    };
    let cover = CoverState {
        colour: Vec3::ONE,
        share: 0.5,
    };
    let look = WaterLook {
        shallow: Vec3::splat(0.75),
        deep: Vec3::splat(0.25),
        mirror: Vec3::ONE,
        image: 0.5,
        opacity: 0.5,
        mirrors_things: false,
        mirrored: 0.5,
        mirrored_from_side: 0.5,
        sun: 8.0,
        fog_above: fog,
        fog_below: fog,
        noise: Some("textures\\made\\noise.dds".into()),
        waves: [wave; 3],
    };
    let level = WaterState {
        surface: WaterSurface::Level {
            height: 1.0,
            area: Rect::new(0.0, 0.0, 8.0, 8.0),
        },
        look: Shared(look.into()),
    };
    let placed = WaterState {
        surface: WaterSurface::Model {
            model: "meshes\\made\\pool.nif".into(),
            place: Vec3::X,
            rotation: Quat::IDENTITY,
            size: 1.0,
        },
        look: level.look.clone(),
    };
    Place {
        time: Duration::from_secs(2),
        light: Some(LightState {
            from: Vec3::Y,
            direct: Vec3::splat(100.0),
            around: Vec3::splat(20.0),
        }),
        lamps: [(
            source(),
            LampState {
                place: Vec3::X,
                colour: Vec3::ONE,
                radius: 4.0,
                exponent: 1.0,
                shadow: false,
                spot: Some(SpotState {
                    direction: Vec3::NEG_Y,
                    angle: 1.0,
                }),
                walls: Some(WallsState {
                    far: vec![7, u32::MAX].into(),
                    share: 0.5,
                }),
            },
        )]
        .into(),
        glows: [(InstanceId(id(THING)), GlowState { colour: Vec3::ONE })].into(),
        fog: Some(FogState {
            colour: Vec3::splat(0.5),
            near: 2.0,
            far: 40.0,
            power: 1.0,
            end: None,
        }),
        wind: Some(WindState {
            direction: Vec2::X,
            strength: 0.5,
        }),
        clouds: Some(CloudsState {
            model: "meshes\\made\\clouds.nif".into(),
            layers: vec![CloudState {
                layer: 0,
                picture: "textures\\made\\cloud.dds".into(),
                speed: Vec2::ZERO,
                colour: Vec3::ONE,
                share: 0.5,
            }],
            flash: Vec3::ZERO,
        }),
        dome: Some(DomeState {
            model: "meshes\\made\\air.nif".into(),
            above: Vec3::Z,
            low: Vec3::splat(0.25),
            horizon: Vec3::splat(0.5),
            clear: 1.0,
            spread: 0.0,
            by_moon: false,
            discs: vec![DiscState {
                picture: "textures\\made\\sun.dds".into(),
                direction: Vec3::Y,
                radius: 0.0625,
                colour: Vec3::ONE,
                share: 1.0,
                adds: true,
                glare_of: Some(0.03125),
            }],
            night: Some(NightState {
                model: "meshes\\made\\night.nif".into(),
                colour: Vec3::ONE,
                moon: Some(MaskState {
                    direction: Vec3::Y,
                    radius: 0.0625,
                }),
            }),
        }),
        falls: Some(FallsState {
            rain: 0.5,
            snow: 0.25,
            wet: 0.5,
            roofs: Some(Shared(
                RoofsState {
                    corner: Vec2::ZERO,
                    heights: [1.0, RoofsState::OPEN].into(),
                }
                .into(),
            )),
        }),
        screen: Some(ScreenState {
            eye: EyeState {
                speed: 1.0,
                goal: 1.0,
                most: 2.0,
            },
            bloom: BloomState {
                radius: 1.0,
                from: 1.0,
                strength: 1.0,
            },
            saturation: 1.0,
            contrast: 1.0,
            contrast_middle: 0.5,
            brightness: 1.0,
            tint: cover.clone(),
            fade: cover,
            blur: 0.0,
            double: 0.0,
            from_middle: Some(StreakState {
                strength: 0.5,
                start: 0.25,
                ramp_up: 0.25,
                down_start: 0.75,
                ramp_down: 0.25,
            }),
            focus: Some(FocusState {
                strength: 0.5,
                distance: 4.0,
                range: 2.0,
            }),
        }),
        waters: [
            (WaterId::Cell(CellId(id(CELL))), level),
            (WaterId::Placed(InstanceId(id(THING))), placed),
        ]
        .into(),
        emitters: [(
            source(),
            EmitterState {
                model: "meshes\\made\\fire.nif".into(),
                place: Vec3::X,
                rotation: Quat::IDENTITY,
                size: 1.0,
                seed: 7,
                born: Duration::from_secs(1),
                limit: Some(40),
                share: 1.0,
            },
        )]
        .into(),
        marks: [(
            MarkId::Left(1),
            MarkState {
                place: Vec3::X,
                rotation: Quat::IDENTITY,
                size: Vec3::splat(0.25),
                picture: "textures\\made\\mark.dds".into(),
                normals: None,
                colour: Vec3::ONE,
                shine: 0.5,
                alpha: MarkAlpha::Mixed,
            },
        )]
        .into(),
        effects: [(
            InstanceId(id(THING)),
            EffectsState {
                seen: 1.0,
                shaders: vec![EffectState {
                    fill: Some(FillState {
                        picture: Some("textures\\made\\fill.dds".into()),
                        moved: Vec2::ZERO,
                        colour: Vec3::ONE,
                        share: 0.5,
                    }),
                    edge: Some(EdgeState {
                        colour: Vec3::ONE,
                        share: 0.5,
                        falloff: 1.0,
                    }),
                    holes: Some(HolesState {
                        picture: "textures\\made\\holes.dds".into(),
                        threshold: 0.5,
                    }),
                }],
            },
        )]
        .into(),
        grasses: [(
            grass(),
            GrassState {
                model: "meshes\\made\\grass.nif".into(),
                period: 2.0,
                tufts: vec![TuftState {
                    place: Vec3::X,
                    rotation: Quat::IDENTITY,
                    width: 1.0,
                    height: 1.0,
                    colour: Vec3::ONE,
                }]
                .into(),
            },
        )]
        .into(),
        trees: [(stand(), trees())].into(),
        far_land: [(FAR, block())].into(),
        far_things: [(FAR, block())].into(),
        far_trees: [(FAR, trees())].into(),
        near: Some(Rect::new(-8.0, -8.0, 8.0, 8.0)),
    }
}

type Change = fn(&mut Place);

fn lamp(place: &mut Place) -> &mut LampState {
    place.lamps.get_mut(&source()).unwrap()
}

fn spot(place: &mut Place) -> &mut SpotState {
    lamp(place).spot.as_mut().unwrap()
}

fn clouds(place: &mut Place) -> &mut CloudsState {
    place.clouds.as_mut().unwrap()
}

fn dome(place: &mut Place) -> &mut DomeState {
    place.dome.as_mut().unwrap()
}

fn moon(place: &mut Place) -> &mut MaskState {
    let night = dome(place).night.as_mut();
    night.unwrap().moon.as_mut().unwrap()
}

fn roofs(place: &mut Place, corner: Vec2, heights: [f32; 2]) {
    let heights = heights.into();
    place.falls.as_mut().unwrap().roofs = Some(Shared(RoofsState { corner, heights }.into()));
}

fn screen(place: &mut Place) -> &mut ScreenState {
    place.screen.as_mut().unwrap()
}

fn water(place: &mut Place) -> &mut WaterState {
    place.waters.values_mut().next().unwrap()
}

fn look(place: &mut Place) -> &mut WaterLook {
    Arc::make_mut(&mut water(place).look.0)
}

fn emitter(place: &mut Place) -> &mut EmitterState {
    place.emitters.values_mut().next().unwrap()
}

fn mark(place: &mut Place) -> &mut MarkState {
    place.marks.values_mut().next().unwrap()
}

fn effect(place: &mut Place) -> &mut EffectState {
    &mut place.effects.values_mut().next().unwrap().shaders[0]
}

fn tufts(place: &mut Place) -> &mut GrassState {
    place.grasses.values_mut().next().unwrap()
}

fn tuft(place: &mut Place) -> &mut TuftState {
    &mut Arc::make_mut(&mut tufts(place).tufts.0)[0]
}

fn tree(place: &mut Place) -> &mut TreeState {
    &mut Arc::make_mut(&mut place.trees.values_mut().next().unwrap().trees.0)[0]
}

/// The surface of the placed water, as its model, its place, its rotation and its size.
fn pool(place: &mut Place) -> (&mut Arc<str>, &mut Vec3, &mut Quat, &mut f32) {
    match &mut place.waters.values_mut().last().unwrap().surface {
        WaterSurface::Model {
            model,
            place,
            rotation,
            size,
        } => (model, place, rotation, size),
        WaterSurface::Level { .. } => panic!("the placed water has a model"),
    }
}

const TURNED: Quat = Quat::from_xyzw(0.0, 0.6, 0.0, 0.8);

/// The light, the lamps, the fog and the sky, number by number.
const LIGHT: &[Change] = &[
    |place| place.time = Duration::from_millis(2001),
    |place| place.light = None,
    |place| place.light.as_mut().unwrap().from = Vec3::X,
    |place| place.light.as_mut().unwrap().direct.z = 50.0,
    |place| place.light.as_mut().unwrap().around.z = 50.0,
    |place| place.lamps.clear(),
    |place| {
        let lamp = place.lamps.pop_first().unwrap().1;
        let number = 1;
        place.lamps.insert(SourceId { number, ..source() }, lamp);
    },
    |place| lamp(place).place.y = 1.0,
    |place| lamp(place).colour.y = -1.0,
    |place| lamp(place).radius = 5.0,
    |place| lamp(place).exponent = 2.0,
    |place| lamp(place).spot = None,
    |place| spot(place).direction = Vec3::X,
    |place| spot(place).angle = 0.5,
    |place| lamp(place).shadow = true,
    |place| lamp(place).walls = None,
    |place| lamp(place).walls.as_mut().unwrap().far = vec![8, u32::MAX].into(),
    |place| lamp(place).walls.as_mut().unwrap().share = 1.0,
    |place| place.glows.clear(),
    |place| place.glows.values_mut().next().unwrap().colour.x = 0.5,
    |place| place.fog = None,
    |place| place.fog.as_mut().unwrap().colour.x = 0.75,
    |place| place.fog.as_mut().unwrap().near = 3.0,
    |place| place.fog.as_mut().unwrap().far = 30.0,
    |place| place.fog.as_mut().unwrap().power = 2.0,
    |place| place.fog.as_mut().unwrap().end = Some(40.0),
    |place| place.wind = None,
    |place| place.wind.as_mut().unwrap().direction = Vec2::Y,
    |place| place.wind.as_mut().unwrap().strength = 0.75,
    |place| place.clouds = None,
    |place| clouds(place).flash = Vec3::ONE,
    |place| clouds(place).model = "another".into(),
    |place| clouds(place).layers.clear(),
    |place| clouds(place).layers[0].layer = 1,
    |place| clouds(place).layers[0].picture = "another".into(),
    |place| clouds(place).layers[0].speed.y = 0.5,
    |place| clouds(place).layers[0].colour.y = 0.5,
    |place| clouds(place).layers[0].share = 0.75,
    |place| place.dome = None,
    |place| dome(place).model = "another".into(),
    |place| dome(place).above.x = 0.5,
    |place| dome(place).horizon.x = 0.75,
    |place| dome(place).low.x = 0.75,
    |place| dome(place).clear = 0.5,
    |place| dome(place).spread = 0.5,
    |place| dome(place).by_moon = true,
    |place| dome(place).discs.clear(),
    |place| dome(place).discs[0].picture = "another".into(),
    |place| dome(place).discs[0].direction = Vec3::X,
    |place| dome(place).discs[0].radius = 0.125,
    |place| dome(place).discs[0].colour.y = 0.5,
    |place| dome(place).discs[0].share = 0.5,
    |place| dome(place).discs[0].adds = false,
    |place| dome(place).discs[0].glare_of = None,
    |place| dome(place).night = None,
    |place| dome(place).night.as_mut().unwrap().model = "another".into(),
    |place| dome(place).night.as_mut().unwrap().colour.y = 0.5,
    |place| dome(place).night.as_mut().unwrap().moon = None,
    |place| moon(place).direction = Vec3::X,
    |place| moon(place).radius = 0.125,
    |place| place.falls = None,
    |place| place.falls.as_mut().unwrap().rain = 0.75,
    |place| place.falls.as_mut().unwrap().snow = 0.75,
    |place| place.falls.as_mut().unwrap().wet = 0.75,
    |place| place.falls.as_mut().unwrap().roofs = None,
    |place| roofs(place, Vec2::X, [1.0, RoofsState::OPEN]),
    |place| roofs(place, Vec2::ZERO, [1.0, 2.0]),
];

const SCREEN: &[Change] = &[
    |place| place.screen = None,
    |place| screen(place).eye.speed = 0.5,
    |place| screen(place).eye.goal = 0.5,
    |place| screen(place).eye.most = 0.5,
    |place| screen(place).bloom.radius = 0.5,
    |place| screen(place).bloom.from = 0.5,
    |place| screen(place).bloom.strength = 0.5,
    |place| screen(place).saturation = 0.5,
    |place| screen(place).contrast = 0.5,
    |place| screen(place).contrast_middle = 0.25,
    |place| screen(place).brightness = 0.5,
    |place| screen(place).tint.colour.x = 0.5,
    |place| screen(place).tint.share = 0.25,
    |place| screen(place).fade.colour.x = 0.5,
    |place| screen(place).fade.share = 0.25,
    |place| screen(place).blur = 0.5,
    |place| screen(place).double = 0.5,
    |place| screen(place).from_middle = None,
    |place| screen(place).from_middle.as_mut().unwrap().strength = 1.0,
    |place| screen(place).from_middle.as_mut().unwrap().start = 0.5,
    |place| screen(place).from_middle.as_mut().unwrap().ramp_up = 0.5,
    |place| screen(place).from_middle.as_mut().unwrap().down_start = 0.5,
    |place| screen(place).from_middle.as_mut().unwrap().ramp_down = 0.5,
    |place| screen(place).focus = None,
    |place| screen(place).focus.as_mut().unwrap().strength = 1.0,
    |place| screen(place).focus.as_mut().unwrap().distance = 8.0,
    |place| screen(place).focus.as_mut().unwrap().range = 1.0,
];

const WATER: &[Change] = &[
    |place| place.waters.clear(),
    |place| {
        let water = place.waters.pop_first().unwrap().1;
        place.waters.insert(WaterId::Far(id(CELL)), water);
    },
    |place| {
        let area = Rect::new(0.0, 0.0, 8.0, 8.0);
        water(place).surface = WaterSurface::Level { height: 2.0, area };
    },
    |place| {
        let area = Rect::new(0.0, 1.0, 8.0, 8.0);
        water(place).surface = WaterSurface::Level { height: 1.0, area };
    },
    |place| {
        let area = Rect::new(0.0, 0.0, 8.0, 9.0);
        water(place).surface = WaterSurface::Level { height: 1.0, area };
    },
    |place| *pool(place).0 = "another".into(),
    |place| pool(place).1.y = 1.0,
    |place| *pool(place).2 = TURNED,
    |place| *pool(place).3 = 2.0,
    |place| look(place).shallow.x = 0.5,
    |place| look(place).deep.x = 0.5,
    |place| look(place).mirror.x = 0.5,
    |place| look(place).image = 1.0,
    |place| look(place).opacity = 0.75,
    |place| look(place).mirrors_things = true,
    |place| look(place).mirrored = 0.75,
    |place| look(place).mirrored_from_side = 0.75,
    |place| look(place).sun = 4.0,
    |place| look(place).fog_above.near = 2.0,
    |place| look(place).fog_above.far = 4.0,
    |place| look(place).fog_above.amount = 1.0,
    |place| look(place).fog_below.near = 2.0,
    |place| look(place).noise = None,
    |place| look(place).waves[2].direction = Vec2::Y,
    |place| look(place).waves[2].speed = 1.0,
    |place| look(place).waves[2].scale = 1.0,
    |place| look(place).waves[2].height = 1.0,
];

/// What is on the things and on the land, and the far land.
const THINGS: &[Change] = &[
    |place| place.emitters.clear(),
    |place| emitter(place).model = "another".into(),
    |place| emitter(place).place.y = 1.0,
    |place| emitter(place).rotation = TURNED,
    |place| emitter(place).size = 2.0,
    |place| emitter(place).seed = 8,
    |place| emitter(place).born = Duration::ZERO,
    |place| emitter(place).limit = None,
    |place| emitter(place).share = 0.5,
    |place| place.marks.clear(),
    |place| {
        let mark = place.marks.pop_first().unwrap().1;
        place.marks.insert(MarkId::Placed(InstanceId(id(1))), mark);
    },
    |place| mark(place).place.y = 1.0,
    |place| mark(place).rotation = TURNED,
    |place| mark(place).size.z = 1.0,
    |place| mark(place).picture = "another".into(),
    |place| mark(place).normals = Some("another".into()),
    |place| mark(place).colour.y = 0.5,
    |place| mark(place).shine = 1.0,
    |place| mark(place).alpha = MarkAlpha::Tested,
    |place| place.effects.clear(),
    |place| place.effects.values_mut().next().unwrap().seen = 0.5,
    |place| effect(place).fill = None,
    |place| effect(place).fill.as_mut().unwrap().picture = None,
    |place| effect(place).fill.as_mut().unwrap().moved.y = 0.5,
    |place| effect(place).fill.as_mut().unwrap().colour.y = 0.5,
    |place| effect(place).fill.as_mut().unwrap().share = 1.0,
    |place| effect(place).edge = None,
    |place| effect(place).edge.as_mut().unwrap().colour.y = 0.5,
    |place| effect(place).edge.as_mut().unwrap().share = 1.0,
    |place| effect(place).edge.as_mut().unwrap().falloff = 2.0,
    |place| effect(place).holes = None,
    |place| effect(place).holes.as_mut().unwrap().picture = "another".into(),
    |place| effect(place).holes.as_mut().unwrap().threshold = 1.0,
    |place| place.grasses.clear(),
    |place| {
        let state = place.grasses.pop_first().unwrap().1;
        let cell = CellId(id(9));
        place.grasses.insert(GrassId { cell, ..grass() }, state);
    },
    |place| {
        let state = place.grasses.pop_first().unwrap().1;
        let kind = id(9);
        place.grasses.insert(GrassId { kind, ..grass() }, state);
    },
    |place| tufts(place).model = "another".into(),
    |place| tufts(place).period = 1.0,
    |place| tufts(place).tufts = vec![].into(),
    |place| tuft(place).place.y = 1.0,
    |place| tuft(place).rotation = TURNED,
    |place| tuft(place).width = 2.0,
    |place| tuft(place).height = 2.0,
    |place| tuft(place).colour.y = 0.5,
    |place| place.trees.clear(),
    |place| {
        let cell = CellId(id(9));
        place.trees = [(TreesId { cell, ..stand() }, trees())].into();
    },
    |place| {
        let kind = id(9);
        place.trees = [(TreesId { kind, ..stand() }, trees())].into();
    },
    |place| place.trees.values_mut().next().unwrap().picture = "another".into(),
    |place| tree(place).place.y = 1.0,
    |place| tree(place).size.y = 1.0,
    |place| tree(place).part.min.x = 0.25,
    |place| tree(place).part.max.x = 0.75,
    |place| place.far_land.clear(),
    |place| {
        let side = 8;
        place.far_land = [(FarId { side, ..FAR }, block())].into();
    },
    |place| {
        let grid = [-8, 8];
        place.far_land = [(FarId { grid, ..FAR }, block())].into();
    },
    |place| place.far_land.get_mut(&FAR).unwrap().model = "another".into(),
    |place| place.far_land.get_mut(&FAR).unwrap().place.x = 2.0,
    |place| place.far_land.get_mut(&FAR).unwrap().pictures = None,
    |place| {
        let block = place.far_land.get_mut(&FAR).unwrap();
        block.pictures.as_mut().unwrap().colours = "another".into();
    },
    |place| {
        let block = place.far_land.get_mut(&FAR).unwrap();
        block.pictures.as_mut().unwrap().normals = "another".into();
    },
    |place| place.far_things.clear(),
    |place| place.far_trees.clear(),
    |place| place.near = None,
    |place| place.near.as_mut().unwrap().max.y = 16.0,
];

/// An app that draws a scene, and the digests of its frames.
fn app() -> (App, Digests) {
    let mut app = App::new();
    app.add_plugins((LoopPlugins, MirrorPlugins, WorldPlugins, RenderPlugins));
    let backend = DigestBackend::default();
    let digests = backend.digests();
    app.world_mut()
        .resource_mut::<Renderer>()
        .switch_to(backend);
    (app, digests)
}

/// The digest of the next frame, with this in the place.
fn with(app: &mut App, digests: &Digests, place: Place) -> String {
    app.insert_resource(place);
    app.update();
    digests.last().to_hex()
}

/// Every change gives a digest that no other one of them gives, and going back gives the old one again. The backend looks
/// each time whether the frame lists what changed.
#[test]
fn every_part_of_a_place_counts() {
    let (mut app, digests) = app();
    let mut seen = vec![with(&mut app, &digests, Place::default())];
    let whole = with(&mut app, &digests, made_up());
    assert!(!seen.contains(&whole));
    seen.push(whole.clone());
    for (name, changes) in [
        ("light", LIGHT),
        ("screen", SCREEN),
        ("water", WATER),
        ("things", THINGS),
    ] {
        for (number, change) in changes.iter().enumerate() {
            let mut place = made_up();
            change(&mut place);
            let digest = with(&mut app, &digests, place);
            assert!(!seen.contains(&digest), "change {number} of {name}");
            seen.push(digest);
        }
        assert_eq!(with(&mut app, &digests, made_up()), whole);
    }
    assert_eq!(with(&mut app, &digests, Place::default()), seen[0]);
}

/// One backend is there from the start and one comes later. Nothing but the state counts: not since when it is there, and
/// not whether two waters share their look.
#[test]
fn nothing_else_counts() {
    let (mut app, digests) = app();
    let whole = with(&mut app, &digests, made_up());
    let shares = |app: &App| {
        let waters = &app.world().resource::<Scene>().frame().place.waters;
        let looks: Vec<_> = waters.keys().map(|id| waters.current(id)).collect();
        Arc::ptr_eq(&looks[0].unwrap().look.0, &looks[1].unwrap().look.0)
    };
    assert!(shares(&app));

    let late = DigestBackend::default();
    let of_late = late.digests();
    app.world_mut().resource_mut::<Renderer>().switch_to(late);
    let mut place = made_up();
    look(&mut place);
    assert_eq!(with(&mut app, &of_late, place), whole);
    assert_eq!(of_late.all().len(), 1);
}

/// The frame lists what is new, other or gone, and nothing else.
#[test]
fn the_frame_lists_what_changed() {
    let (mut app, digests) = app();
    with(&mut app, &digests, made_up());
    let listed = |app: &App| {
        let place = &app.world().resource::<Scene>().frame().place;
        [
            place.lamps.changed().len(),
            place.waters.changed().len(),
            place.grasses.changed().len(),
        ]
    };
    assert_eq!(listed(&app), [1, 2, 1]);
    app.update();
    assert_eq!(listed(&app), [0, 0, 0]);

    let mut place = made_up();
    lamp(&mut place).colour.x = 0.5;
    place.waters.pop_last();
    with(&mut app, &digests, place);
    assert_eq!(listed(&app), [1, 1, 0]);
}
