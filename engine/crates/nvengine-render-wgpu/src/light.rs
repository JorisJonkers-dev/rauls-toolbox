// SPDX-License-Identifier: GPL-3.0-only

//! From the light of a frame to the lights of Bevy, and to the values that every surface shares.
//!
//! There is one light from one side, which is that of the sun, of the moon or of a room, and one light of Bevy for each lamp.
//! Bevy sorts the lamps into the small boxes of the picture that each one reaches, so a surface goes through few of them and
//! none is left out for being one too many. What a lamp does to a surface is `light.wesl` of the seam.

#![allow(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]

use std::collections::HashMap;
use std::f32::consts::{FRAC_PI_4, PI};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use bevy::app::{App, Startup, Update};
use bevy::color::{Color, LinearRgba};
use bevy::ecs::entity::Entity;
use bevy::ecs::query::With;
use bevy::ecs::resource::Resource;
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::system::{Commands, Query, Res, ResMut};
use bevy::light::cluster::{
    ClusterConfig, ClusterFarZMode, ClusterZConfig, GlobalClusterGpuSettings, GlobalClusterSettings,
};
use bevy::light::{
    CascadeShadowConfig, CascadeShadowConfigBuilder, DirectionalLight, GlobalAmbientLight,
    PointLight, SpotLight,
};
use bevy::math::{EulerRot, Quat, Vec3};
use bevy::pbr::gpu_clustering_is_enabled;
use bevy::render::render_resource::PipelineCache;
use bevy::render::view::ExtractedView;
use bevy::render::{Render, RenderApp, RenderSystems};
use bevy::transform::components::Transform;
use nvengine_looks::{Line, add_line};
use nvengine_loop::Stage;
use nvengine_render::place::{LampState, SourceId};
use nvengine_render::{LightState, light_of_number};
use nvengine_settings::{SettingDef, SettingKey, Settings, declare};
use nvengine_wgpu_seam::{PartSystems, SceneLamp, SceneSun, Sunlight, ViewValues, WallValues};

use crate::backend::{Inbox, News, WgpuBackend};
use crate::draw::{FAR, NEAR};

/// Whether light gets less with the angle as real light does, also in the light of a weather or of a room of the game.
pub const NATURAL_SHADING: SettingKey<bool> = SettingKey::new("graphics.natural-shading");

/// Whether the light of the sun is soft under thick clouds.
pub const SOFT_UNDER_CLOUDS: SettingKey<bool> = SettingKey::new("graphics.soft-light-under-clouds");
/// Whether the light of a lamp ends on walls. Whoever gives the lamps of a place gives what is around them too, when this is on.
pub const LAMP_SHADOWS: SettingKey<bool> = SettingKey::new("graphics.lamp-shadows");
/// So much of the light of the sun the thickest clouds take from it. The colours of a weather are those of its light under its clouds
/// already, so this is only about where the light comes from.
const TAKEN: f32 = 0.5;
/// So much of what they take comes down from the whole sky, and the rest is lost: a covered day is darker. Under the thickest clouds
/// level ground has a sixth less light of the sun.
const COMES_DOWN: f32 = 2.0 / 3.0;

/// The sun in lux and the light of the sky in candela per square metre. They are a choice of this
/// engine and say nothing about the game. Together they show a white surface that faces the sun as
/// nearly white.
const SUN: f32 = 2000.0;
pub const SKY: f32 = 300.0;
/// So far above a surface the shadow on it is looked up, in dots of its map times the square root of two. A thing loses so much
/// of its height in its shadow, which takes a foot from somebody far away. With too little of it a surface throws shadows on
/// itself: two points of a plain wall beside each other differ by up to 15 of 255 with 0.6, by 7 with 1.0 and by 3 with this.
/// Bevy has 1.8.
const ABOVE: f32 = 1.3;

/// The widest cone that Bevy can have, in radians from its middle to its side. That is 170 degrees from side to side.
const WIDEST: f32 = 85.0 / 180.0 * PI;
/// From this part of the way to the side of its cone on a spot gets darker. That is a choice of this engine.
const EVEN: f32 = 0.8;

/// How the picture is cut into boxes for the lamps: 24 along the way from the camera, each half as deep again as the one
/// before it, and as many across as Bevy allows. They go as far as the camera sees, because past the last one is no lamp.
const BOXES: ClusterConfig = ClusterConfig::FixedZ {
    total: 4096,
    z_slices: 24,
    z_config: ClusterZConfig {
        first_slice_depth: 2.0,
        far_z_mode: ClusterFarZMode::Constant(FAR),
    },
    dynamic_resizing: false,
};
/// With at most so many lamps the processor finds the boxes that each of them reaches. That takes it a few microseconds for each
/// lamp. The card does it with any number, and then Bevy fills the two lists of [`PLACES`] with zeros and sends them to the card
/// anew for every picture. The places of the games have some tens of lamps, and at most about a hundred. A place with more than this
/// looks the same and takes the time of the lists.
const FEW: usize = 256;
/// How many places there are in the two lists of lamps in boxes, when the card finds them. Bevy makes them larger when they are too small, and until
/// then some lamps are missing for a few frames. So they begin with enough for 1,000 lamps in the picture of which each reaches
/// a quarter of all boxes, and that is 4 MB.
const PLACES: [usize; 2] = [1 << 15, 1 << 20];

