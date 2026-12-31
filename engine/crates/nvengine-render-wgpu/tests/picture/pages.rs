// SPDX-License-Identifier: GPL-3.0-only

//! The steps with many textures: a room with a sheet of tiles that have no light and show their textures as they are.
//!
//! Textures of the same size lie on one page of the graphics card. So what could go wrong is that a tile shows the texture of
//! another one, or another level of its own, or that a mod with hundreds of sizes makes a page for each and the picture slow.

use std::f32::consts::FRAC_PI_2;

use bevy::asset::{AssetId, Assets};
use bevy::color::Srgba;
use bevy::image::Image;
use bevy::math::{Quat, Vec3};
use bevy::render::render_asset::RenderAssetBytesPerFrame;
use nvdata_nif::model::{Model, ModelPart};
use nvdata_nif::surface::{Edges, Fade, Shader, ShaderKind, Surface};
use nvdata_resolve::FormId;
use nvdata_testkit::dds::{Layout, masked_file};
use nvdata_testkit::plugin_file::{GroupSpec, PluginFile, RecordSpec};
use nvengine_render::CameraState;
use nvengine_render_wgpu::Work;
use nvengine_world::axes::to_plugin;
use nvsim_testkit::{CellSpec, id, inner_cells, object};
use nvsim_world::Space;

use super::Shown;
use super::light::{in_the_dark, is, light_at};
use super::many::{card_looks, has_lists};
use super::world::thing;

/// The slot of the plugin, and what is in it.
const SLOT: u32 = 10;
const ROOM: u32 = 1;
const SHEET: u32 = 0x10;
const LEVELS: u32 = 0x11;
/// A tile that stands nowhere at first. No other texture has the size of its own.
const LATE: u32 = 0x12;

/// How many tiles are beside each other in the sheet, and how many rows it has. Each tile has a texture of another size.
const COLUMNS: u32 = 30;
const ROWS: u32 = 20;
/// The tiles with the same texture of two halves: in the first the texture goes on beyond its edges, and in the second it ends
/// there.
const HALVES: [(u32, Edges); 2] = [(0, Edges::REPEAT), (1, Edges(0))];
const LEFT: Vec3 = Vec3::X;
const RIGHT: Vec3 = Vec3::Z;

/// Where the tiles are that are seen from far away: they are small there, so the smaller levels of their textures are seen.
const FAR: Vec3 = Vec3::new(500.0, 0.0, 0.0);
const SIDE: u32 = 96;

/// How many draws the picture of the sheet may take. All tiles are of one kind, and the two with halves too.
const DRAWS: usize = 2;
/// How many parts the sheet has: the tiles, and the two with halves. Without lists each of them is a draw.
const PARTS: usize = (COLUMNS * ROWS) as usize + HALVES.len();
/// How many parts the levels have, which stand beside the picture at `FAR`.
const BESIDE: u32 = 3;

/// Where a tile is. The row after the last one has those with halves.
#[allow(clippy::cast_precision_loss, reason = "there are a few of them")]
fn middle(column: u32, row: u32) -> Vec3 {
    Vec3::new(column as f32, 0.0, row as f32)
}

/// Where one of those tiles is.
fn far_tile(channel: usize) -> Vec3 {
    let column = u32::try_from(channel * 2).expect("there are three");
    FAR + middle(column, 0)
}

/// The colour of a tile. No other one has it, and those beside it have quite another one.
fn colour(column: u32, row: u32) -> [u8; 3] {
    let far_apart = |number: u32| u8::try_from(number * 97 % 251).expect("it is less");
    [
        far_apart(column + 1),
        far_apart(row + 40),
        far_apart(column * ROWS + row),
    ]
}

fn light([red, green, blue]: [u8; 3]) -> Vec3 {
    let light = bevy::color::LinearRgba::from(Srgba::rgb_u8(red, green, blue));
    Vec3::new(light.red, light.green, light.blue)
}

fn pixel([red, green, blue]: [u8; 3]) -> u32 {
    u32::from_be_bytes([255, red, green, blue])
}

/// A tile without light. Its texture is there so often along each side.
fn tile(at: Vec3, texture: &str, edges: Edges, times: f32) -> ModelPart {
    const HALF: f32 = 0.5;
    let corners = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
    let place =
        |[u, v]: [f32; 2]| to_plugin(at + Vec3::new(2.0 * u - 1.0, 0.0, 2.0 * v - 1.0) * HALF);
    let fade = Fade {
        start: 1.0,
        stop: 0.0,
        start_alpha: 1.0,
        stop_alpha: 1.0,
    };
    ModelPart {
        positions: corners.map(place).into(),
        normals: Some(vec![[0.0, 0.0, 1.0]; 4]),
        uv: Some(corners.map(|place| place.map(|one| one * times)).into()),
        triangles: vec![[0, 3, 2], [0, 2, 1]],
        textures: vec![format!("textures\\made\\{texture}.dds")],
        surface: Some(Surface {
            shader: Some(Shader {
                kind: ShaderKind::NoLighting(edges, fade),
                ..Shader::default()
            }),
            ..Surface::default()
        }),
        unlit: true,
        ..ModelPart::default()
    }
}

