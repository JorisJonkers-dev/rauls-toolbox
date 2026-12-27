// SPDX-License-Identifier: GPL-3.0-only

//! Textures that are seen at a slant.
//!
//! What a pixel of a road shows of its texture is long and thin. Without this the graphics card takes a smaller picture of the
//! texture, which is as coarse as the long side asks for, and the road is a smear. With it the card reads a finer one several
//! times along the long side. The card does all of that. Here each texture is told how often it may be read.

#![allow(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]

use std::collections::HashMap;

use bevy::app::{App, PostUpdate, Update};
use bevy::asset::{AssetEvent, AssetEventSystems, AssetId, Assets};
use bevy::ecs::message::MessageReader;
use bevy::ecs::resource::Resource;
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::schedule::common_conditions::resource_exists;
use bevy::ecs::system::{Local, Res, ResMut};
use bevy::image::{Image, ImageFilterMode, ImageSampler};
use bevy::pbr::StandardMaterial;
use bevy::render::render_asset::RenderAssets;
use bevy::render::renderer::RenderDevice;
use bevy::render::texture::GpuImage;
use bevy::render::{Extract, ExtractSchedule, RenderApp};
use nvengine_looks::{Line, add_line};
use nvengine_settings::{SettingDef, SettingKey, Settings, declare};
use nvengine_wgpu_seam::{CameraNeeds, PartSystems, Samplers};

use crate::Effect;

/// How often the graphics card may read a texture for one pixel.
const FILTERING: SettingKey<String> = SettingKey::new("graphics.anisotropic-filtering");

/// The values, each with the number for the card.
const TIMES: [(&str, u16); 5] = [("off", 1), ("2x", 2), ("4x", 4), ("8x", 8), ("16x", 16)];

fn times(settings: &Settings) -> u16 {
    let chosen = settings.get(FILTERING);
    let found = TIMES.iter().find(|(name, _)| *name == chosen);
    found.map_or(1, |(_, times)| *times)
}

/// How often one texture may be read for a pixel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Reads {
    /// As it came. It never has less, so the ground keeps its 8.
    own: u16,
    now: u16,
}

/// The textures that the setting changes.
#[derive(Resource, Debug, Default)]
// state: presentation
struct Filtered {
    textures: HashMap<AssetId<Image>, Reads>,
    /// The number of the setting that they have now, or 0 before the first frame.
    times: u16,
    /// How often that became another one. Then the graphics card has textures that have to follow.
    changes: u64,
}

pub fn add(app: &mut App) -> Effect {
    let about = "Keeps roads, floors and walls sharp where you see them at a slant.";
    let def = SettingDef::choice(
        FILTERING,
        "Anisotropic filtering",
        about,
        &TIMES.map(|(name, _)| name),
        "off",
    );
    declare(app, [def.graphics_addition()]);
    let steps = ["4x", "8x", "16x", "16x"];
    add_line(app, Line::of(FILTERING).beautiful(steps));
    // An app without a renderer has no materials.
    let drawn = resource_exists::<Assets<StandardMaterial>>;
    app.init_resource::<Filtered>()
        .add_systems(Update, change.in_set(PartSystems).run_if(drawn))
        .add_systems(PostUpdate, arrive.after(AssetEventSystems).run_if(drawn));
    if let Some(render) = app.get_sub_app_mut(RenderApp) {
        render.add_systems(ExtractSchedule, follow);
    }
    Effect {
        switch: FILTERING.name(),
        // It is a part of drawing everything that has a texture, so nothing measures it alone.
        passes: |settings| (times(settings) > 1).then_some(&[]),
        needs: CameraNeeds::default(),
    }
}

/// Lets a texture be read so often. Nothing is given for one that has no smaller pictures of itself or that is not mixed from the
/// nearest pixels: it cannot be read in this way, or it would gain nothing. One that is read as the app says for all is left as it
/// is too. A texture from a file of the game says by itself how it is read.
fn read(image: &mut Image, known: Option<Reads>, times: u16) -> Option<Reads> {
    let has_smaller = image.texture_descriptor.mip_level_count > 1;
    let ImageSampler::Descriptor(sampler) = &mut image.sampler else {
        return None;
    };
    let clamp = &mut sampler.anisotropy_clamp;
    let filters = [
        sampler.mag_filter,
        sampler.min_filter,
        sampler.mipmap_filter,
    ];
    // What came from here is not its own.
    let own = known
        .filter(|known| known.now == *clamp)
        .map_or(*clamp, |known| known.own);
    // The ground has all of its textures read as one says that has a single pixel.
    if filters != [ImageFilterMode::Linear; 3] || !(has_smaller || own > 1) {
        return None;
    }
    let now = own.max(times);
    *clamp = now;
    Some(Reads { own, now })
}

impl Filtered {
    /// Lets each of these textures be read as often as the setting says.
    fn give(&mut self, images: &mut Assets<Image>, ids: impl IntoIterator<Item = AssetId<Image>>) {
        for id in ids {
            let known = self.textures.get(&id).copied();
            // The pixels are the same as before, so nobody has to send them to the graphics card again.
            let image = images.get_mut_untracked(id);
            match image.and_then(|image| read(image, known, self.times)) {
                Some(reads) => drop(self.textures.insert(id, reads)),
                None => drop(self.textures.remove(&id)),
            }
        }
    }
}

