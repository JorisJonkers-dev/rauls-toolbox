// SPDX-License-Identifier: GPL-3.0-only

//! The steps with the ground: the hills of the made-up world, a chart that shows how textures mix, and the room.

use std::f32::consts::{FRAC_PI_2, PI};
use std::time::Duration;

use bevy::color::{ColorToComponents, LinearRgba, Mix, Srgba};
use bevy::math::{DVec3, Quat, Vec2, Vec3};
use nvdata_land::write::{Heights, encode_atxt, encode_vhgt, encode_vtxt};
use nvdata_testkit::plugin_file::{GroupSpec, PluginFile, RecordSpec};
use nvengine_render::{CameraState, Scene};
use nvengine_render_wgpu::Picture;
use nvengine_settings::{SettingValue, Settings};
use nvengine_testkit::places::{Hills, Place, Room, hills, room};
use nvengine_testkit::things::LOST;
use nvengine_world::axes::to_plugin;
use nvengine_world::{CELLS_AROUND, CameraSpace};
use nvsim_almanac::refracted;
use nvsim_testkit::{CellSpec, cell, id, land_texture, worldspace};
use nvsim_world::Space;
use nvsim_world::commands::place;

use super::sky::civil;
use super::{HEIGHT, Shown, WIDTH, area, is_block, magenta, seen};

/// The width of a cell in metres.
const CELL: f32 = 4096.0 / 70.0;
/// How many cells of hills there are on each side of the middle one.
pub const AROUND: u16 = 1;

/// The worldspace of the chart in its own plugin, and a land texture that is yellow everywhere.
const CHART: u32 = 1;
const YELLOW: u32 = 0x10;
/// A land texture that is no record, so it has the plain colour.
const NOWHERE: u32 = 0x11;

impl Shown {
    pub(super) fn go(&mut self, space: Space, camera: CameraState) {
        let space = CameraSpace(Some(space));
        self.app.insert_resource(space).insert_resource(camera);
    }

    /// How many cells have their ground in the scene.
    pub(super) fn grounds(&self) -> usize {
        let scene = self.app.world().resource::<Scene>().frame();
        scene.ground.keys().len()
    }
}

fn on_hills() -> Space {
    Hills.space()
}

/// A camera that looks straight down, with the north at the top.
fn down(place: Vec3) -> CameraState {
    CameraState {
        place,
        rotation: Quat::from_rotation_x(-FRAC_PI_2),
        field_of_view: 0.9,
    }
}

/// The place of a pixel, or the size of a picture.
#[allow(clippy::cast_precision_loss, reason = "a picture has few pixels")]
fn vec([x, y]: [u32; 2]) -> Vec2 {
    Vec2::new(x as f32, y as f32)
}

pub fn pixel(picture: &Picture, at: Vec2) -> [u8; 4] {
    let mut found = picture
        .pixels()
        .filter(|(place, _)| vec(*place) == at.floor());
    found.next().expect("it is in the picture").1
}

/// The places on the way from here to there, each with how high it is above the ground, by the rule that made the
/// hills. Beyond their edge there is nothing.
fn way(from: Vec3, to: Vec3) -> impl Iterator<Item = (Vec2, f32)> {
    let edge = f32::from(AROUND) * CELL;
    let steps = (1..600_u16).map(move |step| from + to * f32::from(step) * 0.3);
    let steps = steps.map(|at| (Vec2::new(at.x, -at.z), at.y));
    let inside = move |along: f32| (-edge..edge + CELL).contains(&along);
    let on = steps.filter(move |(at, _)| inside(at.x) && inside(at.y));
    on.map(|(at, high)| (at, high - hills::height(at)))
}

/// Where somebody who looks this way from here sees the hills, if they do.
fn meets(from: Vec3, to: Vec3) -> Option<Vec2> {
    way(from, to).find(|(_, above)| *above < 0.0).map(|at| at.0)
}

/// The way in which the camera looks at a pixel.
fn through(camera: &CameraState, [x, y]: [u32; 2]) -> Vec3 {
    let half = vec([WIDTH, HEIGHT]) / 2.0;
    let scale = (camera.field_of_view / 2.0).tan() / half.y;
    let aside = (vec([x, y]) + 0.5 - half) * scale;
    camera.rotation * Vec3::new(aside.x, -aside.y, -1.0).normalize()
}

pub fn hills_in_place(shown: &mut Shown) {
    let at = Vec2::new(8.0, -30.0);
    let camera = CameraState {
        place: Vec3::new(at.x, hills::height(at) + 4.0, -at.y),
        rotation: Quat::from_rotation_y(-0.7),
        field_of_view: 0.9,
    };
    shown.go(on_hills(), camera);
    let picture = shown.picture();
    assert_eq!(shown.grounds(), 9);
    let mut pixels = picture.pixels();
    // Nothing but the sky is in this corner.
    let sky = pixels.next().unwrap().1;
    let (mut ground, mut wrong, mut all) = (0, 0, 0);
    for (at, colour) in pixels.filter(|([x, y], _)| x % 4 == 2 && y % 4 == 2) {
        let expected = meets(camera.place, through(&camera, at)).is_some();
        ground += usize::from(expected);
        wrong += usize::from(expected != (colour != sky));
        all += 1;
    }
    assert!(
        (all / 4..all * 9 / 10).contains(&ground),
        "{ground} of {all}"
    );
    // Only at the edge between the hills and the sky, and where a stone lies on it.
    assert!(wrong * 100 < all, "{wrong} of {all}");
}

