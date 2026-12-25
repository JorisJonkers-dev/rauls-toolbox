// SPDX-License-Identifier: GPL-3.0-only

//! A made-up world: one archive with models and textures, and one plugin with hills, a room and a few
//! things. Code makes every byte of it, with the generators that the tests use.

#[path = "hills.rs"]
pub mod hills;
#[path = "room.rs"]
pub mod room;

use std::path::Path;
use std::sync::Arc;

use bevy::app::App;
use bevy::math::{Quat, Vec3};
use nvdata_nif::model::{Alpha, AlphaTest, Model, ModelPart, Transform};
use nvdata_resolve::FormId;
use nvdata_testkit::TempDir;
use nvdata_testkit::dds::{Layout, masked_file};
use nvdata_testkit::lod_bsa::BsaBuilder;
use nvdata_testkit::plugin_file::{GroupSpec, PluginFile, RecordSpec};
use nvengine_app::EnginePlugins;
use nvengine_assets::{AssetPlugins, AssetSource, GameFiles, Layers};
use nvengine_loop::RunningGame;
use nvengine_render::CameraState;
use nvengine_render_wgpu::{Target, WgpuPlugins};
use nvengine_world::CameraSpace;
use nvengine_world::axes::to_plugin;
use nvsim_core::{CommandSource, Grants};
use nvsim_game::{Setup, Simulation};
use nvsim_testkit::{CellSpec, Plugins, id, object, placed, schema, worldspace};
use nvsim_world::commands::move_;
use nvsim_world::{Space, WorldCommand};

/// A red box of a metre.
pub const BOX: Placed = Placed(0x10, Vec3::new(-1.5, 0.5, 0.0));
/// A blue post, 0.4 metres wide and 2 metres high. It has no texture.
pub const POST: Placed = Placed(0x11, Vec3::new(1.5, 1.0, 0.0));
/// A yellow board, a metre wide and half a metre high, on which no light falls.
pub const BOARD: Placed = Placed(0x12, Vec3::new(0.0, 1.75, -1.0));

/// An object whose model is not in the archive.
pub const LOST: u32 = 6;

/// A reference of the plugin and where it stands first, in metres.
#[derive(Clone, Copy)]
pub struct Placed(u32, pub Vec3);

impl Placed {
    pub fn id(self) -> FormId {
        id(0, self.0)
    }

    /// The command that moves it.
    pub fn moved_to(self, to: Vec3) -> WorldCommand {
        let to = to_plugin(to);
        let reference = self.id();
        WorldCommand::from(move_::Command { reference, to })
    }
}

