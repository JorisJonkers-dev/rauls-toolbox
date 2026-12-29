// SPDX-License-Identifier: GPL-3.0-only

//! Glass, smoke and flames before three walls. Each pixel is compared with what their numbers make of it, or their light.
//!
//! Joins the seam with the renderer of Bevy, because no function says what a graphics card mixes.

use std::f32::consts::FRAC_PI_2;
use std::process::ExitCode;

use bevy::app::{App, Plugin, Update};
use bevy::asset::{Asset, Assets, Handle, embedded_asset};
use bevy::camera::{Hdr, MainPassResolutionOverride};
use bevy::ecs::entity::Entity;
use bevy::ecs::query::With;
use bevy::ecs::resource::Resource;
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::system::{Res, ResMut};
use bevy::material::AlphaMode;
use bevy::math::{UVec2, Vec2, Vec3, Vec4};
use bevy::mesh::{Mesh, Mesh3d, MeshVertexBufferLayoutRef};
use bevy::pbr::{Material, MaterialPipeline, MaterialPipelineKey, MaterialPlugin, MeshMaterial3d};
use bevy::reflect::TypePath;
use bevy::render::RenderApp;
use bevy::render::camera::ExtractedCamera;
use bevy::render::render_resource::{
    AsBindGroup, RenderPipelineDescriptor, SpecializedMeshPipelineError,
};
use bevy::render::storage::ShaderBuffer;
use bevy::render::view::Msaa;
use bevy::shader::ShaderRef;
use bevy::shape::Rectangle;
use bevy::transform::components::Transform;
use nvengine_render::CameraState;
use nvengine_wgpu_seam::alone::{self, SIDE};
use nvengine_wgpu_seam::{PartSystems, SceneCamera, ViewBuffer, ViewValues, mixture, own_light};

/// The numbers of the three walls, from the left to the right.
const WALLS: [f32; 3] = [0.0, 0.5, 1.0];

/// What a card is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Kind {
    /// It is mixed with what is behind it.
    Glass,
    /// It is added to that.
    Flame,
    /// It hides that, and shines.
    Lamp,
    /// It hides that.
    Wall,
}

/// A card with its numbers for red, green and blue, and an alpha.
type Look = (Kind, [f32; 3], f32);

/// The numbers of a flame.
const FIRE: [f32; 3] = [0.5, 0.2, 0.05];
/// Those of a lamp.
const LAMP: [f32; 3] = [0.3, 0.7, 0.4];

const fn grey(number: f32) -> [f32; 3] {
    [number; 3]
}

/// The cards of each row, from the farthest to the nearest.
const ROWS: [&[Look]; 9] = [
    &[(Kind::Glass, grey(1.0), 0.1)],
    &[(Kind::Glass, grey(1.0), 0.5)],
    &[(Kind::Glass, grey(1.0), 0.9)],
    &[
        (Kind::Glass, [0.8, 0.7, 0.1], 0.3),
        (Kind::Glass, grey(0.2), 0.3),
    ],
    &[(Kind::Flame, FIRE, 1.0)],
    &[(Kind::Flame, FIRE, 0.5), (Kind::Flame, FIRE, 0.3)],
    &[(Kind::Lamp, LAMP, 1.0)],
    &[(Kind::Lamp, LAMP, 1.0), (Kind::Flame, LAMP, 0.4)],
    // Black smoke takes from everything alike, so the light behind it keeps its colour.
    &[(Kind::Lamp, LAMP, 1.0), (Kind::Glass, grey(0.0), 0.5)],
];

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
#[bind_group_data(Kind)]
struct Card {
    #[storage(0, read_only)]
    values: Handle<ShaderBuffer>,
    #[uniform(1)]
    number: Vec4,
    kind: Kind,
}

impl From<&Card> for Kind {
    fn from(card: &Card) -> Self {
        card.kind
    }
}

impl Material for Card {
    fn fragment_shader() -> ShaderRef {
        "embedded://mixture/card.wesl".into()
    }

    fn alpha_mode(&self) -> AlphaMode {
        match self.kind {
            Kind::Glass | Kind::Flame => AlphaMode::Blend,
            Kind::Lamp | Kind::Wall => AlphaMode::Opaque,
        }
    }

