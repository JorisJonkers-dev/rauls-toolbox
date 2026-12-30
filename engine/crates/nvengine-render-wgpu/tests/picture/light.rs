// SPDX-License-Identifier: GPL-3.0-only

//! The steps with lamps and fog.
//!
//! Most of them are before a white board, in a place without any other light: a room of its own without a record of its
//! light, in which the step puts lamps into the scene. So each number that is expected can be worked out by hand. The last
//! one is in a room of a plugin, and there everything comes from its records.

use std::collections::BTreeSet;
use std::f32::consts::{FRAC_1_SQRT_2, PI, SQRT_2};
use std::sync::Arc;
use std::time::Duration;

use bevy::color::{ColorToComponents, LinearRgba, Srgba};
use bevy::light::cluster::GlobalClusterSettings;
use bevy::math::{EulerRot, Quat, Vec2, Vec3};
use nvdata_nif::model::{Model, ModelPart};
use nvdata_resolve::FormId;
use nvdata_testkit::plugin_file::{GroupSpec, PluginFile, RecordSpec};
use nvengine_loop::RunningGame;
use nvengine_render::place::{FogState, LampState, Place, SourceId, SpotState, WallsState};
use nvengine_render::{
    CameraState, LightState, MilkyWayState, MoonState, Scene, Sky, SkyState, light_of_number,
};
use nvengine_render_wgpu::{NATURAL_SHADING, Picture};
use nvengine_sky::{MILKY_WAY_MAP, MOON_MAP};
use nvengine_testkit::made_up_sky;
use nvengine_testkit::places::{Place as _, Room};
use nvplay_contract::describe::SettingValue;
use nvsim_testkit::{CellSpec, id, inner_cells, object};
use nvsim_world::Space;
use nvsim_world::commands::enable;

use super::world::thing;
use super::{Shown, lit, seen, under_clouds};

/// The slot of the plugin, and what is in it.
const SLOT: u32 = 4;
const ROOM: u32 = 1;
const BOARD: u32 = 0x10;
const BLOCK: u32 = 0x11;
const GREYS: u32 = 0x12;
const SHED: u32 = 0x13;

/// How far the board goes to each side, in metres. It stands in the middle and faces south.
const HALF: f32 = 6.0;
/// A black cube beside the way from the camera to the board. It is there for its shadow.
const BESIDE: Vec3 = Vec3::new(1.0, 0.0, 1.0);
const SIDE: f32 = 0.5;

/// Squares of a metre beside each other from the west to the east, whose colours have these numbers. They hang far below all else.
const GREY: [u8; 5] = [13, 26, 51, 89, 204];
const BELOW: Vec3 = Vec3::new(0.0, -30.0, 0.0);

/// How much two graphics drivers may differ in a byte of a pixel.
const ROUNDS: f32 = 3.0;

/// The plugin with the board and the cube.
pub fn plugin() -> PluginFile {
    let base = [BOARD, BLOCK, GREYS, SHED].map(|number| {
        let path = format!("made\\light{number}.nif\0");
        object(number).sub(b"MODL", path.as_bytes())
    });
    let things = vec![
        thing(0x100, BOARD, Vec3::ZERO, [0.0; 3], 1.0),
        thing(0x101, BLOCK, BESIDE, [0.0; 3], 1.0),
        thing(0x102, GREYS, BELOW, [0.0; 3], 1.0),
        thing(0x103, SHED, under_clouds::SHED, [0.0; 3], 1.0),
    ];
    let room = RecordSpec::new(b"CELL", ROOM).sub(b"DATA", &[1]);
    PluginFile::new()
        .group(
            base.into_iter()
                .fold(GroupSpec::top(b"STAT"), GroupSpec::record),
        )
        .group(inner_cells(vec![CellSpec::new(room, things)]))
}

/// The models, for the archive of the world.
pub fn files() -> Vec<(String, Vec<u8>)> {
    let half = SIDE / 2.0;
    // Four sides are enough for a shadow: seen from the south, from the north, from the east and from the west.
    let ways = [Vec3::Z, Vec3::NEG_Z, Vec3::X, Vec3::NEG_X];
    let block = ways.map(|way| square(way, way * half, half, [0.0; 3]));
    let greys = (0..).zip(GREY).map(|(column, grey)| {
        let colour = [f32::from(grey) / 255.0; 3];
        square(Vec3::Z, grey_at(column), 0.5, colour)
    });
    let models = [
        (GREYS, greys.collect()),
        (BOARD, vec![square(Vec3::Z, Vec3::ZERO, HALF, [1.0; 3])]),
        (BLOCK, block.to_vec()),
        (SHED, under_clouds::parts()),
    ];
    let file = |(number, parts)| {
        let left_out = Vec::new();
        let file = Model { parts, left_out }.to_file();
        let bytes = file.and_then(|file| file.write()).expect("it is sound");
        (format!("meshes/made/light{number}.nif"), bytes)
    };
    models.map(file).into()
}

