// SPDX-License-Identifier: GPL-3.0-only

//! What each step of the sharp picture costs, and what it looks like on a road. Everything is made by code.
//!
//! Run it in `engine/`: `mise exec -- cargo run -p nvengine-wgpu-screen --example sharp_steps`. It measures two scenes
//! and ends. With a folder behind it, it draws the road into that folder instead, once for each step.

#[path = "../two_looks/made_up.rs"]
mod made_up;
#[path = "../two_looks/png.rs"]
mod png;
mod scenes;

use std::collections::BTreeMap;
use std::error::Error;
use std::fmt;
use std::path::Path;
use std::process::ExitCode;

use bevy::diagnostic::DiagnosticsStore;
use bevy::platform::time::Instant;
use made_up::MadeUp;
use nvengine_render_wgpu::{Picture, adapter};
use nvengine_settings::SettingValue;
use scenes::Scene;

/// The size of the pictures that are measured, and of those that are drawn into a folder.
const MEASURED: [u32; 2] = [1920, 1080];
const DRAWN: [u32; 2] = [1600, 900];

/// How often each step is measured, in turn with the others, and for how many pictures.
const PASSES: usize = 5;
const PICTURES: u32 = 48;

const FILTERING: &str = "graphics.anisotropic-filtering";
const EDGES: &str = "graphics.anti-aliasing";
const SHARPENING: &str = "graphics.sharpening";
const SCALE: &str = "graphics.render-scale";

/// Settings of the engine that are not at their default.
type Step = &'static [(&'static str, Value)];

#[derive(Clone, Copy)]
enum Value {
    Word(&'static str),
    Percent(i64),
}
use Value::{Percent, Word};

impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Word(word) => f.write_str(word),
            Percent(number) => write!(f, "{number}"),
        }
    }
}

const STEPS: [Step; 14] = [
    &[],
    &[(FILTERING, Word("2x"))],
    &[(FILTERING, Word("4x"))],
    &[(FILTERING, Word("8x"))],
    &[(FILTERING, Word("16x"))],
    &[(EDGES, Word("fxaa"))],
    &[(EDGES, Word("smaa"))],
    &[(EDGES, Word("msaa-2x"))],
    &[(EDGES, Word("msaa-4x"))],
    &[(EDGES, Word("msaa-8x"))],
    &[(SHARPENING, Percent(30))],
    &[(SCALE, Percent(75))],
    &[(SCALE, Percent(50))],
    &[
        (FILTERING, Word("16x")),
        (EDGES, Word("smaa")),
        (SHARPENING, Percent(30)),
    ],
];

