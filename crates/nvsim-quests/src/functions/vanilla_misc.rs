// SPDX-License-Identifier: GPL-3.0-only

//! The bodies of the rows in `catalogue/vanilla_misc.toml` that this domain builds.
//!
//! Only `SetQuestDelay` has a body here; the other rows of that file are documented and not built. What a script asks
//! of a quest that is not there stops it at the call, with the reason, as with the functions of
//! [`mod@crate::functions::vanilla_quests`].

use nvsim_script::{BodyCtx, CallError, FunctionTable, Value, form_at};

/// Binds the bodies of this file. The build calls it; nobody lists this file.
pub fn register(table: &mut FunctionTable) {
    table.register("SetQuestDelay", set_quest_delay);
}

/// Sets how many seconds pass between two runs of the script of a quest: `[documented]`, claim C10 of
/// `specs/quests/stages-and-objectives.md` and claim C17 of `specs/script/language-script-types-and-blocks.md`. A delay
/// of 0 means the default, not the delay of the record. What a negative delay does no page says: a `[hypothesis]`,
/// with the request `observation:quest-script-delay`.
fn set_quest_delay(ctx: &mut BodyCtx<'_>, args: &[Value]) -> Result<Value, CallError> {
    let quest = form_at(args, 0, "quest")?;
    // The row names a float, so the vm gives a float; a script that leaves the number out gives nothing, and 0 means
    // the default.
    let seconds = match args.get(1) {
        Some(Value::Float(number)) => *number,
        _ => 0.0,
    };
    // The delay is kept as an `f32`, like the one of the record of the quest.
    #[allow(clippy::cast_possible_truncation)]
    let seconds = seconds as f32;
    ctx.quests()?.set_delay(quest, seconds)?;
    Ok(Value::Nothing)
}

#[cfg(test)]
mod tests {
    use nvsim_core::Origin;
    use nvsim_script::capabilities::{NullLog, WITH_A_TRAIT};
    use nvsim_script::vm::rules::GAME_MODE;
    use nvsim_script::{Players, Value};
    use nvsim_testkit::script::{Script, count};

    use super::*;
    use crate::stores::scripts::{DEFAULT_DELAY, SCRIPTS, delay_of};
    use crate::stores::waiting::HOME;
    use crate::testing::{ANN, Game, bare, of};

    const QUEST: u32 = 0x10;
    const OTHER: u32 = 0x11;
    const SCRIPT: u32 = 0x20;

    /// The rows of the game with the bodies of this crate.
    fn functions() -> FunctionTable {
        let rows = nvdata_script::Catalogue::builtin().unwrap();
        let mut table = FunctionTable::new(rows, &WITH_A_TRAIT);
        crate::functions::register(&mut table);
        table
    }

    /// A game with two quests that name a script, each with a delay of 1 second in its record.
    fn game() -> Game {
        let script = Script::new()
            .int("n")
            .block(GAME_MODE, [count("n")])
            .record(SCRIPT);
        let quest = |local: u32| {
            let data: Vec<u8> = [0, 0, 0, 0]
                .into_iter()
                .chain(1.0_f32.to_le_bytes())
                .collect();
            bare(*b"QUST", local)
                .sub(b"SCRI", &SCRIPT.to_le_bytes())
                .sub(b"DATA", &data)
        };
        Game::of(&[script, quest(QUEST), quest(OTHER)])
    }

    #[test]
    fn the_row_says_built_and_the_body_is_bound() {
        let table = functions();
        assert!(table.is_built("SetQuestDelay"));
        // No body is bound to a row that does not say it is built, and no row that says it is built lacks one here.
        let problems = table.problems();
        assert!(
            problems
                .iter()
                .all(|problem| matches!(problem, nvsim_script::BindProblem::RowWithoutBody(_))),
            "{problems:?}"
        );
    }

    #[test]
    fn a_script_sets_the_delay_of_its_own_quest_and_of_another() {
        let table = functions();
        let origin = Origin::Script(of(0x12));
        let players = Players::new(Some(of(ANN)), vec![of(ANN)]);
        let made = game();
        let ((gave, kept), _, _) = made.first_tick(QUEST, |change| {
            let mut gave = Vec::new();
            for (quest, seconds) in [(QUEST, 2.5_f32), (OTHER, 0.0_f32)] {
                let (mut quests, mut log) = (crate::ScriptQuests::new(change), NullLog);
                let ctx = BodyCtx::new(&mut log, &origin).with_players(&players);
                let args = [
                    Value::Form(Some(of(quest))),
                    Value::Float(f64::from(seconds)),
                ];
                let called = table.call(&mut ctx.with_quests(&mut quests), "SetQuestDelay", &args);
                gave.push(called);
            }
            let change = change.borrow();
            let scripts = change.read(SCRIPTS);
            let kept = scripts.get(HOME).cloned().unwrap_or_default();
            let own = delay_of(scripts, change.forms(), of(QUEST));
            let other = delay_of(scripts, change.forms(), of(OTHER));
            (gave, (kept, own, other))
        });
        assert_eq!(gave, [Ok(Value::Nothing), Ok(Value::Nothing)]);
        let (kept, own, other) = kept;
        // The number is kept as it was given, also 0.
        assert_eq!(kept.changed.get(&of(QUEST)), Some(&2.5));
        assert_eq!(kept.changed.get(&of(OTHER)), Some(&0.0));
        // 0 means the default of 5 seconds, and not the delay of 1 second that the record names.
        assert_eq!(own, 2.5);
        assert_eq!(other, DEFAULT_DELAY);
    }

    #[test]
    fn what_is_not_there_is_refused_and_nothing_is_changed() {
        let table = functions();
        let origin = Origin::Script(of(0x12));
        let players = Players::new(Some(of(ANN)), vec![of(ANN)]);
        let made = game();
        let (((no_quest, not_a_number, no_form), kept), _, _) = made.first_tick(QUEST, |change| {
            let call = |quest: Value, seconds: Value| {
                let (mut quests, mut log) = (crate::ScriptQuests::new(change), NullLog);
                let ctx = BodyCtx::new(&mut log, &origin).with_players(&players);
                let args = [quest, seconds];
                table
                    .call(&mut ctx.with_quests(&mut quests), "SetQuestDelay", &args)
                    .unwrap_err()
                    .to_string()
            };
            // The script itself is no quest, and a delay that is not a number is refused.
            let no_quest = call(Value::Form(Some(of(SCRIPT))), Value::Float(1.0));
            let not_a_number = call(Value::Form(Some(of(QUEST))), Value::Float(f64::NAN));
            let no_form = call(Value::Form(None), Value::Float(1.0));
            let kept = change
                .borrow()
                .read(SCRIPTS)
                .get(HOME)
                .cloned()
                .unwrap_or_default();
            ((no_quest, not_a_number, no_form), kept)
        });
        assert!(no_quest.contains("no quest"), "{no_quest}");
        assert!(not_a_number.contains("not a number"), "{not_a_number}");
        assert!(no_form.contains("names no quest"), "{no_form}");
        assert_eq!(kept, crate::stores::scripts::Scripts::default());
    }
}
