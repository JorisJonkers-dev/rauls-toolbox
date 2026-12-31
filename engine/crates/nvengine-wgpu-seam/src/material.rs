// SPDX-License-Identifier: GPL-3.0-only

//! Materials that are seen in the frame in which they come.
//!
//! Bevy hands new textures to the graphics card in the same step in which it binds them for new materials, and does not say which of
//! the two comes first. When it is the material, its textures are not there. Bevy then tries again in the next frame, and until then
//! nothing with this material is drawn. The ground of a cell that comes is a hole for one frame then.
//!
//! Which one comes first changes when anybody adds or takes away another step of the drawing. So it is said here.

use std::hash::Hash;
use std::marker::PhantomData;

use bevy::app::{App, Plugin};
use bevy::ecs::schedule::{IntoScheduleConfigs, SystemSet};
use bevy::pbr::{Material, MaterialPlugin, MeshMaterial3d};
use bevy::render::erased_render_asset::{ErasedRenderAsset, prepare_erased_assets};
use bevy::render::render_asset::prepare_assets;
use bevy::render::storage::GpuShaderBuffer;
use bevy::render::texture::GpuImage;
use bevy::render::{Render, RenderApp};

/// Adds a material like the [`MaterialPlugin`] of Bevy, and has its textures and buffers ready before it. Every material of the engine is
/// added with this.
#[derive(Debug, Clone, Copy)]
pub struct ReadyMaterialPlugin<M>(PhantomData<fn() -> M>);

impl<M> Default for ReadyMaterialPlugin<M> {
    fn default() -> Self {
        Self(PhantomData)
    }
}

impl<M: Material> Plugin for ReadyMaterialPlugin<M>
where
    M::Data: PartialEq + Eq + Hash + Clone,
{
    fn build(&self, app: &mut App) {
        app.add_plugins(MaterialPlugin::<M>::default());
        after_its_textures::<M>(app);
    }
}

/// Between the textures and buffers, and the materials. No system is in it.
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct TexturesAreReady;

/// Says it for a material that Bevy has added by itself.
pub(crate) fn after_its_textures<M: Material>(app: &mut App)
where
    MeshMaterial3d<M>: ErasedRenderAsset,
{
    if let Some(drawing) = app.get_sub_app_mut(RenderApp) {
        let between = TexturesAreReady
            .after(prepare_assets::<GpuImage>)
            .after(prepare_assets::<GpuShaderBuffer>)
            .before(prepare_erased_assets::<MeshMaterial3d<M>>);
        drawing.configure_sets(Render, between);
    }
}