/// The lights that are there.
#[derive(Resource)]
// state: presentation
pub struct Lights {
    inbox: Inbox,
    /// The light from one side, and whether it throws shadows.
    sun: Option<(LightState, bool)>,
    /// Each lamp, and whether it is a spot.
    lamps: HashMap<SourceId, (Entity, bool)>,
}

/// How the card finds the boxes of the lamps, where it can.
#[derive(Resource)]
// state: presentation
struct ByTheCard(GlobalClusterGpuSettings);

/// Whether the shaders are there with which the card finds the lamps. The part of Bevy that draws says so. Bevy asks for them in
/// the first picture for which the card does it, and until they are compiled no lamp shines at all. So the card does it from
/// the start until they are there, and later a place with many lamps is lit in its first picture.
#[derive(Resource, Clone, Default)]
// state: presentation
struct HasShaders(Arc<AtomicBool>);

/// Adds the systems that keep the lights up to date with this backend.
pub fn add(app: &mut App, backend: &WgpuBackend) {
    declare(app, [def(), soft_def(), walls_def()]);
    add_line(app, Line::of(NATURAL_SHADING).beautiful([true; 4]));
    add_line(app, Line::of(SOFT_UNDER_CLOUDS).beautiful([true; 4]));
    add_line(app, Line::of(LAMP_SHADOWS).beautiful([true; 4]));
    app.init_resource::<WallValues>()
        .insert_resource(Lights {
            inbox: backend.inbox(),
            sun: None,
            lamps: HashMap::new(),
        })
        .add_systems(
            Update,
            (shine, (hang, find).chain(), share)
                .after(Stage::Present)
                .before(PartSystems),
        );
}

fn def() -> SettingDef {
    let about = "A side that the sun or a lamp only grazes is as light as in the real world. Without it such a side is darker, \
                 as in the game. What faces the light and what lies in the shade is the same with both.";
    SettingDef::switch(NATURAL_SHADING, "Natural shading", about, false).graphics_addition()
}

fn soft_def() -> SettingDef {
    let about = "Under a grey sky up to half of the sunlight is taken, and most of that comes from the whole sky. So small shadows are \
                 soft and weak, and what is under a roof gets no lighter. Without it things throw the same hard shadow under every sky.";
    SettingDef::switch(SOFT_UNDER_CLOUDS, "Soft light under clouds", about, false)
        .graphics_addition()
}

fn walls_def() -> SettingDef {
    let about = "The light of a lamp ends on walls, floors and large things, so it no longer shines into the next room. People, glass, \
                 fences and things that can be pushed or carried do not stop it. Without it light goes through everything.";
    SettingDef::switch(LAMP_SHADOWS, "Lamp shadows", about, false).graphics_addition()
}

/// Adds the one light from one side. The light from all sides is not Bevy's: the shared piece of shader adds it.
pub fn add_sun(app: &mut App) {
    app.insert_resource(GlobalAmbientLight::NONE).add_systems(
        Startup,
        |mut commands: Commands<'_, '_>| {
            commands.spawn((SceneSun, plain_sun(), shadows()));
        },
    );
}

/// How the camera finds the lamps.
pub fn boxes() -> ClusterConfig {
    BOXES
}

/// Notes whether the card can find the lamps, and makes room for many of them. The resource is there when Bevy knows the graphics
/// card.
pub fn ask_the_card(app: &mut App) {
    let Some(mut settings) = app.world_mut().get_resource_mut::<GlobalClusterSettings>() else {
        return;
    };
    let Some(card) = &mut settings.gpu_clustering else {
        return;
    };
    [
        card.initial_z_slice_list_capacity,
        card.initial_index_list_capacity,
    ] = PLACES;
    let card = ByTheCard(*card);
    let has_shaders = HasShaders::default();
    if let Some(drawing) = app.get_sub_app_mut(RenderApp) {
        let look = look_at_shaders.run_if(gpu_clustering_is_enabled);
        drawing
            .insert_resource(has_shaders.clone())
            .add_systems(Render, look.in_set(RenderSystems::Cleanup));
    }
    app.insert_resource(has_shaders).insert_resource(card);
}

