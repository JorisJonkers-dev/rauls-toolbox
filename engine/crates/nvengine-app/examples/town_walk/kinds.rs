// SPDX-License-Identifier: GPL-3.0-only

//! What each way to look, such as a mixture or a light of its own, does to a picture: how much of it changes when all parts
//! with that way are left out. A kind of thing that is drawn wrong is found with it.

use std::collections::HashSet;
use std::fmt::Write as _;

use bevy::asset::{AssetId, Assets};
use bevy::camera::visibility::Visibility;
use bevy::ecs::entity::Entity;
use bevy::ecs::world::World;
use bevy::mesh::{Mesh, Mesh3d};
use nvengine_assets::{Feature, Model};

use crate::album::Pixels;
use crate::png::Image;
use crate::shown::Shown;

/// The meshes of all parts that look like this.
fn meshes(world: &World, feature: Feature) -> HashSet<AssetId<Mesh>> {
    let models = world.resource::<Assets<Model>>().iter();
    let parts = models.flat_map(|(_, model)| &model.parts);
    let parts = parts.filter(|part| part.material.features().has(feature));
    parts.map(|part| part.mesh.id()).collect()
}

/// Shows or hides everything with one of these meshes, and counts it.
fn show(world: &mut World, meshes: &HashSet<AssetId<Mesh>>, is_shown: bool) -> usize {
    let mut all = world.query::<(Entity, &Mesh3d)>();
    let of_these = all
        .iter(world)
        .filter(|(_, mesh)| meshes.contains(&mesh.id()));
    let of_these: Vec<_> = of_these.map(|(entity, _)| entity).collect();
    let visibility = if is_shown {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    };
    for entity in &of_these {
        world.entity_mut(*entity).insert(visibility);
    }
    of_these.len()
}

/// How many pixels in a hundred of two pictures differ by more than a little.
pub fn differ(one: &Image, other: &Image) -> f64 {
    let pairs = one.pixels.iter().zip(&other.pixels);
    let is_other = |(one, other): &(&[u8; 3], &[u8; 3])| {
        let parts = one.iter().zip(*other);
        parts
            .into_iter()
            .any(|(one, other)| one.abs_diff(*other) > 6)
    };
    let count = u32::try_from(pairs.filter(is_other).count()).unwrap_or(u32::MAX);
    #[expect(
        clippy::cast_precision_loss,
        reason = "a picture has some million pixels"
    )]
    let all = one.pixels.len().max(1) as f64;
    f64::from(count) / all * 100.0
}

/// The table of all ways to look that something has here. `keep` gets each picture that differs from the whole one.
pub fn table(
    shown: &mut Shown,
    whole: &Image,
    mut keep: impl FnMut(&str, &Image) -> Result<(), String>,
) -> Result<String, String> {
    let of = Pixels::of(whole);
    let mut text = format!(
        "without | things in the scene | pixels that change, % | white, % | mean\nnothing | | | {:.3} | {:.1}\n",
        of.white, of.mean
    );
    for feature in Feature::ALL {
        let meshes = meshes(shown.app.world(), *feature);
        let count = show(shown.app.world_mut(), &meshes, false);
        if count == 0 {
            continue;
        }
        let picture = shown.picture();
        show(shown.app.world_mut(), &meshes, true);
        let (of, part) = (Pixels::of(&picture), differ(whole, &picture));
        let name = feature.name();
        let _ = writeln!(
            text,
            "{name} | {count} | {part:.3} | {:.3} | {:.1}",
            of.white, of.mean
        );
        if part > 0.05 {
            keep(name, &picture)?;
        }
    }
    Ok(text)
}
