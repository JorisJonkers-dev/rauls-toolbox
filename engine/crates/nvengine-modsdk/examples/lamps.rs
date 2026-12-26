// SPDX-License-Identifier: GPL-3.0-only

//! A small code mod about things of the game: each time a lamp is used its light gets wider by half,
//! three times at most. How often is kept for each lamp, so it holds after a load too.
//!
//! "Used" is "switched on" here. The engine has no event yet that says that somebody used a thing.
//!
//! The mod is the type [`Lamps`] and its manifest. A real one is a crate of its own, with one more
//! line at its end: `nvengine_modsdk::export_mod!(Lamps);`.

use nvengine_modsdk::guest::{Engine, FormId, Mod, News, Value};
use nvengine_modsdk::rows::{get_radius, mod_data_int, set_mod_data_int, set_radius};

/// What stands in `mod.toml`.
pub const MANIFEST: &str = r#"
schema_version = 2
id = "lamps"
name = "Lamps"
version = "1.0.0"
license = "GPL-3.0-only"
runtime = "component"
program = "lamps.wasm"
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
kind = "enabled"

[data]
schema = 1

[data.values]
steps = { kind = "int", each = "form" }
"#;

/// The mod.
pub struct Lamps;

impl Mod for Lamps {
    /// Hears after each tick what was switched on or off. The one value of the event says which.
    fn on_events(engine: &mut dyn Engine, news: News) {
        let enabled = engine.event_number("enabled");
        for event in news.events {
            if Some(event.kind) != enabled || event.values != [Value::Int(1)] {
                continue;
            }
            if let Some(lamp) = event.about
                && let Err(why) = widen(engine, lamp)
            {
                // When that is refused too there is nobody else to tell.
                let _ = engine.log(&format!("{lamp} stays as it is: {why}"));
            }
        }
    }
}

/// Both changes come with the next tick. So a lamp that is used twice in one tick gets one step, as
/// both read the same number.
fn widen(engine: &mut dyn Engine, lamp: FormId) -> Result<(), String> {
    // Everything can be switched on. What is no lamp, or is gone by now, has no radius.
    let Ok(radius) = get_radius(engine, Some(lamp)) else {
        return Ok(());
    };
    let steps = mod_data_int(engine, "steps", Some(lamp))?;
    if steps < 3 {
        set_mod_data_int(engine, "steps", steps + 1, Some(lamp))?;
        set_radius(engine, radius * 1.5, Some(lamp))?;
    }
    Ok(())
}
