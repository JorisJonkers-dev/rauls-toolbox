// SPDX-License-Identifier: GPL-3.0-only

//! What is new is seen in the frame in which it comes.

use std::collections::HashSet;

use bevy::app::App;
use bevy::ecs::schedule::Schedules;
use bevy::pbr::PreparedMaterial;
use bevy::render::erased_render_asset::ErasedRenderAssets;
use bevy::render::render_asset::RenderAssets;
use bevy::render::storage::GpuShaderBuffer;
use bevy::render::texture::GpuImage;
use bevy::render::{Render, RenderApp};

/// Every material is made after the textures and the buffers that come in the same frame. When nobody says so, what has the material is
/// seen a frame late as soon as the order of all steps happens to be another one. A picture shows that only by chance, so this asks for the
/// order itself.
pub fn come_after_their_textures(app: &mut App) {
    let world = app.sub_app_mut(RenderApp).world_mut();
    let textures = world.register_component::<RenderAssets<GpuImage>>();
    let buffers = world.register_component::<RenderAssets<GpuShaderBuffer>>();
    let materials = world.register_component::<ErasedRenderAssets<PreparedMaterial>>();
    // Bevy tells of steps that need the same and are in no order, but not when they need one of these three, because the app allows it.
    // So it is asked while the world does not know what is allowed.
    let mut all = world.remove_resource::<Schedules>().unwrap();
    let mut drawing = all.remove(Render).unwrap();
    // With one step more the order is worked out anew.
    drawing.add_systems(|| {});
    drawing.initialize(world).unwrap();
    let pairs = drawing.graph().conflicting_systems().0.clone();
    all.insert(drawing);
    world.insert_resource(all);

    // The steps that make materials are in no order among themselves.
    let makes = pairs.iter().filter(|(.., on)| on.contains(&materials));
    let makes: HashSet<_> = makes.flat_map(|(one, other, _)| [*one, *other]).collect();
    println!("{} kinds of materials", makes.len());
    assert!(makes.len() > 5);
    let late = pairs.iter().filter(|(one, other, on)| {
        let is_one = makes.contains(one) || makes.contains(other);
        is_one && (on.contains(&textures) || on.contains(&buffers))
    });
    let late = late.count();
    assert_eq!(late, 0, "add every material with `ReadyMaterialPlugin`");
}
