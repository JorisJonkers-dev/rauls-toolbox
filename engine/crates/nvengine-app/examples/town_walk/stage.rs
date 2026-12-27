// SPDX-License-Identifier: GPL-3.0-only

//! One piece of a town by itself, from eight sides and from near, for whoever builds its kit.
//!
//! The piece stands on a grey ground with a line for every metre, and beside it a rod of two metres, whose bands are a quarter
//! of a metre high. That is a small plugin of its own, so the piece goes the same way into the picture as in the town: a record,
//! a reference, the archive, the sky and the settings. Its front looks to the south, and before noon the sun comes from the
//! side, so what stands out of a wall is seen.

use bevy::math::{Quat, Vec2, Vec3};
use nvdata_nif::model::{Model, ModelPart};
use nvdata_testkit::TempDir;
use nvdata_testkit::dds::{Layout, masked_file};
use nvdata_testkit::plugin_file::{GroupSpec, PluginFile, RecordSpec};
use nvdata_testkit::tempdir::write_file;
use nvengine_app::{Enters, Play};
use nvengine_assets::AssetSource;
use nvengine_world::axes::{to_bevy, to_plugin};
use nvsim_testkit::{CellSpec, id, object, worldspace};
use nvsim_world::Space;

use crate::folder::goes_anywhere;
use crate::game::plan;
use crate::guide::Stop;

/// The records of the stage.
const PIECE: u32 = 1;
const GROUND: u32 = 2;
const ROD: u32 = 3;
const NOBODY: u32 = 4;
const WORLD: u32 = 0x10;
const FIRST_REFERENCE: u32 = 0x20;

/// The name of its plugin.
const PLUGIN: &str = "Stage.esm";

/// How much of the height is in the picture, in radians: about that of a lens for people, so that nothing is drawn out.
const FIELD_OF_VIEW: f32 = 0.6;
/// How far above the middle of a piece the camera stands, in radians.
const ABOVE: f32 = 0.24;

/// The sides, in the order in which one walks around the piece: first to the right of somebody who looks at its front.
const SIDES: [&str; 8] = [
    "front",
    "front-right",
    "right",
    "back-right",
    "back",
    "back-left",
    "left",
    "front-left",
];

