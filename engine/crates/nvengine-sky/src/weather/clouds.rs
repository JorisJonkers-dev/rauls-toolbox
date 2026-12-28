// SPDX-License-Identifier: GPL-3.0-only

//! The clouds of the weather where the camera is.
//!
//! A weather has four layers of clouds, each with a picture, a speed and a colour for each time of the day. The model of the game
//! has one part for each of them, in the same order: claims C41 and C42 of `specs/weather/weather-climate-and-day.md`.

#[cfg(test)]
mod tests;

use std::collections::BTreeMap;
use std::sync::Arc;

use bevy::ecs::change_detection::DetectChangesMut;
use bevy::ecs::resource::Resource;
use bevy::ecs::system::{Res, ResMut};
use bevy::math::{FloatExt, Vec2, Vec3};
use nvdata_resolve::FormId;
use nvengine_loop::RunningGame;
use nvengine_render::light_of_number;
use nvengine_render::place::{CloudState, CloudsState};
use nvsim_weather::forms::weather::{Class, Weather};

use super::{WeatherNow, by_number, filled};
use crate::look::smooth;

/// The model with the layers, claim C41.
const MODEL: &str = "meshes\\sky\\clouds.nif";
/// The folder that every picture is in.
const PICTURES: &str = "textures\\";
/// The page of the record divides the byte of a speed by this, claim C43. That it is then a part of the width of the picture in a
/// second is a `[hypothesis]` there too.
const SPEED: f32 = 2550.0;

/// The layers that reach over the whole sky. The other two stand along the horizon: claim C41.
const DOMES: [usize; 2] = [0, 3];
/// Clouds that hide less of the sky than this change nothing under them, and with more than this one sees no sun. Between the
/// weathers of both games is a gap there: 57 of the 109 hide at most 0.42 of it, and all others at least 0.72 `[observed]`, by the
/// pictures and C41.
const THICK: [f32; 2] = [0.45, 0.8];
/// The clouds of a fine weather spread only this part of the light that those of a rain do, also when no sun is seen through them. That
/// the usual weather of both games has clouds and still hard shadows is a `[hypothesis]`.
const FINE: f32 = 0.2;
/// Clouds that hide more of the sky than the first hide the sun in a fine weather too, and with the second they do it wholly. No fine
/// weather of both games is between 0.9 and 1 `[observed]`.
const CLOSED: [f32; 2] = [0.92, 1.0];

/// How thick each picture of clouds is on the whole, from 0 to 1, by its path in the game. Whoever reads the files writes it, and
/// until then a picture counts as clear.
#[derive(Resource, Debug, Default, Clone, PartialEq)]
// state: presentation
pub struct CloudPictures(pub BTreeMap<Arc<str>, f32>);

/// How much of the sky the clouds of a weather hide, from 0 to 1. The layers do not know of each other, so of what one lets through
/// the next one hides its share.
pub fn cover(weather: &Weather, pictures: &CloudPictures) -> f32 {
    let through = |layer: usize| {
        let picture = weather.clouds.get(layer)?.picture.as_deref()?;
        let thick = pictures.0.get(path(picture).as_str())?;
        Some(1.0 - thick)
    };
    1.0 - DOMES
        .map(|layer| through(layer).unwrap_or(1.0))
        .iter()
        .product::<f32>()
}

/// How much of the light of the sun comes through as it is when the clouds hide this much of the sky.
pub fn clear(cover: f32) -> f32 {
    1.0 - smooth(THICK[0], THICK[1], cover)
}

/// How much the clouds of a weather spread the light of the sun over the whole sky when they hide this much of it: from 0 to 1, where 1
/// is as much as any clouds do. The class of the record says whether it is fine: claim C3.
pub fn spread(weather: &Weather, cover: f32) -> f32 {
    let is_grey = [Class::Cloudy, Class::Rainy, Class::Snow].map(|class| weather.is(class));
    let most = if is_grey.contains(&true) {
        1.0
    } else {
        FINE.lerp(1.0, smooth(CLOSED[0], CLOSED[1], cover))
    };
    most * (1.0 - clear(cover))
}

/// Where a picture of the record is among the files.
fn path(picture: &str) -> String {
    format!("{PICTURES}{picture}")
}

/// The clouds of the weather where the camera is. There are none in most rooms, and where no weather is on.
#[derive(Resource, Debug, Default, Clone, PartialEq)]
// state: presentation
pub struct WeatherClouds(pub Option<CloudsState>);

/// The layers of the weathers that are on, each with its share. A layer without a picture is not there.
fn layers<'a>(
    now: &WeatherNow,
    weather: impl Fn(FormId) -> Option<&'a Weather>,
) -> Vec<CloudState> {
    let mut layers: Vec<CloudState> = Vec::new();
    // The times of one weather come one after the other.
    for parts in now.0.chunk_by(|(one, ..), (other, ..)| one == other) {
        let Some(weather) = parts.first().and_then(|(id, ..)| weather(*id)) else {
            continue;
        };
        let share: f32 = parts.iter().map(|(.., share)| share).sum();
        for (layer, clouds) in (0..).zip(&weather.clouds) {
            let picture = clouds.picture.as_deref().filter(|path| !path.is_empty());
            let Some(picture) = picture else { continue };
            let colours = parts.iter().map(|(_, time, part)| {
                by_number(clouds.colors[filled(weather, *time) as usize]) * *part
            });
            layers.push(CloudState {
                layer,
                picture: path(picture).into(),
                speed: Vec2::X * f32::from(clouds.speed) / SPEED,
                colour: light_of_number(colours.sum::<Vec3>() / share),
                share,
            });
        }
    }
    layers
}

/// Works out the clouds after the weather is known.
#[allow(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]
pub fn tell(
    now: Res<'_, WeatherNow>,
    game: Option<Res<'_, RunningGame>>,
    mut clouds: ResMut<'_, WeatherClouds>,
) {
    let layers = game.as_deref().map_or_else(Vec::new, |game| {
        let forms = game.world().stores().forms();
        layers(&now, |id| forms.get::<Weather>(id))
    });
    let is_now = (!layers.is_empty()).then(|| CloudsState {
        model: Arc::from(MODEL),
        layers,
        ..CloudsState::default()
    });
    clouds.set_if_neq(WeatherClouds(is_now));
}
