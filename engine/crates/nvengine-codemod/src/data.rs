// SPDX-License-Identifier: GPL-3.0-only

//! The rows through which a mod reads and changes what it keeps.
//!
//! They are plain rows of the function table. Whoever starts the host puts [`data_rows`] into the
//! [`Offer`](crate::Offer), and its [`EngineRows`](crate::EngineRows) asks [`read_data`] and
//! [`change_data`] first.

use nvdata_resolve::FormId;
use nvdata_script::{Function, parse_group};
use nvsim_moddata::commands::{remove, set};
use nvsim_moddata::{DataProblem, DataValue, Kind, ModData, ModDataCommand};
use nvsim_script::{CallError, Value};

use crate::border::empty;
use crate::call::Caller;

/// The rows for the data of a mod.
///
/// # Panics
///
/// Panics when the file with the rows is wrong, which a test would have found.
#[must_use]
pub fn data_rows() -> Vec<Function> {
    let group = parse_group("mod_data", include_str!("data/rows.toml"));
    group.expect("the rows for the data of a mod").functions
}

/// What a mod gets to know that asks for its data and does not have it.
pub(crate) const NO_DATA: &str = "the mod has no data now";

/// What a row that reads gives the mod `caller`, or `None` when the row is not one for its data.
///
/// A mod sees only data with its own schema. Until the first tick applied the command that opens it,
/// the game can still have that of an older version.
///
/// # Errors
///
/// Returns what the mod gets to know when it declared no such value, or does not have its data.
#[must_use]
pub fn read_data(
    kept: &ModData,
    caller: Caller<'_>,
    row: &Function,
    args: &[Value],
) -> Option<Result<Value, CallError>> {
    let asked = match &*row.name {
        "HasModData" => None,
        "ModDataInt" => Some(Kind::Int),
        "ModDataFloat" => Some(Kind::Float),
        "ModDataText" => Some(Kind::Text),
        _ => return None,
    };
    let [Value::Text(name), form @ ..] = args else {
        return Some(Err(misfit(row)));
    };
    let read = about(row, form).and_then(|form| {
        let data = kept.of(caller.id);
        let data = data.filter(|data| caller.data == Some(data.schema()));
        let data = data.ok_or_else(|| CallError::Failed(NO_DATA.to_owned()))?;
        let value = data.get(form, name).map_err(|problem| said(&problem))?;
        let Some(given) = asked else {
            return Ok(Value::Int(value.is_some().into()));
        };
        // Also without a value the mod hears that it asked for the wrong kind.
        let declared = data.schema().fields().get(name).map(|field| field.kind);
        match declared.filter(|declared| *declared != given) {
            Some(declared) => Err(said(&DataProblem::WrongKind {
                name: name.clone(),
                declared,
                given,
            })),
            None => Ok(value.map_or_else(|| empty(row.returns), value_of)),
        }
    });
    Some(read)
}

/// The command for a row that writes, or `None` when the row is not one for the data of a mod. The
/// mod that calls the row is the source of the command, and nothing in it names a mod.
///
/// # Errors
///
/// Returns what the mod gets to know when the arguments make no command. Whether it declared the
/// value like that is known when the command is applied.
#[must_use]
pub fn change_data(row: &Function, args: &[Value]) -> Option<Result<ModDataCommand, CallError>> {
    let sets = match &*row.name {
        "SetModDataInt" | "SetModDataFloat" | "SetModDataText" => true,
        "RemoveModData" => false,
        _ => return None,
    };
    let command = match args {
        [Value::Text(name), value, form @ ..] if sets => about(row, form).and_then(|form| {
            let value = data_value(value).ok_or_else(|| misfit(row))?;
            let name = name.clone();
            Ok(set::Command { form, name, value }.into())
        }),
        [Value::Text(name), form @ ..] if !sets => about(row, form).map(|form| {
            let name = name.clone();
            remove::Command { form, name }.into()
        }),
        _ => Err(misfit(row)),
    };
    Some(command)
}

/// What a value is about, from the last argument of a row: a form, or the game.
fn about(row: &Function, last: &[Value]) -> Result<Option<FormId>, CallError> {
    match last {
        [] => Ok(None),
        [Value::Form(form)] => Ok(*form),
        _ => Err(misfit(row)),
    }
}

/// The value as a mod gets it.
pub(crate) fn value_of(value: &DataValue) -> Value {
    match value {
        DataValue::Int(number) => Value::Int(*number),
        DataValue::Float(number) => Value::Float(*number),
        DataValue::Text(text) => Value::Text(text.clone()),
    }
}

/// The value as it is kept, when there is one.
pub(crate) fn data_value(value: &Value) -> Option<DataValue> {
    match value {
        Value::Int(number) => Some(DataValue::Int(*number)),
        Value::Float(number) => Some(DataValue::Float(*number)),
        Value::Text(text) => Some(DataValue::Text(text.clone())),
        Value::Form(_) | Value::Nothing => None,
    }
}

fn said(problem: &DataProblem) -> CallError {
    CallError::Failed(problem.to_string())
}

/// The host has checked the arguments before, so this is a fault of whoever calls without it.
fn misfit(row: &Function) -> CallError {
    CallError::Failed(format!("the arguments do not fit `{}`", row.name))
}

#[cfg(test)]
mod tests {
    use super::*;
    use nvdata_script::{Capability, Effect};

    #[test]
    fn every_row_says_what_it_needs_and_is_known_to_one_of_the_two() {
        let kept = ModData::default();
        let id = "made-up".parse().unwrap();
        let caller = Caller {
            id: &id,
            data: None,
        };
        for row in data_rows() {
            assert_eq!(row.needs, [Capability::ModData], "{}", row.name);
            let read = read_data(&kept, caller, &row, &[]).is_some();
            let written = change_data(&row, &[]).is_some();
            assert_eq!(read, row.effect == Effect::Reads, "{}", row.name);
            assert_eq!(written, row.effect == Effect::Writes, "{}", row.name);
        }
        let mut other = data_rows().remove(0);
        other.name = "Other".to_owned();
        assert!(read_data(&kept, caller, &other, &[]).is_none());
        assert!(change_data(&other, &[]).is_none());
    }

    #[test]
    fn a_value_is_about_a_form_or_about_the_game() {
        let row = data_rows().pop().unwrap();
        assert_eq!(row.name, "RemoveModData");
        let form = FormId::from_u64(12).ok();
        let removes = |last: &[Value]| {
            let args = [&[Value::Text("mood".to_owned())], last].concat();
            change_data(&row, &args).unwrap()
        };
        let command = |form| {
            let name = "mood".to_owned();
            Ok(remove::Command { form, name }.into())
        };
        assert_eq!(removes(&[]), command(None));
        assert_eq!(removes(&[Value::Form(None)]), command(None));
        assert_eq!(removes(&[Value::Form(form)]), command(form));
        assert!(removes(&[Value::Int(12)]).is_err());
    }
}
