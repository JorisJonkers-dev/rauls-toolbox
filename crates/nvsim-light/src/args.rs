// SPDX-License-Identifier: GPL-3.0-only

//! What the functions about light read of their arguments, and what they give.

use nvdata_resolve::FormId;
use nvsim_script::capabilities::Lit;
use nvsim_script::{BodyCtx, CallError, Value, form_at, int_at};

use crate::Numbered;

/// The form in the first place, as this kind of light. `what` says what it should be.
pub(crate) fn first(args: &[Value], kind: fn(FormId) -> Lit, what: &str) -> Result<Lit, CallError> {
    form_at(args, 0, what).map(kind)
}

/// The whole number in this place. The row says that it is there.
pub(crate) fn whole(args: &[Value], at: usize) -> i64 {
    int_at(args, at).unwrap_or_default()
}

/// The number with a fraction in this place. The row says that it is there.
pub(crate) fn float(args: &[Value], at: usize) -> f64 {
    match args.get(at) {
        Some(Value::Float(number)) => *number,
        _ => 0.0,
    }
}

/// The form in this place, or nothing where the script names none.
pub(crate) fn form(args: &[Value], at: usize) -> Option<FormId> {
    match args.get(at) {
        Some(Value::Form(form)) => *form,
        _ => None,
    }
}

/// The numbers of one kind of light, in the order in which the functions of an extender count them.
pub(crate) struct Traits<V: 'static> {
    /// The number that the first one has in a script.
    pub from: i64,
    /// All of them.
    pub order: &'static [V],
}

impl<V: Numbered> Traits<V> {
    /// The place that the domain has for the number in the second argument.
    fn place(&self, args: &[Value]) -> Result<u8, CallError> {
        let number = whole(args, 1);
        let at = usize::try_from(number.saturating_sub(self.from)).ok();
        let which = at.and_then(|at| self.order.get(at));
        let none = || CallError::Failed(format!("a light has no trait {number}"));
        which.map(|which| which.number()).ok_or_else(none)
    }

    /// The body of a function that gives a number of a light.
    pub fn get(
        &self,
        ctx: &mut BodyCtx<'_>,
        args: &[Value],
        light: Lit,
    ) -> Result<Value, CallError> {
        let number = ctx.light()?.number(light, self.place(args)?)?;
        Ok(Value::Float(number))
    }

    /// The body of a function that sets one, to the third argument.
    pub fn set(&self, ctx: &mut BodyCtx<'_>, args: &[Value], light: Lit) -> Result<(), CallError> {
        let which = self.place(args)?;
        ctx.light()?.set_number(light, which, float(args, 2))
    }
}