/// Where the middle of a grey square is in its thing.
fn grey_at(column: u8) -> Vec3 {
    Vec3::X * (f32::from(column) - 2.0)
}

/// An upright square of one colour that faces this way. The numbers are metres of the scene.
pub fn square(way: Vec3, middle: Vec3, half: f32, [r, g, b]: [f32; 3]) -> ModelPart {
    let right = Vec3::Y.cross(way) * half;
    let up = Vec3::Y * half;
    let corners = [-right - up, right - up, right + up, -right + up];
    ModelPart {
        positions: corners
            .map(|corner| nvengine_world::axes::to_plugin(middle + corner))
            .into(),
        normals: Some(vec![[way.x, -way.z, way.y]; 4]),
        colours: Some(vec![[r, g, b, 1.0]; 4]),
        triangles: vec![[0, 1, 2], [0, 2, 3]],
        ..ModelPart::default()
    }
}

/// Goes before the board, where nothing gives light, and takes everything away again that `step` puts into the scene.
fn before_the_board(shown: &mut Shown, step: impl FnOnce(&mut Shown)) {
    in_the_dark(shown, Space::Inside(id(SLOT, ROOM)), south(5.0), step);
}

/// Goes to a place, takes its light away, and takes everything away again that `step` puts into the scene.
pub fn in_the_dark(
    shown: &mut Shown,
    space: Space,
    camera: CameraState,
    step: impl FnOnce(&mut Shown),
) {
    shown.go(space, camera);
    // When a room with a light is left, its light is taken away in the next frame.
    shown.app.update();
    place(shown).light = Some(DARK);
    step(shown);
    *place(shown) = Place::default();
}

const DARK: LightState = LightState {
    from: Vec3::Y,
    direct: Vec3::ZERO,
    around: Vec3::ZERO,
};

/// A camera so many metres south of the board, which looks at its middle.
fn south(metres: f32) -> CameraState {
    CameraState {
        place: Vec3::Z * metres,
        rotation: Quat::IDENTITY,
        ..CameraState::default()
    }
}

pub fn place(shown: &mut Shown) -> bevy::ecs::world::Mut<'_, Place> {
    shown.app.world_mut().resource_mut()
}

/// Hangs these lamps and no other ones.
pub fn hang(shown: &mut Shown, lamps: impl IntoIterator<Item = LampState>) {
    let form = FormId::from_parts(0, 0x999).unwrap();
    let lamps = (0..).zip(lamps);
    place(shown).lamps = lamps
        .map(|(number, lamp)| (SourceId { form, number }, lamp))
        .collect();
}

/// A lamp a metre before the middle of the board that reaches four metres.
fn lamp(exponent: f32) -> LampState {
    LampState {
        place: Vec3::Z,
        colour: of_number(0.8),
        radius: 4.0,
        exponent,
        shadow: false,
        spot: None,
        walls: None,
    }
}

/// The number that is left of a lamp with an exponent of 1 on a white surface at a place that faces this way.
pub fn falls_to(lamp: &LampState, at: Vec3, way: Vec3) -> Vec3 {
    assert!((lamp.exponent - 1.0).abs() < f32::EPSILON);
    let to_lamp = lamp.place - at;
    let share = 1.0 - to_lamp.length() / lamp.radius;
    lamp.colour.powf(1.0 / 2.2) * share * way.dot(to_lamp.normalize()).max(0.0)
}

/// How bright each colour is at a place of the scene: a number for which a screen shows light, from 0 to 1.
pub fn light_at(picture: &Picture, camera: &CameraState, at: Vec3) -> Vec3 {
    let at = seen(camera, at);
    #[allow(clippy::cast_precision_loss, reason = "a picture has few pixels")]
    let is_there = |[x, y]: [u32; 2]| at.floor() == Vec2::new(x as f32, y as f32);
    let mut pixels = picture.pixels();
    let pixel = pixels.find(|(place, _)| is_there(*place));
    let [r, g, b, _] = pixel.expect("the place is in the picture").1;
    LinearRgba::from(Srgba::rgb_u8(r, g, b)).to_vec3()
}

/// Whether both are the same byte on a screen, but for how a driver rounds.
#[track_caller]
pub fn is(light: Vec3, expected: Vec3) {
    let bytes = |light: Vec3| Srgba::from(LinearRgba::from_vec3(light)).to_vec3() * 255.0;
    let off = (bytes(light) - bytes(expected)).abs().max_element();
    assert!(off <= ROUNDS, "{light} for {expected}");
}

