// SPDX-License-Identifier: GPL-3.0-only

//! How textures are read, on the graphics card.

use bevy::app::App;
use bevy::ecs::resource::Resource;
use bevy::ecs::system::ResMut;
use bevy::image::ImageSamplerDescriptor;
use bevy::render::render_resource::Sampler;
use bevy::render::renderer::RenderDevice;
use bevy::render::{RenderApp, RenderStartup};

/// One sampler for each way in which a texture is read, in the app that draws.
///
/// Bevy makes one for each texture. All materials share one list of textures and samplers, which has room for some two thousand of
/// both, and thousands of textures are read in a handful of ways. So who puts a texture on the graphics card takes its sampler
/// from here.
#[derive(Resource, Debug, Default)]
// state: presentation
pub struct Samplers(Vec<(ImageSamplerDescriptor, Sampler)>);

impl Samplers {
    /// The sampler that reads like this.
    pub fn of(&mut self, how: &ImageSamplerDescriptor, device: &RenderDevice) -> Sampler {
        if let Some((_, sampler)) = self.0.iter().find(|(known, _)| known == how) {
            return sampler.clone();
        }
        let sampler = device.create_sampler(&how.as_wgpu());
        self.0.push((how.clone(), sampler.clone()));
        sampler
    }
}

pub(crate) fn add(app: &mut App) {
    if let Some(render) = app.get_sub_app_mut(RenderApp) {
        render
            .init_resource::<Samplers>()
            .add_systems(RenderStartup, begin);
    }
}

/// Another graphics card knows none of the samplers of the last one.
fn begin(mut samplers: ResMut<'_, Samplers>) {
    samplers.0.clear();
}