    fn enable_prepass() -> bool {
        false
    }

    fn specialize(
        _: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _: &MeshVertexBufferLayoutRef,
        key: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        let kind = key.bind_group_data;
        if let Some(fragment) = &mut descriptor.fragment {
            fragment.shader_defs.extend(match kind {
                Kind::Glass => None,
                Kind::Flame => Some("FLAME".into()),
                Kind::Lamp => Some("LAMP".into()),
                Kind::Wall => Some("WALL".into()),
            });
            for target in fragment.targets.iter_mut().flatten() {
                if kind == Kind::Flame {
                    target.blend = Some(own_light::ADDED);
                }
            }
        }
        mixture::draw(descriptor, key.mesh_key);
        Ok(())
    }
}

/// Whether what shines adds its light.
#[derive(Resource, Clone, Copy, PartialEq, Eq)]
struct AddsLight(bool);

struct Cards;

impl Plugin for Cards {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "tests", "card.wesl");
        app.add_plugins(MaterialPlugin::<Card>::default())
            .insert_resource(AddsLight(false))
            .add_systems(Update, choose.in_set(PartSystems));
    }
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]
fn choose(adds_light: Res<'_, AddsLight>, mut values: ResMut<'_, ViewValues>) {
    values.adds_light = adds_light.0;
}

fn to_light(number: f32) -> f32 {
    if number <= 0.04045 {
        number / 12.92
    } else {
        ((number + 0.055) / 1.055).powf(2.4)
    }
}

fn to_number(light: f32) -> f32 {
    if light <= 0.003_130_8 {
        light * 12.92
    } else {
        1.055 * light.powf(1.0 / 2.4) - 0.055
    }
}

/// What the graphics card mixes, and what it adds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mixes {
    Numbers,
    /// Numbers, to which light is added.
    NumbersAndLight,
    Light,
}

impl Mixes {
    /// The number that a screen shows for these cards before a wall, for one of the three colours.
    fn shows(self, wall: f32, cards: &[Look], colour: usize) -> f32 {
        // What is seen through, and the light that is added to it.
        let mut below = if self == Self::Light {
            to_light(wall)
        } else {
            wall
        };
        let mut own = 0.0;
        for &(kind, numbers, alpha) in cards {
            let number = numbers[colour];
            let light = to_light(number);
            let part = if self == Self::Light { light } else { number };
            match (kind, self) {
                (Kind::Glass, _) => {
                    below = below * (1.0 - alpha) + part * alpha;
                    own *= 1.0 - alpha;
                }
                (Kind::Flame, Self::NumbersAndLight) => own += light * alpha,
                (Kind::Flame, _) => below += part * alpha,
                (Kind::Lamp, Self::NumbersAndLight) => (below, own) = (0.0, light),
                (Kind::Lamp | Kind::Wall, _) => below = part,
            }
        }
        let light = if self == Self::Light {
            below
        } else {
            to_light(below)
        };
        to_number((light + own).min(1.0))
    }
}

struct Shown {
    app: App,
    camera: Entity,
    cards: Vec<Entity>,
}

impl Shown {
    fn new() -> Self {
        let mut app = alone::app();
        app.add_plugins(Cards);
        app.finish();
        app.cleanup();
        app.insert_resource(CameraState {
            place: Vec3::ZERO,
            field_of_view: FRAC_PI_2,
            ..CameraState::default()
        });
        app.update();
        let world = app.world_mut();
        let mut cameras = world.query_filtered::<Entity, With<SceneCamera>>();
        let camera = cameras.single(world).unwrap();
        let mut shown = Self {
            app,
            camera,
            cards: Vec::new(),
        };
        for (column, wall) in WALLS.into_iter().enumerate() {
            let middle = Vec2::new(middle(column, WALLS.len()), 0.0);
            shown.put(
                (Kind::Wall, grey(wall), 1.0),
                middle,
                Vec2::new(0.7, 2.0),
                10.0,
            );
        }
        shown
    }