/// Whether a surface shows this product of its colour and the light on it. The games multiply numbers, and the light here is a
/// power of them.
#[track_caller]
pub fn is_lit(light: Vec3, product: Vec3) {
    shows(light, product.max(Vec3::ZERO).powf(1.0 / 2.2));
}

/// Whether a place shows this number, where 1 is 255.
#[track_caller]
pub fn shows(light: Vec3, number: Vec3) {
    is(light, LinearRgba::from(Srgba::from_vec3(number)).to_vec3());
}

/// The numbers for which a screen shows this light.
pub fn numbers(light: Vec3) -> Vec3 {
    Srgba::from(LinearRgba::from_vec3(light)).to_vec3()
}

/// What is seen of a colour behind so much of a fog of this colour. The numbers of the two are mixed.
pub fn in_the_fog(colour: Vec3, fog: Vec3, share: f32) -> Vec3 {
    let mixed = numbers(colour).lerp(numbers(fog), share);
    LinearRgba::from(Srgba::from_vec3(mixed)).to_vec3()
}

/// The light at the middle of the board, from the camera of [`before_the_board`].
fn middle(shown: &mut Shown) -> Vec3 {
    light_at(&shown.picture(), &south(5.0), Vec3::ZERO)
}

/// A point `x` metres beside the middle is `d` metres from the lamp, the root of `1 + x * x`. It faces the lamp by `1 / d`, and
/// the number of the lamp there is 0.8 times `1 - (d / 4) ^ exponent`.
pub fn falls_off(shown: &mut Shown) {
    before_the_board(shown, |shown| {
        for (exponent, expected) in [
            (0.5, [0.4, 0.2293, 0.0903]),
            (1.0, [0.6, 0.3657, 0.1578]),
            (2.0, [0.75, 0.495, 0.246]),
        ] {
            hang(shown, [lamp(exponent)]);
            let picture = shown.picture();
            for (beside, expected) in [0.0, 1.0, 2.0].into_iter().zip(expected) {
                let light = light_at(&picture, &south(5.0), Vec3::NEG_X * beside);
                shows(light, Vec3::splat(expected));
            }
        }
        // Past its radius there is nothing of it, and a lamp with a colour has no other one.
        hang(
            shown,
            [LampState {
                colour: Vec3::X,
                radius: 1.5,
                ..lamp(1.0)
            }],
        );
        let picture = shown.picture();
        let at = |x: f32| light_at(&picture, &south(5.0), Vec3::NEG_X * x);
        shows(at(0.0), Vec3::X / 3.0);
        assert_eq!(at(1.2), Vec3::ZERO);
    });
}

pub fn none_goes_out(shown: &mut Shown) {
    before_the_board(shown, |shown| {
        // Together they are one lamp of 0.8, so one of ten that is missing would be seen.
        for many in [10_u8, 200] {
            let colour = of_number(0.8 / f32::from(many));
            hang(
                shown,
                (0..many).map(|_| LampState {
                    colour,
                    ..lamp(1.0)
                }),
            );
            shows(middle(shown), Vec3::splat(0.6));
        }
        // A lamp before the board, and then so many others that no list of a fixed length has room for all of them.
        hang(shown, [lamp(1.0)]);
        shows(middle(shown), Vec3::splat(0.6));
        let others = (0..1500_u16).map(|number| LampState {
            place: Vec3::new(
                f32::from(number % 50) - 25.0,
                f32::from(number / 50) - 15.0,
                -3.0,
            ),
            radius: 2.5,
            ..lamp(1.0)
        });
        hang(shown, others.chain([lamp(1.0)]));
        // In the first frame, and not only when Bevy has seen how many there are.
        let at_once = Picture::at_once(&mut shown.app);
        shows(
            light_at(&at_once, &south(5.0), Vec3::ZERO),
            Vec3::splat(0.6),
        );
        // Neither is a lamp out that is far away.
        hang(shown, [lamp(1.0)]);
        let camera = CameraState {
            field_of_view: 0.01,
            ..south(600.0)
        };
        shown.go(Space::Inside(id(SLOT, ROOM)), camera);
        let far = light_at(&shown.picture(), &camera, Vec3::ZERO);
        shows(far, Vec3::splat(0.6));
    });
}