/// The object of that tile.
pub fn late() -> FormId {
    id(SLOT, LATE)
}

/// The plugin with the room.
pub fn plugin() -> PluginFile {
    let models = [
        object(SHEET).sub(b"MODL", b"made\\sheet.nif\0"),
        object(LEVELS).sub(b"MODL", b"made\\levels.nif\0"),
        object(LATE).sub(b"MODL", b"made\\late.nif\0"),
    ];
    let things = vec![
        thing(0x100, SHEET, Vec3::ZERO, [0.0; 3], 1.0),
        thing(0x101, LEVELS, FAR, [0.0; 3], 1.0),
    ];
    let room = RecordSpec::new(b"CELL", ROOM).sub(b"DATA", &[1]);
    let models = models.into_iter();
    PluginFile::new()
        .group(models.fold(GroupSpec::top(b"STAT"), GroupSpec::record))
        .group(inner_cells(vec![CellSpec::new(room, things)]))
}

/// All tiles of the sheet.
fn tiles() -> impl Iterator<Item = (u32, u32)> {
    (0..ROWS).flat_map(|row| (0..COLUMNS).map(move |column| (column, row)))
}

/// The models and the textures, for the archive of the world.
pub fn files() -> Vec<(String, Vec<u8>)> {
    let texture = |name: &str, file| (format!("textures/made/{name}.dds"), file);
    let model = |name: &str, parts: Vec<ModelPart>| {
        let left_out = Vec::new();
        let file = Model { parts, left_out }.to_file();
        let bytes = file.and_then(|file| file.write()).expect("it is sound");
        (format!("meshes/made/{name}.nif"), bytes)
    };
    let name = |column: u32, row: u32| format!("odd{column}by{row}");
    let sheet = tiles().map(|(column, row)| {
        let at = middle(column, row);
        tile(at, &name(column, row), Edges::REPEAT, 1.0)
    });
    let halves = HALVES.map(|(column, edges)| tile(middle(column, ROWS), "halves", edges, 2.0));
    let far = (0..BESIDE).map(|channel| {
        let name = format!("levels{channel}");
        tile(middle(channel * 2, 0), &name, Edges::REPEAT, 1.0)
    });
    let mut files = vec![
        model("sheet", sheet.chain(halves).collect()),
        model("levels", far.collect()),
        model("late", vec![tile(Vec3::ZERO, "late", Edges::REPEAT, 1.0)]),
        texture(
            "late",
            masked_file(COLUMNS + 7, ROWS + 7, 1, &Layout::ARGB8888, |_, _, _| {
                pixel([240, 10, 240])
            }),
        ),
        texture(
            "halves",
            masked_file(8, 8, 1, &Layout::ARGB8888, |_, x, _| {
                pixel(if x < 4 { [255, 0, 0] } else { [0, 0, 255] })
            }),
        ),
    ];
    files.extend(tiles().map(|(column, row)| {
        let colour = pixel(colour(column, row));
        let file = masked_file(column + 1, row + 1, 1, &Layout::ARGB8888, |_, _, _| colour);
        texture(&name(column, row), file)
    }));
    // All of the same size, so they are on one page. Each has a colour of its own, which is darker in each smaller level.
    files.extend((0..3).map(|channel| {
        let levels = SIDE.ilog2() + 1;
        let file = masked_file(SIDE, SIDE, levels, &Layout::ARGB8888, |level, _, _| {
            let mut colour = [0; 3];
            colour[channel] = of_level(level);
            pixel(colour)
        });
        texture(&format!("levels{channel}"), file)
    }));
    files
}

fn of_level(level: u32) -> u8 {
    u8::try_from(255 - 30 * level).expect("there are seven")
}

/// Goes above a place in the room, where nothing gives light.
fn above(shown: &mut Shown, at: Vec3, high: f32, step: impl FnOnce(&mut Shown, &CameraState)) {
    let camera = CameraState {
        place: at + Vec3::Y * high,
        rotation: Quat::from_rotation_x(-FRAC_PI_2),
        field_of_view: 0.7,
    };
    let room = Space::Inside(id(SLOT, ROOM));
    in_the_dark(shown, room, camera, |shown| step(shown, &camera));
}

