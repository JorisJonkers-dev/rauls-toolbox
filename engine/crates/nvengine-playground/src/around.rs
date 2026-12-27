// SPDX-License-Identifier: GPL-3.0-only

//! What a script function gets of this world. `nvsim-game` has the same for the whole game and keeps it to itself.

use std::cell::RefCell;

use nvdata_resolve::FormId;
use nvsim_core::{Change, Forms, Origin};
use nvsim_items::ScriptInventory;
use nvsim_light::ScriptLight;
use nvsim_script::capabilities::{EventSound, EventUi, Inventory, Light, NullLog, World};
use nvsim_script::{Around, BodyCtx, CallError, FunctionTable, Players, Value};
use nvsim_world::Family;
use nvsim_world::forms::reference::{all, all_made, find};
use nvsim_world::stores::disabled::{FAMILIES, enable_reference};
use nvsim_world::stores::positions::{POSITIONS, move_reference};
use nvsim_world::stores::spaces::{SPACES, space_of};

use crate::event::Event;
use crate::scene;

/// The one who plays, who did everything that somebody did.
pub fn players() -> Players {
    let player = scene::player();
    Players::new(Some(player), vec![player])
}

/// Calls a function of the game with everything that this world has.
pub fn call(
    functions: &FunctionTable,
    change: Change<'_, Event>,
    on: Option<FormId>,
    name: &str,
    args: &[Value],
) -> Result<Value, CallError> {
    let origin: Origin = change.origin().clone();
    let change = RefCell::new(change);
    let (mut ui, mut sound) = (EventUi::new(&change), EventSound::new(&change));
    let (mut world, players) = (Bridge(&change), players());
    let mut inventory = ScriptInventory::new(&change);
    let mut light = ScriptLight::new(&change);
    let mut log = NullLog;
    let mut ctx = BodyCtx::new(&mut log, &origin)
        .with_players(&players)
        .with_ui(&mut ui)
        .with_sound(&mut sound)
        .with_world(&mut world)
        .with_inventory(&mut inventory)
        .with_light(&mut light);
    if let Some(on) = on {
        ctx = ctx.on(on);
    }
    functions.call(&mut ctx, name, args)
}

/// The room, for the scripts of what stands in it.
pub struct Room;

impl Around for Room {
    type Event = Event;

    fn base(forms: Forms<'_>, reference: FormId) -> Option<FormId> {
        find(forms, reference).map(|form| form.base)
    }

    fn references(forms: Forms<'_>) -> impl Iterator<Item = FormId> {
        all(forms).map(|(id, _)| id)
    }

    fn made(forms: Forms<'_>) -> impl Iterator<Item = FormId> {
        all_made(forms)
    }

    fn is_placed(change: &Change<'_, Event>, reference: FormId) -> bool {
        change.read(POSITIONS).get(reference).is_some()
    }

    fn world(script: &RefCell<Change<'_, Event>>) -> impl World {
        Bridge(script)
    }

    fn players(_: &Change<'_, Event>) -> Players {
        players()
    }

    fn inventory(script: &RefCell<Change<'_, Event>>) -> Option<impl Inventory> {
        Some(ScriptInventory::new(script))
    }

    fn light(script: &RefCell<Change<'_, Event>>) -> Option<impl Light> {
        Some(ScriptLight::new(script))
    }
}

/// The bridge of the capability `world`.
struct Bridge<'s, 'a>(&'s RefCell<Change<'a, Event>>);

impl World for Bridge<'_, '_> {
    fn move_to(&mut self, reference: FormId, xyz: [f32; 3]) -> Result<(), CallError> {
        let moved = move_reference(&mut self.0.borrow_mut(), reference, xyz);
        moved.map_err(|refusal| CallError::Failed(refusal.to_string()))
    }

    fn enable(&mut self, reference: FormId, on: bool) -> Result<(), CallError> {
        let mut change = self.0.borrow_mut();
        // Its enable parent decides.
        if change.read(FAMILIES).get(reference) == Some(&Family::Member) {
            return Ok(());
        }
        let switched = enable_reference(&mut change, reference, on);
        switched.map_err(|refusal| CallError::Failed(refusal.to_string()))
    }

    fn way(&self, from: FormId, to: FormId) -> Result<Option<[f64; 3]>, CallError> {
        let change = self.0.borrow();
        let place = |id| {
            let stands = change.read(POSITIONS).get(id)?.xyz();
            Some((stands, space_of(change.forms(), change.read(SPACES), id)))
        };
        let both = place(from).zip(place(to));
        let together = both.filter(|((_, one), (_, other))| one == other);
        Ok(together.map(|((from, _), (to, _))| {
            [0, 1, 2].map(|axis| f64::from(to[axis]) - f64::from(from[axis]))
        }))
    }
}
