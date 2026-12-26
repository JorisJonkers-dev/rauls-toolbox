// SPDX-License-Identifier: GPL-3.0-only

//! The state of the simulation, for one script.

use std::cell::RefCell;
use std::collections::BTreeMap;

use nvdata_resolve::FormId;
use nvsim_core::{Change, Origin};

use crate::capabilities::{EventSound, EventUi, NullLog};
use crate::forms::script::{Script, ScriptForm};
use crate::stores::globals::{GLOBALS, set_global};
use crate::stores::variables::{set_variable, variable};
use crate::vm::{Held, Host, Why, rules};
use crate::{Around, BodyCtx, CallError, FunctionTable, Players, Value, script_of};

/// The state of the simulation, for one script that runs. What it does carries `origin`.
pub struct InPlay<'c, 'w, A: Around> {
    pub change: RefCell<Change<'w, A::Event>>,
    pub origin: Origin,
    pub functions: &'c FunctionTable,
    pub players: &'c Players,
    /// On whom it runs. The script of a quest runs on nobody.
    pub on: Option<FormId>,
    pub form: &'c Script,
    pub own: Own,
}

/// Where the variables are that the script declares.
pub enum Own {
    /// In the state, because the reference keeps them between two runs.
    Kept { reference: FormId, script: FormId },
    /// Here, by their numbers, because they are gone when the script ends.
    Lost(BTreeMap<u32, Held>),
}

impl<A: Around> InPlay<'_, '_, A> {
    /// The script whose variables another reference has.
    fn script_of(&self, of: FormId) -> Result<FormId, Why> {
        let script = script_of::<A>(self.change.borrow().forms(), of);
        script.ok_or(Why::NoScript(of))
    }
}

impl<A: Around> Host for InPlay<'_, '_, A> {
    fn variable(&self, of: Option<FormId>, index: u32) -> Result<Held, Why> {
        let none = Why::NoVariable { of, index };
        let change = self.change.borrow();
        if let Some(of) = of {
            let script = self.script_of(of)?;
            let form = change.forms().get::<ScriptForm>(script);
            let declared = form.and_then(|form| form.script().variable(index));
            declared.ok_or(none)?;
            return Ok(variable(&change, of, script, index));
        }
        self.form.variable(index).ok_or(none)?;
        Ok(match &self.own {
            Own::Kept { reference, script } => variable(&change, *reference, *script, index),
            Own::Lost(values) => values.get(&index).copied().unwrap_or(Held::NOTHING),
        })
    }

    fn set_variable(&mut self, of: Option<FormId>, index: u32, value: Held) -> Result<(), Why> {
        let (reference, script) = match (of, &mut self.own) {
            (Some(of), _) => (of, self.script_of(of)?),
            (None, Own::Kept { reference, script }) => (*reference, *script),
            (None, Own::Lost(values)) => {
                let declared = self.form.variable(index);
                let ty = declared.ok_or(Why::NoVariable { of, index })?.ty;
                values.insert(index, rules::stored(ty, value)?);
                return Ok(());
            }
        };
        let done = set_variable(self.change.get_mut(), reference, script, index, value);
        done.map_err(|why| match why {
            Why::NoVariable { index, .. } => Why::NoVariable { of, index },
            why => why,
        })
    }

    fn global(&self, global: FormId) -> Result<f32, Why> {
        let change = self.change.borrow();
        let number = change.read(GLOBALS).get(global).copied();
        number.ok_or(Why::NoGlobal(global))
    }

    fn set_global(&mut self, global: FormId, number: f64) -> Result<(), Why> {
        set_global(self.change.get_mut(), global, number)
    }

    fn is_there(&self, form: FormId) -> bool {
        self.change.borrow().forms().record_kind(form).is_some()
    }

    fn functions(&self) -> &FunctionTable {
        self.functions
    }

    fn call(
        &mut self,
        on: Option<FormId>,
        opcode: u32,
        args: &[Value],
    ) -> Result<Value, CallError> {
        let (mut ui, mut sound) = (EventUi::new(&self.change), EventSound::new(&self.change));
        let mut world = A::world(&self.change);
        let mut inventory = A::inventory(&self.change);
        let mut quests = A::quests(&self.change);
        let mut light = A::light(&self.change);
        let mut weather = A::weather(&self.change);
        // Nobody reads the lines for the developer yet.
        let mut log = NullLog;
        let mut ctx = BodyCtx::new(&mut log, &self.origin)
            .with_players(self.players)
            .with_ui(&mut ui)
            .with_sound(&mut sound)
            .with_world(&mut world);
        if let Some(on) = on.or(self.on) {
            ctx = ctx.on(on);
        }
        if let Some(inventory) = &mut inventory {
            ctx = ctx.with_inventory(inventory);
        }
        if let Some(quests) = &mut quests {
            ctx = ctx.with_quests(quests);
        }
        if let Some(light) = &mut light {
            ctx = ctx.with_light(light);
        }
        if let Some(weather) = &mut weather {
            ctx = ctx.with_weather(weather);
        }
        self.functions.call_opcode(&mut ctx, opcode, args)
    }
}
