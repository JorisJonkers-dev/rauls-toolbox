// SPDX-License-Identifier: GPL-3.0-only

//! The scripts that run when something happens, and not in every tick.

use std::cell::RefCell;
use std::collections::BTreeMap;

use nvdata_resolve::FormId;
use nvdata_script::unit::UnitOwner;
use nvsim_core::Change;

use crate::forms::result::result;
use crate::in_play::{InPlay, Own};
use crate::vm::{Limits, NoProgram, Stop, Why, run_result};
use crate::{Around, FunctionTable, Players};

/// Runs the script of an entry of a stage, or one of the two of a line of dialogue, from its first statement to its last.
///
/// `on` is the reference that a function is called on when the script names none, and `players` says who "the player" is.
/// What the script does has the quest or the line as its origin.
///
/// The limits are those of a script of [`GameMode`](crate::GameMode). A script calls no other one, so it ends. The variables
/// that it declares itself are gone at its end. `[hypothesis]`: no page says what becomes of them.
///
/// # Errors
///
/// Returns where it stopped and why. What it did before stays done.
pub fn run_once<A: Around>(
    change: &mut Change<'_, A::Event>,
    functions: &FunctionTable,
    owner: &UnitOwner<FormId>,
    on: Option<FormId>,
    players: &Players,
) -> Result<(), Stop> {
    let none = |why| Stop {
        place: 0,
        why: Why::NoProgram(why),
    };
    let form = result(change.forms(), owner).ok_or_else(|| none(NoProgram::NotCompiled))?;
    let plan = form.plan.as_ref().map_err(|why| none(*why))?;
    let change = change.for_script(owner.form());
    let mut host = InPlay::<A> {
        origin: change.origin().clone(),
        change: RefCell::new(change),
        functions,
        players,
        on,
        form: &form,
        own: Own::Lost(BTreeMap::new()),
    };
    let ran = run_result(plan, &form.references, Limits::DEFAULT, &mut host);
    ran.stop.map_or(Ok(()), Err)
}

#[cfg(test)]
mod tests {
    use nvdata_testkit::plugin_file::RecordSpec;
    use nvsim_core::Stores;
    use nvsim_testkit::id;
    use nvsim_testkit::script::{
        Line, On, Part, Script, Var, a_global, count, global, num, op, set_global, var,
    };

    use super::*;
    use crate::stores::globals::GLOBALS;
    use crate::testing::{Game, Places, change};

    const SUM: u32 = 0x30;
    const QUEST: u32 = 0x40;
    const LINE: u32 = 0x41;

    /// A script that adds this number to the sum. It counts its own variable first, which is 1 in every run.
    fn adds(number: &'static str) -> Script {
        let sum = [global(SUM), num(number), op("+"), var("n"), op("*")];
        Script::new()
            .int("n")
            .result([count("n"), set_global(SUM, sum)])
    }

    /// A quest with the stage 10, whose two entries have a script each, and the stage 20 without one that was compiled; and
    /// a line of dialogue with two scripts.
    fn game() -> Game {
        let stage = |quest: RecordSpec, number: i16| quest.sub(b"INDX", &number.to_le_bytes());
        let entry = |quest: RecordSpec| quest.sub(b"QSDT", &[0]);
        let quest = stage(RecordSpec::new(b"QUST", QUEST), 10);
        let quest = adds("1").add_to(entry(quest));
        // It calls something on nobody after it has added.
        let stops = Line::Set(Var::Of(On::Form(SUM), 1), vec![Part::Num("1")]);
        let sum = [global(SUM), num("2"), op("+")];
        let second =
            Script::new().result([set_global(SUM, sum), stops, set_global(SUM, [num("0")])]);
        let quest = second.add_to(entry(quest));
        let quest = entry(stage(quest, 20)).sub(b"SCHR", &[0; 20]);
        let line = adds("4").add_to(RecordSpec::new(b"INFO", LINE));
        let line = adds("8").add_to(line.sub(b"NEXT", &[]));
        Game::new(&[("Base.esm", &[], &[a_global(SUM, b'f', 0.0), quest, line])])
    }

    fn sum(stores: &Stores) -> f32 {
        *stores.get(GLOBALS).get(id(0, SUM)).unwrap()
    }

    #[test]
    fn each_script_of_a_record_runs_by_its_place_and_from_its_start() {
        let game = game();
        let mut stores = game.stores();
        let table = crate::built_in();
        let mut run = |owner| {
            let (ran, _) = change(&mut stores, |change| {
                run_once::<Places>(change, &table, &owner, None, &Players::default())
            });
            (ran.map_err(|stop| stop.to_string()), sum(&stores))
        };
        let line = |end| UnitOwner::Info {
            form: id(0, LINE),
            end,
        };
        assert_eq!(run(line(false)), (Ok(()), 4.0));
        assert_eq!(run(line(true)), (Ok(()), 12.0));
        // Its own variable is 0 again, or this would add more.
        assert_eq!(run(line(false)), (Ok(()), 16.0));
        let quest = |stage, entry| UnitOwner::QuestStage {
            form: id(0, QUEST),
            stage,
            entry,
        };
        assert_eq!(run(quest(10, 0)), (Ok(()), 17.0));
        let stops = "the script stopped at statement 1: 00000030 has no script with variables";
        assert_eq!(run(quest(10, 1)), (Err(stops.to_owned()), 19.0));
        let none = "the script stopped at statement 0: it was never compiled";
        for nothing in [quest(20, 0), quest(20, 1), quest(30, 0)] {
            assert_eq!(run(nothing), (Err(none.to_owned()), 19.0));
        }
    }
}
