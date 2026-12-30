// SPDX-License-Identifier: GPL-3.0-only

//! How long the graphics card takes for a picture, how much of its memory the program has, and whether every shader and every plant
//! of the picture is there.

#![allow(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use bevy::app::{App, Update};
use bevy::diagnostic::{DiagnosticsPlugin, DiagnosticsStore};
use bevy::ecs::resource::Resource;
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::system::{Local, Res};
use bevy::render::diagnostic::RenderDiagnosticsPlugin;
use bevy::render::render_resource::PipelineCache;
use bevy::render::renderer::RenderDevice;
use bevy::render::{Render, RenderApp, RenderSystems};
use nvengine_wgpu_plants::Field;
use nvengine_wgpu_seam::PartSystems;

/// For how many frames in a row the shaders have been the same, with none that is still compiled.
#[derive(Resource, Debug, Clone, Default)]
// state: presentation
pub struct Shaders(Arc<AtomicUsize>);

impl Shaders {
    /// Counts from the beginning again, because something else is drawn from now on.
    pub fn begin(&self) {
        self.0.store(0, Ordering::Relaxed);
    }

    pub fn calm_for(&self) -> usize {
        self.0.load(Ordering::Relaxed)
    }
}

pub fn add(app: &mut App) {
    if !app.is_plugin_added::<DiagnosticsPlugin>() {
        app.add_plugins(DiagnosticsPlugin);
    }
    if !app.is_plugin_added::<RenderDiagnosticsPlugin>() {
        app.add_plugins(RenderDiagnosticsPlugin);
    }
    let shaders = Shaders::default();
    app.insert_resource(shaders.clone())
        .add_systems(Update, grow.after(PartSystems));
    if let Some(render) = app.get_sub_app_mut(RenderApp) {
        render
            .insert_resource(shaders)
            .add_systems(Render, count.in_set(RenderSystems::Cleanup));
        render.add_systems(Render, measure.in_set(RenderSystems::Cleanup));
    }
}

/// Measurement for one run: how much the card holds, every ten frames.
fn measure(device: Res<'_, RenderDevice>, mut frames: Local<'_, usize>) {
    let frame = *frames;
    *frames += 1;
    if frame % 10 != 0 {
        return;
    }
    let report = device.wgpu_device().generate_allocator_report();
    let card = report.map_or("none".to_owned(), |report| {
        format!("{}B in {} blocks", report.total_allocated_bytes, report.blocks.len())
    });
    let process = std::fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|status| {
            status
                .lines()
                .find(|line| line.starts_with("VmRSS:"))
                .and_then(|line| line.split_whitespace().nth(1).map(str::to_owned))
        });
    eprintln!("measure frame={frame} card={card} process={process:?}kB");
}

/// Grass and trees come a few hundred at a time, so a picture is not whole until all of them are there. Those of a game grow over
/// some frames too, when it gets denser.
fn grow(shaders: Res<'_, Shaders>, field: Option<Res<'_, Field>>, mut last: Local<'_, usize>) {
    let Some(field) = field else { return };
    let plants = field.plants();
    if !field.is_settled() || std::mem::replace(&mut *last, plants) != plants {
        shaders.begin();
    }
}

fn count(shaders: Res<'_, Shaders>, cache: Res<'_, PipelineCache>, mut last: Local<'_, usize>) {
    let all = cache.pipelines().count();
    if cache.waiting_pipelines().next().is_some() || std::mem::replace(&mut *last, all) != all {
        shaders.begin();
    } else {
        shaders.0.fetch_add(1, Ordering::Relaxed);
    }
}

/// The time of all passes of the world together: the average of what came since that moment. The passes of the menus are no
/// part of it. Nothing when the driver gives no times.
pub fn of_the_world(store: &DiagnosticsStore, since: Instant) -> Option<Duration> {
    let passes = store.iter().filter_map(|pass| {
        let name = pass.path().as_str().strip_prefix("render/")?;
        let name = name.strip_suffix("/elapsed_gpu")?;
        // What has a part in it is counted with its parts.
        if name.contains("ui") || name.contains('/') {
            return None;
        }
        let times = pass.measurements().filter(|time| time.time >= since);
        let (sum, number) = times.fold((0.0, 0.0), |(sum, number), time| {
            (sum + time.value, number + 1.0)
        });
        (number > 0.0).then_some(sum / number)
    });
    let sum: f64 = passes.sum();
    // A clock that began anew between the two gives no time.
    let sum = Duration::try_from_secs_f64(sum / 1000.0).ok();
    sum.filter(|sum| !sum.is_zero())
}

/// How many bytes of the memory of the graphics card this program has in use. Nothing when the driver is one that keeps no count.
pub fn memory(device: &RenderDevice) -> Option<u64> {
    let report = device.wgpu_device().generate_allocator_report()?;
    Some(report.total_allocated_bytes).filter(|bytes| *bytes > 0)
}
