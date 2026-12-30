// SPDX-License-Identifier: GPL-3.0-only

//! The steps with many things that are mixed with what is behind them, in a room of their own.
//!
//! The first one looks at spots from above. On each of its spots two tiles without light lie over a grey one. One adds its colour
//! and the other one multiplies, and which of them is on top alternates from spot to spot. So each spot shows whether its two were
//! drawn in their order, and a call for each tile would be one for every tile.
//!
//! The second one has a stack of sheets of which every other one is seen from behind too, and sheets that show their backs.
//!
//! In the third one sheets with one mesh lie over each other. It has to look as it does when each of them has a mesh of its own, in
//! every frame.
//!
//! In the last one smoke, glass and fire hang behind and before each other. Its picture has to be the one that Bevy makes when it
//! draws them from the farthest to the nearest.

use std::f32::consts::FRAC_PI_2;
use std::iter;

use bevy::app::App;
use bevy::asset::Assets;
use bevy::color::Color;
use bevy::core_pipeline::core_3d::Transparent3d;
use bevy::ecs::entity::Entity;
use bevy::ecs::resource::Resource;
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::schedule::common_conditions::resource_exists;
use bevy::ecs::system::{Query, ResMut};
use bevy::math::{Quat, Vec3};
use bevy::mesh::{Mesh, Mesh3d};
use bevy::pbr::{MeshMaterial3d, StandardMaterial};
use bevy::prelude::{AlphaMode, Rectangle};
use bevy::render::render_phase::{PhaseItem, PhaseItemExtraIndex, ViewSortedRenderPhases};
use bevy::render::view::ExtractedView;
use bevy::render::{Render, RenderApp, RenderSystems};
use bevy::transform::components::Transform;
use nvdata_nif::model::{Alpha, Model, ModelPart};
use nvdata_nif::surface::{AlphaRule, Edges, Fade, Material, Shader, ShaderKind, Stencil, Surface};
use nvdata_testkit::plugin_file::{GroupSpec, PluginFile, RecordSpec};
use nvengine_render::CameraState;
use nvengine_render::place::LampState;
use nvengine_render_wgpu::Work;
use nvengine_world::axes::to_plugin;
use nvsim_testkit::{CellSpec, id, inner_cells, object};
use nvsim_world::Space;

use super::Shown;
use super::light::{self, in_the_dark, light_at, numbers};
use super::many::has_lists;
use super::world::thing;

/// The slot of the plugin, and what is in it.
const SLOT: u32 = 8;
const ROOM: u32 = 1;
const SPOTS: u32 = 0x10;
const SIDES: u32 = 0x11;

/// The spots, and how far one is from the next in metres. Then no thing covers a part of another spot.
const COLUMNS: u8 = 8;
const ROWS: u8 = 6;
const APART: f32 = 2.5;

/// The colour of a tile over the grey one, its alpha, and the grey one, as the numbers of a file. The camera of the scene mixes those
/// and not light.
const COLOUR: Vec3 = Vec3::new(1.0, 0.5, 0.0);
const ALPHA: f32 = 0.5;
const GREY: Vec3 = Vec3::splat(0.5);

/// The numbers of the file for what a colour and what is behind it are multiplied with.
const ADDS: [u16; 2] = [6, 0];
const MULTIPLIES: [u16; 2] = [1, 2];
const IS_MIXED: [u16; 2] = [6, 7];

/// The most calls for the 96 tiles that are mixed. Three would do: the lower ones that multiply, all that add, and the upper ones
/// that multiply.
const CALLS: usize = 8;
/// The most parts in which the card gets the draws of a frame ready: one for each list of each picture.
const PARTS: usize = 12;

/// Where the sheets with one side and with two are.
const SHEETS: Vec3 = Vec3::new(-100.0, 0.0, 0.0);
/// So many lie over each other, and the numbers that each of them adds.
const STACK: u8 = 6;
const ADDED: Vec3 = Vec3::new(0.125, 0.0, 0.125);
/// A sheet alone that shows its back, with one side and with two.
const NO_SIDE: Vec3 = Vec3::new(0.0, 0.1, 2.5);
const ITS_BACK: Vec3 = Vec3::new(0.0, 0.1, -2.5);
/// Solid glass that hangs in the light of a lamp: the first shows it its front, and the others their backs, the last with two sides.
const GLASS: [Vec3; 3] = [
    Vec3::new(3.0, 1.0, -3.0),
    Vec3::new(3.0, 1.0, 0.0),
    Vec3::new(3.0, 1.0, 3.0),
];
const LAMP: Vec3 = Vec3::new(-1.0, 6.0, 0.0);

