// SPDX-License-Identifier: GPL-3.0-only

//! What a mod hands in where a form belongs. The rules are the same for every kind of mod and on every
//! machine, because the answer to all questions is in the state of the simulation:
//!
//! - A form has to be there at the moment when a mod hands it in. One that is gone and a number that
//!   the mod made up are the same thing: there is no form with that id. An argument like that is
//!   refused, and the mod goes on. A result like that makes the call of the mod fail.
//! - What the mod was given in a call it can give back in that call, whatever became of it.
//! - The rows for the data of the mod take a form that is gone, so that the mod can read and remove
//!   what it kept for it. The simulation refuses a new value for one.
//! - No form is a value too, and a mod says `nothing` for it, where a form can be left out.

use nvdata_resolve::FormId;
use nvdata_script::{Capability, Function, ValueType};
use nvsim_script::{CallError, Value};

use crate::border::{BadValue, cross_as};
use crate::call::Call;
use crate::runtime::Refused;

impl<C> Call<'_, C> {
    /// The form, when it is there now.
    pub fn there(&mut self, form: FormId) -> Result<FormId, BadValue> {
        let there = self.engine.has_form(form);
        there.then_some(form).ok_or(BadValue::NoForm(form.as_u64()))
    }

    /// The arguments of the mod that runs as this row takes them. Whether they are of the types of
    /// the row is not looked at.
    pub fn taken(&mut self, row: &Function, args: Vec<Value>) -> Result<Vec<Value>, Refused> {
        let forms = self.mods[self.running()].has_forms;
        let own_data = row.needs.contains(&Capability::ModData);
        let mut taken = Vec::with_capacity(args.len());
        for (nth, arg) in args.into_iter().enumerate() {
            let param = row.params.get(nth);
            let param = param.filter(|param| param.ty == ValueType::Form);
            taken.push(match (arg, param) {
                (Value::Form(Some(form)), _) if !own_data => {
                    Value::Form(Some(self.there(form).map_err(Refused::BadValue)?))
                }
                (Value::Nothing, Some(param)) if forms && param.optional => Value::Form(None),
                (Value::Int(number), Some(_)) if !forms && own_data => {
                    Value::Form(Some(by_number(number)?))
                }
                (arg, _) => arg,
            });
        }
        Ok(taken)
    }

    /// What the mod at this place gave back, when it has this type and is no form that is not there.
    /// `given` is what the mod got for the call.
    pub fn given_back(
        &mut self,
        at: usize,
        ty: ValueType,
        value: Value,
        given: &[Value],
    ) -> Result<Value, BadValue> {
        let value = match value {
            Value::Nothing if ty == ValueType::Form && self.mods[at].has_forms => Value::Form(None),
            value => cross_as(ty, value)?,
        };
        match value {
            Value::Form(Some(form)) if !given.contains(&value) => {
                self.there(form).map(|form| Value::Form(Some(form)))
            }
            value => Ok(value),
        }
    }
}

/// The form that a mod for version 0.4 of the interface names by its number, which it can do only for
/// its data.
fn by_number(number: i64) -> Result<FormId, Refused> {
    let number = u64::try_from(number).ok();
    let form = number.and_then(|number| FormId::from_u64(number).ok());
    let none = || CallError::Failed("this number is of no form".to_owned());
    form.ok_or_else(|| Refused::Call(none()))
}
