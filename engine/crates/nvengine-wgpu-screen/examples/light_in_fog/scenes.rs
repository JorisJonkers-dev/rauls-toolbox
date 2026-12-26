// SPDX-License-Identifier: GPL-3.0-only

//! The six scenes: blocks and boxes of fog that stand high above the made-up land, so that nothing else throws a shadow there.

use std::f32::consts::PI;

use bevy::asset::Assets;
use bevy::color::{Color, LinearRgba};
use bevy::ecs::entity::Entity;
use bevy::ecs::world::World;
use bevy::math::{Quat, Vec3};
use bevy::mesh::{Mesh, Mesh3d};
use bevy::pbr::{MeshMaterial3d, StandardMaterial};
use bevy::shape::Cuboid;
use bevy::transform::components::Transform;
use nvengine_wgpu_screen::air::FogBox;

/// Where the middle of every scene is.
const HIGH: Vec3 = Vec3::new(0.0, 300.0, 0.0);

/// The colours of dust and of fog. All light is linear.
const DUST: Vec3 = Vec3::new(0.9, 0.78, 0.6);
const FOG: Vec3 = Vec3::new(0.95, 0.97, 1.0);

/// One view at one time of the day.
pub struct Scene {
    pub name: &'static str,
    pub about: &'static str,
    /// The hour and the minute.
    pub at: (u8, u8),
    /// How far the camera turns to the right from one picture to the next, in degrees.
    pub turns: f32,
    /// Puts what is in the scene into the world, gives every entity of it, and says where the camera is and where it looks.
    /// It gets the direction of the sun.
    pub build: fn(&mut World, Vec3) -> (Vec<Entity>, Transform),
}

pub const SCENES: [Scene; 6] = [
    Scene {
        name: "roof",
        about: "beams through a broken roof",
        at: (14, 0),
        turns: 0.0,
        build: roof,
    },
    Scene {
        name: "gap",
        about: "a gap between two walls",
        at: (15, 0),
        turns: 0.0,
        build: gap,
    },
    Scene {
        name: "sunrise",
        about: "a bank of fog at sunrise",
        at: (7, 30),
        turns: 0.0,
        build: sunrise,
    },
    Scene {
        name: "haze",
        about: "a wide thin haze between trees",
        at: (15, 30),
        turns: 0.0,
        build: haze,
    },
    Scene {
        name: "turning",
        about: "the broken roof, from a camera that turns",
        at: (14, 0),
        turns: 1.5,
        build: roof,
    },
    Scene {
        name: "shack",
        about: "a dark shack in a bank of fog, with the sun on its other side",
        at: (15, 0),
        turns: 0.0,
        build: shack,
    },
];

/// Blocks that become one model: the middle and the half of the sides of each, and how it is turned.
#[derive(Default)]
struct Blocks(Vec<(Transform, Vec3)>);

impl Blocks {
    fn add(&mut self, middle: [f32; 3], half: [f32; 3]) {
        self.turned(middle, half, Quat::IDENTITY);
    }

    fn turned(&mut self, middle: [f32; 3], half: [f32; 3], turn: Quat) {
        let place = Transform::from_translation(HIGH + Vec3::from(middle)).with_rotation(turn);
        self.0.push((place, half.into()));
    }

    fn spawn(self, world: &mut World, colour: [f32; 3]) -> Entity {
        let blocks = self.0.into_iter();
        let mut blocks = blocks
            .map(|(place, half)| Mesh::from(Cuboid::from_size(half * 2.0)).transformed_by(place));
        let mut all = blocks.next().expect("a scene has blocks");
        for block in blocks {
            all.merge(&block).expect("all blocks are alike");
        }
        let shape = Mesh3d(world.resource_mut::<Assets<Mesh>>().add(all));
        let [red, green, blue] = colour;
        let dull = StandardMaterial {
            base_color: Color::from(LinearRgba::rgb(red, green, blue)),
            perceptual_roughness: 1.0,
            reflectance: 0.0,
            ..StandardMaterial::default()
        };
        let dull = world.resource_mut::<Assets<StandardMaterial>>().add(dull);
        world.spawn((shape, MeshMaterial3d(dull))).id()
    }
}

/// Numbers from 0 to 1 that look like chance and are the same in every run.
struct Chance(u32);

impl Chance {
    fn next(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        f32::from(u16::try_from(self.0 >> 16).expect("it has 16 bits")) / 65_536.0
    }

    fn between(&mut self, low: f32, high: f32) -> f32 {
        low + (high - low) * self.next()
    }
}