/// The sun is low in the east. Where a hill is between it and a place, the ground is dark, and elsewhere it is not.
pub fn shadows(shown: &mut Shown) {
    let sky = shown.sky_at(0, civil(2281, 10, 19, 7.0));
    let sun = DVec3::from_array(refracted(sky.sun.direction)).as_vec3();
    let camera = down(Vec3::new(40.0, 130.0, -40.0));
    shown.go(on_hills(), camera);
    let picture = shown.picture();
    let (mut lit, mut dark) = (Vec::new(), Vec::new());
    let pixels = picture.pixels();
    for (at, [_, green, _, _]) in pixels.filter(|([x, y], _)| x % 4 == 2 && y % 4 == 2) {
        let Some(at) = meets(camera.place, through(&camera, at)) else {
            continue;
        };
        let high = |east: f32, north: f32| hills::height(at + Vec2::new(east, north));
        let faces = Vec3::new(
            high(-1.0, 0.0) - high(1.0, 0.0),
            2.0,
            high(0.0, 1.0) - high(0.0, -1.0),
        );
        // Ground that turns away from the sun is dark without a shadow.
        if faces.normalize().dot(sun) < 0.1 {
            continue;
        }
        let place = Vec3::new(at.x, hills::height(at), -at.y);
        // The first three metres are the place itself.
        let above = way(place + sun * 3.0, sun).map(|(_, above)| above);
        let above = above.fold(f32::MAX, f32::min);
        if above > 1.0 {
            lit.push(green);
        } else if above < -1.0 {
            dark.push(green);
        }
    }
    lit.sort_unstable();
    dark.sort_unstable();
    assert!(lit.len() > 100 && dark.len() > 100, "{lit:?} {dark:?}");
    let part = |colours: &[u8], percent: usize| f32::from(colours[colours.len() * percent / 100]);
    let [light, shadow] = [&lit, &dark].map(|colours| part(colours, 50));
    assert!(shadow < 0.7 * light, "{shadow} and {light}");
    // All but a few at the edges of the shadows are on their side of the middle.
    let middle = f32::midpoint(shadow, light);
    assert!(
        part(&lit, 5) > middle && part(&dark, 95) < middle,
        "{lit:?} {dark:?}"
    );
    shown.real_sky(false);
}

/// The colour of the plain sky, seen from high above the hills. It is one colour, so a pixel with another one has something
/// in front of the sky.
pub fn sky(shown: &mut Shown) -> [u8; 4] {
    let up = CameraState {
        place: Vec3::Y * 500.0,
        rotation: Quat::from_rotation_x(FRAC_PI_2),
        ..CameraState::default()
    };
    shown.real_sky(false);
    shown.go(on_hills(), up);
    let picture = shown.picture();
    let mut colours = picture.pixels().map(|(_, colour)| colour);
    let sky = colours.next().unwrap();
    assert!(colours.all(|colour| colour == sky));
    sky
}

pub fn no_hole(shown: &mut Shown) {
    let sky = sky(shown);
    // Over two places on which four cells meet, and over a border within a cell.
    for corner in [[1.0, 0.0], [0.0, 1.0], [1.0, 1.0], [0.5, 0.5]] {
        let at = Vec2::from(corner) * CELL;
        let above = Vec3::new(at.x, hills::height(at) + 12.0, -at.y);
        shown.go(on_hills(), down(above));
        let picture = shown.picture();
        let holes = picture.pixels().filter(|(_, colour)| *colour == sky);
        assert_eq!(holes.count(), 0, "at {at}");
    }
}

/// It looks back to the west from so many cells east of the middle one, high enough to see over the hills.
pub fn to_the_west(cells: f32) -> CameraState {
    CameraState {
        place: Vec3::new((cells + 0.5) * CELL, 60.0, -0.5 * CELL),
        rotation: Quat::from_rotation_y(FRAC_PI_2) * Quat::from_rotation_x(-0.5),
        field_of_view: 0.9,
    }
}

