// SPDX-License-Identifier: GPL-3.0-only

//! What a script function gets of this domain.

use std::cell::RefCell;

use nvdata_resolve::FormId;
use nvsim_core::{Change, Refusal};
use nvsim_script::CallError;
use nvsim_script::capabilities::{Light, Lit};
use nvsim_world::forms::reference::find;

use crate::forms::cell::LAST_FROM_TEMPLATE;
use crate::stores::lamps::{Lamps, set_lamp_mark, set_lamp_value, set_radius};
use crate::stores::rooms::{
    Rooms, copy_room, set_room_mark, set_room_value, set_template, set_template_value,
};
use crate::{LampValue, Numbered, RoomValue};

/// The bridge of the capability `light`: a script changes the light with the functions of [`mod@crate::stores`], through
/// the change of the tick in which it runs. The place of a number is that in [`Numbered::ALL`].
#[derive(Clone, Copy)]
pub struct ScriptLight<'s, 'a, E>(&'s RefCell<Change<'a, E>>);

impl<'s, 'a, E> ScriptLight<'s, 'a, E> {
    /// The bridge of a script that writes through this change.
    #[must_use]
    pub const fn new(script: &'s RefCell<Change<'a, E>>) -> Self {
        Self(script)
    }
}

impl<E> Light for ScriptLight<'_, '_, E> {
    fn number(&self, light: Lit, which: u8) -> Result<f64, CallError> {
        let change = &self.0.borrow();
        let number = match light {
            Lit::Room(id) => {
                let room = Rooms::of(change).cell(id).filter(|cell| cell.is_room);
                let own = room.ok_or_else(|| not_there(light))?.own;
                own.unwrap_or_default().get(place(which)?)
            }
            Lit::Template(id) => {
                let template = Rooms::of(change).template(id);
                let template = template.ok_or_else(|| not_there(light))?;
                template.get(place(which)?)
            }
            Lit::Lamp(id) => {
                let lamp = Lamps::of(change).lamp(id);
                lamp.ok_or_else(|| not_there(light))?.get(place(which)?)
            }
        };
        Ok(number)
    }

    fn set_number(&mut self, light: Lit, which: u8, to: f64) -> Result<(), CallError> {
        let change = &mut self.0.borrow_mut();
        // The store refuses what is too large for it.
        #[allow(clippy::cast_possible_truncation)]
        let to = to as f32;
        let done = match light {
            Lit::Room(id) => set_room_value(change, id, place(which)?, to),
            Lit::Template(id) => set_template_value(change, id, place(which)?, to),
            Lit::Lamp(id) => set_lamp_value(change, id, place(which)?, to),
        };
        done.map_err(told)
    }

    fn mark(&self, light: Lit, mark: i64) -> Result<bool, CallError> {
        let change = &self.0.borrow();
        let (marks, last) = match light {
            Lit::Room(id) => {
                let marks = Rooms::of(change).cell(id).map(|cell| cell.marks);
                (marks, LAST_FROM_TEMPLATE)
            }
            Lit::Template(_) => return Err(no_mark(mark)),
            Lit::Lamp(id) => (Lamps::of(change).lamp(id).map(|lamp| lamp.marks), 31),
        };
        let marks = marks.ok_or_else(|| not_there(light))?;
        let number = u8::try_from(mark).ok().filter(|number| *number <= last);
        Ok(marks.has(number.ok_or_else(|| no_mark(mark))?))
    }

    fn set_mark(&mut self, light: Lit, mark: i64, on: bool) -> Result<(), CallError> {
        let change = &mut self.0.borrow_mut();
        let number = u8::try_from(mark).map_err(|_| no_mark(mark))?;
        let done = match light {
            Lit::Room(id) => set_room_mark(change, id, number, on),
            Lit::Template(_) => return Err(no_mark(mark)),
            Lit::Lamp(id) => set_lamp_mark(change, id, number, on),
        };
        done.map_err(told)
    }

    fn follows(&self, light: Lit) -> Result<Option<FormId>, CallError> {
        let change = &self.0.borrow();
        let rooms = Rooms::of(change);
        let followed = match light {
            Lit::Room(id) => rooms.cell(id).map(|cell| cell.template),
            Lit::Template(id) => rooms.template(id).map(|_| rooms.copied(id)),
            Lit::Lamp(_) => return Ok(None),
        };
        followed.ok_or_else(|| not_there(light))
    }

    fn follow(&mut self, light: Lit, whom: Option<FormId>) -> Result<(), CallError> {
        let change = &mut self.0.borrow_mut();
        let done = match light {
            Lit::Room(id) => set_template(change, id, whom),
            Lit::Template(id) => copy_room(change, id, whom),
            Lit::Lamp(_) => return Err(CallError::Failed("a lamp follows nobody".to_owned())),
        };
        done.map_err(told)
    }

    /// 0 for a reference that is no lamp and has no radius: claim C32.
    fn radius(&self, reference: FormId) -> Result<f64, CallError> {
        let change = &self.0.borrow();
        if find(change.forms(), reference).is_none() {
            let why = format!("there is no reference with the id {reference}");
            return Err(CallError::Failed(why));
        }
        let radius = Lamps::of(change).radius(reference);
        Ok(radius.unwrap_or_default().into())
    }

    fn set_radius(&mut self, reference: FormId, to: f64) -> Result<(), CallError> {
        #[allow(clippy::cast_possible_truncation)]
        let to = to as f32;
        set_radius(&mut self.0.borrow_mut(), reference, to).map_err(told)
    }
}

/// The number with this place.
trait Placed: Numbered {
    /// The list, in words.
    const OF: &'static str;
}

impl Placed for RoomValue {
    const OF: &'static str = "the light of a room";
}

impl Placed for LampValue {
    const OF: &'static str = "a lamp";
}

fn place<V: Placed>(which: u8) -> Result<V, CallError> {
    let none = || CallError::Failed(format!("{} has no number {which}", V::OF));
    V::of_number(which).ok_or_else(none)
}

fn not_there(light: Lit) -> CallError {
    let (what, id) = match light {
        Lit::Room(id) => ("room", id),
        Lit::Template(id) => ("template of light", id),
        Lit::Lamp(id) => ("lamp", id),
    };
    CallError::Failed(format!("there is no {what} with the id {id}"))
}

fn no_mark(mark: i64) -> CallError {
    CallError::Failed(format!("there is no mark {mark}"))
}

/// A script is told what a command would be told. The type of both functions that use it hands the refusal over.
#[allow(clippy::needless_pass_by_value)]
fn told(refusal: Refusal) -> CallError {
    CallError::Failed(refusal.to_string())
}