    /// Puts a card before the camera. Its middle and its sides are parts of half the picture.
    fn put(
        &mut self,
        (kind, numbers, alpha): Look,
        middle: Vec2,
        sides: Vec2,
        away: f32,
    ) -> Entity {
        let world = self.app.world_mut();
        let values = world.resource::<ViewBuffer>().0.clone();
        let material = world.resource_mut::<Assets<Card>>().into_inner().add(Card {
            values,
            number: Vec3::from(numbers).extend(alpha),
            kind,
        });
        let mesh = Mesh::from(Rectangle::from_size(sides * away));
        let mesh = world.resource_mut::<Assets<Mesh>>().add(mesh);
        let place = Transform::from_translation((middle * away).extend(-away));
        world
            .spawn((Mesh3d(mesh), MeshMaterial3d(material), place))
            .id()
    }

    /// Puts a card of each row before each wall, from the farthest to the nearest.
    fn fill(&mut self) {
        for (row, cards) in ROWS.into_iter().enumerate() {
            for column in 0..WALLS.len() {
                let middle = Vec2::new(middle(column, WALLS.len()), -middle(row, ROWS.len()));
                for (away, look) in [5.0, 4.0].into_iter().zip(cards) {
                    let card = self.put(*look, middle, Vec2::new(0.4, 0.15), away);
                    self.cards.push(card);
                }
            }
        }
    }

    fn empty(&mut self) {
        for card in self.cards.drain(..) {
            self.app.world_mut().despawn(card);
        }
    }

    /// Each card before each wall has the number that it has to have, in a picture with so many pixels along a side.
    fn is(&mut self, what: &str, mixes: Mixes, side: usize) {
        self.app
            .insert_resource(AddsLight(mixes == Mixes::NumbersAndLight));
        self.fill();
        let picture = alone::picture(&mut self.app);
        let at = |column: usize, row: usize| {
            let part = |number, of| (2 * number + 1) * side / (2 * of);
            picture[part(row, ROWS.len()) * SIDE as usize + part(column, WALLS.len())]
        };
        for (row, cards) in ROWS.into_iter().enumerate() {
            for (column, wall) in WALLS.into_iter().enumerate() {
                let seen = at(column, row);
                let want = [0, 1, 2].map(|colour| 255.0 * mixes.shows(wall, cards, colour));
                let away = |colour: usize| (f32::from(seen[colour]) - want[colour]).abs();
                assert!(
                    (0..3).all(|colour| away(colour) <= 2.0),
                    "{what}: {seen:?} and not {want:?} for {cards:?} before {wall}"
                );
                // The mark of a flame is not seen in the finished picture.
                assert_eq!(seen[3], u8::MAX, "{what}: {cards:?} before {wall}");
            }
        }
        self.empty();
    }

    /// The scene has so many pixels along a side, in the corner of the picture.
    fn draws(&mut self, side: Option<u32>) {
        let world = self.app.sub_app_mut(RenderApp).world_mut();
        let mut cameras = world.query_filtered::<Entity, With<ExtractedCamera>>();
        let camera = cameras.single(world).unwrap();
        let mut camera = world.entity_mut(camera);
        if let Some(side) = side {
            camera.insert(MainPassResolutionOverride(UVec2::splat(side)));
        } else {
            camera.remove::<MainPassResolutionOverride>();
        }
    }
}

/// The middle of one of so many equal parts of a line from -1 to 1.
#[expect(clippy::cast_precision_loss, reason = "there are few of them")]
fn middle(number: usize, of: usize) -> f32 {
    (number as f32 + 0.5) / of as f32 * 2.0 - 1.0
}

/// How far the hue of a pixel is on the way from its brightest colour to the second one: 0 is that colour alone, and 1 both alike.
fn hue([red, green, blue]: [f32; 3]) -> f32 {
    let [most, least] = [red.max(green).max(blue), red.min(green).min(blue)];
    (red + green + blue - most - 2.0 * least) / (most - least)
}

