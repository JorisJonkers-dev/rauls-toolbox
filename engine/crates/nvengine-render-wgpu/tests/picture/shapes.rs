// SPDX-License-Identifier: GPL-3.0-only

//! The steps with the directions and the gloss of the ground: a cell of its own, which is flat, under one lamp and no other
//! light.
//!
//! In its quarter in the south-west the ground is white, and strips of textures lie on it that face to eight sides. In that
//! in the south-east it is black, so only what shines is seen.

use std::f32::consts::{FRAC_PI_2, FRAC_PI_4};

use bevy::math::{Quat, Vec2, Vec3};
use bevy::transform::components::Transform;
use nvdata_land::write::{Heights, encode_atxt, encode_btxt, encode_vhgt, encode_vtxt};
use nvdata_testkit::dds::{Layout, bc1_block, coded_header, masked_file};
use nvdata_testkit::plugin_file::{GroupSpec, PluginFile, RecordSpec};
use nvengine_render::CameraState;
use nvengine_render::place::LampState;
use nvengine_settings::SettingValue;
use nvsim_testkit::{CellSpec, cell, id, land_texture, worldspace};
use nvsim_world::Space;

use super::Shown;
use super::light::{falls_to, hang, in_the_dark, is_lit, light_at};

/// The slot of the plugin, and its worldspace.
const SLOT: u32 = 5;
const WORLD: u32 = 1;
/// The width of a square between four points of the ground, in metres.
const STEP: f32 = 128.0 / 70.0;

/// The textures of the quarter in the south-west: one that faces straight up, and eight that lean by 30 degrees, to the east
/// and then on to the south.
const STRAIGHT: u32 = 0x10;
const LEAN: u32 = 0x20;
/// The textures of the one in the south-east. All of them face straight up.
const BLACK: u32 = 0x30;
const SHARP: u32 = 0x31;
const DULL: u32 = 0x32;
/// It has the file with a gloss, and its set says that it has none.
const MARKED: u32 = 0x33;
/// Its gloss is 0 everywhere.
const NO_ALPHA: u32 = 0x34;
/// Its file has no room for a gloss.
const BLOCKS: u32 = 0x35;

/// It gives a light of its own to every step with something that leans or shines.
pub const LAMP: LampState = LampState {
    place: Vec3::new(40.0, 40.0, 10.0),
    colour: Vec3::splat(0.8),
    radius: 1000.0,
    exponent: 1.0,
    shadow: false,
    spot: None,
};

/// To the east, up and to the south, for a texture that leans to one of eight sides.
pub fn lean(side: u32) -> Vec3 {
    #[allow(clippy::cast_precision_loss, reason = "there are eight")]
    let flat = Vec2::from_angle(side as f32 * FRAC_PI_4) * 0.5;
    Vec3::new(flat.x, 0.75_f32.sqrt(), flat.y)
}

/// The records of a texture with these files, the exponent of its shine and the marks of its set.
fn texture(
    number: u32,
    colours: &str,
    directions: Option<&str>,
    rest: (u8, u16),
) -> [RecordSpec; 2] {
    let (exponent, marks) = rest;
    let [texture, set] = land_texture(number, &format!("made\\{colours}.dds"));
    let texture = texture.sub(b"SNAM", &[exponent]);
    let set = directions.iter().fold(set, |set, file| {
        set.sub(b"TX01", format!("made\\{file}.dds\0").as_bytes())
            .sub(b"DNAM", &marks.to_le_bytes())
    });
    [texture, set]
}

/// The plugin with the cell.
pub fn plugin() -> PluginFile {
    let leaning = (0..8).map(|side| {
        let file = format!("lean{side}");
        texture(LEAN + side, "bright", Some(&file), (30, 0))
    });
    let textures = [
        texture(STRAIGHT, "bright", Some("up"), (30, 0)),
        texture(BLACK, "black", None, (30, 0)),
        texture(SHARP, "black", Some("shiny"), (200, 0)),
        texture(DULL, "black", Some("shiny"), (20, 0)),
        texture(MARKED, "black", Some("shiny"), (200, 1)),
        texture(NO_ALPHA, "black", Some("up"), (200, 0)),
        texture(BLOCKS, "black", Some("blocks"), (200, 0)),
    ];
    let textures: Vec<_> = leaning.chain(textures).collect();

    // Each layer covers two columns of points, and the square between them is wholly its own. The rows in the north are free.
    let strip = |quarter: u8, (column, texture): (u16, u32)| {
        let rows = (0..13_u16).flat_map(|row| [0, 1].map(|east| row * 17 + 2 * column + east));
        let points: Vec<_> = rows.map(|point| (point, 1.0)).collect();
        [
            encode_atxt(texture, quarter, i16::try_from(column).unwrap()),
            encode_vtxt(&points),
        ]
    };
    let west = (0..).zip((0..8).map(|side| LEAN + side));
    let east = (0..).zip([SHARP, DULL, MARKED, NO_ALPHA, BLOCKS]);
    let strips = west
        .map(|one| strip(0, one))
        .chain(east.map(|one| strip(1, one)));
    let land = RecordSpec::new(b"LAND", 4)
        .sub(b"VHGT", &encode_vhgt(&Heights::flat(0.0)))
        .sub(b"BTXT", &encode_btxt(STRAIGHT, 0, -1))
        .sub(b"BTXT", &encode_btxt(BLACK, 1, -1));
    let land = strips.fold(land, |land, [header, points]| {
        land.sub(b"ATXT", &header).sub(b"VTXT", &points)
    });

    let group = |kind, at: usize| {
        let records = textures.iter().map(|both| both[at].clone());
        records.fold(GroupSpec::top(kind), GroupSpec::record)
    };
    let stand_in = CellSpec::new(RecordSpec::new(b"CELL", 2), Vec::new());
    let cells = vec![CellSpec::new(cell(3, Some([0, 0])), vec![land])];
    PluginFile::new()
        .group(group(b"TXST", 1))
        .group(group(b"LTEX", 0))
        .group(worldspace(RecordSpec::new(b"WRLD", WORLD), stand_in, cells))
}