/// Textures that come while somebody plays come in portions, here one in each frame. The next step looks at all of them.
pub fn portions(shown: &mut Shown) {
    let limit = RenderAssetBytesPerFrame::new(1);
    shown.app.insert_resource(limit);
    let sheet = middle(COLUMNS / 2, ROWS / 2);
    above(shown, sheet, 32.0, |shown, _| {
        shown.reads();
        let mut left = Work::textures_to_come(&shown.app);
        println!("{left} textures are on their way");
        assert!(left > 50);
        while left > 0 {
            shown.app.update();
            let now = Work::textures_to_come(&shown.app);
            // A thread that is late gives nothing in this frame.
            assert!([left, left - 1].contains(&now), "{left} and then {now}");
            left = now;
        }
    });
    shown
        .app
        .insert_resource(RenderAssetBytesPerFrame::default());
}

/// Each of 600 tiles shows its own texture, though no two of them have the same size. The textures are in one list for the
/// graphics card all the same, and the picture is a draw or two.
pub fn odd_sizes(shown: &mut Shown) {
    let sheet = middle(COLUMNS / 2, ROWS / 2);
    above(shown, sheet, 32.0, |shown, camera| {
        let picture = shown.picture();
        for (column, row) in tiles() {
            let seen = light_at(&picture, camera, middle(column, row));
            is(seen, light(colour(column, row)));
        }
        let (work, lists) = (Work::of(&shown.app), Work::lists(&shown.app));
        let [pages, textures] = Work::pages(&shown.app);
        println!("{work:?}, {lists} lists, {textures} textures on {pages} pages");
        // No two of the sheet can share a page, so there is one for each and a few for the rest of the engine.
        assert!(pages >= 600 && textures >= pages, "{textures} on {pages}");
        if has_lists(shown) {
            assert_eq!(lists, 1);
            assert!(work.picture <= DRAWS && work.before <= DRAWS, "{work:?}");
        } else {
            // There each material is drawn by itself: see `InPlace`.
            assert_eq!(lists, 0);
            // Where the card looks, the parts beside the picture are draws too.
            let beside = if card_looks(shown) {
                BESIDE as usize
            } else {
                0
            };
            assert_eq!(work.picture, PARTS + beside, "{work:?}");
            assert!(work.before <= DRAWS, "{work:?}");
        }
    });
}

/// The same texture goes on beyond its edges on one tile and ends there on the other, as each file says. It is there twice
/// along a side.
pub fn edges(shown: &mut Shown) {
    let halves = middle(0, ROWS);
    above(shown, halves, 5.0, |shown, camera| {
        let picture = shown.picture();
        for ((column, _), expected) in HALVES
            .into_iter()
            .zip([[LEFT, RIGHT, LEFT, RIGHT], [LEFT, RIGHT, RIGHT, RIGHT]])
        {
            for (quarter, expected) in (0_u8..).zip(expected) {
                let aside = (f32::from(quarter) + 0.5) / 4.0 - 0.5;
                let at = middle(column, ROWS) + Vec3::X * aside;
                is(light_at(&picture, camera, at), expected);
            }
        }
    });
}

/// From far away a tile shows the smaller levels of its own texture, and nothing of its neighbours on the page.
pub fn own_levels(shown: &mut Shown) {
    for channel in 0..3 {
        let at = far_tile(channel);
        let mut seen = |high| {
            let mut seen = Vec3::ZERO;
            above(shown, at, high, |shown, camera| {
                seen = light_at(&shown.picture(), camera, at);
            });
            let others = (0..3).filter(|one| *one != channel);
            assert!(others.map(|one| seen[one]).all(|one| one == 0.0), "{seen}");
            seen[channel]
        };
        let near = seen(1.0);
        // A tile is a few pixels wide there.
        let far = seen(60.0);
        let of_level = |level| light([of_level(level); 3]).x;
        assert!(near > of_level(1), "{near}");
        assert!(far > 0.0 && far < of_level(2), "{far}");
    }
}

/// A texture that is changed while it is seen is another one in the next picture, and its neighbours stay as they are.
pub fn changed(shown: &mut Shown) {
    above(shown, far_tile(1), 8.0, |shown, camera| {
        let before = shown.picture();
        let mut images = shown.app.world_mut().resource_mut::<Assets<Image>>();
        let of_ours = |(id, image): (AssetId<Image>, &Image)| {
            (image.texture_descriptor.size.width == SIDE).then_some(id)
        };
        let ours: Vec<_> = images.iter().filter_map(of_ours).collect();
        assert_eq!(ours.len(), 3);
        let mut image = images.get_mut(ours[0]).expect("it is there");
        let levels = (0..=SIDE.ilog2()).map(|level| (SIDE >> level) as usize);
        let pixels: usize = levels.map(|side| side * side).sum();
        image.data = Some(vec![255; pixels * 4]);
        drop(image);
        let after = shown.picture();
        let tiles = [0, 1, 2].map(far_tile);
        let seen = |picture, at| light_at(picture, camera, at);
        let white = tiles.iter().filter(|at| seen(&after, **at) == Vec3::ONE);
        let same = tiles
            .iter()
            .filter(|at| seen(&after, **at) == seen(&before, **at));
        assert_eq!((white.count(), same.count()), (1, 2));
    });
}
