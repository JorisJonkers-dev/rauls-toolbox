// SPDX-License-Identifier: GPL-3.0-only

//! What a place had on the card goes from there in parts.
//!
//! When a place is left, nobody uses its textures and materials any more. Bevy hears of all of them in one frame, and takes all from
//! the card in that frame. Each takes a few microseconds and a place has thousands, so that was a frame which came late. Nothing
//! waits for the room that they leave, so only some go in each frame.

use std::collections::VecDeque;
use std::hash::Hash;

use bevy::app::App;
use bevy::asset::AssetId;
use bevy::ecs::resource::Resource;
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::system::ResMut;
use bevy::image::Image;
use bevy::pbr::MeshMaterial3d;
use bevy::platform::collections::HashSet;
use bevy::render::erased_render_asset::ExtractedAssets as ExtractedMaterials;
use bevy::render::render_asset::ExtractedAssets;
use bevy::render::texture::GpuImage;
use bevy::render::{Render, RenderApp, RenderSystems};

use crate::surface::SurfaceMaterial;

/// So many textures go in a frame, and so many materials.
const GO_IN_A_FRAME: usize = 100;

/// What is on the card although nobody uses it, the first that was left in front.
#[derive(Resource)]
// state: presentation
struct Leaving<I>(VecDeque<I>);

impl<I> Default for Leaving<I> {
    fn default() -> Self {
        Self(VecDeque::new())
    }
}

impl<I: Copy + Eq + Hash> Leaving<I> {
    /// Takes over all that was left in this frame, and puts those there that go in it.
    ///
    /// What waited and came anew stays. What was left and came anew in this frame goes at once, because Bevy takes the old one
    /// away before it makes the new one.
    fn hold(&mut self, left: &mut HashSet<I>, came: &HashSet<I>) {
        if !came.is_empty() {
            self.0.retain(|id| !came.contains(id));
        }
        let waits = left.iter().filter(|id| !came.contains(*id));
        self.0.extend(waits.copied());
        left.retain(|id| came.contains(id));
        let count = self.0.len().min(GO_IN_A_FRAME);
        left.extend(self.0.drain(..count));
    }
}

/// Lets textures and materials go in parts.
pub fn add(app: &mut App) {
    if let Some(drawing) = app.get_sub_app_mut(RenderApp) {
        let holds = (hold_textures, hold_materials).before(RenderSystems::PrepareAssets);
        drawing
            .init_resource::<Leaving<AssetId<Image>>>()
            .init_resource::<Leaving<AssetId<SurfaceMaterial>>>()
            .add_systems(Render, holds);
    }
}

fn hold_textures(
    mut heard: ResMut<'_, ExtractedAssets<GpuImage>>,
    mut leaving: ResMut<'_, Leaving<AssetId<Image>>>,
) {
    let heard = &mut *heard;
    leaving.hold(&mut heard.removed, &heard.added);
}

fn hold_materials(
    mut heard: ResMut<'_, ExtractedMaterials<MeshMaterial3d<SurfaceMaterial>>>,
    mut leaving: ResMut<'_, Leaving<AssetId<SurfaceMaterial>>>,
) {
    let heard = &mut *heard;
    leaving.hold(&mut heard.removed, &heard.added);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_few_go_at_once_and_a_place_in_parts() {
        let mut leaving = Leaving::default();
        let mut frame = |left: std::ops::Range<usize>, came: &[usize]| {
            let mut left: HashSet<_> = left.collect();
            leaving.hold(&mut left, &came.iter().copied().collect());
            (left, leaving.0.len())
        };
        assert_eq!(frame(0..3, &[]), ((0..3).collect(), 0));
        let place = 10..10 + 2 * GO_IN_A_FRAME + 5;
        let mut gone = HashSet::new();
        for (left, waiting) in [
            (place.clone(), GO_IN_A_FRAME + 5),
            (0..0, 5),
            (0..0, 0),
            (0..0, 0),
        ] {
            let (now, waits) = frame(left, &[]);
            assert_eq!(waits, waiting);
            assert!(now.len() <= GO_IN_A_FRAME);
            assert!(now.iter().all(|id| gone.insert(*id)), "one went twice");
        }
        assert_eq!(gone, place.collect());
    }

    #[test]
    fn what_came_anew_while_it_waited_stays() {
        let mut leaving = Leaving::default();
        let mut left: HashSet<_> = (0..GO_IN_A_FRAME + 2).collect();
        leaving.hold(&mut left, &HashSet::default());
        let waiting: Vec<_> = leaving.0.iter().copied().collect();
        assert_eq!(waiting.len(), 2);
        let mut left = HashSet::default();
        leaving.hold(&mut left, &[waiting[0]].into_iter().collect());
        assert_eq!(left, [waiting[1]].into_iter().collect());
    }

    #[test]
    fn what_was_left_and_came_anew_in_one_frame_goes_before_the_new_one_and_not_later() {
        let mut leaving = Leaving::default();
        let place = 3 * GO_IN_A_FRAME;
        leaving.hold(&mut (1..place).collect(), &HashSet::default());
        let mut left: HashSet<_> = [0].into_iter().collect();
        leaving.hold(&mut left, &[0].into_iter().collect());
        assert!(left.contains(&0));
        assert!(!leaving.0.contains(&0));
    }
}