/// The textures, for the archive of the world.
pub fn files() -> Vec<(String, Vec<u8>)> {
    let one = |name: String, pixel: u32| {
        let file = masked_file(4, 4, 1, &Layout::ARGB8888, |_, _, _| pixel);
        (format!("textures/made/{name}.dds"), file)
    };
    let leaning = (0..8).map(|side| {
        let [east, up, south] = lean(side).to_array();
        // Red, green and blue go from -1 at 0 to 1 at 255.
        #[allow(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "it is a byte"
        )]
        let byte = |along: f32| ((along + 1.0) * 127.5).round() as u32;
        let pixel = byte(east) << 16 | byte(south) << 8 | byte(up);
        one(format!("lean{side}"), pixel)
    });
    let rest = [
        ("bright", 0xffff_ffff),
        ("black", 0xff00_0000),
        ("up", 0x0080_80ff),
        ("shiny", 0xff80_80ff),
    ];
    let rest = rest.map(|(name, pixel)| one(name.to_owned(), pixel));
    // The same as `up`, in the kind of blocks without an alpha. A card reads 1 there.
    let blocks = bc1_block(16 << 11 | 32 << 5 | 31);
    let blocks = [coded_header(4, 4, 1, *b"DXT1"), blocks].concat();
    let blocks = ("textures/made/blocks.dds".to_owned(), blocks);
    leaning.chain(rest).chain([blocks]).collect()
}

/// The middle of a strip, or a place in the north of it that no strip covers.
pub fn on_strip(quarter: u8, column: u8, is_covered: bool) -> Vec3 {
    let east = f32::from(quarter * 16 + 2 * column) + 0.5;
    let north = if is_covered { 6.0 } else { 14.5 };
    Vec3::new(east, 0.0, -north) * STEP
}

pub fn space() -> Space {
    Space::World(id(SLOT, WORLD))
}

/// Each texture is lit by the way it leans, and red is to the east and green to the south.
pub fn leaning(shown: &mut Shown) {
    let camera = CameraState {
        place: Vec3::new(8.0, 0.0, -8.0) * STEP + Vec3::Y * 40.0,
        rotation: Quat::from_rotation_x(-FRAC_PI_2),
        field_of_view: 0.9,
    };
    in_the_dark(shown, space(), camera, |shown| {
        hang(shown, [LAMP]);
        let picture = shown.picture();
        let check = |at: Vec3, way: Vec3| {
            let to_lamp = (LAMP.place - at).normalize();
            let expected = way.dot(to_lamp).max(0.0) * falls_to(&LAMP, at);
            is_lit(light_at(&picture, &camera, at), expected);
        };
        for column in 0..8 {
            check(on_strip(0, column, true), lean(column.into()));
            check(on_strip(0, column, false), Vec3::Y);
        }
    });
}

/// What the ground gives back of a lamp when it is black there.
fn shine(shown: &mut Shown, column: u8, aside: f32, colour: f32) -> f32 {
    let colour = Vec3::splat(colour);
    let lamp = LampState { colour, ..LAMP };
    gives_back(shown, space(), on_strip(1, column, true), aside, lamp).x
}

/// What something that lies flat at a place gives back of a lamp, seen from where it mirrors the lamp, and from so many
/// radians beside that.
pub fn gives_back(shown: &mut Shown, space: Space, at: Vec3, aside: f32, lamp: LampState) -> Vec3 {
    let to_lamp = (lamp.place - at).normalize();
    let mirrored = Vec3::new(-to_lamp.x, to_lamp.y, -to_lamp.z);
    let to_camera = Quat::from_rotation_y(aside) * mirrored;
    let ahead = Transform::default().looking_to(-to_camera, Vec3::Y);
    let camera = CameraState {
        place: at + to_camera * 20.0,
        rotation: ahead.rotation,
        field_of_view: 0.5,
    };
    shown.go(space, camera);
    hang(shown, [lamp]);
    light_at(&shown.picture(), &camera, at)
}

/// The ground of the game is dull, and so is this one until the setting is on. Then a higher exponent makes a spot that is
/// brighter in its middle and smaller, and without a gloss there is none.
pub fn shining(shown: &mut Shown) {
    let specular = |shown: &mut Shown, on| {
        shown.set("graphics.terrain-specular", SettingValue::Bool(on));
    };
    in_the_dark(shown, space(), CameraState::default(), |shown| {
        let all = [0, 1, 2, 3, 4];
        assert_eq!(all.map(|column| shine(shown, column, 0.0, 0.3)), [0.0; 5]);
        specular(shown, true);
        let [sharp, dull, none @ ..] = all.map(|column| shine(shown, column, 0.0, 0.3));
        assert!(sharp > 3.0 * dull && dull > 0.005, "{sharp} {dull}");
        assert_eq!(none, [0.0; 3]);
        let [sharp, dull] = [0, 1].map(|column| shine(shown, column, 1.2, 3.0));
        assert!(dull > 1.5 * sharp && sharp > 0.0, "{sharp} {dull}");
        specular(shown, false);
    });
}
