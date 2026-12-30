// SPDX-License-Identifier: GPL-3.0-only

//! The maps of the sun's shadows take turns.
//!
//! The sun has three maps of its shadows, one for each distance from the camera, and drawing all three takes the card a quarter of
//! a frame. At 500 frames in a second nothing moves far between two of them. So a frame draws one map anew and keeps the other two,
//! and no map gets older than [`OLDEST`].
//!
//! A map that is kept is looked at with the numbers it was drawn with. So the shadow of what stands still is where it always was,
//! however the camera moves and turns. A map that no longer holds all that the camera sees is drawn at once.
//!
//! A camera with the mark [`SharesShadows`] draws no maps. It looks into those of the scene, as they are on the card from the last
//! frame, with the numbers of that frame.
//!
//! The turns are only taken while the picture is drawn beside the game
//! ([`draw_beside_the_game`](crate::draw_beside_the_game)), as in a window. At fewer than 200 frames in a second every frame draws all
//! three, and so does each picture of a check.

#![allow(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]

use std::time::Duration;

use bevy::app::{App, PostUpdate};
use bevy::camera::Projection;
use bevy::camera::visibility::CascadesVisibleEntities;
use bevy::ecs::entity::Entity;
use bevy::ecs::query::With;
use bevy::ecs::resource::Resource;
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::system::{Commands, Local, Query, Res, ResMut};
use bevy::light::cascade::Cascade;
use bevy::light::{CascadeShadowConfig, Cascades, DirectionalLight, SimulationLightSystems};
use bevy::math::{Affine3A, Mat4, Vec3A, Vec3Swizzles};
use bevy::pbr::{
    LightEntity, ShadowView, SkipGpuPreprocess, ViewLightEntities, ViewShadowBindings,
    prepare_lights,
};
use bevy::render::pipelined_rendering::RenderAppChannels;
use bevy::render::render_resource::TextureId;
use bevy::render::sync_world::RenderEntity;
use bevy::render::view::ExtractedView;
use bevy::render::{Extract, ExtractSchedule, Render, RenderApp, RenderSystems};
use bevy::time::{Real, Time};
use bevy::transform::components::GlobalTransform;
use nvengine_wgpu_seam::{SceneCamera, SceneSun, SharesShadows};

/// So old a map gets, the nearest first. In that time somebody who runs comes 3 cm further, and 5 cm in the two far ones, where a dot
/// of the map is 4 and 13 cm wide.
const OLDEST: [Duration; 3] = [
    Duration::from_millis(5),
    Duration::from_millis(10),
    Duration::from_millis(10),
];

/// Which maps four frames draw that follow each other, when each takes no more than so long. Every frame draws as many as the others,
/// because one that has more to do comes later than they.
const TURNS: [(Duration, [[bool; 3]; 4]); 2] = [
    (
        Duration::from_micros(2_500),
        [
            [true, false, false],
            [false, true, false],
            [true, false, false],
            [false, false, true],
        ],
    ),
    (
        Duration::from_micros(5_000),
        [
            [true, true, false],
            [true, false, true],
            [true, true, false],
            [true, false, true],
        ],
    ),
];

/// So many dots of a map around a place say whether it lies in the shadow. A map has to hold them too.
const AROUND: f32 = 6.0;
/// A map holds so much more along the light than the camera sees, in parts of its width. So it still holds everything when the
/// camera has turned a little.
const DEEPER: f32 = 0.05;

/// The maps as they were drawn last.
#[derive(Resource, Default)]
// state: presentation
struct Turns {
    maps: Vec<Map>,
    /// Which of them this frame keeps. Nothing when it draws all.
    kept: Vec<bool>,
    /// The numbers of the maps that the card has after this frame.
    on_card: Vec<Cascade>,
    /// How long a frame takes, in the middle.
    frame: Duration,
    /// The number of the frame.
    number: usize,
}

struct Map {
    cascade: Cascade,
    drawn: Duration,
}

/// Which maps the frame that is drawn keeps.
#[derive(Resource, Default)]
// state: presentation
struct Kept(Vec<bool>);

/// The cameras that look into the maps of the scene, in the render world.
#[derive(Resource, Default)]
// state: presentation
struct Guests(Vec<Entity>);

/// What the maps on the card hold.
#[derive(Default)]
struct Held {
    texture: Option<TextureId>,
    drawn: Vec<Option<Mat4>>,
}

