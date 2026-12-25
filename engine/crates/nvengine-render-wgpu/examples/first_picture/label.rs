// SPDX-License-Identifier: GPL-3.0-only

//! Words in the upper left corner of the picture, on a sheet right in front of the camera.

use bevy::app::{App, Update};
use bevy::asset::{Assets, Handle, RenderAssetUsages};
use bevy::camera::Camera;
use bevy::camera::visibility::{NoFrustumCulling, Visibility};
use bevy::ecs::change_detection::DetectChanges;
use bevy::ecs::component::Component;
use bevy::ecs::entity::Entity;
use bevy::ecs::query::With;
use bevy::ecs::resource::Resource;
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::system::{Commands, Local, Query, Res, ResMut, Single};
use bevy::image::{Image, ImageSampler};
use bevy::material::AlphaMode;
use bevy::math::{UVec2, Vec3};
use bevy::mesh::{Indices, Mesh, Mesh3d, PrimitiveTopology};
use bevy::pbr::{MeshMaterial3d, StandardMaterial};
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use bevy::transform::components::Transform;
use nvengine_loop::Stage;
use nvengine_render::CameraState;

use crate::words::Words;

/// What stands in the corner.
#[derive(Resource, Default)]
// state: presentation
pub struct Label(pub String);

/// The sheet with the words, and how many pixels it has.
#[derive(Component)]
// state: presentation
struct Sheet(UVec2);

/// How far the sheet is from the eye, in metres. What is nearer than 0.1 is not drawn.
const AWAY: f32 = 0.12;

pub fn add(app: &mut App) {
    app.init_resource::<Label>()
        .add_systems(Update, (write, place).chain().after(Stage::Present));
}

/// A point of a letter is this many pixels wide.
fn size(picture: UVec2) -> u32 {
    (picture.y / 300).max(1)
}

/// Makes a new sheet when the words or the height of the picture are other ones.
#[expect(
    clippy::needless_pass_by_value,
    clippy::too_many_arguments,
    reason = "Bevy hands a system its parameters by value"
)]
fn write(
    mut commands: Commands<'_, '_>,
    label: Res<'_, Label>,
    eye: Single<'_, '_, &Camera>,
    old: Query<'_, '_, Entity, With<Sheet>>,
    mut images: ResMut<'_, Assets<Image>>,
    mut meshes: ResMut<'_, Assets<Mesh>>,
    mut materials: ResMut<'_, Assets<StandardMaterial>>,
    mut drawn: Local<'_, UVec2>,
) {
    let Some(picture) = eye.physical_viewport_size() else {
        return;
    };
    if std::mem::replace(&mut *drawn, picture) == picture && !label.is_changed() {
        return;
    }
    for sheet in &old {
        commands.entity(sheet).despawn();
    }
    if label.0.is_empty() {
        return;
    }
    let words = Words::new(&label.0, size(picture) as usize);
    let [width, height] = [words.width, words.height]
        .map(|side| u32::try_from(side).expect("a label has few letters"));
    let words = image(width, height, &words);
    let material = materials.add(StandardMaterial {
        base_color_texture: Some(images.add(words)),
        unlit: true,
        alpha_mode: AlphaMode::Blend,
        ..StandardMaterial::default()
    });
    commands.spawn((
        Sheet(UVec2::new(width, height)),
        Mesh3d(square(&mut meshes)),
        MeshMaterial3d(material),
        Visibility::default(),
        NoFrustumCulling,
    ));
}

fn image(width: u32, height: u32, words: &Words) -> Image {
    let size = Extent3d {
        width,
        height,
        depth_or_array_layers: 1,
    };
    let mut image = Image::new(
        size,
        TextureDimension::D2,
        words.pixels.as_flattened().to_vec(),
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.sampler = ImageSampler::nearest();
    image
}

/// A square that hangs from its upper left corner, with sides of 1.
fn square(meshes: &mut Assets<Mesh>) -> Handle<Mesh> {
    let corners = [[0.0, 0.0], [0.0, 1.0], [1.0, 1.0], [1.0, 0.0]];
    let mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    );
    meshes.add(
        mesh.with_inserted_attribute(
            Mesh::ATTRIBUTE_POSITION,
            corners.map(|[x, y]| [x, -y, 0.0]).to_vec(),
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0, 0.0, 1.0]; 4])
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, corners.to_vec())
        .with_inserted_indices(Indices::U16(vec![0, 1, 2, 0, 2, 3])),
    )
}

/// Keeps the sheet in the corner, with a pixel of it on each pixel of the picture.
#[expect(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]
fn place(
    camera: Res<'_, CameraState>,
    eye: Single<'_, '_, &Camera>,
    mut sheets: Query<'_, '_, (&Sheet, &mut Transform)>,
) {
    let Some(picture) = eye.physical_viewport_size() else {
        return;
    };
    let pixel = (camera.field_of_view / 2.0).tan() * 2.0 * AWAY / picture.as_vec2().y;
    let edge = UVec2::splat(6 * size(picture)).as_vec2();
    let corner = (edge - (picture / 2).as_vec2()) * pixel;
    for (Sheet(sides), mut place) in &mut sheets {
        let ahead = Vec3::new(corner.x, -corner.y, -AWAY);
        *place = Transform {
            translation: camera.place + camera.rotation * ahead,
            rotation: camera.rotation,
            scale: (sides.as_vec2() * pixel).extend(1.0),
        };
    }
}
