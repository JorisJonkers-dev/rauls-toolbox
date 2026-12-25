// SPDX-License-Identifier: GPL-3.0-only

//! The clock of this example. The date of a game comes from the game, and here a person sets it.

use bevy::app::App;
use bevy::ecs::resource::Resource;
use bevy::ecs::system::{Local, Res, ResMut};
use bevy::input::ButtonInput;
use bevy::input::keyboard::KeyCode;
use bevy::math::{DVec3, Vec3};
use bevy::time::{Real, Time};
use bevy::transform::components::Transform;
use nvengine_render::CameraState;
use nvengine_settings::Settings;
use nvengine_sky::{Civil, MILKY_WAY_CREDIT, MOON_CREDIT, MOON_SIZE, PLACE, PLACES, REAL, SkyTime};
use nvplay_contract::describe::SettingValue;
use nvsim_almanac::{Sky, refracted};

use crate::label::Label;

/// What the keys do, for the words at the start.
pub const KEYS: &str = "\
Space stops the clock, Left and Right go an hour back and on, Up and Down a day.
P goes to the other place, M looks at the moon through a lens, R shows the plain sky and the real one.";

/// How many seconds of the sky one second takes.
const FAST: f64 = 60.0;
const HOUR: f64 = 3600.0;
const DAY: f64 = 24.0 * HOUR;
/// How high the picture is through the lens, in radians: about twice as high as a moon of the real size.
const LENS: f32 = 0.018;

/// A place, as a number in [`PLACES`], and a time there.
#[derive(Resource, Debug, Clone, Copy)]
// state: presentation
pub struct Clock {
    pub place: usize,
    pub civil: Civil,
}

impl Clock {
    /// What the almanac says.
    pub fn sky(&self) -> Sky {
        Sky::at(self.civil, PLACES[self.place].1)
    }

    /// The name of the place.
    pub fn city(&self) -> &'static str {
        ["Las Vegas", "Washington"][self.place]
    }

    pub fn words(&self) -> String {
        let (civil, moon) = (self.civil, self.sky().moon);
        let month = MONTHS[usize::from(civil.month()) - 1];
        let up = seen(moon.body.direction).y > 0.0;
        let minutes = (0..24 * 60).rev();
        let minute = minutes
            .into_iter()
            .find(|minute| f64::from(*minute) * 60.0 <= civil.seconds());
        let minute = minute.unwrap_or(0);
        format!(
            "{}, {} {month} {}, {:02}:{:02}\nThe moon: {}, {:.0} % lit{}\n{MOON_CREDIT}\n{MILKY_WAY_CREDIT}",
            self.city(),
            civil.day(),
            civil.year(),
            minute / 60,
            minute % 60,
            moon.phase.name(),
            moon.lit * 100.0,
            if up { "" } else { ", below the horizon" },
        )
    }

    /// Hands the time and the place to the engine.
    pub fn show(&self, time: &mut SkyTime, settings: &mut Settings) {
        if time.0 != Some(self.civil) {
            time.0 = Some(self.civil);
        }
        let place = PLACES[self.place].0;
        if settings.get::<String>(PLACE) != place {
            let place = SettingValue::Text(place.to_owned());
            settings
                .set(PLACE.name(), place)
                .expect("it is one of the places");
        }
    }

    /// The same for a program without keys.
    pub fn set(&self, app: &mut App) {
        let world = app.world_mut();
        world.resource_scope(|world, mut time| {
            self.show(&mut time, &mut world.resource_mut::<Settings>());
        });
    }
}

pub const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

/// Switches the real sky on or off.
pub fn real(settings: &mut Settings, on: bool) {
    let on = SettingValue::Bool(on);
    settings.set(REAL.name(), on).expect("it is a switch");
}

/// This date and time so many seconds later, or earlier when they are below 0. It takes at most a day.
fn later(civil: Civil, seconds: f64) -> Civil {
    let (year, month, day) = (civil.year(), civil.month(), civil.day());
    let seconds = civil.seconds() + seconds;
    let date = |year, month, day, seconds| Civil::new(year, month, day, seconds).ok();
    let moved = if seconds >= DAY {
        let seconds = seconds - DAY;
        date(year, month, day + 1, seconds)
            .or_else(|| date(year, month + 1, 1, seconds))
            .or_else(|| date(year + 1, 1, 1, seconds))
    } else if seconds < 0.0 {
        let seconds = seconds + DAY;
        let last = |year, month| {
            (28..=31)
                .rev()
                .find_map(|day| date(year, month, day, seconds))
        };
        date(year, month, day - 1, seconds)
            .or_else(|| last(year, month - 1))
            .or_else(|| last(year - 1, 12))
    } else {
        date(year, month, day, seconds)
    };
    // The almanac ends in the year 3000, and there the clock stands still.
    moved.unwrap_or(civil)
}

/// Lets the time run and does what the keys say.
#[expect(
    clippy::needless_pass_by_value,
    clippy::too_many_arguments,
    reason = "Bevy hands a system its parameters by value"
)]
pub fn run(
    keys: Res<'_, ButtonInput<KeyCode>>,
    time: Res<'_, Time<Real>>,
    mut clock: ResMut<'_, Clock>,
    mut sky: ResMut<'_, SkyTime>,
    mut settings: ResMut<'_, Settings>,
    mut label: ResMut<'_, Label>,
    mut camera: ResMut<'_, CameraState>,
    mut stopped: Local<'_, bool>,
    mut without_lens: Local<'_, Option<CameraState>>,
) {
    let pressed = |key| keys.just_pressed(key);
    *stopped ^= pressed(KeyCode::Space);
    let mut seconds = if *stopped {
        0.0
    } else {
        time.delta_secs_f64() * FAST
    };
    for (key, jump) in [
        (KeyCode::ArrowLeft, -HOUR),
        (KeyCode::ArrowRight, HOUR),
        (KeyCode::ArrowDown, -DAY),
        (KeyCode::ArrowUp, DAY),
    ] {
        if pressed(key) {
            seconds += jump;
        }
    }
    clock.civil = later(clock.civil, seconds.clamp(-DAY, DAY));
    if pressed(KeyCode::KeyP) {
        clock.place = (clock.place + 1) % PLACES.len();
    }
    if pressed(KeyCode::KeyR) {
        let on: bool = settings.get(REAL);
        real(&mut settings, !on);
    }
    if pressed(KeyCode::KeyM) {
        *without_lens = match without_lens.take() {
            Some(before) => {
                *camera = before;
                None
            }
            None => Some(*camera),
        };
    }
    if without_lens.is_some() {
        *camera = CameraState {
            place: camera.place,
            ..through_lens(&clock.sky(), &settings)
        };
    }
    clock.show(&mut sky, &mut settings);
    let words = clock.words();
    if label.0 != words {
        label.0 = words;
    }
}

/// The camera that has the moon in the middle, with the sky as a place on the ground sees it.
#[expect(clippy::cast_precision_loss, reason = "it is at most 10")]
pub fn through_lens(sky: &Sky, settings: &Settings) -> CameraState {
    CameraState {
        // Far above the world.
        place: Vec3::Y * 500.0,
        rotation: Transform::default()
            .looking_to(seen(sky.moon.body.direction), Vec3::Y)
            .rotation,
        field_of_view: LENS * settings.get::<i64>(MOON_SIZE) as f32,
    }
}

/// Where something in this direction is seen through the air.
pub fn seen(direction: [f64; 3]) -> Vec3 {
    DVec3::from_array(refracted(direction)).as_vec3()
}
