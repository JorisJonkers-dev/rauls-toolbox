// SPDX-License-Identifier: GPL-3.0-only

//! What each effect of the eye costs on "Day in a minute": the made-up village from midnight to midnight, in full HD.
//!
//! It is no test, because a time says something about one graphics card only. The program of the tests that draw runs it with
//! the words `drawn::eye day-in-a-minute`.

use std::time::{Duration, Instant};

use bevy::app::App;
use bevy::diagnostic::DiagnosticsStore;
use bevy::time::TimeUpdateStrategy;
use nvengine_looks::{Cost, Costs};
use nvengine_settings::SettingValue;
use nvengine_testkit::places::Village;

use super::{AUTO_EXPOSURE, BLOOM, BRIGHTNESS, DITHERING, TONE_MAPPING, choose, text};
use crate::made_up::{MadeUp, looks};

const WORD: &str = "day-in-a-minute";
const SIZE: [u32; 2] = [1920, 1080];
/// So many pictures an hour has at 60 in a second, when a day is a minute. The time of an effect is the average of the last 120.
const PICTURES: u32 = 150;

pub fn is_asked() -> bool {
    std::env::args().any(|word| word == WORD)
}

pub fn day_in_a_minute() {
    // A bench asks the card for the times of its passes; a program of a player does not, because they cost a little.
    let mut made_up = MadeUp::new(SIZE, &Village, |app| {
        looks(app);
        app.add_plugins(nvengine_wgpu_screen::PassTimesPlugin);
    });
    let frame = TimeUpdateStrategy::ManualDuration(Duration::from_secs(1) / 60);
    made_up.app.insert_resource(frame);
    let on = || SettingValue::Bool(true);
    let enhanced = [
        (BLOOM.name(), text("enhanced")),
        (AUTO_EXPOSURE.name(), on()),
        (TONE_MAPPING.name(), text("filmic")),
        (DITHERING.name(), on()),
    ];
    // The four colours are one pass, whichever is set.
    let colours = [(BRIGHTNESS.name(), SettingValue::Integer(20))];
    let [width, height] = SIZE;
    println!("{width} by {height}, for each of 24 hours, in milliseconds");
    for effects in [&[] as &[(&str, SettingValue)], &enhanced, &colours] {
        for (name, value) in effects {
            choose(&mut made_up.app, name, Some(value.clone()));
        }
        // The first pictures are without an effect, until its shaders are ready.
        for _ in 0..200 {
            let _ = made_up.picture();
        }
        let mut each = vec![Vec::new(); effects.len()];
        let mut whole = Vec::new();
        for hour in 0..24 {
            made_up.at(hour, 0);
            let since = Instant::now();
            // Each waits for the card. Without that some of the times never come.
            for _ in 0..PICTURES {
                let _ = made_up.picture();
            }
            for ((name, _), times) in effects.iter().zip(&mut each) {
                times.push(of_effect(&made_up.app, name));
            }
            whole.push(of_all(&made_up.app, since));
        }
        for ((name, _), times) in effects.iter().zip(each) {
            print(&format!("  {name}"), times);
        }
        print(
            &format!("all passes with {} of these on", effects.len()),
            whole,
        );
        for (name, _) in effects {
            choose(&mut made_up.app, name, None);
        }
    }
}

fn of_effect(app: &App, switch: &str) -> Duration {
    match app.world().resource::<Costs>().beside(switch) {
        Some(Cost::Measured(time)) => time,
        other => panic!("{switch}: {other:?}, does the driver have a clock?"),
    }
}

/// The times of all passes together that were drawn since then.
fn of_all(app: &App, since: Instant) -> Duration {
    let store = app.world().resource::<DiagnosticsStore>();
    let passes = store.iter().filter_map(|pass| {
        // What a pass measured inside of it has a longer path.
        let [_, _, "elapsed_gpu"] = pass.path().components().collect::<Vec<_>>()[..] else {
            return None;
        };
        let times = pass.measurements().filter(|time| time.time >= since);
        let (sum, count) = times.fold((0.0, 0_u32), |(sum, count), time| {
            (sum + time.value, count + 1)
        });
        (count > 0).then(|| sum / f64::from(count) / 1000.0)
    });
    Duration::from_secs_f64(passes.sum())
}

fn print(name: &str, mut times: Vec<Duration>) {
    times.sort_unstable();
    let ms = |time: Duration| time.as_secs_f64() * 1000.0;
    let [least, middle, most] = [0, times.len() / 2, times.len() - 1].map(|at| ms(times[at]));
    println!("{name:44} {middle:.3} in the middle, {least:.3} to {most:.3}");
}