fn fog(world: &mut World, middle: [f32; 3], size: [f32; 3], density: f32, colour: Vec3) -> Entity {
    let fog = FogBox {
        place: HIGH + Vec3::from(middle),
        size: size.into(),
        density,
        colour,
    };
    world.spawn(fog).id()
}

fn camera(place: [f32; 3], to: [f32; 3]) -> Transform {
    let [place, to] = [place, to].map(|place| HIGH + Vec3::from(place));
    Transform::from_translation(place).looking_at(to, Vec3::Y)
}

/// A room of 10 by 8 metres. Some planks of its roof are gone, and others are broken.
fn roof(world: &mut World, _: Vec3) -> (Vec<Entity>, Transform) {
    let mut chance = Chance(7);
    let mut walls = Blocks::default();
    walls.add([0.0, -0.1, 0.0], [5.2, 0.1, 4.2]);
    walls.add([0.0, 1.5, -4.1], [5.2, 1.5, 0.1]);
    walls.add([0.0, 1.5, 4.1], [5.2, 1.5, 0.1]);
    walls.add([-5.1, 1.5, 0.0], [0.1, 1.5, 4.2]);
    walls.add([5.1, 1.5, 0.0], [0.1, 1.5, 4.2]);
    let mut wood = Blocks::default();
    // One plank from its northern to its southern end.
    let mut plank = |x: f32, north: f32, south: f32| {
        let middle = f32::midpoint(north, south);
        wood.add([x, 3.03, middle], [0.12, 0.03, south - middle]);
    };
    for number in 0..42_u8 {
        let x = f32::from(number) * 0.25 - 5.125;
        match number % 7 {
            2 => {}
            4 => {
                let hole = chance.between(-3.0, 2.0);
                plank(x, -4.2, hole);
                plank(x, hole + chance.between(0.6, 1.4), 4.2);
            }
            _ => plank(x, -4.2, 4.2),
        }
    }
    for z in [-2.0, 2.0] {
        wood.add([0.0, 2.85, z], [5.0, 0.1, 0.08]);
    }
    wood.add([-1.5, 0.45, 1.5], [0.6, 0.45, 0.45]);
    wood.turned([1.8, 0.4, 1.9], [0.4, 0.4, 0.4], Quat::from_rotation_y(0.5));
    let all = vec![
        walls.spawn(world, [0.3, 0.27, 0.22]),
        wood.spawn(world, [0.2, 0.12, 0.06]),
        fog(world, [0.0, 1.5, 0.0], [10.0, 3.0, 8.0], 0.08, DUST),
    ];
    (all, camera([3.8, 1.6, -3.4], [-2.6, 1.5, 3.0]))
}

/// A shack without a window but with an open door stands in a bank of fog.
fn shack(world: &mut World, sun: Vec3) -> (Vec<Entity>, Transform) {
    let ahead = Vec3::new(sun.x, 0.0, sun.z).normalize();
    let turn = Transform::default().looking_to(ahead, Vec3::Y).rotation;
    let mut walls = Blocks::default();
    let mut wall = |middle: Vec3, half: [f32; 3]| {
        walls.turned((turn * middle).to_array(), half, turn);
    };
    wall(Vec3::new(0.0, -0.1, 0.0), [20.0, 0.1, 20.0]);
    wall(Vec3::new(0.0, 3.1, 0.0), [4.2, 0.1, 5.2]);
    wall(Vec3::new(0.0, 1.5, 5.1), [4.2, 1.5, 0.1]);
    wall(Vec3::new(-4.1, 1.5, 0.0), [0.1, 1.5, 5.2]);
    wall(Vec3::new(4.1, 1.5, 0.0), [0.1, 1.5, 5.2]);
    wall(Vec3::new(-1.6, 1.5, -5.1), [2.6, 1.5, 0.1]);
    wall(Vec3::new(3.1, 1.5, -5.1), [1.1, 1.5, 0.1]);
    let all = vec![
        walls.spawn(world, [0.3, 0.27, 0.22]),
        fog(world, [0.0, 2.0, 0.0], [40.0, 4.0, 40.0], 0.05, FOG),
    ];
    let eye = turn * Vec3::new(2.0, 1.6, 3.5);
    let to = turn * Vec3::new(-1.5, 1.4, -5.0);
    (all, camera(eye.to_array(), to.to_array()))
}

