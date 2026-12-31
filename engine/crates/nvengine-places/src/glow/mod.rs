// SPDX-License-Identifier: GPL-3.0-only

//! The light of things that have it from their place: a window by day, a beam of the sun, the glow around a lamp.
//!
//! A placed thing can name a lamp or a region: claim C23 of `specs/light/rooms-and-lamps.md`. What of its model asks for a light
//! from outside then shows the colour and the strength of that lamp, or the light of the sun in the weather of that region. So a
//! beam through a window follows the hour, also in a room. [`Place::glows`] has the light of each such thing of the scene. Whether
//! the model of a thing asks for it is for whoever draws.

#![allow(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]

#[cfg(test)]
mod tests;

use std::collections::{BTreeMap, BTreeSet};

use bevy::app::{App, Update};
use bevy::ecs::resource::Resource;
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::schedule::common_conditions::resource_exists;
use bevy::ecs::system::{Res, ResMut};
use bevy::math::Vec3;
use nvdata_resolve::FormId;
use nvengine_loop::{RunningGame, Stage};
use nvengine_render::place::GlowState;
use nvengine_render::{InstanceId, Place, Scene, light_of_number};
use nvengine_sky::{TheSun, WeatherSystems};
use nvengine_world::CameraSystems;
use nvsim_light::Lamp;
use nvsim_light::forms::placed::OwnLight;

/// So many steps of the light of the sun there are from black to white: two for each one of a screen.
const STEPS: f32 = 510.0;

/// The things of the scene whose light is that of the sun over a region.
#[derive(Resource, Debug, Default)]
// state: presentation
struct Glows {
    things: BTreeMap<InstanceId, FormId>,
    regions: BTreeMap<FormId, Over>,
}

/// A region with at least one thing.
#[derive(Debug, Default)]
struct Over {
    things: BTreeSet<InstanceId>,
    /// The light that the things have.
    light: Option<Vec3>,
}

impl Glows {
    fn forget(&mut self, id: InstanceId) {
        let Some(region) = self.things.remove(&id) else {
            return;
        };
        if let Some(over) = self.regions.get_mut(&region) {
            over.things.remove(&id);
            if over.things.is_empty() {
                self.regions.remove(&region);
            }
        }
    }
}

/// Follows the things of the scene of the last frame.
fn follow(
    scene: Res<'_, Scene>,
    game: Option<Res<'_, RunningGame>>,
    mut glows: ResMut<'_, Glows>,
    mut place: ResMut<'_, Place>,
) {
    let forms = game.as_ref().map(|game| game.world().stores().forms());
    let meshes = &scene.frame().meshes;
    for id in meshes.changed() {
        let is_there = meshes.current(id).is_some();
        let own = forms.and_then(|forms| forms.get::<OwnLight>(id.0)?.glow());
        let source = own.filter(|_| is_there);
        let lamp = source.and_then(|source| forms?.get::<Lamp>(source));
        let region = source.filter(|_| lamp.is_none());
        if region != glows.things.get(&id).copied() {
            glows.forget(id);
        }
        match (lamp, region) {
            (Some(lamp), _) => {
                let colour = of_lamp(lamp);
                place.glows.insert(id, GlowState { colour });
            }
            (None, Some(region)) => {
                glows.things.insert(id, region);
                let over = glows.regions.entry(region).or_default();
                over.things.insert(id);
                put(&mut place, id, over.light);
            }
            (None, None) => put(&mut place, id, None),
        }
    }
}

/// Follows the sun.
fn shine(
    game: Option<Res<'_, RunningGame>>,
    sun: Res<'_, TheSun>,
    mut glows: ResMut<'_, Glows>,
    mut place: ResMut<'_, Place>,
) {
    let forms = game.as_ref().map(|game| game.world().stores().forms());
    for (region, over) in &mut glows.regions {
        let number = forms.and_then(|forms| sun.over(*region, forms));
        // The sun goes on in every frame. Only a step that a screen can show is passed on.
        let light = number.map(|number| light_of_number((number * STEPS).round() / STEPS));
        if light != over.light {
            over.light = light;
            for id in &over.things {
                put(&mut place, *id, light);
            }
        }
    }
}

fn put(place: &mut Place, id: InstanceId, light: Option<Vec3>) {
    match light {
        Some(colour) => place.glows.insert(id, GlowState { colour }),
        None => place.glows.remove(&id),
    };
}

/// The colour and the strength of a lamp, whether it is switched on or not. It can be brighter than white.
fn of_lamp(lamp: &Lamp) -> Vec3 {
    let number = Vec3::from_array(lamp.colour.map(f32::from)) / 255.0 * lamp.fade.max(0.0);
    let light = light_of_number(number);
    if light.is_finite() { light } else { Vec3::ZERO }
}

/// Adds the systems of the glows. The build calls it.
pub fn register(app: &mut App) {
    let show = (follow, shine)
        .chain()
        .run_if(resource_exists::<Place>)
        .run_if(resource_exists::<Scene>)
        .run_if(resource_exists::<TheSun>)
        .after(Stage::Mirror)
        .after(WeatherSystems)
        .after(CameraSystems)
        .before(Stage::Present);
    app.init_resource::<Glows>().add_systems(Update, show);
}