/// Notes when the card found the lamps for a picture and no shader was missing.
fn look_at_shaders(
    cache: Res<'_, PipelineCache>,
    views: Query<'_, '_, (), With<ExtractedView>>,
    has_shaders: Res<'_, HasShaders>,
) {
    if !views.is_empty() && cache.waiting_pipelines().next().is_none() {
        has_shaders.0.store(true, Ordering::Relaxed);
    }
}

/// The sun of the plain sky, which is not seen itself. It shines over the shoulder of a camera that looks
/// north.
fn plain_sun() -> (DirectionalLight, Transform) {
    let down = Quat::from_euler(EulerRot::YXZ, -FRAC_PI_4 / 2.0, -FRAC_PI_4, 0.0);
    let light = DirectionalLight {
        illuminance: SUN,
        shadow_maps_enabled: false,
        shadow_normal_bias: ABOVE,
        ..DirectionalLight::default()
    };
    (light, Transform::from_rotation(down))
}

/// How the shadows of the one light are drawn, when it has any: with so much detail close to the camera, and
/// with less up to the farthest that has one.
fn shadows() -> CascadeShadowConfig {
    let shadows = CascadeShadowConfigBuilder {
        num_cascades: 3,
        minimum_distance: NEAR,
        first_cascade_far_bound: 15.0,
        maximum_distance: 150.0,
        overlap_proportion: 0.2,
    };
    shadows.build()
}

/// How much of the light from one side the clouds of this frame take, when the player wants to see that.
fn taken(news: &News, settings: &Settings) -> f32 {
    if news.spread > 0.0 && settings.get(SOFT_UNDER_CLOUDS) {
        news.spread * TAKEN
    } else {
        0.0
    }
}

/// What a level white surface gives back of the light from one side when no cloud takes any, in candela per square metre. The surfaces
/// add that light to the one around in the same way: `light.wesl` of the seam.
fn on_level(light: LightState, view: &ViewValues) -> Vec3 {
    let height = light.from.y.max(0.0);
    let full = light.direct / PI;
    if view.sunlight != Sunlight::ByNumbers {
        return full * height;
    }
    let [shade, both] = [view.around, view.around + full].map(|light| light.powf(1.0 / 2.2));
    light_of_number(shade.lerp(both, height)) - view.around
}

/// Turns the one light to where it comes from, when it is another one than before.
fn shine(
    mut lights: ResMut<'_, Lights>,
    settings: Res<'_, Settings>,
    mut suns: Query<'_, '_, (&mut DirectionalLight, &mut Transform), With<SceneSun>>,
) {
    let now = lights.inbox.with(|news| {
        let (light, has_shadows) = news.sun?;
        let left = 1.0 - taken(news, &settings);
        let direct = light.direct * left;
        Some((LightState { direct, ..light }, has_shadows))
    });
    if lights.sun == now {
        return;
    }
    lights.sun = now;
    let sun = now.map_or_else(plain_sun, |(light, has_shadows)| {
        let (color, illuminance) = apart(light.direct);
        let sun = DirectionalLight {
            color,
            illuminance,
            shadow_maps_enabled: has_shadows && illuminance > 0.0,
            ..DirectionalLight::default()
        };
        // Light goes along -Z of the light.
        let way = Transform::default().looking_to(-light.from, light.from.any_orthonormal_vector());
        (sun, way)
    });
    let (now, place) = sun;
    for (mut light, mut way) in &mut suns {
        // The rest is what a part switched on.
        light.color = now.color;
        light.illuminance = now.illuminance;
        light.shadow_maps_enabled = now.shadow_maps_enabled;
        *way = place;
    }
}

/// A colour of which the largest part is 1, and how strong it is.
fn apart(light: Vec3) -> (Color, f32) {
    let strength = light.max_element();
    let colour = if strength > 0.0 {
        light / strength
    } else {
        Vec3::ONE
    };
    (linear(colour), strength)
}

fn linear(colour: Vec3) -> Color {
    LinearRgba::rgb(colour.x, colour.y, colour.z).into()
}

