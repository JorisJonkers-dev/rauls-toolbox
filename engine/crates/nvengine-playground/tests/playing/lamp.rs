// SPDX-License-Identifier: GPL-3.0-only

//! The lamp of `docs/design/making-mods.md`, and its test. The page for authors shows both.

use nvengine_modsdk::guest::{Engine, FormId, Mod, News};
use nvengine_modsdk::rows::{get_radius, mod_data_int, set_mod_data_int, set_radius};
use nvengine_playground::Playground;

pub const MANIFEST: &str = r#"
schema_version = 2
id = "lamp"
name = "The lamp that grows"
version = "1.0.0"
license = "GPL-3.0-only"
runtime = "component"
program = "lamp.wasm"
permissions = [
    "world.read",
    "light.read",
    "light.write",
    "mod_data.read",
    "mod_data.write",
    "log.write",
]

[requires]
"nvengine:code-mod" = "0.5"

[[subscription]]
kind = "activated"

[data]
schema = 1

[data.values]
steps = { kind = "int", each = "form" }
"#;

pub struct Lamp;

impl Mod for Lamp {
    fn on_events(engine: &mut dyn Engine, news: News) {
        let activated = engine.event_number("activated");
        for event in news.events {
            if Some(event.kind) == activated
                && let Some(lamp) = event.about
                && let Err(why) = grow(engine, lamp)
            {
                let _ = engine.log(&format!("{lamp} does not grow: {why}"));
            }
        }
    }
}

fn grow(engine: &mut dyn Engine, lamp: FormId) -> Result<(), String> {
    let steps = mod_data_int(engine, "steps", Some(lamp))?;
    if steps < 3 {
        let radius = get_radius(engine, Some(lamp))?;
        set_mod_data_int(engine, "steps", steps + 1, Some(lamp))?;
        set_radius(engine, radius * 1.5, Some(lamp))?;
    }
    Ok(())
}

#[test]
fn the_lamp_grows_three_times() {
    let mut w = Playground::with_mod::<Lamp>(MANIFEST);
    let lamp = w.place("lamp", &[("radius", 100.0)]);
    for _ in 0..5 {
        w.activate(lamp);
        w.tick();
    }
    w.call("GetRadius", &[lamp.into()]).equals(337.5);
    w.value("steps", Some(lamp)).equals(3);
}

/// What the mod reads is what was there before its own changes, so each step takes one tick more.
#[test]
fn every_step_comes_with_the_tick_after_the_use() {
    let mut w = Playground::with_mod::<Lamp>(MANIFEST);
    let lamp = w.place("lamp", &[("radius", 100.0)]);
    let other = w.place("lamp", &[("radius", 100.0), ("x", 500.0)]);
    let mut radii = Vec::new();
    for _ in 0..6 {
        w.activate(lamp);
        w.tick();
        radii.push(w.call("GetRadius", &[lamp.into()]).value().clone());
    }
    let radius = |radius: f64| nvengine_playground::Value::Float(radius);
    let [first, second, third] = [150.0, 225.0, 337.5].map(radius);
    let grown = [
        radius(100.0),
        first,
        second,
        third.clone(),
        third.clone(),
        third,
    ];
    assert_eq!(radii, grown);
    w.call("GetRadius", &[other.into()]).equals(100);
    w.value("steps", Some(other))
        .equals(nvengine_playground::Value::Nothing);
}