/// Every spot, and whether its upper tile adds.
fn spots() -> impl Iterator<Item = (Vec3, bool)> {
    (0..ROWS).flat_map(|row| {
        (0..COLUMNS).map(move |column| {
            let at = |number: u8, all: u8| (f32::from(number) - f32::from(all - 1) / 2.0) * APART;
            let place = Vec3::new(at(column, COLUMNS), 0.0, at(row, ROWS));
            (place, (row + column) % 2 == 0)
        })
    })
}

/// A tile that lies flat and has no light. It covers what is under it, or is mixed with it.
fn tile(at: Vec3, stored: [f32; 3], mixed: Option<[u16; 2]>) -> ModelPart {
    let [red, green, blue] = stored;
    let corners = [[-1.0, -1.0], [-1.0, 1.0], [1.0, 1.0], [1.0, -1.0]];
    let place = |[x, z]: [f32; 2]| to_plugin(at + Vec3::new(x, 0.0, z) * 0.45);
    let same = Fade {
        start: 1.0,
        stop: 0.0,
        start_alpha: 1.0,
        stop_alpha: 1.0,
    };
    let shader = Shader {
        kind: ShaderKind::NoLighting(Edges(3), same),
        ..Shader::default()
    };
    ModelPart {
        positions: corners.map(place).into(),
        normals: Some(vec![[0.0, 0.0, 1.0]; 4]),
        triangles: vec![[0, 1, 2], [0, 2, 3]],
        surface: Some(Surface {
            shader: Some(shader),
            material: Some(Material {
                alpha: ALPHA,
                ..Material::default()
            }),
            alpha: mixed.map(|[own, behind]| AlphaRule {
                flags: 1 | own << 1 | behind << 5,
                threshold: 0,
            }),
            ..Surface::default()
        }),
        unlit: true,
        alpha: Alpha {
            blend: mixed.is_some(),
            ..Alpha::default()
        },
        colours: Some(vec![[red, green, blue, 1.0]; 4]),
        // Its one texture has no name, so only its corners have colours.
        uv: Some(vec![[0.0; 2]; 4]),
        textures: vec![String::new()],
        ..ModelPart::default()
    }
}

/// The same with one side or two, and with its front up or down.
fn sheet(part: ModelPart, double_sided: bool, is_up: bool) -> ModelPart {
    let mut surface = part.surface.clone();
    if let Some(surface) = &mut surface {
        surface.stencil = double_sided.then(Stencil::default);
    }
    let turned = |[a, b, c]: [u16; 3]| if is_up { [a, b, c] } else { [a, c, b] };
    ModelPart {
        normals: Some(vec![[0.0, 0.0, if is_up { 1.0 } else { -1.0 }]; 4]),
        triangles: part.triangles.iter().copied().map(turned).collect(),
        surface,
        double_sided,
        ..part
    }
}

/// The floor, the sheets over it, and the glass that takes the light of a lamp from it.
fn sides() -> Vec<ModelPart> {
    let corners = [[-6.0, -6.0], [-6.0, 6.0], [6.0, 6.0], [6.0, -6.0]];
    let floor = ModelPart {
        positions: corners.map(|[x, z]| to_plugin(Vec3::new(x, 0.0, z))).into(),
        normals: Some(vec![[0.0, 0.0, 1.0]; 4]),
        triangles: vec![[0, 1, 2], [0, 2, 3]],
        colours: Some(vec![[1.0; 4]; 4]),
        ..ModelPart::default()
    };
    let adds = |at| tile(at, [0.25, 0.0, 0.25], Some(ADDS));
    let stack = (1..=STACK).map(|number| {
        let at = Vec3::Y * 0.1 * f32::from(number);
        sheet(adds(at), number % 2 == 0, true)
    });
    let alone = [
        sheet(adds(NO_SIDE), false, false),
        sheet(adds(ITS_BACK), true, false),
    ];
    let glass = GLASS
        .into_iter()
        .zip([(false, true), (false, false), (true, false)]);
    let glass = glass.map(|(at, (double_sided, is_up))| {
        let mut part = tile(at, [0.0; 3], Some(IS_MIXED));
        part.unlit = false;
        // The usual surface, which has light.
        (part.surface, part.uv) = (None, None);
        part.textures.clear();
        sheet(part, double_sided, is_up)
    });
    iter::once(floor)
        .chain(stack)
        .chain(alone)
        .chain(glass)
        .collect()
}