pub fn far_is_gone(shown: &mut Shown) {
    let mut settings = shown.app.world_mut().resource_mut::<Settings>();
    let one = SettingValue::Integer(1);
    settings.set(CELLS_AROUND.name(), one).unwrap();
    let sky = sky(shown);
    // Before the last camera is a thing whose model is missing, which is seen as a magenta cube.
    let last = to_the_west(4.0);
    let cube = last.place + last.rotation * Vec3::new(1.0, 1.0, -12.0);
    let (base, space, at) = (id(0, LOST), Hills.space(), to_plugin(cube));
    shown.send(place::Command { base, space, at }.into());
    shown.pass(Duration::from_millis(50));
    for (cells, grounds) in [(0.0, 9), (2.0, 6), (3.0, 3)] {
        shown.go(on_hills(), to_the_west(cells));
        let picture = shown.picture();
        assert_eq!(shown.grounds(), grounds);
        let ground = picture.pixels().filter(|(_, colour)| *colour != sky);
        assert!(ground.count() > 1000, "{cells}");
    }
    // The hills are still there for the simulation, and only the cube is seen.
    shown.go(on_hills(), last);
    let picture = shown.picture();
    assert_eq!(shown.grounds(), 0);
    let area = area(&picture, magenta).unwrap();
    assert!(is_block(&area, &last, cube, Vec3::ONE), "{area:?}");
    let mut seen = picture.pixels().filter(|(_, colour)| *colour != sky);
    assert!(seen.all(|(_, [r, g, b, _])| magenta([r, g, b].map(f32::from))));
}

/// A plugin with one flat cell. In its quarter in the south-west yellow comes from nothing in the west to all in the
/// east, in that in the south-east from the south to the north, and in that in the north-west it is below another texture
/// that covers half of it. The one in the north-east has only the plain colour.
pub fn chart() -> PluginFile {
    let grid = || (0_u16..).zip((0..17_u8).flat_map(|y| (0..17_u8).map(move |x| [x, y])));
    let layer = |quarter, texture, number, opacity: fn([u8; 2]) -> f32| {
        let points = grid().map(|(number, point)| (number, opacity(point)));
        let points: Vec<_> = points.collect();
        [encode_atxt(texture, quarter, number), encode_vtxt(&points)]
    };
    let layers = [
        layer(0, YELLOW, 0, |[x, _]| f32::from(x) / 16.0),
        layer(1, YELLOW, 0, |[_, y]| f32::from(y) / 16.0),
        layer(2, YELLOW, 0, |_| 1.0),
        layer(2, NOWHERE, 1, |_| 0.5),
    ];
    let land = RecordSpec::new(b"LAND", 3).sub(b"VHGT", &encode_vhgt(&Heights::flat(0.0)));
    let land = layers.iter().fold(land, |land, [header, points]| {
        land.sub(b"ATXT", header).sub(b"VTXT", points)
    });
    let cells = vec![CellSpec::new(cell(4, Some([0, 0])), vec![land])];
    let stand_in = CellSpec::new(RecordSpec::new(b"CELL", 2), Vec::new());
    let [texture, set] = land_texture(YELLOW, "made\\light.dds");
    PluginFile::new()
        .group(GroupSpec::top(b"TXST").record(set))
        .group(GroupSpec::top(b"LTEX").record(texture))
        .group(worldspace(RecordSpec::new(b"WRLD", CHART), stand_in, cells))
}

pub fn mixed(shown: &mut Shown) {
    let camera = down(Vec3::new(CELL / 2.0, 70.0, -CELL / 2.0));
    shown.go(Space::World(id(1, CHART)), camera);
    let picture = shown.picture();
    let numbers =
        |[red, green, blue, _]: [u8; 4]| Vec3::from([red, green, blue].map(f32::from)) / 255.0;
    // A point of the grid of the cell, from the west and from the south.
    let at = |x: f32, y: f32| {
        let place = Vec3::new(x, 0.0, -y) * CELL / 32.0;
        numbers(pixel(&picture, seen(&camera, place)))
    };
    let plain = [126, 118, 102, 0];
    // All of the cell faces up, so the light is the same everywhere.
    let light = at(24.0, 24.0) / numbers(plain);
    let as_light = |colour| {
        let [red, green, blue] = numbers(colour).to_array();
        LinearRgba::from(Srgba::rgb(red, green, blue))
    };
    let check = |x: f32, y: f32, opacity: f32| {
        // The textures are mixed as light, and the number of what comes out is multiplied with that of the light.
        let mixed = Srgba::from(as_light(plain).mix(&as_light([250, 220, 40, 0]), opacity));
        let expected = light * Vec3::from(mixed.to_f32_array_no_alpha());
        let is = at(x, y);
        assert!(
            is.distance(expected) < 0.02,
            "{x}, {y}: {is} and not {expected}"
        );
    };
    for part in [1.0, 4.0, 8.0, 12.0, 15.0] {
        check(part, 5.0, part / 16.0);
        check(16.0 + 5.0, part, part / 16.0);
        check(16.0 + part, 20.0, 0.0);
        check(part, 20.0, 0.5);
    }
}

pub fn room(shown: &mut Shown) {
    let camera = CameraState {
        rotation: Quat::from_rotation_y(PI + 0.6),
        field_of_view: 0.9,
        ..Room.stands()[0].camera()
    };
    shown.go(Room.space(), camera);
    // No light makes it darker, and wood is never so bright.
    let lamp = area(&shown.picture(), |[r, _, b]| r > 200.0 && b < 100.0).unwrap();
    let board = room::LAMP;
    assert!(
        is_block(&lamp, &camera, board.middle, board.sides),
        "{lamp:?}"
    );
    assert_eq!(shown.grounds(), 0);
}