/// The processor finds out what up to 256 lamps reach, and the graphics card what more of them do. That is the same to a step of
/// a colour, which is how much the order of the lamps can do.
pub fn on_the_card_and_not(shown: &mut Shown) {
    let one = |number: u16| {
        let [column, row] = [number % 16, number / 16].map(f32::from);
        let colour = [Vec3::X, Vec3::Y, Vec3::Z][usize::from(number % 3)];
        LampState {
            place: Vec3::new(column / 2.0 - 3.75, row / 2.0 - 3.75, 0.2 + column / 10.0),
            colour: colour * 0.7 + 0.1,
            radius: 0.4 + row / 8.0,
            spot: number.is_multiple_of(5).then_some(SpotState {
                direction: Vec3::NEG_Z,
                angle: 1.0,
            }),
            ..lamp(1.0)
        }
    };
    let on_the_card = |shown: &Shown| {
        let world = shown.app.world();
        world
            .resource::<GlobalClusterSettings>()
            .gpu_clustering
            .is_some()
    };
    before_the_board(shown, |shown| {
        hang(shown, (0..256).map(one));
        let few = shown.picture();
        assert!(!on_the_card(shown));
        // One more, which gives no light.
        let more = LampState {
            colour: Vec3::ZERO,
            ..lamp(1.0)
        };
        hang(shown, (0..256).map(one).chain([more]));
        let many = Picture::at_once(&mut shown.app);
        assert!(on_the_card(shown));
        let mut colours = BTreeSet::new();
        for ((at, few), (_, many)) in few.pixels().zip(many.pixels()) {
            let off = few.iter().zip(many).map(|(few, many)| few.abs_diff(many));
            assert!(off.max() <= Some(1), "{few:?} and {many:?} at {at:?}");
            colours.insert(few);
        }
        assert!(colours.len() > 100, "{} colours", colours.len());
        hang(shown, (0..256).map(one));
        assert_eq!(shown.picture(), few);
        assert!(!on_the_card(shown));
    });
}

pub fn switched_off(shown: &mut Shown) {
    before_the_board(shown, |shown| {
        hang(shown, [lamp(1.0), lamp(1.0)]);
        // Two of them are more than a screen shows.
        shows(middle(shown), Vec3::ONE);
        hang(shown, [lamp(1.0)]);
        let at_once = |shown: &mut Shown| {
            let picture = Picture::at_once(&mut shown.app);
            light_at(&picture, &south(5.0), Vec3::ZERO)
        };
        shows(at_once(shown), Vec3::splat(0.6));
        hang(shown, []);
        assert_eq!(at_once(shown), Vec3::ZERO);
        hang(shown, [lamp(1.0)]);
        shows(at_once(shown), Vec3::splat(0.6));
    });
}

pub fn takes_light_away(shown: &mut Shown) {
    before_the_board(shown, |shown| {
        let negative = LampState {
            colour: -of_number(0.8),
            ..lamp(1.0)
        };
        hang(shown, [lamp(1.0), negative.clone()]);
        is_lit(middle(shown), Vec3::ZERO);
        // It takes from the light around too, and what is taken twice is gone.
        let around = Vec3::splat(LampState::WHITE);
        place(shown).light = Some(LightState { around, ..DARK });
        hang(shown, []);
        is_lit(middle(shown), Vec3::ONE);
        hang(shown, [negative.clone()]);
        shows(middle(shown), Vec3::splat(0.4));
        hang(shown, [negative.clone(), negative]);
        is_lit(middle(shown), Vec3::ZERO);
    });
}

/// A lamp on the other side of the cube, so that the cube is between it and the middle of the board.
fn behind_the_cube(shadow: bool, spot: Option<SpotState>) -> LampState {
    LampState {
        place: BESIDE * 2.0,
        radius: 12.0,
        shadow,
        spot,
        ..lamp(1.0)
    }
}

pub fn spots(shown: &mut Shown) {
    before_the_board(shown, |shown| {
        // The way is the root of 8, so 2.828 metres of 12, and the board is turned away by 45 degrees.
        let lit = Vec3::splat(0.8 * (1.0 - 2.828 / 12.0) * FRAC_1_SQRT_2);
        let cone = |direction: Vec3| SpotState {
            direction: direction.normalize(),
            angle: 30_f32.to_radians(),
        };
        let to_the_middle = Some(cone(-BESIDE));
        for (spot, name) in [(None, "a bulb"), (to_the_middle.clone(), "a spot")] {
            hang(shown, [behind_the_cube(false, spot.clone())]);
            shows(middle(shown), lit);
            hang(shown, [behind_the_cube(true, spot)]);
            assert_eq!(middle(shown), Vec3::ZERO, "{name} with a shadow");
        }
        // The point below the lamp is 45 degrees out of the middle of the cone, which has 15 on each side.
        let picture = {
            hang(shown, [behind_the_cube(false, to_the_middle)]);
            shown.picture()
        };
        let below = light_at(&picture, &south(5.0), Vec3::X * 2.0);
        assert_eq!(below, Vec3::ZERO);
        hang(shown, [behind_the_cube(false, Some(cone(Vec3::NEG_Z)))]);
        let below = light_at(&shown.picture(), &south(5.0), Vec3::X * 2.0);
        shows(below, Vec3::splat(0.8 * (1.0 - 2.0 / 12.0)));
        assert_eq!(middle(shown), Vec3::ZERO);
    });
}

