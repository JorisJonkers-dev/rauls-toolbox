// SPDX-License-Identifier: GPL-3.0-only

//! What the views cost, beside what the plan of the town allows (`docs/design/demo-town.md`).
//!
//! What is counted is what the camera of the picture sees: a thing behind it costs nothing here, and neither does what is drawn
//! once more for a shadow. The time holds all of it.

use std::any::TypeId;
use std::collections::BTreeSet;
use std::time::Instant;

use bevy::asset::AssetId;
use bevy::camera::Camera3d;
use bevy::camera::visibility::VisibleEntities;
use bevy::ecs::query::With;
use bevy::ecs::world::World;
use bevy::image::Image as Texture;
use bevy::mesh::Mesh3d;
use bevy::render::RenderApp;
use bevy::render::mesh::{RenderMesh, RenderMeshBufferInfo};
use bevy::render::render_asset::RenderAssets;
use bevy::render::render_resource::{PollType, TextureUsages};
use bevy::render::renderer::RenderDevice;
use bevy::render::texture::GpuImage;

use crate::shown::{FRAME, Shown};
use crate::systems::Systems;

/// How many frames are timed, which is four seconds of the game.
const TIMED: usize = 240;

/// The sizes at which it is measured. The plan counts at the first one.
pub const SIZES: [[u32; 2]; 2] = [[2560, 1440], [1920, 1080]];

/// What a view costs, or may cost.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Numbers {
    /// How long a frame takes in milliseconds: the one in the middle, and that which only one of a hundred is slower than.
    pub frame: f64,
    pub slow: f64,
    /// How long of the first the program waits for the graphics card.
    pub card: f64,
    pub triangles: u64,
    pub drawn: u64,
    /// The memory of the textures that came with the town, in MiB.
    pub textures: f64,
}

/// What the plan allows: 60 frames in a second.
pub const MOST: Numbers = Numbers {
    frame: 16.6,
    slow: 16.6,
    card: 16.6,
    triangles: 1_000_000,
    drawn: 2_000,
    textures: 700.0,
};

/// The textures of the graphics card. Those that are there before a game begins are not the town's.
pub fn textures(shown: &mut Shown) -> BTreeSet<AssetId<Texture>> {
    let world = shown.app.sub_app(RenderApp).world();
    let images = world.resource::<RenderAssets<GpuImage>>();
    images.iter().map(|(id, _)| id).collect()
}

/// Measures what is seen now, and what each system takes when somebody listens to them. `before` has the textures that do not
/// count.
pub fn measure(shown: &mut Shown, before: &BTreeSet<AssetId<Texture>>) -> (Numbers, Systems) {
    let mut systems = Systems::default();
    shown.draws(true);
    shown.passes(FRAME);
    let (mut frames, mut waits) = (Vec::new(), Vec::new());
    // The first ones make what is kept afterwards.
    for number in 0..TIMED + 30 {
        let listens = (number >= 30).then(Systems::begins).flatten();
        let begins = Instant::now();
        shown.app.update();
        let given = Instant::now();
        if let Some(began) = listens {
            systems.ends(began);
        }
        let card = shown.app.sub_app(RenderApp).world();
        let card = card.resource::<RenderDevice>();
        card.poll(PollType::wait_indefinitely())
            .expect("the graphics card finishes its work");
        if number >= 30 {
            frames.push(begins.elapsed().as_secs_f64() * 1000.0);
            waits.push(given.elapsed().as_secs_f64() * 1000.0);
        }
    }
    let (triangles, drawn) = seen(shown);
    shown.draws(false);
    let numbers = Numbers {
        frame: at(&mut frames, 50),
        slow: at(&mut frames, 99),
        card: at(&mut waits, 50),
        triangles,
        drawn,
        textures: memory(shown.app.sub_app(RenderApp).world(), before),
    };
    (numbers, systems)
}

/// The time that this part of a hundred does not pass.
fn at(times: &mut [f64], part: usize) -> f64 {
    times.sort_by(f64::total_cmp);
    times[(times.len() * part / 100).min(times.len() - 1)]
}

