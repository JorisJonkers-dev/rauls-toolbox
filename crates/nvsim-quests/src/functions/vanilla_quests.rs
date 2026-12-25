// SPDX-License-Identifier: GPL-3.0-only

//! The bodies of the rows in `catalogue/vanilla_quests.toml`.
//!
//! What a script asks of a quest, a stage or an objective that is not there stops it at the call, with the reason. No
//! saved page says what the game does then, so that is a `[hypothesis]`, with the request `script-quest-functions`. The
//! reasons come from [`mod@crate::stores::progress`], where a command gets the same ones.

use nvdata_resolve::FormId;
use nvsim_script::{BodyCtx, CallError, FunctionTable, Value, form_at, int_at};

/// Binds the bodies of this file. The build calls it; nobody lists this file.
pub fn register(table: &mut FunctionTable) {
    table.register("GetStage", get_stage);
    table.register("SetStage", set_stage);
    table.register("StartQuest", |ctx, args| run(ctx, args, true));
    table.register("StopQuest", |ctx, args| run(ctx, args, false));
    table.register("GetObjectiveDisplayed", |ctx, args| {
        let (quest, objective) = objective(args)?;
        let is_shown = ctx.quests()?.is_shown(quest, objective)?;
        Ok(Value::Int(is_shown.into()))
    });
    table.register("GetObjectiveCompleted", |ctx, args| {
        let (quest, objective) = objective(args)?;
        let is_completed = ctx.quests()?.is_completed(quest, objective)?;
        Ok(Value::Int(is_completed.into()))
    });
    table.register("SetObjectiveDisplayed", |ctx, args| {
        let ((quest, objective), on) = (objective(args)?, is_on(args));
        ctx.quests()?.show(quest, objective, on)?;
        Ok(Value::Nothing)
    });
    table.register("SetObjectiveCompleted", |ctx, args| {
        let ((quest, objective), on) = (objective(args)?, is_on(args));
        ctx.quests()?.complete(quest, objective, on)?;
        Ok(Value::Nothing)
    });
}

/// The highest stage: `[documented]`, claim C14 of `specs/quests/stages-and-objectives.md`.
///
/// 0 for a quest of which no stage was set is a `[hypothesis]` with the request `script-quest-functions`. A tutorial
/// says only that it is less than the first stage, 10:
/// <https://geckwiki.com/index.php?title=Bethsoft_Tutorial_Basic_Quest>.
fn get_stage(ctx: &mut BodyCtx<'_>, args: &[Value]) -> Result<Value, CallError> {
    let stage = ctx.quests()?.stage(quest(args)?)?;
    Ok(Value::Int(stage.unwrap_or(0)))
}

/// A stage that was reached already is no fault of the script: claim C15 there.
fn set_stage(ctx: &mut BodyCtx<'_>, args: &[Value]) -> Result<Value, CallError> {
    let (quest, stage) = (quest(args)?, int_at(args, 1).unwrap_or_default());
    let acting = ctx.players().acting();
    ctx.quests()?.set_stage(quest, stage, acting)?;
    Ok(Value::Nothing)
}

fn run(ctx: &mut BodyCtx<'_>, args: &[Value], runs: bool) -> Result<Value, CallError> {
    ctx.quests()?.run(quest(args)?, runs)?;
    Ok(Value::Nothing)
}

fn quest(args: &[Value]) -> Result<FormId, CallError> {
    form_at(args, 0, "quest")
}

fn objective(args: &[Value]) -> Result<(FormId, i64), CallError> {
    Ok((quest(args)?, int_at(args, 1).unwrap_or_default()))
}

/// Every number but 0 counts as 1.
fn is_on(args: &[Value]) -> bool {
    int_at(args, 2).unwrap_or_default() != 0
}

#[cfg(test)]
mod tests {
    use nvsim_core::Origin;
    use nvsim_script::capabilities::{NullLog, RecordingQuests, WITH_A_TRAIT};
    use nvsim_script::{Players, Recording};

    use super::*;
    use crate::testing::{ANN, Game, bare, of, stage as begin};
    use crate::{Mark, Progress, QuestEvent, ScriptQuests};

    const QUEST: u32 = 0x10;
    const OBJECT: u32 = 0x11;

    /// The rows of the game with the bodies of this crate.
    fn functions() -> FunctionTable {
        let rows = nvdata_script::Catalogue::builtin().unwrap();
        let mut table = FunctionTable::new(rows, &WITH_A_TRAIT);
        crate::functions::register(&mut table);
        table
    }

    fn game() -> Game {
        let quest = bare(*b"QUST", QUEST).sub(b"DATA", &[0, 0]);
        let quest = begin(begin(quest, 10), 20).sub(b"QOBJ", &1_i32.to_le_bytes());
        Game::of(&[quest, bare(*b"MISC", OBJECT)])
    }

    /// Calls these functions with these arguments, one after the other in one tick, for a script that Ann caused. Gives
    /// what each gave, how the quest is after them, and what they said.
    fn calls(calls: &[(&str, u32, &[i64])]) -> (Vec<String>, Option<Progress>, Vec<QuestEvent>) {
        let (table, origin) = (functions(), Origin::Script(of(0x12)));
        let players = Players::new(Some(of(ANN)), vec![of(ANN)]);
        game().first_tick(QUEST, |change| {
            let gave = calls.iter().map(|(name, form, numbers)| {
                let (mut quests, mut log) = (ScriptQuests::new(change), NullLog);
                let ctx = BodyCtx::new(&mut log, &origin).with_players(&players);
                let mut args = vec![Value::Form(Some(of(*form)))];
                args.extend(numbers.iter().map(|number| Value::Int(*number)));
                match table.call(&mut ctx.with_quests(&mut quests), name, &args) {
                    Ok(Value::Int(number)) => number.to_string(),
                    Ok(value) => format!("{value:?}"),
                    Err(why) => why.to_string(),
                }
            });
            gave.collect()
        })
    }