/// Hangs up, changes and takes away the lamps that a frame names, and touches no other. One that changes keeps what a part switched
/// on.
fn hang(
    mut commands: Commands<'_, '_>,
    mut lights: ResMut<'_, Lights>,
    mut walls: ResMut<'_, WallValues>,
    bulbs: Query<'_, '_, &PointLight>,
    spots: Query<'_, '_, &SpotLight>,
) {
    let (changes, off) = lights
        .inbox
        .with(|news| (std::mem::take(&mut news.lamps), news.off));
    if off {
        for (id, (lamp, _)) in lights.lamps.drain() {
            commands.entity(lamp).despawn();
            let _ = WallValues::put(&mut walls, id, None);
        }
        return;
    }
    for (id, state) in changes {
        // One with shadows of Bevy needs no others.
        let alone = state.as_ref().filter(|state| !state.shadow);
        let mark = WallValues::put(&mut walls, id, alone.and_then(|state| state.walls.as_ref()));
        let known = lights.lamps.remove(&id);
        let is_spot = state.as_ref().is_some_and(|state| state.spot.is_some());
        let same = known.filter(|(_, was_spot)| state.is_some() && *was_spot == is_spot);
        if let (Some((before, _)), None) = (known, same) {
            commands.entity(before).despawn();
        }
        let Some(state) = state else { continue };
        let lamp = same.map_or_else(|| commands.spawn(SceneLamp(id)).id(), |(lamp, _)| lamp);
        let mut entity = commands.entity(lamp);
        if let Some((mut spot, place)) = spot(&state, spots.get(lamp).copied().unwrap_or_default())
        {
            mark_with(
                mark,
                &mut spot.shadow_depth_bias,
                SpotLight::DEFAULT_SHADOW_DEPTH_BIAS,
            );
            entity.insert((spot, place));
        } else {
            let before = bulbs.get(lamp).copied().unwrap_or_default();
            let (mut bulb, place) = bulb(&state, before);
            mark_with(
                mark,
                &mut bulb.shadow_depth_bias,
                PointLight::DEFAULT_SHADOW_DEPTH_BIAS,
            );
            entity.insert((bulb, place));
        }
        lights.lamps.insert(id, (lamp, is_spot));
    }
    WallValues::expect(&mut walls, lights.lamps.len());
}

/// Puts what [`WallValues::put`] says where Bevy has how far a shadow of a light is from what throws it. Only a light with shadows of
/// Bevy uses that, and a lamp with a map has none. Without a map there is what was there before the lamp had one.
fn mark_with(mark: Option<f32>, bias: &mut f32, plain: f32) {
    if let Some(mark) = mark {
        *bias = mark;
    } else if *bias >= 1.0 {
        *bias = plain;
    }
}

/// Lets the processor find the boxes of [`FEW`] lamps, and the card those of more.
fn find(
    lights: Res<'_, Lights>,
    card: Option<Res<'_, ByTheCard>>,
    has_shaders: Option<Res<'_, HasShaders>>,
    settings: Option<ResMut<'_, GlobalClusterSettings>>,
) {
    let (Some(card), Some(has_shaders), Some(mut settings)) = (card, has_shaders, settings) else {
        return;
    };
    let does_the_card = lights.lamps.len() > FEW || !has_shaders.0.load(Ordering::Relaxed);
    if settings.gpu_clustering.is_some() != does_the_card {
        settings.gpu_clustering = does_the_card.then_some(card.0);
    }
}

/// The strength of a lamp for Bevy. It counts a lamp by the light that goes to all sides, and spreads that over them.
const ALL_SIDES: f32 = 4.0 * PI * LampState::WHITE;

/// A lamp that shines to all sides, with the rest of what it was before.
///
/// Its exponent stands where Bevy has the size of a lamp, because `light.wesl` has nothing else from this side. Bevy itself
/// uses the size for gloss and for soft shadows, and neither is on.
fn bulb(lamp: &LampState, before: PointLight) -> (PointLight, Transform) {
    let light = PointLight {
        color: linear(lamp.colour),
        intensity: ALL_SIDES,
        range: lamp.radius,
        radius: lamp.exponent,
        shadow_maps_enabled: lamp.shadow,
        ..before
    };
    (light, Transform::from_translation(lamp.place))
}

/// A lamp that shines in a cone, with the rest of what it was before. Nothing for one that does not.
fn spot(lamp: &LampState, before: SpotLight) -> Option<(SpotLight, Transform)> {
    let cone = lamp.spot.as_ref()?;
    let outer_angle = (cone.angle / 2.0).min(WIDEST);
    let light = SpotLight {
        color: linear(lamp.colour),
        intensity: ALL_SIDES,
        range: lamp.radius,
        radius: lamp.exponent,
        shadow_maps_enabled: lamp.shadow,
        outer_angle,
        inner_angle: outer_angle * EVEN,
        ..before
    };
    let any = cone.direction.any_orthonormal_vector();
    let way = Transform::from_translation(lamp.place).looking_to(cone.direction, any);
    Some((light, way))
}

/// Writes what every surface shares, before a part reads it.
pub fn share(
    lights: Res<'_, Lights>,
    settings: Res<'_, Settings>,
    mut values: ResMut<'_, ViewValues>,
) {
    let now = lights.inbox.with(|news| {
        let mut view = news.view;
        if view.sunlight == Sunlight::ByNumbers && settings.get(NATURAL_SHADING) {
            view.sunlight = Sunlight::AsLight;
        }
        let taken = taken(news, &settings);
        if let Some((light, _)) = news.sun.filter(|_| taken > 0.0) {
            view.above = on_level(light, &view) * taken * COMES_DOWN;
        }
        view
    });
    if *values != now {
        *values = now;
    }
}

#[cfg(test)]
mod tests;
