// SPDX-License-Identifier: GPL-3.0-only

//! What the shade in corners costs on "Crowded cell": 20,000 things of 500 models in one cell, in full HD.
//!
//! It is no test, because a time says something about one graphics card only. The program of the tests that draw runs it with
//! the words `drawn::shade crowded-cell`.

#[allow(dead_code)]
#[path = "../../examples/sharp_steps/scenes.rs"]
mod scenes;

use bevy::diagnostic::{DiagnosticPath, DiagnosticsStore};
use bevy::platform::time::Instant;
use nvengine_render_wgpu::{Picture, adapter};
use nvengine_wgpu_screen::shade::AMBIENT_OCCLUSION;
use scenes::Scene;

use crate::made_up::MadeUp;
use crate::text;

/// The word that asks for this bench.
const WORD: &str = "crowded-cell";

/// The size of the pictures that are measured: full HD, as the aim of the project names it.
const SIZE: [u32; 2] = [1920, 1080];

/// So many pictures are drawn for one word after its shaders are ready, and so many before them.
const PICTURES: u32 = 16;
const WARMUP: u32 = 40;

/// What the graphics card does before it draws the picture. It is the same with every word.
const BEFORE: [&str; 6] = [
    "auxiliary_views",
    "bin_unpacking",
    "clustering",
    "early_mesh_preprocessing",
    "per_view_shadow_pass",
    "uniform_allocation",
];

pub fn is_asked() -> bool {
    std::env::args().any(|word| word == WORD)
}

pub fn crowded_cell() {
    let Some(adapter) = adapter() else {
        println!("there is nothing to draw with: no graphics driver was found");
        return;
    };
    println!("Drawing with {adapter}.");
    let mut game = Scene::CrowdedCell.begin(SIZE);
    let [width, height] = SIZE;
    println!(
        "Crowded cell, {width} by {height}: milliseconds for one picture, the middle of {PICTURES}"
    );
    for word in ["off", "low", "high", "highest"] {
        game.set(AMBIENT_OCCLUSION.name(), text(word))
            .expect("it is a setting");
        // The first pictures compile the shaders of the word, and the times of the card come some frames later.
        for _ in 0..WARMUP {
            let _ = game.picture();
        }
        let since = Instant::now();
        for _ in 0..PICTURES {
            let _ = Picture::at_once(&mut game.app);
        }
        let wall = since.elapsed().as_secs_f64() * 1000.0 / f64::from(PICTURES);
        let shade = of_pass(&game, "ssao", since);
        let whole = of_all(&game, since);
        match shade {
            Some(shade) => println!(
                "{word:8} the passes of the shade {shade:8.3} ms, all passes {whole:8.3} ms, with the wait {wall:8.3} ms"
            ),
            None => println!(
                "{word:8} the driver has no clock: all passes {whole:8.3} ms, with the wait {wall:8.3} ms"
            ),
        }
    }
}

/// The middle of the times of one pass since then, in milliseconds, or nothing when the driver has no clock.
fn of_pass(game: &MadeUp, pass: &str, since: Instant) -> Option<f64> {
    let store = game.app.world().resource::<DiagnosticsStore>();
    let path = DiagnosticPath::from_components(["render", pass, "elapsed_gpu"]);
    let times: Vec<f64> = store
        .get(&path)?
        .measurements()
        .filter(|time| time.time > since)
        .map(|time| time.value)
        .collect();
    (!times.is_empty()).then(|| middle(times))
}

/// The sum of the middle times of the passes that draw the picture since then, in milliseconds.
fn of_all(game: &MadeUp, since: Instant) -> f64 {
    let store = game.app.world().resource::<DiagnosticsStore>();
    let passes = store.iter().filter_map(|pass| {
        let name = pass.path().as_str().strip_prefix("render/")?;
        let name = name.strip_suffix("/elapsed_gpu")?;
        // A name with another one in it is a part of a pass.
        let counts = !name.contains('/') && !BEFORE.contains(&name);
        let times: Vec<f64> = pass
            .measurements()
            .filter(|time| time.time > since)
            .map(|time| time.value)
            .collect();
        (counts && !times.is_empty()).then(|| middle(times))
    });
    passes.sum()
}

/// The one that as many are above as below. There is at least one.
fn middle(mut numbers: Vec<f64>) -> f64 {
    numbers.sort_by(f64::total_cmp);
    numbers[numbers.len() / 2]
}