    #[test]
    fn every_row_of_the_quests_has_its_body_here_and_every_body_its_row() {
        let table = functions();
        let groups = table.catalogue().groups().iter();
        let mut rows = groups.filter(|group| group.name == "vanilla_quests");
        let rows = &rows.next().unwrap().functions;
        assert!(rows.iter().all(|row| table.is_built(&row.name)));
        let problems = table.problems();
        let mut others = problems.iter();
        assert!(
            others.all(|problem| matches!(problem, nvsim_script::BindProblem::RowWithoutBody(_))),
            "{problems:?}"
        );
    }

    #[test]
    fn a_script_sets_stages_and_reads_the_highest_one() {
        let (gave, now, said) = calls(&[
            ("GetStage", QUEST, &[]),
            ("SetStage", QUEST, &[20]),
            ("SetStage", QUEST, &[10]),
            ("SetStage", QUEST, &[20]),
            ("GetStage", QUEST, &[]),
        ]);
        assert_eq!(gave, ["0", "Nothing", "Nothing", "Nothing", "20"]);
        assert!(now.unwrap().is_running(), "a stage starts the quest");
        let stages = said.iter().filter_map(|event| match event {
            QuestEvent::Stage(event) => Some((event.stage, event.acting)),
            _ => None,
        });
        // The third call reaches nothing, and that is no fault.
        assert!(stages.eq([(20, Some(of(ANN))), (10, Some(of(ANN)))]));
    }

    #[test]
    fn a_script_starts_and_stops_a_quest() {
        let run = |names: &[&str]| {
            let all: Vec<_> = names.iter().map(|name| (*name, QUEST, &[][..])).collect();
            let (gave, now, _) = calls(&all);
            assert!(gave.iter().all(|gave| gave == "Nothing"), "{gave:?}");
            now.is_some_and(|now| now.marks.has(Mark::Running))
        };
        assert!(run(&["StartQuest"]) && run(&["StopQuest", "StartQuest", "StartQuest"]));
        assert!(!run(&["StartQuest", "StopQuest"]) && !run(&["StopQuest"]));
    }

    #[test]
    fn a_script_shows_and_completes_an_objective_and_asks_for_both() {
        let ask: [(&str, u32, &[i64]); 2] = [
            ("GetObjectiveDisplayed", QUEST, &[1]),
            ("GetObjectiveCompleted", QUEST, &[1]),
        ];
        let after = |does: &[(&'static str, i64)]| {
            let numbers: Vec<_> = does.iter().map(|(_, on)| [1, *on]).collect();
            let does = does.iter().zip(&numbers);
            let mut all: Vec<_> = does
                .map(|((name, _), on)| (*name, QUEST, &on[..]))
                .collect();
            all.extend(ask);
            let (mut gave, now, _) = calls(&all);
            let runs = now.is_some_and(|now| now.marks.has(Mark::Running));
            (gave.split_off(all.len() - 2).concat(), runs)
        };
        let (show, complete) = ("SetObjectiveDisplayed", "SetObjectiveCompleted");
        assert_eq!(after(&[]), ("00".to_owned(), false), "nobody started it");
        assert_eq!(after(&[(show, 0)]), ("00".to_owned(), false));
        assert_eq!(
            after(&[(show, 1)]),
            ("10".to_owned(), true),
            "it starts the quest"
        );
        assert_eq!(after(&[(show, 1), (complete, 1)]).0, "11");
        assert_eq!(after(&[(show, 1), (complete, 1), (show, 0)]).0, "01");
        assert_eq!(after(&[(complete, 1), (complete, 0)]).0, "00");
    }

    #[test]
    fn what_is_not_there_is_refused_with_the_reason_and_nothing_is_changed() {
        let (gave, now, said) = calls(&[
            ("GetStage", OBJECT, &[]),
            ("SetStage", OBJECT, &[10]),
            ("StartQuest", OBJECT, &[]),
            ("GetObjectiveCompleted", OBJECT, &[1]),
            ("SetStage", QUEST, &[11]),
            // No number of a stage is this large, and cut to 16 bits it would be 10.
            ("SetStage", QUEST, &[0x1_000A]),
            ("GetObjectiveDisplayed", QUEST, &[2]),
            ("SetObjectiveCompleted", QUEST, &[0x1_0000_0001, 1]),
        ]);
        let (no_quest, quest) = ("there is no quest 00000011", "the quest 00000010 has no");
        assert_eq!(gave[..4], [no_quest; 4]);
        assert_eq!(gave[4], format!("{quest} stage 11"));
        assert_eq!(gave[5], format!("{quest} stage 65546"));
        assert_eq!(gave[6], format!("{quest} objective 2"));
        assert_eq!(gave[7], format!("{quest} objective 4294967297"));
        assert_eq!((now, said), (None, vec![]));
    }

    #[test]
    fn a_variable_that_holds_no_quest_stops_the_script() {
        let mut asked = Recording::new(Origin::Script(of(0x12)));
        let table = functions();
        for name in ["GetStage", "StartQuest", "StopQuest"] {
            let refused = table.call(&mut asked.ctx(), name, &[Value::Form(None)]);
            assert_eq!(
                refused.unwrap_err().to_string(),
                "the script names no quest"
            );
        }
        assert_eq!(asked.quests, RecordingQuests::default());
    }
}