/// Lets the maps take turns.
pub fn add(app: &mut App) {
    let turns = take_turns
        .after(SimulationLightSystems::UpdateDirectionalLightCascades)
        .before(SimulationLightSystems::UpdateLightFrusta);
    let leave_out = leave_out.after(SimulationLightSystems::CheckLightVisibility);
    app.init_resource::<Turns>()
        .add_systems(PostUpdate, (turns, leave_out));
    if let Some(drawing) = app.get_sub_app_mut(RenderApp) {
        drawing
            .init_resource::<Kept>()
            .init_resource::<Guests>()
            .add_systems(ExtractSchedule, hand_over)
            .add_systems(
                Render,
                (
                    share
                        .in_set(RenderSystems::CreateViews)
                        .after(prepare_lights),
                    keep.in_set(RenderSystems::PrepareBindGroups),
                ),
            );
    }
}

/// Chooses which maps are drawn anew, and gives the others the numbers they were drawn with.
fn take_turns(
    mut turns: ResMut<'_, Turns>,
    time: Res<'_, Time<Real>>,
    beside: Option<Res<'_, RenderAppChannels>>,
    eyes: Query<'_, '_, (Entity, &GlobalTransform, &Projection), With<SceneCamera>>,
    mut suns: Query<
        '_,
        '_,
        (&DirectionalLight, &CascadeShadowConfig, &mut Cascades),
        With<SceneSun>,
    >,
    guests: Query<'_, '_, Entity, With<SharesShadows>>,
) {
    // One frame that is late changes no turn.
    turns.frame = (turns.frame * 7 + time.delta()) / 8;
    turns.number = turns.number.wrapping_add(1);
    turns.kept.clear();
    // A guest is drawn before the scene, when the card still has the maps of the last frame.
    let on_card = std::mem::take(&mut turns.on_card);
    let (Ok((eye, place, projection)), Ok((sun, config, mut all))) =
        (eyes.single(), suns.single_mut())
    else {
        turns.maps.clear();
        return;
    };
    if beside.is_some()
        && sun.shadow_maps_enabled
        && let Some(cascades) = all.cascades.get_mut(&eye)
    {
        let seen = slices(config, &place.affine(), projection);
        turns.choose(time.elapsed(), &seen, cascades);
    } else {
        turns.maps.clear();
    }
    if let Some(cascades) = all.cascades.get(&eye) {
        turns.on_card.clone_from(cascades);
    }
    for guest in &guests {
        if let Some(cascades) = all.cascades.get_mut(&guest)
            && on_card.len() == cascades.len()
        {
            cascades.clone_from(&on_card);
        }
    }
}

/// Keeps no lists of what throws a shadow for the guests, who draw no maps. Every list has all things of a place that stand still,
/// and there is one for each map: for a guest that comes in a town the renderer would fill three of them in one frame.
fn leave_out(
    mut lights: Query<'_, '_, &mut CascadesVisibleEntities>,
    guests: Query<'_, '_, Entity, With<SharesShadows>>,
) {
    for mut light in &mut lights {
        for guest in &guests {
            light.entities.remove(&guest);
        }
    }
}

/// The corners of what the camera sees in each map.
fn slices(
    config: &CascadeShadowConfig,
    world_from_eye: &Affine3A,
    projection: &Projection,
) -> Vec<[Vec3A; 8]> {
    // From there on a map is mixed with the one before it.
    let mixed = config.bounds.iter();
    let mixed = mixed.map(|bound| (1.0 - config.overlap_proportion) * bound);
    let near = std::iter::once(config.minimum_distance).chain(mixed);
    let slices = near.zip(&config.bounds).map(|(near, far)| {
        let corners = projection.get_frustum_corners(-near, -far);
        corners.map(|corner| world_from_eye.transform_point3a(corner))
    });
    slices.collect()
}

impl Turns {
    /// Of these maps, which are those of this frame, it keeps some as they were drawn before.
    fn choose(&mut self, now: Duration, seen: &[[Vec3A; 8]], maps: &mut [Cascade]) {
        let dots = |map: &Cascade| map.texel_size.to_bits();
        let before = self.maps.iter().map(|map| dots(&map.cascade));
        if !before.eq(maps.iter().map(dots)) {
            self.maps.clear();
        }
        let turn = turn(self.frame, self.number);
        for (number, (cascade, seen)) in maps.iter_mut().zip(seen).enumerate() {
            let has_turn = turn.get(number).is_none_or(|has_turn| *has_turn);
            let oldest = OLDEST.get(number).copied().unwrap_or_default();
            let before = self.maps.get(number).filter(|map| {
                let is_new = now.saturating_sub(map.drawn) < oldest;
                !has_turn && is_new && holds(&map.cascade, seen)
            });
            self.kept.push(before.is_some());
            if let Some(map) = before {
                *cascade = map.cascade.clone();
                continue;
            }
            deepen(cascade);
            let map = Map {
                cascade: cascade.clone(),
                drawn: now,
            };
            match self.maps.get_mut(number) {
                Some(before) => *before = map,
                None => self.maps.push(map),
            }
        }
    }
}

