// SPDX-License-Identifier: GPL-3.0-only

//! What the views cost, beside what the plan of the town allows (`docs/design/demo-town.md`).
//!
//! What is counted is what the camera of the picture sees: a thing behind it costs nothing here, and neither does what is drawn
//! once more for a shadow. The time holds all of it.
//!
//! It is timed in two ways. First the game, the drawing and the graphics card come one after the other, and each has its own time. Then
//! they work beside each other, as in a window, and that is how long a frame takes.

use std::any::TypeId;
use std::collections::BTreeSet;
use std::time::{Duration, Instant};

use bevy::app::App;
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
use nvengine_render_wgpu::{draw_after_the_game, draw_beside_the_game};

use crate::shown::{FRAME, Shown};
use crate::systems::Systems;

/// How much of the game passes in a frame that is timed. 500 frames in a second are the aim, so most of them have no tick.
const PASSES: Duration = Duration::from_millis(2);
/// How many frames are timed in each way, which is a second of the game.
const TIMED: usize = 500;
/// So many come before them, and make what is kept afterwards.
const FIRST: usize = 30;

/// What a frame may take on the small machine of the plan, with a chip that draws beside the processor, in milliseconds.
const ON_A_SMALL_MACHINE: f64 = 16.6;

/// The sizes at which it is measured. The plan counts at the first one.
pub const SIZES: [[u32; 2]; 2] = [[2560, 1440], [1920, 1080]];

/// What a view costs, or may cost.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Numbers {
    /// How long a frame takes in milliseconds, when all three work beside each other: the one in the middle, and that which only one
    /// of a hundred is slower than.
    pub frame: f64,
    pub slow: f64,
    /// How long each takes by itself: the game, the drawing by the processor, and what the graphics card still has to do then.
    pub game: f64,
    pub drawing: f64,
    pub card: f64,
    pub triangles: u64,
    pub drawn: u64,
    /// The memory of the textures that came with the town, in MiB.
    pub textures: f64,
}

/// What the plan allows on a Radeon RX 7900 XTX with a Ryzen 7 5800X3D at 1920 by 1080: 500 frames in a second. The game, the
/// drawing and the card work beside each other, so each has all of that time.
pub const MOST: Numbers = Numbers {
    frame: 2.0,
    slow: 3.0,
    game: 2.0,
    drawing: 2.0,
    card: 2.0,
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
    shown.passes(PASSES);
    let [mut games, mut drawings, mut cards] = [const { Vec::new() }; 3];
    for number in 0..FIRST + TIMED {
        let listens = (number >= FIRST).then(Systems::begins).flatten();
        let took = in_turn(&mut shown.app, || {
            if let Some(began) = listens {
                systems.ends(began);
            }
        });
        if number >= FIRST {
            for (times, took) in [&mut games, &mut drawings, &mut cards]
                .into_iter()
                .zip(took)
            {
                times.push(took);
            }
        }
    }
    let (triangles, drawn) = seen(shown);
    let textures = memory(shown.app.sub_app(RenderApp).world(), before);
    draw_beside_the_game(&mut shown.app);
    let mut frames = Vec::new();
    for number in 0..FIRST + TIMED {
        let begins = Instant::now();
        shown.app.update();
        if number >= FIRST {
            frames.push(milliseconds(begins));
        }
    }
    draw_after_the_game(&mut shown.app);
    shown.draws(false);
    shown.passes(FRAME);
    let numbers = Numbers {
        frame: at(&mut frames, 50),
        slow: at(&mut frames, 99),
        game: at(&mut games, 50),
        drawing: at(&mut drawings, 50),
        card: at(&mut cards, 50),
        triangles,
        drawn,
        textures,
    };
    (numbers, systems)
}

/// One frame of an app that draws after the game, as `App::update` does it: how long the game takes, the drawing after it, and the
/// card until it is done with all. The processor is done when `is_given` is called.
fn in_turn(app: &mut App, is_given: impl FnOnce()) -> [f64; 3] {
    let begins = Instant::now();
    let parts = app.sub_apps_mut();
    parts.main.run_default_schedule();
    let game = milliseconds(begins);
    let played = Instant::now();
    for part in parts.sub_apps.values_mut() {
        part.extract(parts.main.world_mut());
        part.update();
    }
    parts.main.world_mut().clear_trackers();
    let drawing = milliseconds(played);
    let given = Instant::now();
    is_given();
    let card = app.sub_app(RenderApp).world().resource::<RenderDevice>();
    card.poll(PollType::wait_indefinitely())
        .expect("the graphics card finishes its work");
    [game, drawing, milliseconds(given)]
}

fn milliseconds(since: Instant) -> f64 {
    since.elapsed().as_secs_f64() * 1000.0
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
            "| {name} | {:.1} | {:.1} | {:.1} | {:.1} | {:.1} | {} | {} | {:.0} |",
            self.frame,
            self.slow,
            self.game,
            self.drawing,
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
            ("the slowest frames", self.slow > MOST.slow),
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
        "| View | A frame, ms | One of a hundred, ms | The game, ms | Drawing, ms | The card, ms | Triangles | Drawn objects | Textures, MiB |".to_owned(),
        "| --- | --- | --- | --- | --- | --- | --- | --- | --- |".to_owned(),
    ];
    lines.extend(all.iter().map(|(name, numbers)| numbers.row(name)));
    lines.push(MOST.row("**The most**"));
    lines.push(String::new());
    lines.push(format!(
        "The most is meant for a Radeon RX 7900 XTX with a Ryzen 7 5800X3D at 1920x1080. A small machine may take {ON_A_SMALL_MACHINE} ms for a frame."
    ));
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
        assert!(table.contains("| well | 2.0 | 3.0 | 2.0 | 2.0 | 2.0 | 1,234,567 | 90 | 700 |"));
        assert!(
            table.contains(
                "| **The most** | 2.0 | 3.0 | 2.0 | 2.0 | 2.0 | 1,000,000 | 2,000 | 700 |"
            )
        );
        assert!(
            table.ends_with("well: too much are the triangles."),
            "{table}"
        );
    }
}
