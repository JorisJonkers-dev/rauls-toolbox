// SPDX-License-Identifier: GPL-3.0-only

//! What is known of the original engine, which cannot say it itself, and whether a load order fits an engine.

use nvplay_contract::describe::{Description, Limits};
use nvplay_contract::protocol::Verb;

/// The most plugins of the original engine. A plugin has one byte in the id of a form, and the value 255 is the one of
/// forms made at run time (ADR 0049); the check of the Load order warns from the same number on. In practice the
/// ceiling can be lower, which nobody can tell from outside.
const ORIGINAL_PLUGINS: u32 = 255;

/// The description of the original engine. It speaks no contract, so Raul speaks for it.
#[must_use]
pub fn original(version: &str) -> Description {
    Description {
        verbs: vec![Verb::Play],
        limits: Limits {
            plugins: Some(ORIGINAL_PLUGINS),
        },
        ..Description::new("original", version)
    }
}

/// Why a load order of `plugins` plugins does not fit the engine that `engine` describes. None when it fits.
#[must_use]
pub fn too_many_plugins(engine: &Description, plugins: usize) -> Option<String> {
    let limit = engine.limits.plugins?;
    (plugins as u64 > u64::from(limit)).then(|| {
        format!(
            "{plugins} plugins are active, and the engine `{}` takes {limit} at most",
            engine.engine
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_load_order_fits_up_to_the_limit_of_the_engine() {
        let original = original("1.4");
        assert_eq!(original.verbs, [Verb::Play]);
        assert_eq!(original.problems(), []);
        assert_eq!(too_many_plugins(&original, 255), None);
        assert_eq!(
            too_many_plugins(&original, 256).unwrap(),
            "256 plugins are active, and the engine `original` takes 255 at most"
        );
    }

    #[test]
    fn an_engine_without_a_limit_takes_any_load_order() {
        let engine = Description::new("made-up", "1");
        assert_eq!(too_many_plugins(&engine, 100_000), None);
    }
}