/// The middle of a box, and how far it goes from there to each side.
type Boxed = (Vec3, Vec3);

const CUBE: Boxed = (BESIDE, Vec3::splat(SIDE / 2.0));

/// A flat box as large as the board, so far before it.
const fn board(before: f32) -> Boxed {
    (Vec3::new(0.0, 0.0, before), Vec3::new(HALF, HALF, 0.0))
}

/// What a lamp sees of these boxes.
fn walls_around(lamp: &LampState, boxes: &[Boxed], share: f32) -> WallsState {
    let far = |way: Vec3| {
        let through = |&(middle, half): &Boxed| {
            let [one, other] = [-half, half].map(|corner| (middle + corner - lamp.place) / way);
            let (from, to) = (one.min(other).max_element(), one.max(other).min_element());
            (from <= to && from > 0.0).then_some(from)
        };
        boxes.iter().filter_map(through).fold(lamp.radius, f32::min)
    };
    WallsState {
        far: WallsState::around(lamp.radius, far),
        share,
    }
}

/// The light of a lamp with a map of what is around it ends on that, as it does with the shadows of Bevy. What is seen from the lamp
/// has all of its light, also where it falls on it at a slant.
pub fn walls(shown: &mut Shown) {
    before_the_board(shown, |shown| {
        let mut with = |lamp: &LampState, walls: Option<WallsState>, shadow: bool| {
            let lamp = LampState {
                walls,
                shadow,
                ..lamp.clone()
            };
            hang(shown, [lamp]);
            shown.picture()
        };
        let number = |picture: &Picture, east: f32, north: f32| {
            let light = light_at(picture, &south(5.0), Vec3::new(east, north, 0.0));
            numbers(light).x
        };
        let behind = behind_the_cube(false, None);
        let free = with(&behind, None, false);
        let ends = with(
            &behind,
            Some(walls_around(&behind, &[CUBE, board(0.0)], 1.0)),
            false,
        );
        let shadows = with(&behind, None, true);
        // The cube is between the lamp and the middle of the board. A lamp goes around no corner.
        assert!(number(&free, 0.0, 0.0) > 0.3);
        assert!(number(&ends, 0.0, 0.0) < 0.004);
        // At the edge of the shadow both differ in a strip as wide as three directions of the map, half a metre here.
        let steps = -20..=20_i8;
        let places = steps
            .clone()
            .flat_map(|east| steps.clone().map(move |north| [east, north]));
        let [mut lit, mut dark, mut differs] = [0; 3];
        for [east, north] in places.map(|at| at.map(|step| f32::from(step) / 10.0)) {
            let [free, ends, shadows] = [&free, &ends, &shadows].map(|it| number(it, east, north));
            let is = |one: f32, other: f32| (one - other).abs() < ROUNDS / 255.0;
            lit += u32::from(is(ends, free) && is(shadows, free));
            dark += u32::from(is(ends, 0.0) && is(shadows, 0.0) && free > 0.1);
            differs += u32::from(!is(ends, shadows));
        }
        println!("of 1681 places {lit} are lit, {dark} are dark and {differs} are at an edge");
        assert!(
            lit > 1150 && dark > 80 && differs < 430,
            "{lit}, {dark}, {differs}"
        );
        // Half of the shadow takes half of the number.
        let half = with(
            &behind,
            Some(walls_around(&behind, &[CUBE, board(0.0)], 0.5)),
            false,
        );
        let expected = number(&free, 0.0, 0.0) / 2.0;
        assert!((number(&half, 0.0, 0.0) - expected).abs() < ROUNDS / 255.0);
        // Nothing but the board: it is as bright everywhere as without a map, from a lamp close to it too. So it is when its solid
        // shape is a little before it, as that of a wall is before a window. A wall that is farther before it leaves no light.
        for away in [0.1, 0.3, 1.0, 3.0] {
            let near = LampState {
                place: Vec3::new(-1.0, 0.5, away),
                ..behind.clone()
            };
            let free = with(&near, None, false);
            for before in [0.0, 0.1, 0.5] {
                if before * 2.0 >= away {
                    continue;
                }
                let walls = walls_around(&near, &[board(before)], 1.0);
                let ends = with(&near, Some(walls), false);
                let is_as = |of: f32| {
                    let pixels = free.pixels().zip(ends.pixels());
                    let part = pixels.filter(|((_, one), (_, other))| {
                        let numbers = [one, other].map(|pixel| f32::from(pixel[0]));
                        (numbers[0] * of - numbers[1]).abs() <= 1.0
                    });
                    part.count() == free.pixels().count()
                };
                let light = if before < 0.2 { 1.0 } else { 0.0 };
                assert!(
                    is_as(light),
                    "from {away} metres, {before} before the board"
                );
            }
        }
    });
}