fn main() -> ExitCode {
    let Some(adapter) = adapter() else {
        eprintln!("There is nothing to draw with: no graphics driver was found.");
        return ExitCode::FAILURE;
    };
    println!("Drawing with {adapter}.");
    let result = match std::env::args().nth(1) {
        Some(folder) => draw(Path::new(&folder)),
        None => Scene::MEASURED.into_iter().try_for_each(measure),
    };
    if let Err(error) = result {
        eprintln!("{error}");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}

/// The name of a step, as a line of the table and as a file.
fn name(step: Step) -> String {
    let words = step
        .iter()
        .map(|(name, value)| format!("{}-{value}", name.trim_start_matches("graphics.")));
    let words: Vec<_> = words.collect();
    if words.is_empty() {
        "off".to_owned()
    } else {
        words.join("-and-")
    }
}

/// Chooses these values, and the default of every other setting of [`STEPS`].
fn choose(game: &mut MadeUp, step: Step) -> Result<(), String> {
    let off = [
        (FILTERING, Word("off")),
        (EDGES, Word("off")),
        (SHARPENING, Percent(0)),
        (SCALE, Percent(100)),
    ];
    off.iter().chain(step).try_for_each(|(name, value)| {
        let value = match *value {
            Word(word) => SettingValue::Text(word.to_owned()),
            Percent(number) => SettingValue::Integer(number),
        };
        game.set(name, value)
    })
}

/// The game of a scene for each kind of anisotropic filtering, because the ground keeps the one with which it was loaded.
type Games = BTreeMap<String, MadeUp>;

/// The one for this step, with its values.
fn game(
    games: &mut Games,
    scene: Scene,
    size: [u32; 2],
    step: Step,
) -> Result<&mut MadeUp, String> {
    let filtering = step.iter().filter(|(setting, _)| *setting == FILTERING);
    let kind = filtering.map(|(_, value)| value.to_string()).collect();
    let game = games.entry(kind).or_insert_with(|| scene.begin(size));
    choose(game, step)?;
    Ok(game)
}

/// Draws the road with each step into the folder.
fn draw(folder: &Path) -> Result<(), Box<dyn Error>> {
    std::fs::create_dir_all(folder)?;
    let mut games = Games::new();
    for step in STEPS {
        let game = game(&mut games, Scene::Road, DRAWN, step)?;
        let picture = game.picture();
        let pixels = picture.pixels().map(|(_, [r, g, b, _])| [r, g, b]);
        let file = folder.join(format!("{}.png", name(step)));
        std::fs::write(&file, png::png(DRAWN, &pixels.collect::<Vec<_>>()))?;
        println!("{}", file.display());
    }
    Ok(())
}

/// Prints how long the graphics card takes for a picture of the scene with each step.
fn measure(scene: Scene) -> Result<(), Box<dyn Error>> {
    let [width, height] = MEASURED;
    println!(
        "\n{scene:?}, {width}x{height}: milliseconds of the graphics card for a picture, and how many more than with all off"
    );
    let mut games = Games::new();
    let mut times: Vec<Vec<f64>> = vec![Vec::new(); STEPS.len()];
    for _ in 0..PASSES {
        for (step, times) in STEPS.into_iter().zip(&mut times) {
            let game = game(&mut games, scene, MEASURED, step)?;
            let _ = game.picture();
            times.push(time(game, scene));
        }
    }
    let mut off = None;
    for (step, times) in STEPS.into_iter().zip(times) {
        let [least, most] = [f64::min, f64::max].map(|of| times.iter().copied().reduce(of));
        let noise = most
            .zip(least)
            .map_or(0.0, |(most, least)| (most - least) / 2.0);
        let middle = middle(times);
        let more = middle - *off.get_or_insert(middle);
        println!("{middle:.3} {more:+.3} (+-{noise:.3})  {}", name(step));
    }
    Ok(())
}

/// What the graphics card does before it draws the picture. It is the same with every step.
const BEFORE: [&str; 6] = [
    "auxiliary_views",
    "bin_unpacking",
    "clustering",
    "early_mesh_preprocessing",
    "per_view_shadow_pass",
    "uniform_allocation",
];

/// The sum of the middle times of the passes that draw the picture.
fn time(game: &mut MadeUp, scene: Scene) -> f64 {
    let begin = Instant::now();
    for picture in 0..PICTURES {
        scene.goes_on(game, picture, PICTURES);
        let _ = Picture::at_once(&mut game.app);
    }
    let store = game.app.world().resource::<DiagnosticsStore>();
    let passes = store.iter().filter_map(|pass| {
        let name = pass.path().as_str().strip_prefix("render/")?;
        let name = name.strip_suffix("/elapsed_gpu")?;
        // A name with another one in it is a part of a pass.
        let counts = !name.contains('/') && !BEFORE.contains(&name);
        let new = pass.measurements().filter(|one| one.time > begin);
        let new: Vec<_> = new.map(|one| one.value).collect();
        (counts && !new.is_empty()).then(|| middle(new))
    });
    passes.sum()
}

/// The one that as many are above as below. There is at least one.
fn middle(mut numbers: Vec<f64>) -> f64 {
    numbers.sort_by(f64::total_cmp);
    numbers[numbers.len() / 2]
}