/// The models, for the archive of the world.
pub fn files() -> [(String, Vec<u8>); 2] {
    let parts = spots().flat_map(|(at, adds)| {
        let [lower, upper] = if adds {
            [MULTIPLIES, ADDS]
        } else {
            [ADDS, MULTIPLIES]
        };
        [
            tile(at, [0.5; 3], None),
            tile(at + Vec3::Y * 0.1, [1.0, 0.5, 0.0], Some(lower)),
            tile(at + Vec3::Y * 0.2, [1.0, 0.5, 0.0], Some(upper)),
        ]
    });
    [("spots", parts.collect()), ("sides", sides())].map(|(name, parts)| {
        let file = Model {
            parts,
            left_out: Vec::new(),
        };
        let bytes = file.to_file().and_then(|file| file.write()).unwrap();
        (format!("meshes/made/{name}.nif"), bytes)
    })
}

/// The plugin with the room.
pub fn plugin() -> PluginFile {
    let spots = object(SPOTS).sub(b"MODL", b"made\\spots.nif\0");
    let sides = object(SIDES).sub(b"MODL", b"made\\sides.nif\0");
    let things = vec![
        thing(0x100, SPOTS, Vec3::ZERO, [0.0; 3], 1.0),
        thing(0x101, SIDES, SHEETS, [0.0; 3], 1.0),
    ];
    let room = RecordSpec::new(b"CELL", ROOM).sub(b"DATA", &[1]);
    PluginFile::new()
        .group(GroupSpec::top(b"STAT").record(spots).record(sides))
        .group(inner_cells(vec![CellSpec::new(room, things)]))
}

/// What covers something is drawn after it, and 96 things that alternate are a few calls.
pub fn few_calls(shown: &mut Shown) {
    let camera = CameraState {
        place: Vec3::Y * 24.0,
        rotation: Quat::from_rotation_x(-FRAC_PI_2),
        field_of_view: 0.7,
    };
    in_the_dark(shown, Space::Inside(id(SLOT, ROOM)), camera, |shown| {
        let picture = shown.picture();
        let (work, parts) = (Work::of(&shown.app), Work::parts(&shown.app));
        println!("{work:?} in {parts} parts");
        for (at, adds) in spots() {
            let expected = if adds {
                GREY * COLOUR + COLOUR * ALPHA
            } else {
                (GREY + COLOUR * ALPHA) * COLOUR
            };
            let seen = numbers(light_at(&picture, &camera, at));
            assert!(
                seen.abs_diff_eq(expected, 0.012),
                "{at}: {seen} for {expected}"
            );
        }
        assert!(work.mixed > 1 && parts <= PARTS);
        // Where the processor finds out what is seen, each thing is drawn by itself, and so it is where each material is.
        if parts > 0 && has_lists(shown) {
            assert!(work.mixed <= CALLS);
        }
    });
}

/// A sheet that has one side is not seen from behind and throws no shadow away from a lamp behind it, and it shares a call with those
/// that have two.
pub fn one_side_and_two(shown: &mut Shown) {
    let camera = CameraState {
        place: SHEETS + Vec3::Y * 24.0,
        rotation: Quat::from_rotation_x(-FRAC_PI_2),
        field_of_view: 0.7,
    };
    in_the_dark(shown, Space::Inside(id(SLOT, ROOM)), camera, |shown| {
        let picture = shown.picture();
        let (work, parts) = (Work::of(&shown.app), Work::parts(&shown.app));
        println!("{work:?} in {parts} parts");
        for (at, sheets) in [(Vec3::ZERO, STACK), (NO_SIDE, 0), (ITS_BACK, 1)] {
            let seen = numbers(light_at(&picture, &camera, SHEETS + at));
            let expected = ADDED * f32::from(sheets);
            assert!(seen.abs_diff_eq(expected, 0.012), "{at}: {seen}");
        }
        // The sheets are of one kind, and the glass is of another one.
        if parts > 0 && cfg!(not(target_vendor = "apple")) {
            assert!(work.mixed <= 2);
        }
        let mut under = |shadow| {
            let lamp = LampState {
                place: SHEETS + LAMP,
                colour: Vec3::ONE,
                radius: 20.0,
                exponent: 1.0,
                shadow,
                spot: None,
                walls: None,
            };
            light::hang(shown, [lamp]);
            let picture = shown.picture();
            GLASS.map(|glass| {
                // Where the way from the lamp through the glass meets the floor, a little beside what the glass itself hides.
                let floor = LAMP + (glass - LAMP) * (LAMP.y / (LAMP.y - glass.y));
                light_at(&picture, &camera, SHEETS + floor + Vec3::X * 0.2)
            })
        };
        let (open, shaded) = (under(false), under(true));
        assert!(
            open.iter().all(|light| light.min_element() > 0.05),
            "{open:?}"
        );
        let [front, no_side, back] = shaded;
        assert_eq!([front, back], [Vec3::ZERO; 2]);
        assert_eq!(no_side, open[1]);
    });
}