/// The triangles and the objects that the camera sees.
fn seen(shown: &mut Shown) -> (u64, u64) {
    let world = shown.app.world_mut();
    let mut eyes = world.query_filtered::<&VisibleEntities, With<Camera3d>>();
    let entities = eyes
        .iter(world)
        .flat_map(|seen| seen.get(TypeId::of::<Mesh3d>()));
    let meshes: Vec<_> = entities
        .filter_map(|entity| Some(world.get::<Mesh3d>(*entity)?.id()))
        .collect();
    let drawn = shown.app.sub_app(RenderApp).world();
    let drawn = drawn.resource::<RenderAssets<RenderMesh>>();
    let corners = |mesh: &RenderMesh| match mesh.buffer_info {
        RenderMeshBufferInfo::Indexed { count, .. } => count,
        RenderMeshBufferInfo::NonIndexed => mesh.vertex_count,
    };
    let triangles = meshes.iter().filter_map(|mesh| drawn.get(*mesh));
    let triangles = triangles.map(|mesh| u64::from(corners(mesh) / 3)).sum();
    (triangles, meshes.len().try_into().unwrap_or(u64::MAX))
}

/// The memory of the textures that came since then, with all their sizes, in MiB.
fn memory(world: &World, before: &BTreeSet<AssetId<Texture>>) -> f64 {
    let images = world.resource::<RenderAssets<GpuImage>>();
    let of_the_town = |(id, image): &(AssetId<Texture>, &GpuImage)| {
        let usage = image.texture_descriptor.usage;
        !before.contains(id) && !usage.contains(TextureUsages::RENDER_ATTACHMENT)
    };
    let bytes = images.iter().filter(of_the_town).map(|(_, image)| {
        let texture = &image.texture_descriptor;
        let (wide, high) = texture.format.block_dimensions();
        let block = texture.format.block_copy_size(None).unwrap_or(0);
        let levels = (0..texture.mip_level_count).map(|level| {
            let size = texture.size.mip_level_size(level, texture.dimension);
            let blocks = size.width.div_ceil(wide) * size.height.div_ceil(high);
            u64::from(blocks * block * size.depth_or_array_layers)
        });
        levels.sum::<u64>()
    });
    #[expect(clippy::cast_precision_loss, reason = "a few GiB at most")]
    let bytes = bytes.sum::<u64>() as f64;
    bytes / f64::from(1 << 20)
}

impl Numbers {
    /// A row of the table.
    fn row(&self, name: &str) -> String {
        format!(
            "| {name} | {:.1} | {:.1} | {:.1} | {} | {} | {:.0} |",
            self.frame,
            self.slow,
            self.card,
            thousands(self.triangles),
            thousands(self.drawn),
            self.textures
        )
    }

    /// What is more than the plan allows.
    fn over(&self) -> Vec<&'static str> {
        let all = [
            ("the time of a frame", self.frame > MOST.frame),
            ("the triangles", self.triangles > MOST.triangles),
            ("the drawn objects", self.drawn > MOST.drawn),
            ("the memory of the textures", self.textures > MOST.textures),
        ];
        let over = all.into_iter().filter(|(_, is_over)| *is_over);
        over.map(|(name, _)| name).collect()
    }
}

/// A number with a comma after its thousands.
fn thousands(number: u64) -> String {
    let digits = number.to_string();
    let mut text = String::new();
    for (place, digit) in digits.chars().enumerate() {
        if place > 0 && (digits.len() - place).is_multiple_of(3) {
            text.push(',');
        }
        text.push(digit);
    }
    text
}

/// The table of all views at one size, as a page of the plan has it, and below it what is over.
pub fn table([width, height]: [u32; 2], quality: &str, all: &[(String, Numbers)]) -> String {
    let mut lines = vec![
        format!("At {width}x{height} with the quality {quality}:"),
        String::new(),
        "| View | A frame, ms | One of a hundred, ms | Of it the card, ms | Triangles | Drawn objects | Textures, MiB |".to_owned(),
        "| --- | --- | --- | --- | --- | --- | --- |".to_owned(),
    ];
    lines.extend(all.iter().map(|(name, numbers)| numbers.row(name)));
    lines.push(MOST.row("**The most**"));
    lines.push(String::new());
    for (name, numbers) in all {
        let over = numbers.over();
        if !over.is_empty() {
            lines.push(format!("{name}: too much are {}.", over.join(", ")));
        }
    }
    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_table_has_each_view_beside_the_most_and_says_what_is_over() {
        let well = Numbers {
            triangles: 1_234_567,
            drawn: 90,
            ..MOST
        };
        let table = table([1920, 1080], "high", &[("well".to_owned(), well)]);
        assert!(table.contains("| well | 16.6 | 16.6 | 16.6 | 1,234,567 | 90 | 700 |"));
        assert!(table.contains("| **The most** | 16.6 | 16.6 | 16.6 | 1,000,000 | 2,000 | 700 |"));
        assert!(
            table.ends_with("well: too much are the triangles."),
            "{table}"
        );
    }
}