/// Shelves half a metre before the board are thinner than one direction of the map is wide. Along all of its length the shadow of each
/// takes as much light as it should: that between its front edge and its back edge.
pub fn shelves(shown: &mut Shown) {
    before_the_board(shown, |shown| {
        let mut with = |lamp: LampState| {
            hang(shown, [lamp]);
            shown.picture()
        };
        let number = |picture: &Picture, east: f32, north: f32| {
            let light = light_at(picture, &south(5.0), Vec3::new(east, north, 0.0));
            numbers(light).x
        };
        let front = LampState {
            place: Vec3::new(0.2, 0.1, 3.0),
            ..behind_the_cube(false, None)
        };
        let lit = with(front.clone());
        for (high, half) in [(0.4, 0.02), (0.7, 0.015), (-0.3, 0.02)] {
            let shelf = (Vec3::new(0.2, 0.1 + high, 0.5), Vec3::new(1.5, half, 0.15));
            let walls = walls_around(&front, &[shelf, board(0.0)], 1.0);
            let ends = with(LampState {
                walls: Some(walls),
                ..front.clone()
            });
            let taken = |step: i8| {
                let line = (-150..=150_i16).map(|up| f32::from(up) / 100.0);
                let east = f32::from(step) / 20.0;
                let taken = line.map(|up| {
                    let [lit, ends] = [&lit, &ends].map(|it| number(it, east, up));
                    1.0 - ends / lit
                });
                taken.sum::<f32>() / 100.0
            };
            // On the board as the lamp sees it, 3 metres away: from 2.65 metres before the lamp to 2.35.
            let height = 3.0 * ((high.abs() + half) / 2.35 - (high.abs() - half) / 2.65);
            let along = (-20..=20).map(taken);
            let (least, most) = along.fold((f32::MAX, 0.0_f32), |(least, most), taken| {
                (least.min(taken), most.max(taken))
            });
            println!("a shadow of {height} metres takes {least} to {most}");
            assert!(
                least > 0.75 * height && most < 1.25 * height,
                "{high} metres over the lamp: {least} to {most} and not {height}"
            );
        }
    });
}

pub fn of_a_room(shown: &mut Shown) {
    before_the_board(shown, |shown| {
        // What the light from the front adds to half of the light from all sides shows a white wall as white.
        let front = LightState {
            from: Vec3::Z,
            direct: Vec3::splat(0.5 * PI * LampState::WHITE),
            around: Vec3::splat(0.5 * LampState::WHITE),
        };
        place(shown).light = Some(front);
        is_lit(middle(shown), Vec3::ONE);
        let around = Vec3::ZERO;
        place(shown).light = Some(LightState { around, ..front });
        is_lit(middle(shown), Vec3::splat(0.5));
        // From the one side the cube is in the way, and from the other one nothing is. A room has no shadow of its light.
        let [with_cube, without] = [1.0, -1.0].map(|east| {
            let from = (BESIDE * Vec3::new(east, 1.0, 1.0)).normalize();
            place(shown).light = Some(LightState {
                from,
                around,
                ..front
            });
            middle(shown)
        });
        is_lit(without, of_number(FRAC_1_SQRT_2) * 0.5);
        is(with_cube, without);
    });
}

