// SPDX-License-Identifier: GPL-3.0-only

//! Measures on the graphics card what plants cost there.

use std::collections::BTreeMap;
use std::error::Error;

use bevy::diagnostic::DiagnosticsStore;
use nvengine_looks::{LOOK, Look, QUALITY, Quality};
use nvengine_settings::SettingValue;
use nvengine_wgpu_plants::{FOLIAGE_QUALITY, Field, GRASS_DENSITY, GRASS_DISTANCE};

use crate::made_up::MadeUp;
use crate::{SIZE, setting};

/// So many frames each step gets in a round. The times of the last 120 are kept.
const FRAMES: usize = 200;

/// The passes that draw plants, with the heading of each.
const PASSES: [(&str, &str); 2] = [
    ("main_opaque_pass_3d", "picture"),
    ("per_view_shadow_pass", "shadows"),
];

/// What is measured in one step.
struct Step {
    name: String,
    /// The distance and the density of the grass, how fine the leaves are, and whether there are trees.
    grass: [i64; 2],
    foliage: String,
    trees: bool,
    /// The shortest time of each of the [`PASSES`].
    shortest: [f64; 2],
    plants: usize,
}

/// Tells how much longer the graphics card takes for the picture and for the shadows with the grass and the trees of each preset. They
/// are drawn in the same passes as all other things, so nothing tells their time by itself.
///
/// The card changes its clock with what it has to do, and others may use it too. So every step is measured many times, each time right
/// after the same picture without plants, and of both the shortest time counts: that is the one with the highest clock.
pub fn bench(made_up: &mut MadeUp, rounds: usize) -> Result<(), Box<dyn Error>> {
    let text = |word: &str| SettingValue::Text(word.to_owned());
    let step = |name: &str, grass, foliage: &str, trees| Step {
        name: name.to_owned(),
        grass,
        foliage: foliage.to_owned(),
        trees,
        shortest: [f64::INFINITY; 2],
        plants: 0,
    };
    let mut steps = vec![step("trees alone", [0, 0], "high", true)];
    for look in [Look::Original, Look::Beautiful] {
        for quality in Quality::ALL {
            made_up.set(LOOK.name(), text(look.name()))?;
            made_up.set(QUALITY.name(), text(quality.name()))?;
            made_up.app.update();
            let foliage = made_up.word(FOLIAGE_QUALITY.name());
            let grass = [GRASS_DISTANCE, GRASS_DENSITY].map(|key| made_up.number(key));
            let name = format!("{} {}", look.name(), quality.name());
            steps.push(step(&name, grass, &foliage, true));
        }
    }
    // The other settings are the same for all.
    made_up.set(QUALITY.name(), text(Quality::High.name()))?;
    let mut nothing = step("nothing", [0, 0], "low", false);
    for _ in 0..rounds {
        for step in &mut steps {
            nothing.measure(made_up)?;
            step.measure(made_up)?;
        }
    }
    let [width, height] = SIZE;
    let [picture, shadows] = PASSES.map(|(_, heading)| heading);
    println!("{width}x{height}, the shortest of {rounds} rounds, in ms");
    println!("                   distance  density  foliage   plants  {picture}  {shadows}");
    let [without, shadows_without] = nothing.shortest;
    println!("{:55}{without:8.2} {shadows_without:8.2}", "without plants");
    for step in steps {
        let [distance, density] = step.grass;
        let [picture, shadows] = step.shortest;
        println!(
            "{:18} {distance:7} m {density:6} %  {:7} {:8} {:+8.2} {:+8.2}",
            step.name,
            step.foliage,
            step.plants,
            picture - without,
            shadows - shadows_without,
        );
    }
    Ok(())
}

impl Step {
    fn measure(&mut self, made_up: &mut MadeUp) -> Result<(), Box<dyn Error>> {
        for (key, value) in [GRASS_DISTANCE, GRASS_DENSITY].iter().zip(self.grass) {
            made_up.set(key.name(), SettingValue::Integer(value))?;
        }
        made_up.set(FOLIAGE_QUALITY.name(), setting(&self.foliage))?;
        made_up.plant(self.trees);
        let times = times(made_up);
        self.plants = made_up.app.world().resource::<Field>().plants();
        for ((pass, _), shortest) in PASSES.iter().zip(&mut self.shortest) {
            *shortest = times
                .get(*pass)
                .map_or(*shortest, |time| time.min(*shortest));
        }
        Ok(())
    }
}

/// The middle time of each pass on the card, in milliseconds.
pub fn times(made_up: &mut MadeUp) -> BTreeMap<String, f64> {
    // The grass has to grow first, and the times of the step before go.
    let _ = made_up.picture();
    let world = made_up.app.world_mut();
    world.insert_resource(DiagnosticsStore::default());
    // Nobody asks for these pictures, so the card has one after the other to draw, as in a game.
    for _ in 0..FRAMES {
        made_up.app.update();
    }
    let store = made_up.app.world().resource::<DiagnosticsStore>();
    let passes = store.iter().filter_map(|pass| {
        let path = pass.path().as_str().strip_prefix("render/")?;
        let name = path.strip_suffix("/elapsed_gpu")?;
        let mut times: Vec<f64> = pass.values().copied().collect();
        times.sort_by(f64::total_cmp);
        Some((name.to_owned(), *times.get(times.len() / 2)?))
    });
    passes.collect()
}
