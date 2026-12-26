// SPDX-License-Identifier: GPL-3.0-only

//! Smooth edges of what is cut out of a texture: a fence, leaves, hair.
//!
//! The alpha of the texture says what is there. The graphics card asks that once for each pixel, so the samples of MSAA alone
//! would leave these edges as they are. With them the alpha decides how many of the samples are there.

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
use bevy::ecs::system::{Res, ResMut};
use bevy::material::AlphaMode;
use bevy::pbr::StandardMaterial;
use nvengine_settings::Settings;
use nvengine_wgpu_seam::PartSystems;

use super::anti_aliasing::asked;

/// The materials that are smooth now, each with the least alpha that is there without it.
#[derive(Resource, Debug, Default)]
// state: presentation
struct Smooth {
    materials: HashMap<AssetId<StandardMaterial>, f32>,
    is_on: bool,
}

pub fn add(app: &mut App) {
    // An app without a renderer has no materials.
    let drawn = resource_exists::<Assets<StandardMaterial>>;
    app.init_resource::<Smooth>()
        .add_systems(Update, change.in_set(PartSystems).run_if(drawn))
        .add_systems(PostUpdate, arrive.after(AssetEventSystems).run_if(drawn));
}

/// Follows the setting.
fn change(
    mut smooth: ResMut<'_, Smooth>,
    mut materials: ResMut<'_, Assets<StandardMaterial>>,
    settings: Res<'_, Settings>,
) {
    let is_on = asked(&settings) > 1;
    if is_on == smooth.is_on {
        return;
    }
    smooth.is_on = is_on;
    if !is_on {
        for (id, least) in smooth.materials.drain() {
            // Somebody else may have changed it meanwhile.
            let is_ours =
                |material: &StandardMaterial| material.alpha_mode == AlphaMode::AlphaToCoverage;
            if materials.get(id).is_some_and(is_ours)
                && let Some(mut material) = materials.get_mut(id)
            {
                material.alpha_mode = AlphaMode::Mask(least);
            }
        }
        return;
    }
    let cut = materials
        .iter()
        .filter_map(|(id, material)| match material.alpha_mode {
            AlphaMode::Mask(least) => Some((id, least)),
            _ => None,
        });
    for (id, least) in cut.collect::<Vec<_>>() {
        if let Some(mut material) = materials.get_mut(id) {
            material.alpha_mode = AlphaMode::AlphaToCoverage;
        }
        smooth.materials.insert(id, least);
    }
}

/// Makes each material smooth that arrives, before it goes to the graphics card.
fn arrive(
    mut smooth: ResMut<'_, Smooth>,
    mut materials: ResMut<'_, Assets<StandardMaterial>>,
    mut events: MessageReader<'_, '_, AssetEvent<StandardMaterial>>,
) {
    for event in events.read() {
        match event {
            AssetEvent::Added { id } | AssetEvent::Modified { id } if smooth.is_on => {
                // Who hears of the event looks at the material after this, so nobody has to be told again.
                let Some(material) = materials.get_mut_untracked(*id) else {
                    continue;
                };
                match material.alpha_mode {
                    AlphaMode::Mask(least) => {
                        material.alpha_mode = AlphaMode::AlphaToCoverage;
                        smooth.materials.insert(*id, least);
                    }
                    AlphaMode::AlphaToCoverage => {}
                    _ => drop(smooth.materials.remove(id)),
                }
            }
            AssetEvent::Removed { id } => drop(smooth.materials.remove(id)),
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use bevy::app::TaskPoolPlugin;
    use bevy::asset::{AssetApp, AssetPlugin, Handle};
    use bevy::image::Image;
    use nvengine_settings::SettingValue;

    use super::*;

    #[test]
    fn what_is_cut_out_is_smooth_with_several_samples_and_has_its_own_edge_again_without() {
        use AlphaMode::{AlphaToCoverage, Blend, Mask, Opaque};

        let mut app = App::new();
        app.add_plugins((TaskPoolPlugin::default(), AssetPlugin::default()))
            .init_asset::<Image>()
            .init_asset::<StandardMaterial>();
        let _ = super::super::anti_aliasing::add(&mut app);
        add(&mut app);
        let set = |app: &mut App, value: &str| {
            let mut settings = app.world_mut().resource_mut::<Settings>();
            let value = SettingValue::Text(value.to_owned());
            settings.set("graphics.anti-aliasing", value).unwrap();
            app.update();
        };
        let new = |app: &mut App, alpha_mode| {
            let mut materials = app.world_mut().resource_mut::<Assets<StandardMaterial>>();
            materials.add(StandardMaterial {
                alpha_mode,
                ..StandardMaterial::default()
            })
        };
        let has = |app: &App, handles: &[&Handle<StandardMaterial>]| -> Vec<AlphaMode> {
            let materials = app.world().resource::<Assets<StandardMaterial>>();
            let one = |handle: &&Handle<_>| materials.get(*handle).unwrap().alpha_mode;
            handles.iter().map(one).collect()
        };
        let [fence, leaves, wall, glass] =
            [Mask(0.5), Mask(0.25), Opaque, Blend].map(|alpha| new(&mut app, alpha));
        let all = [&fence, &leaves, &wall, &glass];
        for (value, is_smooth) in [
            ("off", false),
            ("msaa-4x", true),
            ("smaa", false),
            ("msaa-2x", true),
            ("msaa-8x", true),
        ] {
            set(&mut app, value);
            let want = if is_smooth {
                [AlphaToCoverage, AlphaToCoverage, Opaque, Blend]
            } else {
                [Mask(0.5), Mask(0.25), Opaque, Blend]
            };
            assert_eq!(has(&app, &all), want, "{value}");
        }
        // One comes later, and another one becomes a wall meanwhile.
        let hair = new(&mut app, Mask(0.75));
        let mut materials = app.world_mut().resource_mut::<Assets<StandardMaterial>>();
        materials.get_mut(&leaves).unwrap().alpha_mode = Opaque;
        app.update();
        assert_eq!(has(&app, &[&hair, &leaves]), [AlphaToCoverage, Opaque]);
        set(&mut app, "off");
        assert_eq!(
            has(&app, &[&fence, &leaves, &hair]),
            [Mask(0.5), Opaque, Mask(0.75)]
        );
    }
}