/// A room with known lights: the numbers of all of them are added on a white surface. With the setting a side that a lamp only
/// grazes is lighter, and one that faces all of them is the same.
pub fn of_many_lamps(shown: &mut Shown) {
    before_the_board(shown, |shown| {
        // One lamp of 0.8 at a quarter, a half and three quarters of its radius.
        for (share, expected) in [(0.25, 0.6), (0.5, 0.4), (0.75, 0.2)] {
            let radius = 4.0;
            let place = Vec3::Z * radius * share;
            hang(shown, [LampState { place, ..lamp(1.0) }]);
            shows(middle(shown), Vec3::splat(expected));
        }
        // 0.1 from all sides, 0.15 from the front, and three lamps that have 0.15, 0.2 and 0.25 left at the board.
        let around = of_number(0.1);
        let numbers = [0.15_f32, 0.2, 0.25];
        place(shown).light = Some(LightState {
            from: Vec3::Z,
            direct: (of_number(0.25) - around) * LampState::WHITE * PI,
            around: around * LampState::WHITE,
        });
        hang(
            shown,
            numbers.map(|number| LampState {
                colour: of_number(number / 0.75),
                ..lamp(1.0)
            }),
        );
        shows(middle(shown), Vec3::splat(0.85));
        shown.set(NATURAL_SHADING.name(), SettingValue::Bool(true));
        shows(middle(shown), Vec3::splat(0.85));
        // A lamp that stands as far beside the board as before it, 1.41 metres away. It has 0.65 of its number left there.
        place(shown).light = Some(DARK);
        let beside = LampState {
            place: Vec3::new(-1.0, 0.0, 1.0),
            ..lamp(1.0)
        };
        hang(shown, [beside]);
        let left = 0.8 * (1.0 - SQRT_2 / 4.0);
        shows(
            middle(shown),
            Vec3::splat(left * FRAC_1_SQRT_2.powf(1.0 / 2.2)),
        );
        shown.set(NATURAL_SHADING.name(), SettingValue::Bool(false));
        shows(middle(shown), Vec3::splat(left * FRAC_1_SQRT_2));
    });
}

/// The light of the number that a white surface shows, where 1 is the white of a screen.
pub fn of_number(number: f32) -> Vec3 {
    light_of_number(Vec3::splat(number))
}

/// What a colour shows in the shade is its number multiplied with that of the light, as in the games, also where it is dark. In
/// white light it is the colour itself.
pub fn by_numbers(shown: &mut Shown) {
    before_the_board(shown, |shown| {
        let camera = CameraState {
            place: BELOW + Vec3::Z * 8.0,
            ..south(0.0)
        };
        shown.go(Space::Inside(id(SLOT, ROOM)), camera);
        // Blue shade, and white light.
        for light in [Vec3::new(70.0, 130.0, 160.0), Vec3::splat(255.0)] {
            let around = light_of_number(light / 255.0) * LampState::WHITE;
            place(shown).light = Some(LightState { around, ..DARK });
            let picture = shown.picture();
            for (column, grey) in (0..).zip(GREY) {
                let seen = light_at(&picture, &camera, BELOW + grey_at(column));
                let seen = Srgba::from(LinearRgba::from_vec3(seen)).to_vec3() * 255.0;
                let expected = light * f32::from(grey) / 255.0;
                let off = (seen - expected).abs().max_element();
                assert!(off <= 2.0, "{seen} for {expected}, a grey of {grey}");
            }
        }
    });
}

/// A sky whose light around has the number 0.25 and whose sun, in this direction, has 0.5. A white surface shows 0.25 in the
/// shade and 0.75 when it faces the sun.
pub fn sunny(from: Vec3, is_of_weather: bool) -> Sky {
    let (shade, in_the_sun) = (of_number(0.25), of_number(0.75));
    let made_up = made_up_sky();
    Sky(Some(Arc::new(SkyState {
        light: LightState {
            from: from.normalize(),
            direct: (in_the_sun - shade) * LampState::WHITE * PI,
            around: shade * LampState::WHITE / LightState::OF_A_SKY,
        },
        is_of_weather,
        // The card needs true pictures, also where nobody sees them.
        moon: MoonState {
            map: MOON_MAP,
            ..made_up.moon
        },
        milky_way: MilkyWayState {
            map: MILKY_WAY_MAP,
            ..made_up.milky_way
        },
        ..made_up
    })))
}

/// Between the shade and the sun it is the angle that decides: by the numbers, or by the light with the setting and in the
/// light of the engine itself.
pub fn of_a_weather(shown: &mut Shown) {
    before_the_board(shown, |shown| {
        // As a room without a light of its own, it has the light of the sky.
        place(shown).light = None;
        let (shade, in_the_sun) = (of_number(0.25), of_number(0.75));
        // Half of the light of this sun falls on the board. It is in the west, away from the cube.
        let aside = Vec3::new(-3_f32.sqrt(), 0.0, 1.0);
        for (is_of_weather, natural, half) in [
            (true, false, of_number(0.5)),
            (true, true, shade.midpoint(in_the_sun)),
            (false, false, shade.midpoint(in_the_sun)),
        ] {
            shown.set(NATURAL_SHADING.name(), SettingValue::Bool(natural));
            let mut under = |from: Vec3| {
                shown.app.insert_resource(sunny(from, is_of_weather));
                middle(shown)
            };
            is_lit(under(Vec3::Z), in_the_sun);
            is_lit(under(Vec3::NEG_Z), shade);
            // The cube is in the way.
            is_lit(under(BESIDE), shade);
            is_lit(under(aside), half);
        }
        shown.set(NATURAL_SHADING.name(), SettingValue::Bool(false));
        shown.app.insert_resource(Sky(None));
    });
}

