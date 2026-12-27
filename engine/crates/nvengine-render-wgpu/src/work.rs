// SPDX-License-Identifier: GPL-3.0-only

//! What a frame asks of the graphics card, counted. A time says something about one machine at one moment, and these numbers are
//! the same on every machine that draws in the same way.

use bevy::app::App;
use bevy::core_pipeline::core_3d::{AlphaMask3d, Opaque3d, Transparent3d};
use bevy::core_pipeline::prepass::{AlphaMask3dPrepass, Opaque3dPrepass};
use bevy::pbr::Shadow;
use bevy::render::RenderApp;
use bevy::render::render_phase::{
    BinnedPhaseItem, SortedPhaseItem, ViewBinnedRenderPhases, ViewSortedRenderPhases,
};

/// How often the last frame told the graphics card to draw something. One time can be for many things with many meshes and
/// materials: all of them that have the same shader, and whose data lie together.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Work {
    /// For the picture itself, without what is mixed with what is behind it.
    pub picture: usize,
    /// For the pictures of the depth, the normals and the movement before it.
    pub before: usize,
    /// For the shadows, all their pictures together.
    pub shadows: usize,
    /// For what is mixed with what is behind it.
    pub mixed: usize,
}

impl Work {
    /// The work of the last frame. Nothing when the app draws nothing.
    #[must_use]
    pub fn of(app: &App) -> Self {
        let Some(app) = app.get_sub_app(RenderApp) else {
            return Self::default();
        };
        let world = app.world();
        Self {
            picture: binned::<Opaque3d>(world.get_resource())
                + binned::<AlphaMask3d>(world.get_resource()),
            before: binned::<Opaque3dPrepass>(world.get_resource())
                + binned::<AlphaMask3dPrepass>(world.get_resource()),
            shadows: binned::<Shadow>(world.get_resource()),
            mixed: sorted::<Transparent3d>(world.get_resource()),
        }
    }

    /// All of it.
    #[must_use]
    pub const fn all(&self) -> usize {
        self.picture + self.before + self.shadows + self.mixed
    }
}

fn binned<P: BinnedPhaseItem>(phases: Option<&ViewBinnedRenderPhases<P>>) -> usize {
    let phases = phases.into_iter().flat_map(|phases| phases.values());
    let calls = phases.map(|phase| {
        let alone = phase.unbatchable_meshes.values();
        let alone: usize = alone.map(|bin| bin.entities.len()).sum();
        phase.multidrawable_meshes.len() + phase.batchable_meshes.len() + alone
    });
    calls.sum()
}

fn sorted<P: SortedPhaseItem>(phases: Option<&ViewSortedRenderPhases<P>>) -> usize {
    let phases = phases.into_iter().flat_map(|phases| phases.values());
    // Those that are drawn with one before them have no range of their own.
    let calls = phases.map(|phase| {
        let items = phase.items.values();
        items.filter(|item| !item.batch_range().is_empty()).count()
    });
    calls.sum()
}
