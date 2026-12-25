// SPDX-License-Identifier: GPL-3.0-only

//! A small code mod: it counts visits. A script says that there was one with `visits:Visit`, and the
//! number is still there after the game was saved and loaded.
//!
//! The mod is the type [`Visits`] and its manifest. A real one is a crate of its own, with one more
//! line at its end: `nvengine_modsdk::export_mod!(Visits);`.

use nvengine_modsdk::guest::{Answer, Engine, Mod, News, Ticket, Value};
use nvengine_modsdk::rows::{mod_data_int, set_mod_data_int};

/// What stands in `mod.toml`.
pub const MANIFEST: &str = r#"
schema_version = 2
id = "visits"
name = "Visits"
version = "1.0.0"
license = "GPL-3.0-only"
runtime = "component"
program = "visits.wasm"
permissions = ["mod_data.read", "mod_data.write", "log.write"]

[requires]
"nvengine:code-mod" = "0.4"

[[function]]
name = "Visit"
summary = "Counts so many visits more, and gives how many there were before."
returns = "int"
params = [{ name = "more", type = "int" }]

[data]
schema = 1

[data.values]
visits = { kind = "int" }
"#;

/// The mod.
pub struct Visits;

impl Mod for Visits {
    /// Runs `Visit`, the only function of the mod.
    fn call_function(engine: &mut dyn Engine, _: u32, arguments: Vec<Value>) -> Value {
        match visit(engine, &arguments) {
            Ok(before) => before.into(),
            Err(why) => {
                say(engine, &why);
                Value::Nothing
            }
        }
    }

    /// Hears in the tick after a visit whether the new number is kept.
    fn on_events(engine: &mut dyn Engine, news: News) {
        for (Ticket(ticket), answer) in &news.answers {
            let became = match answer {
                Answer::Applied { tick, .. } => format!("kept in tick {tick}"),
                Answer::Refused(why) => format!("refused: {why}"),
                Answer::Dropped => "dropped".to_owned(),
            };
            say(engine, &format!("ticket {ticket} was {became}"));
        }
    }
}

fn visit(engine: &mut dyn Engine, arguments: &[Value]) -> Result<i64, String> {
    let &[Value::Int(more)] = arguments else {
        return Err("`Visit` takes one whole number".to_owned());
    };
    let before = mod_data_int(engine, "visits", None)?;
    let Ticket(ticket) = set_mod_data_int(engine, "visits", before + more, None)?;
    say(
        engine,
        &format!("{before} visits, and {more} more under ticket {ticket}"),
    );
    Ok(before)
}

/// Writes a line into the log. When that is refused there is nobody else to tell.
fn say(engine: &mut dyn Engine, line: &str) {
    let _ = engine.log(line);
}