impl Shown {
    /// Two flames behind each other are brighter than a single one. Fire gets a yellow heart then, and every other hue stays.
    fn has_yellow_hearts(&mut self) {
        /// Orange, yellow, green and blue.
        const FLAMES: [[f32; 3]; 4] = [
            [0.70, 0.46, 0.10],
            [0.70, 0.62, 0.10],
            [0.42, 0.70, 0.10],
            [0.10, 0.42, 0.70],
        ];
        self.app.insert_resource(AddsLight(true));
        for (which, numbers) in FLAMES.into_iter().enumerate() {
            let at = Vec2::new(middle(0, WALLS.len()), 0.0);
            for away in [5.0, 4.0] {
                let card = self.put((Kind::Flame, numbers, 1.0), at, Vec2::splat(0.2), away);
                self.cards.push(card);
            }
            let picture = alone::picture(&mut self.app);
            let side = SIDE as usize;
            let [red, green, blue, _] = picture[side / 2 * side + side / 6].map(f32::from);
            let is = [red, green, blue];
            let was = numbers.map(|number| 255.0 * to_number(2.0 * to_light(number)));
            let brightest = |[red, green, blue]: [f32; 3]| red.max(green).max(blue);
            assert!(
                (brightest(is) - brightest(was)).abs() <= 2.0,
                "{is:?} {was:?}"
            );
            if which == 0 {
                assert!(green > was[1] + 8.0 && hue(is) < 0.66, "{is:?} {was:?}");
            } else {
                assert!((hue(is) - hue(was)).abs() < 0.02, "{is:?} {was:?}");
            }
            self.empty();
        }
    }

    /// A marked flame of another colour before a sky that is brighter than white keeps its colour and its strength, because the
    /// numbers of the sky before it are kept as they are and not cut off at white.
    fn keeps_its_colour_before_a_bright_sky(&mut self) {
        let sky = [2.0, 0.5, 0.25];
        let light = [0.1, 0.4, 0.2];
        self.app.insert_resource(AddsLight(true));
        // It comes before the walls of the rows, so that it alone is behind the flame.
        let wall = self.put((Kind::Wall, sky, 1.0), Vec2::ZERO, Vec2::splat(2.0), 9.0);
        self.cards.push(wall);
        let flame = self.put(
            (Kind::Flame, light.map(to_number), 1.0),
            Vec2::ZERO,
            Vec2::splat(0.2),
            4.0,
        );
        self.cards.push(flame);
        let picture = alone::picture(&mut self.app);
        let side = SIDE as usize;
        let seen = picture[side / 2 * side + side / 2];
        let want = [0, 1, 2].map(|colour| {
            let both = to_light(sky[colour]) + light[colour];
            255.0 * to_number(both).min(1.0)
        });
        assert!(
            (0..3).all(|colour| (f32::from(seen[colour]) - want[colour]).abs() <= 2.0),
            "{seen:?} and not {want:?}"
        );
        assert_eq!(seen[3], u8::MAX, "the mark of the flame is gone");
        self.empty();
    }
}

fn numbers_are_mixed() {
    let mut shown = Shown::new();
    let whole = SIDE as usize;
    let _ = alone::picture(&mut shown.app);
    shown.is("without Hdr", Mixes::Light, whole);

    shown.app.world_mut().entity_mut(shown.camera).insert(Hdr);
    let walls = alone::picture(&mut shown.app);
    shown.is("with Hdr", Mixes::Numbers, whole);
    shown.is("flames add light", Mixes::NumbersAndLight, whole);
    shown.has_yellow_hearts();
    shown.keeps_its_colour_before_a_bright_sky();
    assert_eq!(alone::picture(&mut shown.app), walls, "without a card");

    shown.draws(Some(SIDE / 2));
    shown.is("in half the size", Mixes::Numbers, whole / 2);
    shown.is("light in half the size", Mixes::NumbersAndLight, whole / 2);
    shown.draws(None);

    let camera = shown.camera;
    let mut camera = shown.app.world_mut().entity_mut(camera);
    camera.insert(Msaa::Sample4);
    shown.is("with four samples", Mixes::Light, whole);
}

fn main() -> ExitCode {
    let name = "drawn::what_is_seen_through_is_mixed_by_its_numbers";
    alone::main(name, numbers_are_mixed)
}