/// A piece on its stage.
pub struct Stage {
    pub play: Play,
    /// What is seen, by the name of the side.
    pub stops: Vec<(&'static str, Stop)>,
    /// How many triangles the piece has.
    pub triangles: usize,
    /// Its lowest and its highest corner, in metres from the place at which it is put.
    pub corners: [Vec3; 2],
    _files: TempDir,
}

/// The files of the pieces that somebody means: the one with this name, else that name in each of its states, else every file
/// with the word in its path. Far models count only when they are asked for.
pub fn find(files: &AssetSource, word: &str) -> Vec<String> {
    let word = word.to_lowercase().replace('\\', "/");
    let models = files
        .paths()
        .map(|path| path.as_str().to_lowercase().replace('\\', "/"));
    let is_meant = |path: &String| {
        let model = path
            .strip_prefix("meshes/")
            .and_then(|path| path.strip_suffix(".nif"));
        model.is_some_and(|model| !model.ends_with("_far") || word.contains("_far"))
    };
    let models: Vec<_> = models.filter(is_meant).collect();
    let name = word.trim_end_matches(".nif");
    let ends = |path: &str, name: &str| {
        let before = path
            .strip_suffix(".nif")
            .and_then(|path| path.strip_suffix(name));
        before.is_some_and(|before| before.is_empty() || before.ends_with('/'))
    };
    let states = ["kept", "worn", "broken", "ruined"].map(|state| format!("{name}_{state}"));
    let all = |is_one: &dyn Fn(&String) -> bool| -> Vec<String> {
        models.iter().filter(|path| is_one(path)).cloned().collect()
    };
    let one = all(&|path| ends(path, name));
    let of_states = all(&|path| states.iter().any(|state| ends(path, state)));
    let found = if one.is_empty() { of_states } else { one };
    if found.is_empty() {
        all(&|path| path.contains(name))
    } else {
        found
    }
}

/// The triangles of a model in metres, as it lies in its file.
fn triangles(model: &Model) -> Vec<[Vec3; 3]> {
    let parts = model.parts.iter().flat_map(|part| {
        let corner = |number: u16| {
            let place = part.positions.get(usize::from(number))?;
            Some(to_bevy(part.transform.point(*place)))
        };
        let triangles = part.triangles.iter();
        triangles.filter_map(move |[a, b, c]| Some([corner(*a)?, corner(*b)?, corner(*c)?]))
    });
    parts.collect()
}

impl Stage {
    /// Puts a piece of this town on the stage. `path` is that of its model, as [`find`] gives it.
    pub fn of(town: &Play, path: &str, hour: f32) -> Result<Self, String> {
        let files = AssetSource::mount(&town.files);
        let bytes = files.open(path).map_err(|why| format!("{path}: {why:?}"))?;
        let model = Model::read(&bytes).map_err(|why| format!("{path}: {why}"))?;
        // The front looks to the south, which is a half turn.
        let turned = |corner: Vec3| Quat::from_rotation_y(std::f32::consts::PI) * corner;
        let triangles: Vec<_> = triangles(&model)
            .into_iter()
            .map(|corners| corners.map(turned))
            .collect();
        let mut corners = triangles.iter().flatten();
        let first = *corners
            .next()
            .ok_or_else(|| format!("{path} has nothing that can be seen"))?;
        let (low, high) = corners.fold((first, first), |(low, high), corner| {
            (low.min(*corner), high.max(*corner))
        });

        let folder = TempDir::new("town-stage");
        let model = path.trim_start_matches("meshes/").replace('/', "\\");
        // In a corner, so that it stands beside the piece from its front and from both of its sides. It is farther
        // from the front than the piece, so it stands farther to the side too, or the piece would hide it.
        let beside = 0.35 + 0.2 * (high.z - low.z);
        let rod = Vec3::new(low.x - beside, 0.0, low.z - 0.35);
        write_file(folder.path(), PLUGIN, &plugin(&model, rod).build());
        for (name, bytes) in [
            ("meshes/stage/ground.nif", file(ground())?),
            ("meshes/stage/rod.nif", file(rod_model())?),
            ("textures/stage/ground.dds", ground_texture()),
            ("textures/stage/rod.dds", rod_texture()),
        ] {
            write_file(folder.path(), name, &bytes);
        }

        let mut folders: Vec<_> = town
            .files
            .folders
            .iter()
            .map(|(_, path)| path.clone())
            .collect();
        folders.push(folder.path().to_owned());
        let launch = plan(
            folders,
            town.files.archives.clone(),
            vec![PLUGIN.to_owned()],
            folder.path(),
        );
        let space = Space::World(id(0, WORLD));
        let enters = Enters {
            base: id(0, NOBODY),
            space,
            at: [0.0; 3],
            around: 0,
        };
        let mut play = Play::of_plan(&launch, enters).map_err(|error| error.to_string())?;
        play.starts = goes_anywhere(play.starts);

        let stop = |[eye, looks_at]: [Vec3; 2]| Stop {
            eye,
            looks_at,
            lens: Some(FIELD_OF_VIEW),
            space,
            hour,
            weather: None,
        };
        // What is below the ground is not seen.
        let foot = low.with_y(low.y.max(0.0).min(high.y));
        let around = SIDES.iter().zip(0_u8..).map(|(name, number)| {
            let angle = f32::from(number) * std::f32::consts::FRAC_PI_4;
            (*name, stop(from(angle, foot, high)))
        });
        let mut stops: Vec<_> = around.collect();
        stops.push(("near", stop(near(&triangles, foot, high))));
        Ok(Self {
            play,
            stops,
            triangles: triangles.len(),
            corners: [low, high],
            _files: folder,
        })
    }
}

/// Where the camera is that sees all between two corners, so far to the right of the front, and where it looks.
fn from(angle: f32, low: Vec3, high: Vec3) -> [Vec3; 2] {
    let middle = (low + high) / 2.0;
    let half = (high - low) / 2.0;
    let wide = Vec2::new(half.x, half.z).length();
    // A picture has 16 parts of width for 9 of height.
    let up = (FIELD_OF_VIEW / 2.0).tan();
    let across = up * 16.0 / 9.0;
    let tall = half.y * ABOVE.cos() + wide * ABOVE.sin();
    let away = (tall / up).max(wide / across) * 1.08 + wide * 0.7;
    let flat = Vec3::new(angle.sin(), 0.0, angle.cos());
    let mut eye = middle + (flat * ABOVE.cos() + Vec3::Y * ABOVE.sin()) * away.max(0.4);
    eye.y = eye.y.max(0.15);
    [eye, middle]
}

/// The camera close to the front, where one sees of what a thing is made: at the height of a chest, or in the middle of what is
/// lower, a little from the side.
fn near(triangles: &[[Vec3; 3]], low: Vec3, high: Vec3) -> [Vec3; 2] {
    let middle = (low + high) / 2.0;
    let height = middle.y.min(low.y + 1.3);
    let ways = [0.0, 0.31, -0.27, 0.63, -0.58].map(|part| part * (high.x - low.x) / 2.0);
    let hits = ways.iter().filter_map(|beside| {
        let start = Vec3::new(middle.x + beside, height, high.z + 1.0);
        let first = triangles
            .iter()
            .filter_map(|corners| hit(corners, start))
            .fold(f32::INFINITY, f32::min);
        first.is_finite().then(|| start + Vec3::NEG_Z * first)
    });
    // The part that stands out farthest is behind nothing. Of several it is the one in the middle.
    let farthest = |one: Vec3, other: Vec3| if other.z > one.z + 0.01 { other } else { one };
    let target = hits.reduce(farthest);
    let target = target.unwrap_or(Vec3::new(middle.x, height, high.z));
    let far = ((high - low).length() * 0.6).clamp(0.25, 1.5);
    let away = Vec3::new(0.62, 0.22, 1.0).normalize() * far;
    [target + away, target]
}

/// How far to the north of this place a triangle is hit.
fn hit(corners: &[Vec3; 3], start: Vec3) -> Option<f32> {
    let depths = corners.map(|corner| corner.z);
    let flat = |corner: Vec3| Vec2::new(corner.x - start.x, corner.y - start.y);
    let corners = corners.map(flat);
    let whole = (corners[1] - corners[0]).perp_dot(corners[2] - corners[0]);
    if whole.abs() < 1e-9 {
        return None;
    }
    // Each corner has the part of the triangle that lies across from it.
    let shares =
        [[1, 2], [2, 0], [0, 1]].map(|[from, to]| corners[from].perp_dot(corners[to]) / whole);
    if shares.iter().any(|share| *share < 0.0) {
        return None;
    }
    let depth: f32 = shares
        .iter()
        .zip(depths)
        .map(|(share, depth)| share * depth)
        .sum();
    Some(start.z - depth).filter(|far| *far > 0.0)
}

/// The record of an object with this model, whose path counts from the folder of the models.
pub fn with_model(number: u32, model: &str) -> RecordSpec {
    let path = format!("{model}\0");
    object(number).sub(b"MODL", path.as_bytes())
}

/// The record that puts an object there, turned clockwise by so many radians.
pub fn put(number: u32, base: u32, place: Vec3, turn: f32) -> RecordSpec {
    let data = [to_plugin(place), [0.0, 0.0, turn]].concat();
    let data: Vec<u8> = data.into_iter().flat_map(f32::to_le_bytes).collect();
    RecordSpec::new(b"REFR", number)
        .sub(b"NAME", &base.to_le_bytes())
        .sub(b"DATA", &data)
}

/// The plugin with the piece, the ground and the rod.
fn plugin(piece: &str, rod: Vec3) -> PluginFile {
    let objects = [
        with_model(PIECE, piece),
        with_model(GROUND, "stage\\ground.nif"),
        with_model(ROD, "stage\\rod.nif"),
        object(NOBODY),
    ];
    let stands = [
        (PIECE, Vec3::ZERO, std::f32::consts::PI),
        (GROUND, Vec3::ZERO, 0.0),
        (ROD, rod, 0.0),
    ];
    let placed = (FIRST_REFERENCE..).zip(stands);
    let placed = placed.map(|(number, (base, place, turn))| put(number, base, place, turn));
    let mut stand_in = CellSpec::new(RecordSpec::new(b"CELL", WORLD + 1), Vec::new());
    stand_in.persistent = placed.collect();
    let world = RecordSpec::new(b"WRLD", WORLD);
    let objects = objects
        .into_iter()
        .fold(GroupSpec::top(b"STAT"), GroupSpec::record);
    PluginFile::new()
        .group(objects)
        .group(worldspace(world, stand_in, Vec::new()))
}

/// The file of a model with one part.
pub fn file(part: ModelPart) -> Result<Vec<u8>, String> {
    let model = Model {
        parts: vec![part],
        left_out: Vec::new(),
    };
    let file = model.to_file().and_then(|file| file.write());
    file.map_err(|error| error.to_string())
}

/// Adds a side with four corners, which go round counter-clockwise, and with its part of the texture.
pub fn side(part: &mut ModelPart, corners: [Vec3; 4], uv: [[f32; 2]; 4]) {
    let first = u16::try_from(part.positions.len()).expect("the stage is small");
    let front = (corners[1] - corners[0])
        .cross(corners[2] - corners[0])
        .normalize();
    part.positions.extend(corners.map(to_plugin));
    let normal = to_plugin(front).map(|number| number / 70.0);
    part.normals.get_or_insert_default().extend([normal; 4]);
    part.uv.get_or_insert_default().extend(uv);
    part.triangles
        .extend([[first, first + 1, first + 2], [first, first + 2, first + 3]]);
}

/// A plane of 800 metres with its texture once in each metre, so that its end is the horizon.
fn ground() -> ModelPart {
    let mut part = ModelPart {
        textures: vec!["textures\\stage\\ground.dds".to_owned()],
        ..ModelPart::default()
    };
    let half = 400.0;
    let corners = [[-1.0, 1.0], [1.0, 1.0], [1.0, -1.0], [-1.0, -1.0]];
    let corners = corners.map(|[x, z]| [x * half, z * half]);
    side(
        &mut part,
        corners.map(|[x, z]| Vec3::new(x, 0.0, z)),
        corners,
    );
    part
}

/// A rod of two metres, four centimetres wide.
fn rod_model() -> ModelPart {
    let mut part = ModelPart {
        textures: vec!["textures\\stage\\rod.dds".to_owned()],
        ..ModelPart::default()
    };
    let half = 0.02;
    for (front, right) in [
        (Vec3::Z, Vec3::X),
        (Vec3::X, Vec3::NEG_Z),
        (Vec3::NEG_Z, Vec3::NEG_X),
        (Vec3::NEG_X, Vec3::Z),
    ] {
        let corner = |x: f32, y: f32| (front + right * x) * half + Vec3::Y * y;
        side(
            &mut part,
            [
                corner(-1.0, 0.0),
                corner(1.0, 0.0),
                corner(1.0, 2.0),
                corner(-1.0, 2.0),
            ],
            // Not to the last row, or the first one is mixed into it.
            [[0.0, 0.99], [1.0, 0.99], [1.0, 0.01], [0.0, 0.01]],
        );
    }
    part
}

const PIXELS: u32 = 256;

/// Grey, with a darker line along two sides. A pixel of a smaller picture has the mean of its part of the line, so far away the
/// ground is even.
fn ground_texture() -> Vec<u8> {
    const LINE: u32 = 4;
    masked_file(PIXELS, PIXELS, 9, &Layout::XRGB8888, |level, x, y| {
        let covered = |at: u32| (LINE.saturating_sub(at << level)).min(1 << level);
        let dark = (34 * covered(x).max(covered(y))) >> level;
        let grey = 124 - dark;
        grey << 16 | grey << 8 | (grey - 2)
    })
}

/// Eight bands, red and white in turn.
fn rod_texture() -> Vec<u8> {
    masked_file(8, 64, 4, &Layout::XRGB8888, |level, _, y| {
        if (y << level) / 8 % 2 == 0 {
            0x00a8_2a20
        } else {
            0x00d8_d6cc
        }
    })
}
