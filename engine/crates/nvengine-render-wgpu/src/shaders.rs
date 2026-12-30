// SPDX-License-Identifier: GPL-3.0-only

//! Says how many shaders are still being made for what is in the picture. Bevy leaves out what needs one of them until it is
//! there, so the loading screen stays for as long.

#![allow(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use bevy::app::{App, Update};
use bevy::ecs::resource::Resource;
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::system::{Res, ResMut};
use bevy::render::render_resource::PipelineCache;
use bevy::render::{Render, RenderApp, RenderSystems};
use nvengine_loop::Stage;
use nvengine_render::StillToCome;
use nvengine_world::Portion;

/// How many were missing for the last picture. The part of Bevy that draws writes it.
#[derive(Resource, Clone, Default)]
// state: presentation
struct Missing(Arc<AtomicUsize>);

/// Adds the systems that count them.
pub fn add(app: &mut App) {
    let missing = Missing::default();
    if let Some(drawing) = app.get_sub_app_mut(RenderApp) {
        drawing
            .insert_resource(missing.clone())
            .add_systems(Render, count.in_set(RenderSystems::Cleanup));
    }
    app.insert_resource(missing)
        .init_resource::<Portion>()
        .init_resource::<StillToCome>()
        .add_systems(Update, tell.after(Stage::Present));
}

fn count(cache: Res<'_, PipelineCache>, missing: Res<'_, Missing>) {
    let waiting = cache.waiting_pipelines().count();
    missing.0.store(waiting, Ordering::Relaxed);
}

/// Where frames have no limit, a picture waits for all shaders itself.
fn tell(
    missing: Res<'_, Missing>,
    portion: Res<'_, Portion>,
    mut still_to_come: ResMut<'_, StillToCome>,
) {
    let missing = missing.0.load(Ordering::Relaxed);
    let missing = if portion.is_limited() { missing } else { 0 };
    if still_to_come.shaders != missing {
        still_to_come.shaders = missing;
    }
}