/// While this is there everything is drawn from the farthest to the nearest, as Bevy has it.
#[derive(Resource)]
// state: presentation
struct FromFarToNear;

fn sort(
    views: Query<'_, '_, &ExtractedView>,
    mut lists: ResMut<'_, ViewSortedRenderPhases<Transparent3d>>,
) {
    for view in &views {
        if let Some(list) = lists.get_mut(&view.retained_view_entity) {
            list.recalculate_sort_keys(view);
            list.sort();
        }
    }
}

/// Lets a step choose the order of Bevy.
pub fn orders(app: &mut App) {
    let sort = sort
        .run_if(resource_exists::<FromFarToNear>)
        .after(RenderSystems::PhaseSort)
        .before(RenderSystems::Prepare);
    app.sub_app_mut(RenderApp).add_systems(Render, sort);
}

/// So many things hang in the air, and where the camera looks at them from.
const HANGING: u32 = 150;
const HERE: Vec3 = Vec3::new(100.0, 0.0, 0.0);

/// Smoke, glass and fire by turns, everywhere before the camera. They are of three kinds: fire adds its light, and glass is seen from
/// both sides.
fn hang(shown: &mut Shown) -> Vec<Entity> {
    let mut number = 7_u32;
    let mut next = |most: f32| {
        number = number.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let part = f32::from(u16::try_from(number >> 16).unwrap()) / f32::from(u16::MAX);
        (part - 0.5) * most
    };
    let world = shown.app.world_mut();
    let mut meshes = world.resource_mut::<Assets<Mesh>>();
    let shapes = [[1.6, 1.6], [2.0, 3.0], [0.8, 1.2]]
        .map(|[width, height]| meshes.add(Rectangle::new(width, height)));
    let mut materials = world.resource_mut::<Assets<StandardMaterial>>();
    let kinds = [
        ([0.6, 0.6, 0.6, 0.4], AlphaMode::Blend, false),
        ([0.2, 0.7, 0.5, 0.5], AlphaMode::Blend, true),
        ([0.9, 0.4, 0.1, 0.3], AlphaMode::Add, false),
    ]
    .map(|([red, green, blue, alpha], alpha_mode, both_sides)| {
        materials.add(StandardMaterial {
            base_color: Color::linear_rgba(red, green, blue, alpha),
            unlit: true,
            alpha_mode,
            double_sided: both_sides,
            cull_mode: (!both_sides).then_some(bevy::render::render_resource::Face::Back),
            ..StandardMaterial::default()
        })
    });
    let things = (0..HANGING).map(|number| {
        let kind = number as usize % kinds.len();
        let from_here = Vec3::new(next(16.0), next(10.0), -14.0 + next(18.0));
        let hangs = Transform::from_translation(HERE + from_here);
        let turned = hangs.with_rotation(Quat::from_rotation_y(next(1.0)));
        (
            Mesh3d(shapes[kind].clone()),
            MeshMaterial3d(kinds[kind].clone()),
            turned,
        )
    });
    let things: Vec<_> = things.collect();
    world.spawn_batch(things).collect()
}

/// So many sheets of one kind lie over each other like the tiles of a roof, and in so many frames they are looked at.
const TILES: [u16; 2] = [30, 20];
const FRAMES: usize = 40;