/// Which maps are drawn in the frame with this number, when a frame takes so long.
fn turn(frame: Duration, number: usize) -> [bool; 3] {
    let turns = TURNS.iter().find(|(most, _)| frame <= *most);
    turns.map_or([true; 3], |(_, turns)| turns[number % turns.len()])
}

/// Whether a map holds all these places, and enough around them for the soft edge of a shadow.
fn holds(map: &Cascade, places: &[Vec3A]) -> bool {
    // From one side of the map to the other it is 2.
    let around = AROUND * map.texel_size * map.clip_from_cascade.x_axis.x;
    places.iter().all(|place| {
        let at = map.clip_from_world.transform_point3a(*place);
        at.xy().abs().max_element() <= 1.0 - around && (0.0..=1.0).contains(&at.z)
    })
}

/// Lets a map hold more along the light, to both sides. Across the light every number stays as it was to the last bit, or the dots
/// of the map would shift against each other.
fn deepen(map: &mut Cascade) {
    // The depth is 1 at the end towards the light and 0 at the other one.
    let slope = map.clip_from_cascade.z_axis.z;
    let more = DEEPER * 2.0 / map.clip_from_cascade.x_axis.x;
    let part = 1.0 / (1.0 + 2.0 * more * slope);
    let shift = part * more * slope;
    for clip in [&mut map.clip_from_cascade, &mut map.clip_from_world] {
        clip.x_axis.z *= part;
        clip.y_axis.z *= part;
        clip.z_axis.z *= part;
        clip.w_axis.z = clip.w_axis.z * part + shift;
    }
}

fn hand_over(
    turns: Extract<'_, '_, Res<'_, Turns>>,
    guests: Extract<'_, '_, Query<'_, '_, RenderEntity, With<SharesShadows>>>,
    mut kept: ResMut<'_, Kept>,
    mut invited: ResMut<'_, Guests>,
) {
    kept.0.clone_from(&turns.kept);
    invited.0.clear();
    invited.0.extend(&guests);
}

/// Takes away from the guests what would draw maps for them. Their shaders have the numbers of the maps already.
fn share(
    mut commands: Commands<'_, '_>,
    guests: Res<'_, Guests>,
    mut views: Query<'_, '_, &mut ViewLightEntities>,
) {
    let mut views = views.iter_many_mut(&guests.0);
    while let Some(Ok(mut lights)) = views.fetch_next() {
        for map in lights.lights.drain(..) {
            commands
                .entity(map)
                .remove::<(ExtractedView, ShadowView, LightEntity)>();
        }
    }
}

/// Takes the maps that are kept out of the drawing, when the card has them with the numbers of this frame.
fn keep(
    mut commands: Commands<'_, '_>,
    kept: Res<'_, Kept>,
    guests: Res<'_, Guests>,
    mut held: Local<'_, Held>,
    views: Query<'_, '_, (Entity, &ViewLightEntities, &ViewShadowBindings)>,
    maps: Query<'_, '_, &ExtractedView, With<ShadowView>>,
) {
    let mut scenes = views.iter().filter(|(view, ..)| !guests.0.contains(view));
    let (Some((_, lights, textures)), None) = (scenes.next(), scenes.next()) else {
        // Two cameras draw into the same maps, one after the other.
        for map in views.iter().flat_map(|(_, lights, _)| &lights.lights) {
            commands.entity(*map).remove::<SkipGpuPreprocess>();
        }
        *held = Held::default();
        return;
    };
    let texture = Some(textures.directional_light_depth_texture.id());
    if held.texture != texture {
        *held = Held {
            texture,
            drawn: Vec::new(),
        };
    }
    held.drawn.resize(lights.lights.len(), None);
    for (number, (map, held)) in lights.lights.iter().zip(&mut held.drawn).enumerate() {
        let now = maps.get(*map).ok().and_then(|view| view.clip_from_world);
        let is_there = now.is_some() && *held == now;
        *held = now;
        let mut map = commands.entity(*map);
        if is_there && kept.0.get(number) == Some(&true) {
            map.insert(SkipGpuPreprocess).remove::<ShadowView>();
        } else {
            map.remove::<SkipGpuPreprocess>();
        }
    }
}

#[cfg(test)]
mod tests;