/// The camera looks across a beam between two walls, in which a post stands.
fn gap(world: &mut World, sun: Vec3) -> (Vec<Entity>, Transform) {
    let across = sun.cross(Vec3::Y).normalize();
    let up = across.cross(sun).normalize();
    let turned = Transform::default().looking_to(sun, up).rotation;
    let mut walls = Blocks::default();
    for (side, half) in [(-6.0, 4.4), (0.0, 0.35), (6.0, 4.4)] {
        let middle = up * 14.0 + sun * 9.0 + across * side;
        walls.turned(middle.to_array(), [half, 6.0, 0.2], turned);
    }
    let all = vec![
        walls.spawn(world, [0.3, 0.27, 0.22]),
        fog(world, (up * 14.0).to_array(), [7.0; 3], 0.2, DUST),
    ];
    let eye = Transform::from_translation(HIGH).looking_to(up + sun * 0.12, across);
    (all, eye)
}

/// Fog lies as high as a person on open ground, and posts, walls and a tree throw long shadows into it.
fn sunrise(world: &mut World, sun: Vec3) -> (Vec<Entity>, Transform) {
    let mut chance = Chance(3);
    let mut ground = Blocks::default();
    ground.add([0.0, -0.5, 0.0], [100.0, 0.5, 100.0]);
    let mut posts = Blocks::default();
    // The scene goes to where the sun comes up.
    let ahead = Vec3::new(sun.x, 0.0, sun.z).normalize();
    let side = ahead.cross(Vec3::Y);
    for number in 0..26_u8 {
        let far = 6.0 + f32::from(number) * 1.9;
        let at = ahead * far + side * chance.between(-0.45, 0.45) * far;
        let tall = chance.between(0.9, 2.2);
        posts.add([at.x, tall, at.z], [0.09, tall, 0.09]);
    }
    for (far, right) in [(30.0, -9.0), (42.0, 12.0)] {
        let at = ahead * far + side * right;
        let turn = Quat::from_rotation_y(far);
        posts.turned([at.x, 1.5, at.z], [3.0, 1.5, 0.15], turn);
    }
    let mut leaves = Blocks::default();
    tree(
        &mut leaves,
        &mut posts,
        &mut chance,
        ahead * 16.0 - side * 3.5,
    );
    let middle = ahead * 28.0 + Vec3::Y * 1.1;
    let all = vec![
        ground.spawn(world, [0.25, 0.2, 0.13]),
        posts.spawn(world, [0.15, 0.1, 0.06]),
        leaves.spawn(world, [0.08, 0.14, 0.04]),
        fog(world, middle.to_array(), [64.0, 2.2, 64.0], 0.05, FOG),
    ];
    let eye = Transform::from_translation(HIGH + Vec3::Y * 1.7);
    let to = ahead + side * 0.25 - Vec3::Y * 0.03;
    (all, eye.looking_to(to, Vec3::Y))
}

/// Trees with many small leaves stand in a haze, so that a look through it meets light and shadow many times.
fn haze(world: &mut World, sun: Vec3) -> (Vec<Entity>, Transform) {
    let mut chance = Chance(11);
    let mut ground = Blocks::default();
    ground.add([0.0, -0.5, 0.0], [100.0, 0.5, 100.0]);
    let (mut leaves, mut wood) = (Blocks::default(), Blocks::default());
    // The sun is on the left in front of the camera.
    let ahead = Quat::from_rotation_y(-0.9) * Vec3::new(sun.x, 0.0, sun.z).normalize();
    let side = ahead.cross(Vec3::Y);
    for number in 0..16_u8 {
        let far = 7.0 + f32::from(number) * 3.0;
        let right = if number % 2 == 0 { -0.3 } else { 0.32 } * far + chance.between(-1.5, 1.5);
        tree(
            &mut leaves,
            &mut wood,
            &mut chance,
            ahead * far + side * right,
        );
    }
    let all = vec![
        ground.spawn(world, [0.25, 0.2, 0.13]),
        wood.spawn(world, [0.15, 0.1, 0.06]),
        leaves.spawn(world, [0.08, 0.14, 0.04]),
        fog(world, [0.0, 12.0, 0.0], [120.0, 24.0, 120.0], 0.006, FOG),
    ];
    let eye = Transform::from_translation(HIGH + Vec3::Y * 1.7);
    (all, eye.looking_to(ahead + Vec3::Y * 0.12, Vec3::Y))
}

/// A trunk, and leaves in a ball around its upper end.
fn tree(leaves: &mut Blocks, wood: &mut Blocks, chance: &mut Chance, foot: Vec3) {
    wood.add([foot.x, 1.7, foot.z], [0.12, 1.7, 0.12]);
    for _ in 0..170 {
        let turn = Quat::from_rotation_y(chance.between(0.0, 2.0 * PI))
            * Quat::from_rotation_x(chance.between(0.0, 2.0 * PI));
        let out = turn * Vec3::Z * chance.between(0.4, 1.9);
        let at = foot + Vec3::Y * 4.3 + out;
        leaves.turned(at.to_array(), [0.16, 0.01, 0.1], turn);
    }
}
