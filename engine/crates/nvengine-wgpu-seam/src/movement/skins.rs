// SPDX-License-Identifier: GPL-3.0-only

//! The movement of somebody with bones in the first picture.
//!
//! The graphics card has the bones of this picture and those of the last one, each skin at the same number in both. When somebody
//! comes into the picture, Bevy writes the bones of this one alone. In those of the last one is what was there before: the bones of
//! somebody who has left, or nothing. Every corner would come from there, and leave a streak through the whole picture. This writes
//! the bones of now there, so who is new has not moved.

#![allow(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]

use std::collections::{BTreeSet, HashMap};

use bevy::app::App;
use bevy::core_pipeline::prepass::MotionVectorPrepass;
use bevy::ecs::query::With;
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::system::{Local, Query, Res};
use bevy::math::Mat4;
use bevy::pbr::{SkinUniforms, prepare_skins};
use bevy::render::renderer::RenderQueue;
use bevy::render::sync_world::MainEntity;
use bevy::render::{Render, RenderApp, RenderSystems};

/// Adds the system.
pub fn add(app: &mut App) {
    if let Some(render) = app.get_sub_app_mut(RenderApp) {
        render.add_systems(
            Render,
            let_new_ones_rest
                .in_set(RenderSystems::PrepareResources)
                .after(prepare_skins),
        );
    }
}

/// Where the bones of each skin begin.
type Skins = HashMap<MainEntity, u32>;

fn let_new_ones_rest(
    skins: Res<'_, SkinUniforms>,
    queue: Res<'_, RenderQueue>,
    cameras: Query<'_, '_, (), With<MotionVectorPrepass>>,
    mut last: Local<'_, Skins>,
) {
    if cameras.is_empty() {
        // Nobody asks. Who is there when somebody does is new then.
        last.clear();
        return;
    }
    let with_first = |skin: &MainEntity| Some((*skin, skins.skin_index(*skin)?));
    let now: Skins = skins.all_skins().filter_map(with_first).collect();
    let bones = &skins.current_staging_buffer;
    for [from, to] in new(&last, &now, bones.len()) {
        let bytes: Vec<u8> = bones[from..to].iter().flat_map(bytes_of).collect();
        let at = u64::try_from(from * size_of::<Mat4>()).unwrap_or(u64::MAX);
        queue.write_buffer(&skins.prev_buffer, at, &bytes);
    }
    *last = now;
}

/// From which bone to which one the skins go that were not there before, or somewhere else. One goes at most to where the next one
/// begins, and what lies between the two belongs to nobody.
fn new(last: &Skins, now: &Skins, bones: usize) -> Vec<[usize; 2]> {
    let begins: BTreeSet<u32> = now.values().copied().collect();
    let new = now.iter().filter(|(skin, at)| last.get(skin) != Some(at));
    let new = new.map(|(_, at)| {
        let next = begins.range(at + 1..).next();
        [Some(at), next].map(|at| at.map_or(bones, |at| (*at as usize).min(bones)))
    });
    new.collect()
}

fn bytes_of(bone: &Mat4) -> impl Iterator<Item = u8> {
    bone.to_cols_array().into_iter().flat_map(f32::to_ne_bytes)
}

#[cfg(test)]
mod tests {
    use bevy::ecs::entity::Entity;

    use super::*;

    #[test]
    fn who_is_new_or_was_somewhere_else_is_written_up_to_the_next_one() {
        let skins = |all: &[(u32, u32)]| -> Skins {
            let one = |(skin, at): &(u32, u32)| {
                let skin = Entity::from_raw_u32(*skin).expect("it is a number");
                (MainEntity::from(skin), *at)
            };
            all.iter().map(one).collect()
        };
        let sorted = |last: &[(u32, u32)], now: &[(u32, u32)]| {
            let mut new = new(&skins(last), &skins(now), 40);
            new.sort_unstable();
            new
        };
        let all = [(1, 0), (2, 12), (3, 24)];
        assert_eq!(sorted(&[], &all), [[0, 12], [12, 24], [24, 40]]);
        assert_eq!(sorted(&all, &all), [] as [[usize; 2]; 0]);
        // The second one left, and another one has its bones.
        assert_eq!(sorted(&all, &[(1, 0), (4, 12), (3, 24)]), [[12, 24]]);
        // The first one moved to the end, and nobody is where it was.
        assert_eq!(sorted(&all, &[(1, 32), (2, 12), (3, 24)]), [[32, 40]]);
    }
}