/// The parts of a street, or nothing.
#[derive(Default)]
pub struct Street {
    /// The models by name, each with its parts.
    pub models: Vec<(&'static str, Vec<ModelPart>)>,
    /// The textures by name.
    pub textures: Vec<(&'static str, Vec<u8>)>,
    /// What stands where: the name of a model, and metres to the east and to the south.
    pub things: Vec<(&'static str, f32, f32)>,
}

/// The first model of a street and the first thing in it.
const STREET: [u32; 2] = [0x380, 0x400];

/// The stones on the hills, from the smallest.
const STONES: [u32; 3] = [10, 11, 12];

/// The worldspace without a land. Nothing is there but the things.
pub const FLAT: u32 = 0x200;

/// How the world is made.
pub struct Made {
    /// The worldspace in which the things stand, and the camera before them.
    pub worldspace: u32,
    /// What stands around them on the hills.
    pub street: Street,
    /// How many cells of hills there are on each side of the middle one.
    pub around: u16,
    /// How many pixels a texture has along each side: a power of two.
    pub pixels: u32,
    /// A plugin after that of the world.
    pub after: Option<PluginFile>,
}

/// An app with the whole engine that shows the world. The folder goes when it is dropped.
pub fn show(app: &mut App, target: Target, made: Made) -> TempDir {
    let camera_in = Space::World(id(0, made.worldspace));
    let folder = TempDir::new("made-up-world");
    app.add_plugins((EnginePlugins, AssetPlugins, WgpuPlugins(target)))
        .insert_resource(game(&made))
        .insert_resource(files(folder.path(), made))
        .insert_resource(CameraSpace(Some(camera_in)))
        .insert_resource(CameraState {
            place: Vec3::new(0.0, 1.6, 6.0),
            rotation: Quat::IDENTITY,
            ..CameraState::default()
        });
    folder
}

/// Where the camera is: in the room or on the hills.
#[allow(dead_code, reason = "the tests go in by themselves")]
pub fn space(in_room: bool) -> CameraSpace {
    CameraSpace(Some(if in_room {
        Space::Inside(id(0, room::ROOM))
    } else {
        Space::World(id(0, hills::WORLD))
    }))
}

/// The plugin. Every object has a model but one.
fn game(made: &Made) -> RunningGame {
    let named = |number, model: &str| {
        let path = format!("made\\{model}.nif\0");
        object(number).sub(b"MODL", path.as_bytes())
    };
    let objects = [
        named(1, "ground"),
        named(2, "box"),
        named(3, "post"),
        named(4, "board"),
        named(5, "fence"),
        named(LOST, "lost"),
        object(7),
        named(8, "room"),
        named(STONES[0], "pebble"),
        named(STONES[1], "stone"),
        named(STONES[2], "rock"),
    ];
    let of_street = (STREET[0]..).zip(&made.street.models);
    let of_street = of_street.map(|(number, (name, _))| named(number, name));
    let objects = objects.into_iter().chain(of_street);
    let objects = objects.fold(GroupSpec::top(b"STAT"), GroupSpec::record);
    let in_room = [
        (8, Vec3::ZERO),
        (2, Vec3::new(3.2, 0.5, -2.2)),
        (3, Vec3::new(-3.6, 1.0, 2.6)),
        (4, room::LAMP),
    ];
    // They are where the cell that stands for the whole worldspace has them, and not in that of their place.
    let world = |number, cells| {
        let mut stand_in = CellSpec::new(RecordSpec::new(b"CELL", number + 1), Vec::new());
        if number == made.worldspace {
            stand_in.persistent = things(&made.street);
        }
        worldspace(RecordSpec::new(b"WRLD", number), stand_in, cells)
    };
    let hills = world(hills::WORLD, hills::cells(made.around, STONES));
    let groups = hills::textures().into_iter().chain([
        objects,
        room::group(&in_room),
        hills,
        world(FLAT, Vec::new()),
    ]);
    let file = groups.fold(PluginFile::new(), PluginFile::group);
    let files = [("Made Up.esm", file)].into_iter();
    let files = files.chain(made.after.clone().map(|after| ("After.esp", after)));
    let plugins = Plugins::from_files(&files.collect::<Vec<_>>());
    let setup = Setup {
        order: plugins.order().clone(),
        records: plugins.records(),
        schema: schema(),
        plan_digest: [7; 32].into(),
        mods: Vec::new(),
        grants: Grants::new().with_everything(CommandSource::Lab),
        systems: Vec::new(),
    };
    let started = Simulation::start(setup, |plugin| plugins.open(plugin));
    let (simulation, problems) = started.expect("the plugin is sound");
    assert_eq!(problems, []);
    RunningGame::new(simulation)
}

/// The things before the camera, and the street around them.
fn things(street: &Street) -> Vec<RecordSpec> {
    let at = |number, base, place| placed(number, base, to_plugin(place));
    let mut things = vec![
        at(BOX.0, 2, BOX.1),
        at(POST.0, 3, POST.1),
        at(0x21, 5, Vec3::new(0.0, 0.5, -3.0)),
        // Right in front of the camera, and it is seen as nothing.
        at(0x22, 7, Vec3::new(0.0, 1.6, 5.0)),
    ];
    // A street is on the hills, and a board that shines by itself looks wrong in one at night.
    if street.things.is_empty() {
        things.extend([at(0x20, 1, Vec3::ZERO), at(BOARD.0, 4, BOARD.1)]);
    }
    let base = |model: &str| {
        let place = street.models.iter().position(|(name, _)| *name == model);
        STREET[0] + u32::try_from(place.expect("the model is there")).expect("there are few")
    };
    let of_street = (STREET[1]..).zip(&street.things);
    things.extend(of_street.map(|(number, (name, east, south))| {
        at(number, base(name), Vec3::new(*east, 0.0, *south))
    }));
    things
}

/// Writes the archive and opens it.
fn files(folder: &Path, made: Made) -> GameFiles {
    let ground = ModelPart {
        textures: texture("grass"),
        ..block([12.0, 0.1, 12.0], 6.0)
    };
    // Its upper side is at the height of the reference.
    let ground = moved(ground, Vec3::NEG_Y * 0.05);
    let red = ModelPart {
        textures: texture("paint"),
        ..block([1.0; 3], 1.0)
    };
    let post = block([0.4, 2.0, 0.4], 1.0);
    let blue = vec![[0.1, 0.2, 0.9, 1.0]; post.positions.len()];
    let post = ModelPart {
        colours: Some(blue),
        ..post
    };
    let board = ModelPart {
        textures: texture("light"),
        unlit: true,
        ..block([1.0, 0.5, 0.05], 1.0)
    };
    let test = AlphaTest {
        function: 4,
        threshold: 128,
    };
    // One side of a block is enough, because it is seen from behind too.
    let fence = block([8.0, 1.0, 0.0], 8.0);
    let fence = ModelPart {
        triangles: fence.triangles[8..10].to_vec(),
        textures: texture("bars"),
        double_sided: true,
        alpha: Alpha {
            blend: false,
            test: Some(test),
        },
        ..fence
    };
    let mut archive = BsaBuilder::new().compressed();
    for (name, part) in [
        ("ground", ground),
        ("pebble", hills::stone(0.5, 91)),
        ("stone", hills::stone(1.5, 93)),
        ("rock", hills::stone(3.6, 95)),
        ("box", red),
        ("post", post),
        ("board", board),
        ("fence", fence),
    ] {
        archive = archive.file(&format!("meshes/made/{name}.nif"), &nif(vec![part]));
    }
    for (name, parts) in made.street.models {
        archive = archive.file(&format!("meshes/made/{name}.nif"), &nif(parts));
    }
    archive = archive.file("meshes/made/room.nif", &nif(room::walls()));
    for (name, bytes) in [
        ("grass", squares(0x0046_7a3c, 0x003a_6632)),
        ("paint", squares(0x00c8_281e, 0x00a0_2018)),
        ("light", squares(0x00fa_dc28, 0x00fa_dc28)),
        ("bars", bars()),
    ]
    .into_iter()
    .chain(made.street.textures)
    {
        archive = archive.file(&format!("textures/made/{name}.dds"), &bytes);
    }
    let land = hills::files(made.pixels);
    for (name, bytes) in land.into_iter().chain(room::files(made.pixels)) {
        archive = archive.file(&format!("textures/{name}.dds"), &bytes);
    }
    let path = folder.join("Made Up.bsa");
    std::fs::write(&path, archive.build()).expect("the folder can be written");
    let layers = Layers {
        folders: vec![("Game".to_owned(), folder.to_owned())],
        archives: vec![path],
        ..Layers::default()
    };
    GameFiles(Arc::new(AssetSource::mount(&layers)))
}

fn nif(parts: Vec<ModelPart>) -> Vec<u8> {
    let model = Model {
        parts,
        left_out: Vec::new(),
    };
    let file = model.to_file().and_then(|file| file.write());
    file.expect("the model is sound")
}

/// The part, so many metres from the middle of its model.
pub fn moved(part: ModelPart, by: Vec3) -> ModelPart {
    let translation = to_plugin(by);
    ModelPart {
        transform: Transform {
            translation,
            ..Transform::default()
        },
        ..part
    }
}

pub fn texture(name: &str) -> Vec<String> {
    vec![format!("textures\\made\\{name}.dds")]
}

/// A block around its middle with these sides in metres. Its texture is there so many times along
/// each side.
pub fn block(sides: [f32; 3], times: f32) -> ModelPart {
    let half = Vec3::from_array(sides) / 2.0;
    let mut part = ModelPart::default();
    let (mut normals, mut uv) = (Vec::new(), Vec::new());
    for (front, right) in [
        (Vec3::X, Vec3::NEG_Z),
        (Vec3::NEG_X, Vec3::Z),
        (Vec3::Y, Vec3::X),
        (Vec3::NEG_Y, Vec3::X),
        (Vec3::Z, Vec3::X),
        (Vec3::NEG_Z, Vec3::NEG_X),
    ] {
        let up = front.cross(right);
        let first = u16::try_from(part.positions.len()).expect("a block is small");
        for (x, y) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            let corner = (front + right * x + up * y) * half;
            part.positions.push(to_plugin(corner));
            // A direction has no unit, but it has the axes of the file.
            normals.push(to_plugin(front).map(|number| number / 70.0));
            uv.push([0.5 + x / 2.0, 0.5 - y / 2.0].map(|part| part * times));
        }
        part.triangles
            .extend([[first, first + 1, first + 2], [first, first + 2, first + 3]]);
    }
    part.normals = Some(normals);
    part.uv = Some(uv);
    part
}

const SIZE: u32 = 16;

/// Two by two squares in two colours, with the smaller pictures for what is far away.
pub fn squares(one: u32, other: u32) -> Vec<u8> {
    masked_file(SIZE, SIZE, 4, &Layout::XRGB8888, |level, x, y| {
        let half = (SIZE >> level) / 2;
        if (x / half + y / half).is_multiple_of(2) {
            one
        } else {
            other
        }
    })
}

/// White bars with holes between them.
fn bars() -> Vec<u8> {
    masked_file(SIZE, SIZE, 1, &Layout::ARGB8888, |_, x, _| {
        if x % 8 < 4 { 0xffe6_e6e6 } else { 0x00e6_e6e6 }
    })
}