pub fn under_a_covered_sky(shown: &mut Shown) {
    under_clouds::from_above(shown, Space::Inside(id(SLOT, ROOM)));
}

/// The middle of the board is five metres from the camera.
pub fn fog(shown: &mut Shown) {
    before_the_board(shown, |shown| {
        let around = Vec3::splat(LampState::WHITE);
        place(shown).light = Some(LightState { around, ..DARK });
        let colour = Vec3::new(0.5, 0.25, 0.0);
        let fog = FogState {
            colour,
            near: 1.0,
            far: 9.0,
            power: 1.0,
            end: None,
        };
        let white = Vec3::ONE;
        for (fog, share) in [
            // Half of the way from where it begins to where it is thickest.
            (fog, 0.5),
            (FogState { power: 2.0, ..fog }, 0.25),
            (FogState { power: 0.5, ..fog }, FRAC_1_SQRT_2),
            (FogState { near: 5.5, ..fog }, 0.0),
            (FogState { far: 4.0, ..fog }, 1.0),
            // It ends before the board, however thin it is there.
            (
                FogState {
                    end: Some(4.9),
                    ..fog
                },
                1.0,
            ),
        ] {
            place(shown).fog = Some(fog);
            is(middle(shown), in_the_fog(white, colour, share));
        }
        // Outside it is the same. The board faces a sun that shows it with 0.75.
        place(shown).light = None;
        place(shown).fog = Some(fog);
        shown.app.insert_resource(sunny(Vec3::Z, true));
        let board = LinearRgba::from(Srgba::from_vec3(Vec3::splat(0.75))).to_vec3();
        is(middle(shown), in_the_fog(board, colour, 0.5));
        shown.app.insert_resource(Sky(None));
        place(shown).light = Some(LightState { around, ..DARK });
        place(shown).fog = Some(FogState {
            end: Some(4.9),
            ..fog
        });
        // Where nothing is there is the fog alone.
        let camera = CameraState {
            rotation: Quat::from_rotation_y(PI),
            ..south(5.0)
        };
        shown.go(Space::Inside(id(SLOT, ROOM)), camera);
        let picture = shown.picture();
        is(light_at(&picture, &camera, Vec3::Z * 10.0), colour);
        place(shown).fog = None;
        let picture = shown.picture();
        assert_eq!(light_at(&picture, &camera, Vec3::Z * 10.0), Vec3::ZERO);
    });
}

/// Two rooms of a plugin with the light, the fog and the lamps of their own records.
pub fn of_a_plugin(shown: &mut Shown) {
    // Where somebody stands in both, with the box, the table and the post before them.
    let camera = CameraState {
        place: Room.stands()[0].camera().place,
        rotation: Quat::from_euler(EulerRot::YXZ, -2.2, -0.2, 0.0),
        field_of_view: 1.15,
    };
    let in_the_scene = |shown: &Shown| {
        let place = &shown.app.world().resource::<Scene>().frame().place;
        (place.light.is_some(), place.lamps.keys().len())
    };
    let comes_in = |shown: &mut Shown, space| {
        let mut game = shown.app.world_mut().resource_mut::<RunningGame>();
        lit::somebody_comes_in(&mut game, space);
        shown.go(space, camera);
        shown.pass(Duration::from_millis(100));
    };
    // The house behaves like the outside, so it keeps the light of the sky. Its lamps are there too.
    comes_in(shown, lit::house());
    assert_eq!(in_the_scene(shown), (false, 3));

    comes_in(shown, lit::cellar());
    assert_eq!(in_the_scene(shown), (true, 4));
    // The wall behind the red box, in the cone of the spot, and the floor beside the lamp on the table.
    let lit = |picture: &Picture| {
        let places = [Vec3::new(4.0, 1.5, -2.0), Vec3::new(0.3, 0.0, 0.2)];
        places.map(|at| light_at(picture, &camera, at).x)
    };
    let bright = lit(&shown.picture());
    // A script or a switch turns every lamp off, and in the same frame only the light of the room is left.
    let scene = shown.app.world().resource::<Scene>().frame();
    let lamps: Vec<_> = scene.place.lamps.keys().collect();
    for lamp in lamps {
        let (reference, on) = (lamp.form, false);
        shown.send(enable::Command { reference, on }.into());
    }
    shown.pass(Duration::from_millis(50));
    assert_eq!(in_the_scene(shown), (true, 0));
    let dark = lit(&Picture::at_once(&mut shown.app));
    for (bright, dark) in bright.into_iter().zip(dark) {
        assert!(dark > 0.002 && bright > 1.5 * dark, "{bright} and {dark}");
    }
}