/// Sheets of one size in four colours, each a little nearer than the one before it and partly over it. They have one mesh, or each
/// has a mesh of its own.
fn lay(shown: &mut Shown, is_one_mesh: bool) -> Vec<Entity> {
    let world = shown.app.world_mut();
    let mut meshes = world.resource_mut::<Assets<Mesh>>();
    let [columns, rows] = TILES;
    let count = if is_one_mesh { 1 } else { columns * rows };
    let shape = |_| meshes.add(Rectangle::new(2.4, 2.4));
    let shapes: Vec<_> = (0..count).map(shape).collect();
    let mut materials = world.resource_mut::<Assets<StandardMaterial>>();
    let colours = [
        [0.8, 0.1, 0.1],
        [0.9, 0.6, 0.1],
        [0.1, 0.4, 0.3],
        [0.9, 0.9, 0.7],
    ];
    let colours = colours.map(|[red, green, blue]| {
        materials.add(StandardMaterial {
            base_color: Color::linear_rgba(red, green, blue, 0.8),
            unlit: true,
            alpha_mode: AlphaMode::Blend,
            ..StandardMaterial::default()
        })
    });
    let sheets = (0..columns * rows).map(|number| {
        let [column, row] = [number % columns, number / columns];
        let [left, top] = [f32::from(column) * 0.8 - 11.6, 8.6 - f32::from(row) * 0.9];
        let away = Vec3::new(left, top, f32::from(number) * 0.005 - 20.0);
        (
            Mesh3d(shapes[usize::from(number) % shapes.len()].clone()),
            MeshMaterial3d(colours[usize::from(column + row) % colours.len()].clone()),
            Transform::from_translation(HERE + away),
        )
    });
    let sheets: Vec<_> = sheets.collect();
    world.spawn_batch(sheets).collect()
}

/// How many things each call for what is mixed has, and how many draws the card writes for it.
fn things_and_draws(shown: &Shown) -> Vec<[usize; 2]> {
    let drawing = shown.app.sub_app(RenderApp).world();
    let lists = drawing.resource::<ViewSortedRenderPhases<Transparent3d>>();
    let items = lists.values().flat_map(|list| list.items.values());
    let of_call = |item: &Transparent3d| match item.extra_index() {
        PhaseItemExtraIndex::IndirectParametersIndex { range, .. } => {
            Some([item.batch_range().len(), range.len()])
        }
        _ => None,
    };
    items.filter_map(of_call).collect()
}

/// Of things with one mesh that cover each other, the nearer one is over the farther one in every frame.
pub fn one_mesh(shown: &mut Shown) {
    let camera = CameraState {
        place: HERE,
        rotation: Quat::IDENTITY,
        field_of_view: 0.9,
    };
    in_the_dark(shown, Space::Inside(id(SLOT, ROOM)), camera, |shown| {
        let empty = shown.picture();
        let mut seen = |is_one_mesh| {
            let sheets = lay(shown, is_one_mesh);
            let pictures: Vec<_> = (0..FRAMES).map(|_| shown.picture()).collect();
            let calls = things_and_draws(shown);
            for sheet in sheets {
                shown.app.world_mut().despawn(sheet);
            }
            (pictures, calls)
        };
        let (apart, _) = seen(false);
        let (alike, calls) = seen(true);
        println!("{calls:?}");
        assert_ne!(apart[0], empty, "they are seen");
        let others = |pictures: &[_]| pictures.iter().filter(|&one| *one != apart[0]).count();
        assert_eq!(
            [others(&apart), others(&alike)],
            [0; 2],
            "pictures in another order"
        );
        // The card writes the copies of one draw in any order, also when they came out well here.
        assert!(calls.iter().all(|[things, draws]| things == draws));
    });
}

/// Smoke behind glass and before it looks as it does in the order of Bevy, and takes fewer calls.
pub fn smoke_and_glass(shown: &mut Shown) {
    let camera = CameraState {
        place: HERE,
        rotation: Quat::IDENTITY,
        field_of_view: 0.9,
    };
    in_the_dark(shown, Space::Inside(id(SLOT, ROOM)), camera, |shown| {
        let empty = shown.picture();
        let things = hang(shown);
        let grouped = shown.picture();
        let calls = Work::of(&shown.app).mixed;
        let is_grouped = Work::parts(&shown.app) > 0;
        let drawing = shown.app.sub_app_mut(RenderApp).world_mut();
        drawing.insert_resource(FromFarToNear);
        let apart = shown.picture();
        let calls_apart = Work::of(&shown.app).mixed;
        let drawing = shown.app.sub_app_mut(RenderApp).world_mut();
        drawing.remove_resource::<FromFarToNear>();
        println!("{calls} calls in place of {calls_apart}");
        assert_ne!(grouped, empty, "they are seen");
        assert!(grouped == apart, "the order of two that cover each other");
        if is_grouped {
            assert!(calls < calls_apart, "{calls} of {calls_apart}");
        }
        for thing in things {
            shown.app.world_mut().despawn(thing);
        }
    });
}
