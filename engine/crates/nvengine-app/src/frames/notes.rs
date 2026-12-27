// SPDX-License-Identifier: GPL-3.0-only

//! Notes what happens in a frame that can make it late, or one of those after it.

#![expect(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]

use bevy::app::{App, PostUpdate, SubApp};
use bevy::asset::{Asset, AssetEvent, AssetEventSystems, Assets};
use bevy::ecs::change_detection::DetectChanges;
use bevy::ecs::message::MessageReader;
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::system::{Local, Res};
use bevy::image::Image;
use bevy::mesh::Mesh;
use bevy::render::render_resource::PipelineCache;
use bevy::render::renderer::{RenderGraph, RenderGraphSystems};
use nvengine_loop::Frame;
use nvengine_ui::MenuId;
use nvengine_ui_bevy::{LoadingScreen, Menus};
use nvsim_game::Event;
use nvsim_world::WorldEvent;

use super::{Clock, Frames, Happens, Of};

fn count(clock: &Clock, what: Happens, count: usize) {
    clock.happens(Of::Main, what, u32::try_from(count).unwrap_or(u32::MAX));
}

/// Ticks, cells, menus and the loading screen.
fn of_the_game(
    frames: Res<'_, Frames>,
    frame: Res<'_, Frame>,
    menus: Option<Res<'_, Menus>>,
    screen: Option<Res<'_, LoadingScreen>>,
    mut top: Local<'_, Option<MenuId>>,
) {
    let clock = &frames.0;
    clock.happens(Of::Main, Happens::Tick, frame.ticks);
    if !frame.events.is_empty() {
        let events = frame.events.iter();
        let cells = events.filter(|event| {
            matches!(
                event.event,
                Event::World(WorldEvent::CellReached(_) | WorldEvent::CellLeft(_))
            )
        });
        count(clock, Happens::Cell, cells.count());
    }
    if screen.is_some_and(|screen| screen.covers()) {
        count(clock, Happens::Hidden, 1);
    }
    let Some(menus) = menus.filter(DetectChanges::is_changed) else {
        return;
    };
    let now = menus.0.top().map(|(_, menu)| menu);
    if now != top.as_ref() {
        *top = now.cloned();
        count(clock, Happens::Menu, 1);
    }
}

/// Whether something came or changed, so that the card needs it anew.
fn is_new<A: Asset>(event: &AssetEvent<A>) -> bool {
    matches!(
        event,
        AssetEvent::Added { .. } | AssetEvent::Modified { .. }
    )
}

/// Textures and meshes on their way to the card.
fn of_the_card(
    frames: Res<'_, Frames>,
    images: Res<'_, Assets<Image>>,
    mut textures: MessageReader<'_, '_, AssetEvent<Image>>,
    mut meshes: MessageReader<'_, '_, AssetEvent<Mesh>>,
) {
    let clock = &frames.0;
    let new = meshes.read().filter(|event| is_new(event));
    count(clock, Happens::Mesh, new.count());
    let new = textures.read().filter(|event| is_new(event));
    let (mut all, mut bytes) = (0, 0);
    for event in new {
        let (AssetEvent::Added { id } | AssetEvent::Modified { id }) = event else {
            continue;
        };
        let data = images.get(*id).and_then(|image| image.data.as_ref());
        // One that is only a place to draw to has nothing in it.
        if let Some(data) = data {
            all += 1;
            bytes += data.len();
        }
    }
    count(clock, Happens::Texture, all);
    count(clock, Happens::TextureSize, bytes / 1024);
}

/// New pipelines, in the render world.
fn of_the_pipelines(
    frames: Res<'_, Frames>,
    cache: Res<'_, PipelineCache>,
    mut known: Local<'_, usize>,
) {
    let now = cache.pipelines().count();
    let new = now.saturating_sub(*known);
    *known = now;
    let new = u32::try_from(new).unwrap_or(u32::MAX);
    frames.0.happens(Of::Render, Happens::Pipeline, new);
}

/// Adds the notes of the main world.
pub(super) fn add(app: &mut App) {
    let of_the_card = of_the_card.after(AssetEventSystems);
    app.add_systems(PostUpdate, (of_the_game, of_the_card));
}

/// Adds those of the render world.
pub(super) fn add_to_render(render: &mut SubApp) {
    let of_the_pipelines = of_the_pipelines.in_set(RenderGraphSystems::Finish);
    render.add_systems(RenderGraph, of_the_pipelines);
}
