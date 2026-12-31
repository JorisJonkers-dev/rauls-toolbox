// SPDX-License-Identifier: GPL-3.0-only

//! The look of the screen in a place: its image space, and what the weather changes of it.
//!
//! `nvsim-light` says what the records mean and which one counts. `nvengine-sky` says which weathers are on and at which time
//! of the day. Here the two become [`Place::screen`]. A room and a worldspace without an image space write nothing.
//!
//! A modifier that a script or an effect switches on is not in here yet: nothing of the simulation says which ones are on.

#![allow(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]

#[cfg(test)]
mod tests;

use bevy::app::{App, Update};
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::schedule::common_conditions::resource_exists;
use bevy::ecs::system::{Local, Res, ResMut};
use nvdata_resolve::FormId;
use nvengine_loop::{RunningGame, Stage};
use nvengine_render::Place;
use nvengine_render::place::{BloomState, CoverState, EyeState, ScreenState};
use nvengine_sky::{WeatherNow, WeatherSystems};
use nvengine_world::{CameraSpace, CameraSystems};
use nvsim_core::Forms;
use nvsim_light::screen::{Cover, Look, Number, look_in};
use nvsim_weather::forms::weather::{TimeOfDay, Weather};
use nvsim_world::Space;

/// The modifier that this weather names for this time of the day: claim C12 of `specs/weather/image-spaces.md`. For noon and
/// midnight that of the day and of the night counts where it names none.
fn modifier(weather: &Weather, time: TimeOfDay) -> Option<FormId> {
    let named = |time: TimeOfDay| weather.screens[time as usize];
    named(time).or_else(|| match time {
        TimeOfDay::Noon => named(TimeOfDay::Day),
        TimeOfDay::Midnight => named(TimeOfDay::Night),
        _ => None,
    })
}

/// The look here with these weathers.
fn look(forms: Forms<'_>, space: Space, now: &WeatherNow) -> Option<Look> {
    let modifiers = now.0.iter().map(|(weather, time, share)| {
        let weather = forms.get::<Weather>(*weather);
        (weather.and_then(|weather| modifier(weather, *time)), *share)
    });
    look_in(forms, space, &modifiers.collect::<Vec<_>>())
}

/// The same as the scene has it.
fn state(look: &Look) -> ScreenState {
    let number = |number| look.number(number);
    let cover = |cover: Cover| CoverState {
        colour: cover.colour.into(),
        share: cover.share,
    };
    ScreenState {
        eye: EyeState {
            speed: number(Number::EyeSpeed),
            goal: number(Number::EyeGoal),
            most: number(Number::EyeMost),
        },
        bloom: BloomState {
            radius: number(Number::GlowRadius),
            from: number(Number::GlowFrom),
            strength: number(Number::GlowStrength),
        },
        saturation: number(Number::Saturation),
        contrast: number(Number::Contrast),
        contrast_middle: number(Number::ContrastMiddle),
        brightness: number(Number::Brightness),
        tint: cover(look.tint),
        fade: cover(look.fade),
        blur: 0.0,
        double: 0.0,
        from_middle: None,
        focus: None,
    }
}

/// Writes the look of the place in which the camera is, and nothing where there is none.
fn show(
    game: Option<Res<'_, RunningGame>>,
    space: Res<'_, CameraSpace>,
    now: Option<Res<'_, WeatherNow>>,
    mut is_ours: Local<'_, bool>,
    mut place: ResMut<'_, Place>,
) {
    let none = WeatherNow::default();
    let now = now.as_deref().unwrap_or(&none);
    let screen = game.zip(space.0).and_then(|(game, space)| {
        let look = look(game.world().stores().forms(), space, now)?;
        Some(state(&look))
    });
    if screen.is_none() && !*is_ours {
        // Where no record says anything, a program can have a look of its own.
        return;
    }
    *is_ours = screen.is_some();
    if place.screen != screen {
        place.screen = screen;
    }
}

/// Adds the system of the screen. The build calls it.
pub fn register(app: &mut App) {
    app.add_systems(
        Update,
        show.run_if(resource_exists::<Place>)
            .run_if(resource_exists::<CameraSpace>)
            .after(Stage::Mirror)
            .after(CameraSystems)
            .after(WeatherSystems)
            .before(Stage::Present),
    );
}