/// Follows the setting.
fn change(
    mut filtered: ResMut<'_, Filtered>,
    mut images: ResMut<'_, Assets<Image>>,
    mut materials: ResMut<'_, Assets<StandardMaterial>>,
    settings: Res<'_, Settings>,
) {
    let times = times(&settings);
    if times == filtered.times {
        return;
    }
    filtered.times = times;
    filtered.changes += 1;
    let all: Vec<_> = images.ids().collect();
    filtered.give(&mut images, all);
    // A material is still drawn as its textures were read when it was made, so all of them are made again.
    materials.iter_mut().for_each(drop);
}

/// Tells each texture that arrives how often it may be read, before it goes to the graphics card.
fn arrive(
    mut filtered: ResMut<'_, Filtered>,
    mut images: ResMut<'_, Assets<Image>>,
    mut events: MessageReader<'_, '_, AssetEvent<Image>>,
) {
    let mut new = Vec::new();
    for event in events.read() {
        match event {
            AssetEvent::Added { id } | AssetEvent::Modified { id } => new.push(*id),
            AssetEvent::Removed { id } => drop(filtered.textures.remove(id)),
            AssetEvent::Unused { .. } | AssetEvent::LoadedWithDependencies { .. } => {}
        }
    }
    filtered.give(&mut images, new);
}

/// Tells the graphics card the same about the textures that it has already.
fn follow(
    filtered: Extract<'_, '_, Res<'_, Filtered>>,
    images: Extract<'_, '_, Res<'_, Assets<Image>>>,
    mut on_card: ResMut<'_, RenderAssets<GpuImage>>,
    mut samplers: ResMut<'_, Samplers>,
    device: Res<'_, RenderDevice>,
    mut seen: Local<'_, u64>,
) {
    if *seen == filtered.changes {
        return;
    }
    *seen = filtered.changes;
    for id in filtered.textures.keys() {
        if let (Some(image), Some(on_card)) = (images.get(*id), on_card.get_mut(*id))
            && let ImageSampler::Descriptor(sampler) = &image.sampler
        {
            on_card.sampler = samplers.of(sampler, &device);
        }
    }
}

#[cfg(test)]
mod tests {
    use bevy::app::TaskPoolPlugin;
    use bevy::asset::{AssetApp, AssetPlugin, RenderAssetUsages};
    use bevy::image::ImageSamplerDescriptor;
    use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
    use nvengine_settings::SettingValue;

    use super::*;

    /// A texture with so many sizes, which may be read so often for a pixel.
    fn texture(sizes: u32, own: u16, filter: ImageFilterMode) -> Image {
        let size = Extent3d {
            width: 4,
            height: 4,
            depth_or_array_layers: 1,
        };
        let format = TextureFormat::Rgba8Unorm;
        let usage = RenderAssetUsages::RENDER_WORLD;
        let mut image = Image::new_uninit(size, TextureDimension::D2, format, usage);
        image.texture_descriptor.mip_level_count = sizes;
        let mut sampler = ImageSamplerDescriptor::linear();
        sampler.set_filter(filter);
        sampler.anisotropy_clamp = own;
        image.sampler = ImageSampler::Descriptor(sampler);
        image
    }

    #[test]
    fn every_texture_with_smaller_pictures_follows_the_setting_and_never_loses_what_it_had() {
        let mut app = App::new();
        app.add_plugins((TaskPoolPlugin::default(), AssetPlugin::default()))
            .init_asset::<Image>()
            .init_asset::<StandardMaterial>();
        let _ = add(&mut app);
        let set = |app: &mut App, value: &str| {
            let mut settings = app.world_mut().resource_mut::<Settings>();
            let value = SettingValue::Text(value.to_owned());
            settings.set(FILTERING.name(), value).unwrap();
        };
        let mut handles = Vec::new();
        let mut add = |app: &mut App, image| {
            let handle = app.world_mut().resource_mut::<Assets<Image>>().add(image);
            handles.push(handle.clone());
            handle
        };
        let has = |app: &App, handle| {
            let images = app.world().resource::<Assets<Image>>();
            match &images.get(handle).unwrap().sampler {
                ImageSampler::Default => 0,
                ImageSampler::Descriptor(sampler) => sampler.anisotropy_clamp,
            }
        };
        let wall = add(&mut app, texture(3, 1, ImageFilterMode::Linear));
        // The ground has one pixel that says how all of its textures are read.
        let ground = add(&mut app, texture(1, 8, ImageFilterMode::Linear));
        let letters = add(&mut app, texture(1, 1, ImageFilterMode::Linear));
        // With this number the graphics card would refuse it.
        let map = add(&mut app, texture(3, 1, ImageFilterMode::Nearest));
        for (value, on_wall, on_ground) in [
            ("off", 1, 8),
            ("4x", 4, 8),
            ("16x", 16, 16),
            ("2x", 2, 8),
            ("off", 1, 8),
            ("16x", 16, 16),
        ] {
            set(&mut app, value);
            app.update();
            let all = [&wall, &ground, &letters, &map].map(|image| has(&app, image));
            assert_eq!(all, [on_wall, on_ground, 1, 1], "{value}");
        }
        // One that comes later has it before its first frame ends, which is before it goes to the graphics card.
        let late = add(&mut app, texture(3, 1, ImageFilterMode::Linear));
        app.update();
        assert_eq!(has(&app, &late), 16);
        let known = |app: &App| app.world().resource::<Filtered>().textures.len();
        assert_eq!(known(&app), 3);
        app.world_mut()
            .resource_mut::<Assets<Image>>()
            .remove(&late);
        app.update();
        assert_eq!(known(&app), 2);
    }
}
