// SPDX-License-Identifier: GPL-3.0-only

//! What a frame asks of the graphics card, counted. A time says something about one machine at one moment, and these numbers are
//! the same on every machine that draws in the same way.

use std::any::TypeId;

use bevy::app::{App, SubApp};
use bevy::core_pipeline::core_3d::{AlphaMask3d, Opaque3d, Transparent3d};
use bevy::core_pipeline::prepass::{AlphaMask3dPrepass, Opaque3dPrepass};
use bevy::pbr::{Shadow, Transmissive3d};
use bevy::render::RenderApp;
use bevy::render::batching::gpu_preprocessing::BuildIndirectParametersMetadata;
use bevy::render::material_bind_groups::{MaterialBindGroupAllocator, MaterialBindGroupAllocators};
use bevy::render::render_phase::{
    BinnedPhaseItem, SortedPhaseItem, ViewBinnedRenderPhases, ViewSortedRenderPhases,
};

use crate::joined::calls;
use crate::kept::{Anew, Bound};
use crate::pages::Pages;
use crate::surface::SurfaceMaterial;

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
    /// For what is mixed with what is behind it, and for water that bends it.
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
            mixed: sorted::<Transparent3d>(world.get_resource())
                + sorted::<Transmissive3d>(world.get_resource()),
        }
    }

    /// All of it.
    #[must_use]
    pub const fn all(&self) -> usize {
        self.picture + self.before + self.shadows + self.mixed
    }

    /// In how many lists the materials of things and people are, with their textures. All things whose materials are in one list can
    /// be one draw. It is nothing where each material is drawn by itself.
    #[must_use]
    pub fn lists(app: &App) -> usize {
        let world = app.get_sub_app(RenderApp).map(SubApp::world);
        let lists = world.and_then(|world| world.get_resource::<MaterialBindGroupAllocators>());
        let lists = lists.and_then(|lists| lists.get(&TypeId::of::<SurfaceMaterial>()));
        lists.map_or(0, MaterialBindGroupAllocator::slab_count)
    }

    /// How many pages of textures there are, and how many textures lie on them. One that is on no page takes a place of its own in
    /// the lists.
    #[must_use]
    pub fn pages(app: &App) -> [usize; 2] {
        let world = app.get_sub_app(RenderApp).map(SubApp::world);
        let pages = world.and_then(|world| world.get_resource::<Pages>());
        pages.map_or([0; 2], Pages::count)
    }

    /// How many textures came and are not on the graphics card yet. What has one of them is not in the picture.
    #[must_use]
    pub fn textures_to_come(app: &App) -> usize {
        let world = app.get_sub_app(RenderApp).map(SubApp::world);
        let pages = world.and_then(|world| world.get_resource::<Pages>());
        pages.map_or(0, Pages::coming)
    }

    /// How many bindings were made by which the card finds out what is seen. All that it needs for the things of one kind in one list
    /// count as one. It is the same number for as long as nothing comes and nothing goes, also while things move. It is nothing when
    /// the processor does that work.
    #[must_use]
    pub fn bindings(app: &App) -> u64 {
        let world = app.get_sub_app(RenderApp).map(SubApp::world);
        let bound = world.and_then(|world| world.get_resource::<Bound>());
        bound.map_or(0, |bound| bound.made)
    }

    /// The diary of the diagnostic: one line for every binding made anew so far, with what is
    /// different from the last time. Never merged.
    #[must_use]
    pub fn diary(app: &App) -> Vec<String> {
        let world = app.get_sub_app(RenderApp).map(SubApp::world);
        let bound = world.and_then(|world| world.get_resource::<Bound>());
        bound.map_or_else(Vec::new, |bound| {
            bound.diary.iter().map(Anew::show).collect()
        })
    }

    /// In how many parts the card got the draws of the last frame ready. It finishes each part before it begins the next one, so a
    /// part for each draw takes longer than the drawing. It is nothing when the processor does that work.
    #[must_use]
    pub fn parts(app: &App) -> usize {
        let world = app.get_sub_app(RenderApp).map(SubApp::world);
        let views = world.and_then(|world| world.get_resource::<BuildIndirectParametersMetadata>());
        let lists = views.into_iter().flat_map(|views| views.values());
        let lists = lists.flat_map(|lists| lists.values());
        let parts = lists.flat_map(|list| list.indexed.iter().chain(&list.non_indexed));
        parts.filter(|part| part.batch_count > 0).count()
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
    phases.map(|phase| calls(phase).count()).sum()
}
