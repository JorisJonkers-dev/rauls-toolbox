// SPDX-License-Identifier: GPL-3.0-only

//! What the particles cost: on the graphics card, and on the main thread.

use std::time::{Duration, Instant};

use bevy::app::{App, Update};
use bevy::diagnostic::{Diagnostic, DiagnosticPath, DiagnosticsStore};
use bevy::ecs::resource::Resource;
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::system::ResMut;
use bevy::math::Vec3;
use nvdata_resolve::FormId;
use nvengine_loop::Stage;
use nvengine_render::place::{EmitterState, Place, SourceId};
use nvengine_settings::SettingValue;
use nvengine_wgpu_particles::{Drawn, PARTICLE_DENSITY};
use nvengine_wgpu_seam::PartSystems;

use super::made_up::MadeUp;

/// How long the parts took on the main thread in each frame.
#[derive(Resource, Debug)]
// state: presentation
struct Clock {
    begin: Instant,
    times: Vec<Duration>,
}

/// Measures the time of all parts. The particles are the only one that does anything here.
pub fn time(app: &mut App) {
    let begin = |mut clock: ResMut<'_, Clock>| clock.begin = Instant::now();
    let end = |mut clock: ResMut<'_, Clock>| {
        let time = clock.begin.elapsed();
        clock.times.push(time);
    };
    let clock = Clock {
        begin: Instant::now(),
        times: Vec::new(),
    };
    let begin = begin.after(Stage::Present).before(PartSystems);
    app.insert_resource(clock)
        .add_systems(Update, (begin, end.after(PartSystems)));
}

/// The pass in which all things are drawn that one can see through.
const PASS: [&str; 3] = ["render", "main_transparent_pass_3d", "elapsed_gpu"];
/// So many frames each step gets in a round. The times of the last 120 are kept.
const FRAMES: usize = 200;

fn middle(mut times: Vec<f64>) -> f64 {
    times.sort_by(f64::total_cmp);
    times.get(times.len() / 2).copied().unwrap_or(f64::NAN)
}

/// The milliseconds of the pass and of the main thread in the middle of many frames, and how many particles there were.
fn measure(made_up: &mut MadeUp) -> [f64; 3] {
    // The files and the shaders have to be there first, and the times of the step before go.
    super::settle(made_up);
    let world = made_up.app.world_mut();
    world.insert_resource(DiagnosticsStore::default());
    world.resource_mut::<Clock>().times.clear();
    for _ in 0..FRAMES {
        // Everything moves on, as in a game.
        world_time(made_up, Duration::from_millis(16));
        made_up.app.update();
    }
    let world = made_up.app.world();
    let store = world.resource::<DiagnosticsStore>();
    let times = store.get(&DiagnosticPath::from_components(PASS));
    let card = times.map_or(Vec::new(), |all| Diagnostic::values(all).copied().collect());
    let main = world.resource::<Clock>().times.iter();
    let main = main.map(|time| time.as_secs_f64() * 1000.0).collect();
    let count = u32::try_from(world.resource::<Drawn>().particles()).unwrap_or(u32::MAX);
    [middle(card), middle(main), count.into()]
}

fn world_time(made_up: &mut MadeUp, by: Duration) {
    made_up.app.world_mut().resource_mut::<Place>().time += by;
}

/// Puts so many camp fires beside each other, instead of everything that was there.
fn fires(made_up: &mut MadeUp, count: u16) {
    let form = FormId::from_parts(0, 0xffe).expect("it is small");
    let mut place = made_up.app.world_mut().resource_mut::<Place>();
    place.emitters = (0..count)
        .map(|number| {
            let [column, row] = [number % 10, number / 10].map(f32::from);
            let away = Vec3::new(column * 0.9 - 4.5, 0.0, -row * 2.0 - 4.0);
            let state = EmitterState {
                model: "meshes\\made\\camp fire.nif".into(),
                place: super::FIRE + away,
                rotation: bevy::math::Quat::IDENTITY,
                size: 1.0,
                seed: number.into(),
                born: Duration::ZERO,
                limit: None,
                share: 1.0,
            };
            (SourceId { form, number }, state)
        })
        .collect();
}

/// So many camp fires have about 10,000 particles.
const FIRES: u16 = 78;

/// Tells for each step of the density what this view costs, and what 10,000 particles cost. Of all rounds the
/// shortest one counts, because a card that has little to do runs slower.
pub fn run(made_up: &mut MadeUp, rounds: usize) -> Result<(), String> {
    let words = ["low", "medium", "high", "ultra"];
    // Without particles, each step of the view, and many fires.
    let mut steps = [[f64::INFINITY; 3]; 6];
    let seen = made_up.app.world().resource::<Place>().emitters.clone();
    for _ in 0..rounds {
        for (step, best) in steps.iter_mut().enumerate() {
            let word = words[step.saturating_sub(1).min(3)];
            let word = SettingValue::Text(word.to_owned());
            made_up.set(PARTICLE_DENSITY.name(), word)?;
            made_up.app.world_mut().resource_mut::<Place>().emitters = match step {
                0 | 5 => std::collections::BTreeMap::default(),
                _ => seen.clone(),
            };
            if step == 5 {
                fires(made_up, FIRES);
            }
            let [card, main, count] = measure(made_up);
            *best = [best[0].min(card), best[1].min(main), count];
        }
    }
    made_up.app.world_mut().resource_mut::<Place>().emitters = seen;
    let [width, height] = super::SIZE;
    println!("{width}x{height}, the shortest of {rounds} rounds");
    println!("step          particles   card, whole pass   card, particles   main thread");
    let names = ["none", "low", "medium", "high", "ultra", "many fires"];
    let nothing = steps[0][0];
    for (name, [card, main, count]) in names.iter().zip(steps) {
        let own = card - nothing;
        println!("{name:12}  {count:>9}   {card:>13.3} ms   {own:>12.3} ms   {main:>8.3} ms");
    }
    Ok(())
}
