// SPDX-License-Identifier: GPL-3.0-only

//! The clouds of the weather, its rain, its snow and its lightning.
//!
//! `nvengine-sky` works them out as [`WeatherClouds`] and [`WeatherStorm`], because they hang on where the real sun stands and on which
//! weather is on. Here they go into the place. `lightning.rs` says at which moments it flashes.
//! It also wants to know how much of the sky they hide, and knows no files. So the pictures are looked at here, on another thread.

#![allow(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]

pub mod lightning;
#[cfg(test)]
mod tests;

use std::collections::BTreeMap;
use std::sync::Arc;

use bevy::app::{App, Update};
use bevy::ecs::change_detection::{DetectChanges, DetectChangesMut};
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::schedule::common_conditions::resource_exists;
use bevy::ecs::system::{Local, Res, ResMut};
use bevy::tasks::{IoTaskPool, Task, TaskPool, block_on};
use nvengine_assets::{AssetSource, GameFiles};
use nvengine_loop::Stage;
use nvengine_render::Place;
use nvengine_render::place::{CloudState, CloudsState};
use nvengine_settings::{Settings, declare};
use nvengine_sky::{CloudPictures, WeatherClouds, WeatherStorm, WeatherSystems};

use crate::small_copy::small_copy;
use crate::time::TimeSystems;

/// Writes the clouds, in the light of a lightning when there is one. Where no weather has any, a program can have some of its own.
fn show(
    weather: Res<'_, WeatherClouds>,
    storm: Res<'_, WeatherStorm>,
    settings: Res<'_, Settings>,
    mut are_ours: Local<'_, bool>,
    mut place: ResMut<'_, Place>,
) {
    let flash = storm.lightning.and_then(|lightning| {
        let level = lightning::level(lightning.often, place.time);
        (level > 0.0 && lightning::is_wanted(&settings)).then_some((lightning.colour, level))
    });
    let lit: Option<CloudsState> = weather.0.as_ref().zip(flash).map(|(clouds, light)| {
        let (colour, level) = light;
        lightning::lit(clouds, colour, level)
    });
    let clouds = if lit.is_some() { &lit } else { &weather.0 };
    if (clouds.is_some() || *are_ours) && place.clouds != *clouds {
        place.clouds.clone_from(clouds);
    }
    *are_ours = clouds.is_some();
}

/// How thick a picture is on the whole, from 0 to 1. One that is missing or cannot be read is not drawn, so it hides nothing.
fn thickness(source: &AssetSource, picture: &str) -> f32 {
    let Some(copy) = small_copy(source, picture) else {
        return 0.0;
    };
    let (mut sum, mut count) = (0.0_f32, 0.0_f32);
    for [.., alpha] in copy.rgba().as_chunks::<4>().0 {
        sum += f32::from(*alpha) / 255.0;
        count += 1.0;
    }
    sum / count.max(1.0)
}

/// Looks at every picture of the weather that nobody looked at before.
fn look(
    weather: Res<'_, WeatherClouds>,
    files: Option<Res<'_, GameFiles>>,
    mut looking: Local<'_, BTreeMap<Arc<str>, Task<f32>>>,
    mut known: ResMut<'_, CloudPictures>,
) {
    let Some(files) = files else { return };
    // Another game or other mods have other pictures behind the same paths.
    if files.is_changed() {
        looking.clear();
        known.set_if_neq(CloudPictures::default());
    }
    while let Some(done) = looking.iter().find(|(_, task)| task.is_finished()) {
        let picture = Arc::clone(done.0);
        if let Some(task) = looking.remove(&picture) {
            known.0.insert(picture, block_on(task));
        }
    }
    let layers = weather.0.iter().flat_map(|clouds| &clouds.layers);
    for CloudState { picture, .. } in layers {
        if known.0.contains_key(picture) || looking.contains_key(picture) {
            continue;
        }
        let (source, path) = (Arc::clone(&files.0), Arc::clone(picture));
        let pool = IoTaskPool::get_or_init(TaskPool::default);
        let task = pool.spawn(async move { thickness(&source, &path) });
        looking.insert(Arc::clone(picture), task);
    }
}

/// Adds the systems of the clouds. The build calls it.
pub fn register(app: &mut App) {
    declare(app, [lightning::def()]);
    app.add_systems(
        Update,
        (
            show.run_if(resource_exists::<Place>)
                .run_if(resource_exists::<WeatherStorm>)
                .after(TimeSystems),
            look.run_if(resource_exists::<CloudPictures>),
        )
            .run_if(resource_exists::<WeatherClouds>)
            .after(WeatherSystems)
            .before(Stage::Present),
    );
}
