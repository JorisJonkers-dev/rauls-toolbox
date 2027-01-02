// SPDX-License-Identifier: GPL-3.0-only

//! What a save keeps of this domain.

use std::collections::{BTreeMap, BTreeSet};

use nvdata_resolve::FormId;
use nvsim_core::{DomainSection, Start, StoreKey, Stores, Tick};
use nvsim_save::{
    SaveError, SaveSection, SectionId, SectionReader, SectionWriter, SessionKeys, StableKey,
    Upgrade,
};

use crate::forms::cell::CellForm;
use crate::forms::mark::MarkForm;
use crate::forms::reference::{ReferenceForm, find, is_object};
use crate::space::SpaceKey;
use crate::stores::attended::{ATTENDED, CENTRES, HOME, SIDE, side};
use crate::stores::disabled::{put_back, switched};
use crate::stores::places::{FOUND, Found, VISITED, Visited};
use crate::stores::positions::POSITIONS;
use crate::stores::spaces::SPACES;
use crate::stores::turns::{TURNS, turn_of};
use crate::{CellPlace, Position, Side, Turn};

/// The section `world`: what play has changed in the stores of this domain. A domain has one section with one version,
/// and each store is a field of it.
///
/// It is a copy, so it can be written while the game goes on. Its forms are in the order of their keys, so the same
/// state gives the same bytes, also when the plugins have another order.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct WorldSection {
    /// The references that do not stand where they were put first.
    moved: BTreeMap<StableKey, Position>,
    /// The references that were made in play.
    placed: BTreeMap<StableKey, Placed>,
    /// How large the square of cells around a player is.
    side: Side,
    /// The cell in the middle of what each player attends, by their body.
    centres: BTreeMap<FormId, CellPlace>,
    /// The cells of which a player was told that somebody reached them. They would follow from the rest, but then the
    /// first tick after a load would tell it of each once more.
    attended: BTreeSet<FormId>,
    /// The references that are turned otherwise than they were put first.
    turned: BTreeMap<StableKey, Turn>,
    /// The references that were switched on or off, and whether each is on. What follows its enable parent is not here.
    switched: BTreeMap<StableKey, bool>,
    /// The references that are in another space than their plugin has them in. They are not among those that were moved or
    /// turned, because without the space neither means anything.
    crossed: BTreeMap<StableKey, Crossed>,
    /// The marks that a player has found, by the reference of each. A place that one player finds is found for all: the
    /// choice taken in `docs/design/co-op.md`, open to change. One whose plugin is gone sleeps until it is back.
    found: BTreeSet<StableKey>,
    /// The marks that a player has visited, by the same choice as `found`.
    visited: BTreeSet<StableKey>,
}

/// Where a reference is that was put into another space.
#[derive(Debug, Clone, PartialEq)]
struct Crossed {
    space: SpaceKey,
    /// Where it stands there. Nothing for one that is not in the world, like the body of a player who left.
    at: Option<Position>,
    turn: Turn,
}

/// A reference that was made in play.
#[derive(Debug, Clone, PartialEq)]
struct Placed {
    /// The object.
    object: StableKey,
    /// What its position counts in. Nothing for one from a save of version 1, which did not say it.
    space: Option<SpaceKey>,
    /// Where it was put first.
    position: Position,
    /// How it was turned then.
    turn: Turn,
}

impl DomainSection for WorldSection {
    fn of(stores: &Stores, keys: &SessionKeys<'_>, asleep: Self) -> Result<Self, SaveError> {
        let forms = stores.forms();
        let mut section = asleep;
        for id in forms.made_ids_of::<ReferenceForm>() {
            if let Some(form) = forms.get::<ReferenceForm>(id) {
                let space = form.space.map(|space| SpaceKey::of(space, *keys));
                let placed = Placed {
                    object: keys.to_stable(form.base)?,
                    space: space.transpose()?,
                    position: form.position,
                    turn: form.turn,
                };
                section.placed.insert(keys.to_stable(id)?, placed);
            }
        }
        let (positions, spaces) = (stores.get(POSITIONS), stores.get(SPACES));
        let has_crossed = |id| spaces.get(id).is_some();
        // Whoever was not in the world while the space was gone, and is in it now, came back where they are.
        section.crossed.retain(|key, crossed| {
            let id = keys.from_stable(key);
            crossed.at.is_some() || id.is_none_or(|id| positions.get(id).is_none())
        });
        // Nobody can change where a plugin puts a reference, so all others stand there.
        for id in positions.touched().filter(|id| !has_crossed(*id)) {
            let Some(position) = positions.get(id) else {
                continue;
            };
            let placed = find(forms, id).map(|form| form.position);
            if placed != Some(*position) {
                let key = keys.to_stable(id)?;
                section.crossed.remove(&key);
                section.moved.insert(key, *position);
            }
        }
        for (id, turn) in stores.get(TURNS).iter() {
            if !has_crossed(id) {
                let key = keys.to_stable(id)?;
                section.crossed.remove(&key);
                section.turned.insert(key, *turn);
            }
        }
        for (id, space) in spaces.iter() {
            let crossed = Crossed {
                space: SpaceKey::of(*space, *keys)?,
                at: positions.get(id).copied(),
                turn: turn_of(forms, stores.get(TURNS), id),
            };
            section.crossed.insert(keys.to_stable(id)?, crossed);
        }
        for (id, on) in switched(stores) {
            section.switched.insert(keys.to_stable(id)?, on);
        }
        // What sleeps is kept, and what is found or visited now comes to it.
        for (id, _) in stores.get(FOUND).iter() {
            section.found.insert(keys.to_stable(id)?);
        }
        for (id, _) in stores.get(VISITED).iter() {
            section.visited.insert(keys.to_stable(id)?);
        }
        section.side = side(stores.get(SIDE));
        let centres = stores.get(CENTRES).iter();
        section.centres = centres.map(|(body, centre)| (body, *centre)).collect();
        section.attended = stores.get(ATTENDED).iter().map(|(cell, _)| cell).collect();
        Ok(section)
    }

    /// A reference of the save stands where it was, and is turned as it was, also when its plugin has put it elsewhere
    /// since. One that is not in the save stands where its plugin puts it today. One that was made in play is there again
    /// when the plugins have its object and its space.
    ///
    /// One that is in another space than its plugin has it in is there again, or it stands where its plugin puts it until
    /// that space is back. What play does with it meanwhile counts, and then the space is forgotten.
    ///
    /// A reference that was switched is on or off as it was, with those that follow it today. When its plugin has given it
    /// an enable parent since, that one decides, and the entry sleeps.
    ///
    /// The cells that were near a player are so again. Of what no plugin has any more nothing is kept: when it is back, a
    /// player reaches it anew.
    ///
    /// A place that was found or visited is so again when its mark is there still. One whose plugin is gone, or whose record
    /// is no mark any more, sleeps until it is back.
    ///
    /// # Panics
    ///
    /// Panics when these stores were changed in a tick already.
    fn restore(mut self, stores: &mut Stores, keys: &SessionKeys<'_>) -> Self {
        self.placed.retain(|key, placed| {
            let now = self.crossed.get(key);
            let Some((id, form)) = placed.form(now, key, stores, *keys) else {
                return true;
            };
            let position = form.position;
            stores.put_back(id, form);
            let mut positions = stores.get_mut(POSITIONS).at(Tick(0), &Start::ORIGIN);
            positions.insert(id, position);
            false
        });
        let mut positions = stores.get_mut(POSITIONS).at(Tick(0), &Start::ORIGIN);
        self.moved.retain(|key, position| {
            let id = keys.from_stable(key);
            match id.filter(|id| positions.get(*id).is_some()) {
                Some(id) => {
                    positions.insert(id, *position);
                    false
                }
                None => true,
            }
        });
        self.turned.retain(|key, turn| {
            let id = keys.from_stable(key);
            let id = id.filter(|id| find(stores.forms(), *id).is_some());
            let Some(id) = id else { return true };
            put_back_turn(stores, id, *turn);
            false
        });
        self.crossed
            .retain(|key, crossed| !crossed.put_back(key, stores, *keys));
        self.switched.retain(|key, on| {
            let id = keys.from_stable(key);
            !id.is_some_and(|id| put_back(stores, id, *on))
        });
        self.found.retain(|key| {
            let id = keys.from_stable(key);
            !id.is_some_and(|id| put_back_place(stores, FOUND, id, Found))
        });
        self.visited.retain(|key| {
            let id = keys.from_stable(key);
            !id.is_some_and(|id| put_back_place(stores, VISITED, id, Visited))
        });
        let mut sides = stores.get_mut(SIDE).at(Tick(0), &Start::ORIGIN);
        sides.insert(HOME, self.side);
        let mut centres = stores.get_mut(CENTRES).at(Tick(0), &Start::ORIGIN);
        for (body, centre) in self.centres {
            centres.insert(body, centre);
        }
        for cell in self.attended {
            let form = stores.forms().get::<CellForm>(cell);
            if let Some(place) = form.and_then(|form| form.place(cell)) {
                let mut attended = stores.get_mut(ATTENDED).at(Tick(0), &Start::ORIGIN);
                attended.insert(cell, place);
            }
        }
        Self {
            moved: self.moved,
            placed: self.placed,
            turned: self.turned,
            switched: self.switched,
            crossed: self.crossed,
            found: self.found,
            visited: self.visited,
            ..Self::default()
        }
    }
}

impl Crossed {
    /// Puts the reference into its space, and returns whether it could: the plugins have both. One that was not in the world
    /// is not in it now either, also when the space is gone.
    fn put_back(&self, key: &StableKey, stores: &mut Stores, keys: SessionKeys<'_>) -> bool {
        let forms = stores.forms();
        let form = keys
            .from_stable(key)
            .and_then(|id| Some((id, find(forms, id)?.space)));
        let Some((id, first)) = form else {
            return false;
        };
        let space = self.space.in_session(keys);
        let space = space.filter(|space| space.is_there(forms).is_ok());
        let (tick, by) = (Tick(0), &Start::ORIGIN);
        if self.at.is_none() {
            stores.get_mut(POSITIONS).at(tick, by).remove(id);
        }
        let Some(space) = space else {
            return false;
        };
        // The plugin can have it there itself by now.
        if first != Some(space) {
            stores.get_mut(SPACES).at(tick, by).insert(id, space);
        }
        if let Some(at) = self.at {
            stores.get_mut(POSITIONS).at(tick, by).insert(id, at);
        }
        put_back_turn(stores, id, self.turn);
        true
    }
}

/// Turns a reference as a save has it. The plugin can have turned it in the same way since.
fn put_back_turn(stores: &mut Stores, id: FormId, turn: Turn) {
    if turn_of(stores.forms(), stores.get(TURNS), id) != turn {
        let mut turns = stores.get_mut(TURNS).at(Tick(0), &Start::ORIGIN);
        turns.insert(id, turn);
    }
}

/// Puts a place back as found or visited, and returns whether it could: the plugins have the reference, and its record is
/// a map mark still. One whose plugin is gone, or whose record is no mark any more, sleeps until it is back.
fn put_back_place<V: 'static>(
    stores: &mut Stores,
    store: StoreKey<V>,
    id: FormId,
    value: V,
) -> bool {
    let is_mark = stores
        .forms()
        .get::<MarkForm>(id)
        .is_some_and(|form| form.mark.is_some());
    if !is_mark {
        return false;
    }
    stores
        .get_mut(store)
        .at(Tick(0), &Start::ORIGIN)
        .insert(id, value);
    true
}

impl Placed {
    /// The reference with its id in this session, when the plugins have what it needs. `now` is where it is, when that is
    /// another space than the one in which it was made.
    fn form(
        &self,
        now: Option<&Crossed>,
        key: &StableKey,
        stores: &Stores,
        keys: SessionKeys<'_>,
    ) -> Option<(FormId, ReferenceForm)> {
        let forms = stores.forms();
        let id = keys.from_stable(key)?;
        let base = keys.from_stable(&self.object)?;
        let is_there = |space: &SpaceKey| {
            let space = space.in_session(keys)?;
            space.is_there(forms).ok().map(|()| space)
        };
        let first = self.space.as_ref().map(is_there);
        let form = if let Some(None) = first {
            // It has left the space that is gone, so it counts as made where it is. Else the body of a player would be lost
            // with the room in which they joined.
            let Crossed { space, at, turn } = now?;
            let at = at.unwrap_or(self.position);
            ReferenceForm::made(base, at, *turn, Some(is_there(space)?))
        } else {
            ReferenceForm::made(base, self.position, self.turn, first.flatten())
        };
        is_object(forms, base).then_some((id, form))
    }
}

/// The byte in the place of a space that nobody knows.
const NOWHERE: u8 = 0;

/// Version 4 is two lists, the side of the square of cells around a player as `u8`, and seven more lists.
///
/// 1. The references that were moved: which one, and where it stands: X, Y and Z as `f32`.
/// 2. The references that were made in play: which one, its object, its space, where it was put first, and how it was turned
///    then: the angles about X, Y and Z as `f32`. A space is 1 and a worldspace, 2 and a cell, or 0 when nobody knows it.
/// 3. The cells in the middle of what the players attend: the body, 1 with a worldspace and the two numbers of the cell as
///    `i32`, or 2 and a cell.
/// 4. The cells that are near a player.
/// 5. The references that were turned: which one, and its angles.
/// 6. The references that were switched on or off: which one, and whether it is on.
/// 7. The references that are in another space than their plugin has them in: which one, its space, whether it is in the
///    world, and only then X, Y and Z, and its angles. None of them is in the first list or the fifth.
/// 8. The marks that a player has found: which one.
/// 9. The marks that a player has visited: which one.
///
/// Version 3 ends after the seventh list. Version 2 has no turn in the second list and ends after the fourth. Version 1 is
/// the first two lists, without a space.
impl SaveSection for WorldSection {
    type State = Self;
    const ID: SectionId = SectionId::new("world");
    const VERSION: u32 = 4;
    const UPGRADES: &'static [Upgrade] = &[
        nobody_knows_the_space,
        nothing_is_turned_or_switched,
        no_place_is_found_yet,
    ];
    // Yes would mean: when this section is damaged, the player may go on, and every reference stands where its plugin
    // puts it and those that were made in play are gone, until the section is repaired.
    const CAN_START_EMPTY: bool = false;

    fn write(
        state: &Self,
        keys: &SessionKeys<'_>,
        out: &mut SectionWriter,
    ) -> Result<(), SaveError> {
        out.list(&state.moved, |out, (reference, position)| {
            out.form(reference)?;
            write_position(*position, out);
            Ok(())
        })?;
        out.list(&state.placed, |out, (reference, placed)| {
            out.form(reference)?;
            out.form(&placed.object)?;
            match &placed.space {
                Some(space) => space.write(out)?,
                None => out.u8(NOWHERE),
            }
            write_position(placed.position, out);
            placed.turn.write(out);
            Ok(())
        })?;
        out.u8(state.side.cells());
        let centres = state.centres.iter();
        let centres = centres.map(|(body, centre)| Ok((keys.to_stable(*body)?, *centre)));
        let centres: BTreeMap<_, _> = centres.collect::<Result<_, SaveError>>()?;
        out.list(&centres, |out, (body, centre)| {
            out.form(body)?;
            centre.write(*keys, out)
        })?;
        let cells = state.attended.iter().map(|cell| keys.to_stable(*cell));
        let cells: BTreeSet<_> = cells.collect::<Result<_, _>>()?;
        out.list(&cells, SectionWriter::form)?;
        out.list(&state.turned, |out, (reference, turn)| {
            out.form(reference)?;
            turn.write(out);
            Ok(())
        })?;
        out.list(&state.switched, |out, (reference, on)| {
            out.form(reference)?;
            out.bool(*on);
            Ok(())
        })?;
        out.list(&state.crossed, |out, (reference, crossed)| {
            out.form(reference)?;
            crossed.space.write(out)?;
            out.bool(crossed.at.is_some());
            if let Some(at) = crossed.at {
                write_position(at, out);
            }
            crossed.turn.write(out);
            Ok(())
        })?;
        out.list(&state.found, SectionWriter::form)?;
        out.list(&state.visited, SectionWriter::form)
    }

    fn read(input: &mut SectionReader<'_>, keys: &SessionKeys<'_>) -> Result<Self, SaveError> {
        let mut section = Self::default();
        input.list(|input| {
            let reference = input.form()?;
            let position = read_position(input)?;
            if section.moved.contains_key(&reference) {
                return Err(input.wrong(format!("{reference} was moved twice")));
            }
            section.moved.insert(reference, position);
            Ok(())
        })?;
        input.list(|input| {
            let reference = input.form()?;
            let object = input.form()?;
            let space = match input.u8()? {
                NOWHERE => None,
                kind => Some(SpaceKey::read(kind, input)?),
            };
            let position = read_position(input)?;
            let turn = Turn::read(input)?;
            if matches!(reference, StableKey::Plugin(_)) {
                return Err(input.wrong(format!("{reference} was not made in play")));
            }
            if section.placed.contains_key(&reference) {
                return Err(input.wrong(format!("{reference} was made twice")));
            }
            let placed = Placed {
                object,
                space,
                position,
                turn,
            };
            section.placed.insert(reference, placed);
            Ok(())
        })?;
        let side = Side::new(input.u8()?);
        section.side = side.map_err(|error| input.wrong(error.to_string()))?;
        input.list(|input| {
            let body = input.form()?;
            let centre = CellPlace::read(input, *keys)?;
            if let (Some(id), Some(centre)) = (keys.from_stable(&body), centre)
                && section.centres.insert(id, centre).is_some()
            {
                return Err(input.wrong(format!("{body} attends twice")));
            }
            Ok(())
        })?;
        let cells = input.list(SectionReader::form)?;
        let cells = cells.iter().filter_map(|cell| keys.from_stable(cell));
        section.attended = cells.collect();
        input.list(|input| {
            let reference = input.form()?;
            let turn = Turn::read(input)?;
            if section.turned.contains_key(&reference) {
                return Err(input.wrong(format!("{reference} was turned twice")));
            }
            section.turned.insert(reference, turn);
            Ok(())
        })?;
        input.list(|input| {
            let reference = input.form()?;
            let on = input.bool()?;
            if section.switched.contains_key(&reference) {
                return Err(input.wrong(format!("{reference} was switched twice")));
            }
            section.switched.insert(reference, on);
            Ok(())
        })?;
        input.list(|input| {
            let reference = input.form()?;
            let kind = input.u8()?;
            let space = SpaceKey::read(kind, input)?;
            let at = input.bool()?.then(|| read_position(input)).transpose()?;
            let turn = Turn::read(input)?;
            let is_elsewhere = section.moved.contains_key(&reference)
                || section.turned.contains_key(&reference)
                || section.crossed.contains_key(&reference);
            if is_elsewhere {
                return Err(input.wrong(format!("{reference} is in two places")));
            }
            let crossed = Crossed { space, at, turn };
            section.crossed.insert(reference, crossed);
            Ok(())
        })?;
        input.list(|input| {
            let place = input.form()?;
            if section.found.contains(&place) {
                return Err(input.wrong(format!("{place} was found twice")));
            }
            section.found.insert(place);
            Ok(())
        })?;
        input.list(|input| {
            let place = input.form()?;
            if section.visited.contains(&place) {
                return Err(input.wrong(format!("{place} was visited twice")));
            }
            section.visited.insert(place);
            Ok(())
        })?;
        Ok(section)
    }
}

/// From version 1 to 2: nobody knows the space of what was made in play, the square has the side that it had when this
/// version came, and nobody attends anything.
fn nobody_knows_the_space(
    input: &mut SectionReader<'_>,
    _: SessionKeys<'_>,
    out: &mut SectionWriter,
) -> Result<(), SaveError> {
    input.list_into(out, |input, out| {
        copy_form(input, out)?;
        copy_place(input, out)
    })?;
    input.list_into(out, |input, out| {
        copy_form(input, out)?;
        copy_form(input, out)?;
        out.u8(0);
        copy_place(input, out)
    })?;
    out.u8(5);
    out.u32(0);
    out.u32(0);
    Ok(())
}

/// From version 2 to 3: what was made in play is not turned, and a reference of a plugin is turned as the plugin has it, and
/// on or off as the plugins have it, and in the space where the plugin has it. What was moved in version 2 was never in
/// another space.
fn nothing_is_turned_or_switched(
    input: &mut SectionReader<'_>,
    _: SessionKeys<'_>,
    out: &mut SectionWriter,
) -> Result<(), SaveError> {
    /// A space, and with a square of a grid its two numbers. Its first byte says which.
    fn copy_space(input: &mut SectionReader<'_>, out: &mut SectionWriter) -> Result<u8, SaveError> {
        let kind = input.u8()?;
        out.u8(kind);
        if kind != 0 {
            copy_form(input, out)?;
        }
        Ok(kind)
    }
    input.list_into(out, |input, out| {
        copy_form(input, out)?;
        copy_place(input, out)
    })?;
    input.list_into(out, |input, out| {
        copy_form(input, out)?;
        copy_form(input, out)?;
        copy_space(input, out)?;
        copy_place(input, out)?;
        (0..3).for_each(|_| out.f32(0.0));
        Ok(())
    })?;
    out.u8(input.u8()?);
    input.list_into(out, |input, out| {
        copy_form(input, out)?;
        if copy_space(input, out)? == 1 {
            out.i32(input.i32()?);
            out.i32(input.i32()?);
        }
        Ok(())
    })?;
    input.list_into(out, copy_form)?;
    // Three lists with nothing in them.
    out.u32(0);
    out.u32(0);
    out.u32(0);
    Ok(())
}

/// From version 3 to 4: no place is found or visited yet.
fn no_place_is_found_yet(
    input: &mut SectionReader<'_>,
    _: SessionKeys<'_>,
    out: &mut SectionWriter,
) -> Result<(), SaveError> {
    /// A space, and with a square of a grid its two numbers. Its first byte says which.
    fn copy_space(input: &mut SectionReader<'_>, out: &mut SectionWriter) -> Result<u8, SaveError> {
        let kind = input.u8()?;
        out.u8(kind);
        if kind != 0 {
            copy_form(input, out)?;
        }
        Ok(kind)
    }
    input.list_into(out, |input, out| {
        copy_form(input, out)?;
        copy_place(input, out)
    })?;
    input.list_into(out, |input, out| {
        copy_form(input, out)?;
        copy_form(input, out)?;
        copy_space(input, out)?;
        copy_place(input, out)?;
        copy_place(input, out)
    })?;
    out.u8(input.u8()?);
    input.list_into(out, |input, out| {
        copy_form(input, out)?;
        if copy_space(input, out)? == 1 {
            out.i32(input.i32()?);
            out.i32(input.i32()?);
        }
        Ok(())
    })?;
    input.list_into(out, copy_form)?;
    input.list_into(out, |input, out| {
        copy_form(input, out)?;
        copy_place(input, out)
    })?;
    input.list_into(out, |input, out| {
        copy_form(input, out)?;
        out.bool(input.bool()?);
        Ok(())
    })?;
    input.list_into(out, |input, out| {
        copy_form(input, out)?;
        copy_space(input, out)?;
        let at = input.bool()?;
        out.bool(at);
        if at {
            copy_place(input, out)?;
        }
        copy_place(input, out)
    })?;
    // Two lists with nothing in them.
    out.u32(0);
    out.u32(0);
    Ok(())
}

fn copy_form(input: &mut SectionReader<'_>, out: &mut SectionWriter) -> Result<(), SaveError> {
    out.form(&input.form()?)
}

/// X, Y and Z.
fn copy_place(input: &mut SectionReader<'_>, out: &mut SectionWriter) -> Result<(), SaveError> {
    for _ in 0..3 {
        out.f32(input.f32()?);
    }
    Ok(())
}

fn write_position(position: Position, out: &mut SectionWriter) {
    let numbers = position.xyz().into_iter();
    numbers.for_each(|number| out.f32(number));
}

fn read_position(input: &mut SectionReader<'_>) -> Result<Position, SaveError> {
    let xyz = [input.f32()?, input.f32()?, input.f32()?];
    Position::new(xyz).map_err(|error| input.wrong(error.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stores::disabled::{DISABLED, is_enabled};
    use crate::stores::places::{is_found, is_visited};
    use crate::stores::spaces::space_of;
    use crate::testing::{
        Game, by_a_rule, cell, enable, id, made, marked, move_to, named, object, place, placed,
        send_to, standing, switched_off, turn_to, with_parent,
    };
    use crate::{Space, Stand};
    use nvdata_testkit::plugin_file::{PluginFile, RecordSpec};
    use nvsim_core::Precision;
    use nvsim_save::{SaveFile, SaveHeader, Section};
    use nvsim_testkit::{CellSpec, Plugin, Plugins, inner_cells};

    const NONE: &WorldSection = &WorldSection {
        moved: BTreeMap::new(),
        placed: BTreeMap::new(),
        side: Side::DEFAULT,
        centres: BTreeMap::new(),
        attended: BTreeSet::new(),
        turned: BTreeMap::new(),
        switched: BTreeMap::new(),
        crossed: BTreeMap::new(),
        found: BTreeSet::new(),
        visited: BTreeSet::new(),
    };

    /// How a section ended before version 3 in which nobody attends anything.
    const NO_PLAYER: &[u8] = &[5, 0, 0, 0, 0, 0, 0, 0, 0];

    /// How a section ends in which nobody attends anything, and nothing is turned, switched, in another space, found or
    /// visited.
    const NO_MORE: &[u8] = &[
        5, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    ];

    /// The cell in which references are placed.
    const ROOM: u32 = 3;

    fn empty_save() -> SaveFile {
        SaveFile::new(SaveHeader::new(Vec::new(), 0))
    }

    /// The bytes of the section for this state.
    fn saved(game: &Game, stores: &Stores, asleep: &WorldSection) -> Vec<u8> {
        let section = WorldSection::of(stores, &game.keys(), asleep.clone()).unwrap();
        let mut save = empty_save();
        save.put::<WorldSection>(&section, &game.keys()).unwrap();
        save.section(&WorldSection::ID).unwrap().body().to_vec()
    }

    fn read(game: &Game, bytes: &[u8]) -> Result<WorldSection, SaveError> {
        read_version(game, WorldSection::VERSION, bytes)
    }

    fn read_version(game: &Game, version: u32, bytes: &[u8]) -> Result<WorldSection, SaveError> {
        let mut save = empty_save();
        save.insert(Section::new(WorldSection::ID, version, bytes.to_vec()));
        save.get::<WorldSection>(&game.keys()).map(Option::unwrap)
    }

    /// The state with which the game goes on from these bytes, and what is asleep.
    fn loaded(game: &Game, bytes: &[u8]) -> (Stores, WorldSection) {
        let mut stores = game.stores();
        let asleep = read(game, bytes)
            .unwrap()
            .restore(&mut stores, &game.keys());
        (stores, asleep)
    }

    fn at(stores: &Stores, id: FormId) -> [f32; 3] {
        stores.get(POSITIONS).get(id).unwrap().xyz()
    }

    #[test]
    fn only_a_moved_reference_is_in_the_section() {
        let game = Game::new(&[(
            "Base.esm",
            &[],
            &[
                placed(0x10, 7, [1.0; 3]),
                placed(0x11, 7, [2.0; 3]),
                placed(0x12, 7, [3.0; 3]),
            ],
        )]);
        let mut stores = game.stores();
        assert_eq!(saved(&game, &stores, NONE), [&[0; 8], NO_MORE].concat());

        move_to(&mut stores, id(0, 0x11), [1.0, 0.0, -2.0]);
        // It is moved and goes back, so it stands where the plugin puts it.
        move_to(&mut stores, id(0, 0x12), [9.0; 3]);
        move_to(&mut stores, id(0, 0x12), [3.0; 3]);
        let bytes = saved(&game, &stores, NONE);
        let expected = [
            &[1, 0, 0, 0][..],         // One reference:
            &[1, 0, 0, 0],             // of the first plugin that is named,
            &[8, 0, 0, 0],             // whose name has 8 bytes,
            b"Base.esm",               //
            &[0x11, 0, 0, 0],          // with this local id,
            &1.0_f32.to_le_bytes(),    // and where it stands.
            &0.0_f32.to_le_bytes(),    //
            &(-2.0_f32).to_le_bytes(), //
            &[0, 0, 0, 0],             // None was made in play.
            NO_MORE,
        ];
        assert_eq!(bytes, expected.concat());
    }

    #[test]
    fn a_game_goes_on_from_a_save_in_the_same_state() {
        let game = Game::new(&[(
            "Base.esm",
            &[],
            &[placed(0x10, 7, [1.0; 3]), placed(0x11, 7, [2.0, 0.0, 2.0])],
        )]);
        let mut stores = game.stores();
        move_to(&mut stores, id(0, 0x10), [0.1, -7.5, 1e30]);
        // Back at its place, but with the other zero.
        move_to(&mut stores, id(0, 0x11), [9.0; 3]);
        move_to(&mut stores, id(0, 0x11), [2.0, -0.0, 2.0]);
        let (again, asleep) = loaded(&game, &saved(&game, &stores, NONE));
        assert_eq!(
            again.digest(Precision::Exact),
            stores.digest(Precision::Exact)
        );
        assert_eq!(&asleep, NONE);
    }

    #[test]
    fn the_order_of_the_plugins_changes_neither_the_bytes_nor_the_place() {
        let doors = ("Doors.esp", &[][..], &[placed(0x10, 7, [1.0; 3])][..]);
        let lamps = ("Lamps.esp", &[][..], &[placed(0x10, 7, [2.0; 3])][..]);
        let one = Game::new(&[doors, lamps]);
        let other = Game::new(&[lamps, doors]);
        let mut stores = one.stores();
        move_to(&mut stores, id(0, 0x10), [3.0; 3]);
        move_to(&mut stores, id(1, 0x10), [4.0; 3]);
        let bytes = saved(&one, &stores, NONE);
        let (again, _) = loaded(&other, &bytes);
        assert_eq!(at(&again, id(1, 0x10)), [3.0; 3]);
        assert_eq!(at(&again, id(0, 0x10)), [4.0; 3]);
        assert_eq!(saved(&other, &again, NONE), bytes);
    }

    #[test]
    fn a_new_version_of_a_plugin_moves_only_what_play_did_not() {
        let version = |xyz| {
            let records = [placed(0x10, 7, xyz), placed(0x11, 7, xyz)];
            Game::new(&[("Mod.esp", &[], &records)])
        };
        let (old, new) = (version([1.0; 3]), version([5.0; 3]));
        let mut stores = old.stores();
        move_to(&mut stores, id(0, 0x10), [2.0; 3]);
        let (again, asleep) = loaded(&new, &saved(&old, &stores, NONE));
        assert_eq!(at(&again, id(0, 0x10)), [2.0; 3]);
        assert_eq!(at(&again, id(0, 0x11)), [5.0; 3]);
        assert_eq!(&asleep, NONE);
    }

    #[test]
    fn a_reference_that_is_gone_sleeps_in_the_save_until_it_is_back() {
        let base = ("Base.esm", &[][..], &[placed(0x10, 7, [1.0; 3])][..]);
        let lamp = [placed(0x20, 7, [1.0; 3])];
        let whole = Game::new(&[base, ("Lamps.esp", &[], &lamp)]);
        let mut stores = whole.stores();
        move_to(&mut stores, id(0, 0x10), [2.0; 3]);
        move_to(&mut stores, id(1, 0x20), [3.0; 3]);
        let bytes = saved(&whole, &stores, NONE);

        let without_the_plugin = Game::new(&[base]);
        let without_the_record = Game::new(&[base, ("Lamps.esp", &[], &[])]);
        for game in [without_the_plugin, without_the_record] {
            let (mut stores, asleep) = loaded(&game, &bytes);
            assert_eq!(stores.get(POSITIONS).len(), 1, "nothing stands for it");
            move_to(&mut stores, id(0, 0x10), [4.0; 3]);
            let (back, asleep) = loaded(&whole, &saved(&game, &stores, &asleep));
            assert_eq!(at(&back, id(0, 0x10)), [4.0; 3]);
            assert_eq!(at(&back, id(1, 0x20)), [3.0; 3]);
            assert_eq!(&asleep, NONE);
        }
    }

    #[test]
    fn what_was_found_and_visited_is_so_after_a_load_and_sleeps_without_its_mark() {
        let base = ("Base.esm", &[][..], &[object(7)][..]);
        let mark =
            |local: u32| marked(named(placed(0x0100_0000 | local, 7, [1.0; 3]), "Deep Cave"));
        let places = (
            "Places.esp",
            &["Base.esm"][..],
            &[mark(0x20), mark(0x21)][..],
        );
        let whole = Game::new(&[base, places]);
        assert_eq!(whole.problems, []);
        let mut stores = whole.stores();
        let (one, other) = (id(1, 0x20), id(1, 0x21));
        by_a_rule(&mut stores, |change| {
            change.write(FOUND).insert(one, Found);
            change.write(FOUND).insert(other, Found);
            change.write(VISITED).insert(one, Visited);
            Ok(())
        });
        let bytes = saved(&whole, &stores, NONE);
        let (again, asleep) = loaded(&whole, &bytes);
        assert_eq!(&asleep, NONE);
        assert!(is_found(again.get(FOUND), one) && is_found(again.get(FOUND), other));
        assert!(is_visited(again.get(VISITED), one) && !is_visited(again.get(VISITED), other));
        assert_eq!(saved(&whole, &again, NONE), bytes);

        // Without the plugin of the marks both sleep in the save, and are back when it is.
        let without = Game::new(&[base]);
        let (stores, asleep) = loaded(&without, &bytes);
        assert!(stores.get(FOUND).is_empty() && stores.get(VISITED).is_empty());
        assert_eq!((asleep.found.len(), asleep.visited.len()), (2, 1));
        let kept = saved(&without, &stores, &asleep);
        assert_eq!(kept, bytes);
        let (back, asleep) = loaded(&whole, &kept);
        assert_eq!(&asleep, NONE);
        assert!(is_found(back.get(FOUND), one) && is_visited(back.get(VISITED), one));

        // A new version of the plugin whose record is no mark any more: the place sleeps until the mark is back.
        let changed = Game::new(&[
            base,
            (
                "Places.esp",
                &["Base.esm"][..],
                &[named(placed(0x0100_0020, 7, [1.0; 3]), "Deep Cave")][..],
            ),
        ]);
        let (stores, asleep) = loaded(&changed, &bytes);
        assert!(stores.get(FOUND).is_empty() && stores.get(VISITED).is_empty());
        assert_eq!((asleep.found.len(), asleep.visited.len()), (2, 1));
        let (back, asleep) = loaded(&whole, &saved(&changed, &stores, &asleep));
        assert_eq!(&asleep, NONE);
        assert!(is_found(back.get(FOUND), other) && is_visited(back.get(VISITED), one));
    }

    /// A game with the objects 7 and 8 and a room, in which two references were placed and one of those was moved.
    fn with_two_placed(plugins: &[Plugin<'_>]) -> (Game, Stores) {
        let game = Game::new(plugins);
        let mut stores = game.stores();
        let room = Space::Inside(id(0, ROOM));
        assert_eq!(place(&mut stores, id(0, 7), room, [2.0; 3]), made(0));
        assert_eq!(place(&mut stores, id(1, 8), room, [3.0; 3]), made(1));
        move_to(&mut stores, made(1), [4.0; 3]);
        (game, stores)
    }

    #[test]
    fn a_reference_that_was_made_in_play_is_there_again_with_its_object() {
        let base = ("Base.esm", &[][..], &[object(7), cell(ROOM, None)][..]);
        let lamps = ("Lamps.esp", &[][..], &[object(8)][..]);
        let (game, stores) = with_two_placed(&[base, lamps]);
        let bytes = saved(&game, &stores, NONE);
        let (again, asleep) = loaded(&game, &bytes);
        assert_eq!(&asleep, NONE);
        assert_eq!(saved(&game, &again, NONE), bytes);
        let id_of = id;
        for (id, object, first, now) in [
            (made(0), id(0, 7), [2.0; 3], [2.0; 3]),
            (made(1), id(1, 8), [3.0; 3], [4.0; 3]),
        ] {
            let form = again.forms().get::<ReferenceForm>(id).unwrap();
            assert_eq!((form.base, form.position.xyz()), (object, first));
            assert_eq!(form.space, Some(Space::Inside(id_of(0, ROOM))));
            assert_eq!(at(&again, id), now);
        }

        // The plugins have another order: the reference keeps its number, and its object has a new id.
        let other = Game::new(&[lamps, base]);
        let (turned, _) = loaded(&other, &bytes);
        let form = turned.forms().get::<ReferenceForm>(made(1)).unwrap();
        assert_eq!(form.base, id(0, 8));
        assert_eq!(form.space, Some(Space::Inside(id(1, ROOM))));

        // The plugin or its object is gone: the reference sleeps, with the place to which it was moved.
        for game in [
            Game::new(&[base]),
            Game::new(&[base, ("Lamps.esp", &[], &[])]),
        ] {
            let (stores, asleep) = loaded(&game, &bytes);
            assert_eq!(stores.forms().kind(made(1)), None);
            assert_eq!(stores.get(POSITIONS).len(), 1);
            let (back, asleep) = loaded(&other, &saved(&game, &stores, &asleep));
            assert_eq!(at(&back, made(1)), [4.0; 3]);
            assert_eq!(&asleep, NONE);
        }
    }

    /// A form that was made in play, which needs no name of a plugin.
    const NINE: &[u8] = &[0, 0, 0, 0, 9, 0, 0, 0];

    /// Three numbers, of which the first two are 0.
    fn xyz(last: f32) -> Vec<u8> {
        [&[0; 8], &last.to_le_bytes()[..]].concat()
    }

    fn list(items: &[Vec<u8>]) -> Vec<u8> {
        let count = u32::try_from(items.len()).unwrap().to_le_bytes();
        [&count[..], &items.concat()].concat()
    }

    #[test]
    fn a_section_that_cannot_be_true_is_refused() {
        let game = Game::new(&[("Base.esm", &[], &[object(7)])]);
        let base = &[&[1, 0, 0, 0, 8, 0, 0, 0], &b"Base.esm"[..], &[7, 0, 0, 0]].concat();
        let moved = |last| [NINE, &xyz(last)].concat();
        let made = |reference: &[u8], object: &[u8], last| {
            [reference, object, &[NOWHERE], &xyz(last), &[0; 12]].concat()
        };
        let cases = [
            (
                vec![moved(f32::NAN)],
                vec![],
                "(0, 0, NaN) is not a position",
            ),
            (
                vec![moved(1.0), moved(2.0)],
                vec![],
                "made in play:000009 was moved twice",
            ),
            (
                vec![],
                vec![made(NINE, base, f32::NAN)],
                "(0, 0, NaN) is not a position",
            ),
            (
                vec![],
                vec![made(base, NINE, 1.0)],
                "Base.esm:000007 was not made in play",
            ),
            (
                vec![],
                vec![made(NINE, NINE, 1.0), made(NINE, NINE, 2.0)],
                "made in play:000009 was made twice",
            ),
        ];
        for (moved, placed, told) in cases {
            let error = read(&game, &[list(&moved), list(&placed)].concat()).unwrap_err();
            assert!(error.to_string().contains(told), "{error}");
        }
        let of_a_kind = |kind: u8| [NINE, base, &[kind]].concat();
        let in_room = [NINE, &[2], base].concat();
        for (rest, told) in [
            (vec![4], "a square of 4 by 4 cells cannot be"),
            (
                [&[5][..], &list(&[in_room.clone(), in_room])].concat(),
                "made in play:000009 attends twice",
            ),
            (
                [&[5][..], &list(&[[NINE, &[3]].concat()])].concat(),
                "there is no space of the kind 3",
            ),
        ] {
            let error = read(&game, &[&[0; 8], &rest[..]].concat()).unwrap_err();
            assert!(error.to_string().contains(told), "{error}");
        }
        let error = read(&game, &[&[0; 4], &list(&[of_a_kind(3)])[..]].concat()).unwrap_err();
        assert!(
            error
                .to_string()
                .contains("there is no space of the kind 3"),
            "{error}"
        );
    }

    #[test]
    fn a_reference_that_was_turned_switched_or_sent_away_twice_is_refused() {
        let game = Game::new(&[("Base.esm", &[], &[object(7)])]);
        let turned = |last| [NINE, &xyz(last)].concat();
        for (turned, told) in [
            (
                vec![turned(1.0), turned(2.0)],
                "made in play:000009 was turned twice",
            ),
            (vec![turned(f32::NAN)], "(0, 0, NaN) is not a turn"),
        ] {
            let error = read(&game, &[&[0; 8], NO_PLAYER, &list(&turned)].concat()).unwrap_err();
            assert!(error.to_string().contains(told), "{error}");
        }
        let switched = |on: u8| [NINE, &[on]].concat();
        for (switched, told) in [
            (
                vec![switched(1), switched(0)],
                "made in play:000009 was switched twice",
            ),
            (vec![switched(2)], "2 is neither yes nor no"),
        ] {
            let bytes = [&[0; 8], NO_PLAYER, &[0; 4], &list(&switched)].concat();
            let error = read(&game, &bytes).unwrap_err();
            assert!(error.to_string().contains(told), "{error}");
        }
        let crossed = |kind: u8| [NINE, &[kind], NINE, &[0; 13]].concat();
        for (turned, crossed, told) in [
            (
                vec![],
                vec![crossed(2), crossed(1)],
                "made in play:000009 is in two places",
            ),
            (
                vec![turned(1.0)],
                vec![crossed(2)],
                "made in play:000009 is in two places",
            ),
            (vec![], vec![crossed(0)], "there is no space of the kind 0"),
        ] {
            let ends = [NO_PLAYER, &list(&turned), &[0; 4], &list(&crossed)];
            let error = read(&game, &[&[0; 8], &ends.concat()[..]].concat()).unwrap_err();
            assert!(error.to_string().contains(told), "{error}");
        }
    }

    #[test]
    fn a_place_that_was_found_or_visited_twice_is_refused() {
        let game = Game::new(&[("Base.esm", &[], &[object(7)])]);
        // What is read before the found ones: two lists, the side with two lists, and three more lists.
        let head = [&[0; 8], NO_PLAYER, &[0; 4], &[0; 4], &[0; 4]].concat();
        let twice = list(&[NINE.to_vec(), NINE.to_vec()]);
        let error = read(&game, &[&head[..], &twice].concat()).unwrap_err();
        assert!(
            error
                .to_string()
                .contains("made in play:000009 was found twice"),
            "{error}"
        );
        let error = read(&game, &[&head[..], &[0; 4], &twice].concat()).unwrap_err();
        assert!(
            error
                .to_string()
                .contains("made in play:000009 was visited twice"),
            "{error}"
        );
    }

    /// The bytes that version 1 had: two lists, and no space.
    #[test]
    fn a_save_of_version_1_loads_and_says_no_space() {
        let game = Game::new(&[("Base.esm", &[], &[object(7), placed(0x10, 7, [1.0; 3])])]);
        let xyz = [2.0_f32, 0.5, -3.0].map(f32::to_le_bytes).concat();
        let moved = [
            &[1, 0, 0, 0, 1, 0, 0, 0, 8, 0, 0, 0],
            &b"Base.esm"[..],
            &[0x10, 0, 0, 0],
            &xyz,
        ];
        let made_in_play = [
            &[1, 0, 0, 0][..],
            &[0, 0, 0, 0, 4, 0, 0, 0],
            &[1, 0, 0, 0, 7, 0, 0, 0],
            &xyz,
        ];
        let old = [moved.concat(), made_in_play.concat()].concat();
        let mut stores = game.stores();
        let section = read_version(&game, 1, &old).unwrap();
        assert_eq!(&section.restore(&mut stores, &game.keys()), NONE);
        assert_eq!(at(&stores, id(0, 0x10)), [2.0, 0.5, -3.0]);
        assert_eq!(at(&stores, made(4)), [2.0, 0.5, -3.0]);
        let form = stores.forms().get::<ReferenceForm>(made(4)).unwrap();
        assert_eq!((form.base, form.space), (id(0, 7), None));
        assert_eq!(side(stores.get(SIDE)), Side::DEFAULT);
        assert!(stores.get(CENTRES).is_empty() && stores.get(ATTENDED).is_empty());

        // The next save is of the present version, and nobody knows the space there either. The turn takes 12 bytes.
        let bytes = saved(&game, &stores, NONE);
        assert_eq!(bytes.len(), old.len() + 1 + 12 + NO_MORE.len());
        let (again, _) = loaded(&game, &bytes);
        assert_eq!(
            again.digest(Precision::Exact),
            stores.digest(Precision::Exact)
        );
        // Bytes after the two lists are of no version.
        let longer = [&old[..], NO_PLAYER].concat();
        assert!(read_version(&game, 1, &longer).is_err());
    }

    /// A body in a cell of a worldspace, with what it attends.
    fn attending(
        stores: &mut Stores,
        body: FormId,
        centre: CellPlace,
        cells: &[(FormId, CellPlace)],
    ) {
        let origin = Start::ORIGIN;
        stores
            .get_mut(CENTRES)
            .at(Tick(1), &origin)
            .insert(body, centre);
        for (cell, place) in cells {
            stores
                .get_mut(ATTENDED)
                .at(Tick(1), &origin)
                .insert(*cell, *place);
        }
        stores
            .get_mut(SIDE)
            .at(Tick(1), &origin)
            .insert(HOME, Side::new(7).unwrap());
    }

    #[test]
    fn what_the_players_attend_is_the_same_after_a_load_and_in_another_order_of_the_plugins() {
        let base = [object(7), RecordSpec::new(b"WRLD", 1)];
        let base = ("Base.esm", &[][..], &base[..]);
        let rooms = [cell(2, None), cell(3, None)];
        let rooms = ("Rooms.esp", &[][..], &rooms[..]);
        let game = Game::new(&[base, rooms]);
        let mut stores = game.stores();
        let room = |plugin, local| (id(plugin, local), CellPlace::Room(id(plugin, local)));
        attending(
            &mut stores,
            made(0),
            room(1, 3).1,
            &[room(1, 3), room(1, 2)],
        );
        let grid = CellPlace::Grid(id(0, 1), [-3, i32::MAX]);
        attending(&mut stores, made(1), grid, &[]);
        let bytes = saved(&game, &stores, NONE);
        let (again, asleep) = loaded(&game, &bytes);
        assert_eq!(&asleep, NONE);
        assert_eq!(
            again.digest(Precision::Exact),
            stores.digest(Precision::Exact)
        );

        let turned = Game::new(&[rooms, base]);
        let (stores, _) = loaded(&turned, &bytes);
        let centres: Vec<_> = stores.get(CENTRES).iter().map(|(_, at)| *at).collect();
        let grid = CellPlace::Grid(id(1, 1), [-3, i32::MAX]);
        assert_eq!(centres, [room(0, 3).1, grid]);
        let attended: Vec<_> = stores
            .get(ATTENDED)
            .iter()
            .map(|(id, at)| (id, *at))
            .collect();
        assert_eq!(attended, [room(0, 2), room(0, 3)]);
        assert_eq!(saved(&turned, &stores, NONE), bytes);

        // Without the plugin of the rooms nothing of them is kept, also not asleep.
        let without = Game::new(&[base]);
        let (stores, asleep) = loaded(&without, &bytes);
        assert_eq!(&asleep, NONE);
        let centres: Vec<_> = stores.get(CENTRES).iter().map(|(body, _)| body).collect();
        assert_eq!(centres, [made(1)]);
        assert!(stores.get(ATTENDED).is_empty());
        assert_eq!(side(stores.get(SIDE)).cells(), 7);
    }

    #[test]
    fn a_reference_whose_space_is_gone_sleeps_until_it_is_back() {
        let base = ("Base.esm", &[][..], &[object(7)][..]);
        let world = RecordSpec::new(b"WRLD", 1);
        let lands = [cell(ROOM, None), world];
        let lands = ("Lands.esp", &[][..], &lands[..]);
        let game = Game::new(&[base, lands]);
        for space in [Space::Inside(id(1, ROOM)), Space::World(id(1, 1))] {
            let mut stores = game.stores();
            place(&mut stores, id(0, 7), space, [2.0; 3]);
            move_to(&mut stores, made(0), [3.0; 3]);
            let bytes = saved(&game, &stores, NONE);
            for without in [
                Game::new(&[base]),
                Game::new(&[base, ("Lands.esp", &[], &[])]),
            ] {
                let (stores, asleep) = loaded(&without, &bytes);
                assert_eq!(stores.forms().kind(made(0)), None);
                let (back, asleep) = loaded(&game, &saved(&without, &stores, &asleep));
                assert_eq!(at(&back, made(0)), [3.0; 3]);
                let form = back.forms().get::<ReferenceForm>(made(0)).unwrap();
                assert_eq!(form.space, Some(space));
                assert_eq!(&asleep, NONE);
            }
        }
    }

    /// How a reference is turned.
    fn turn(stores: &Stores, id: FormId) -> [f32; 3] {
        turn_of(stores.forms(), stores.get(TURNS), id).radians()
    }

    /// The angles that `placed` gives every reference.
    const FIRST: [f32; 3] = [0.5, 0.25, 0.125];

    #[test]
    fn what_was_turned_is_turned_after_a_load_and_the_rest_follows_its_plugin() {
        let room = Space::Inside(id(0, ROOM));
        let base = [object(7), cell(ROOM, None), placed(0x10, 7, [1.0; 3])];
        let base = ("Base.esm", &[][..], &base[..]);
        let lamp = |radians| {
            [standing(
                *b"REFR",
                0x20,
                7,
                Stand::turned([1.0; 3], radians),
            )]
        };
        let whole = |lamp: &[RecordSpec]| Game::new(&[base, ("Lamps.esp", &[], lamp)]);
        let game = whole(&lamp(FIRST));
        let mut stores = game.stores();
        let lamp_id = id(1, 0x20);
        turn_to(&mut stores, lamp_id, [3.0, 0.0, -4.0]);
        let own = Stand::turned([2.0; 3], [0.0, 1.0, 0.0]);
        let still = place(&mut stores, id(0, 7), room, own);
        let turned = place(&mut stores, id(0, 7), room, own);
        turn_to(&mut stores, turned, [0.0, 0.0, 9.0]);
        let bytes = saved(&game, &stores, NONE);
        let (again, asleep) = loaded(&game, &bytes);
        assert_eq!(&asleep, NONE);
        let digest = |stores: &Stores| stores.get(TURNS).digest(Precision::Exact);
        assert_eq!(digest(&again), digest(&stores));
        let turns = [id(0, 0x10), lamp_id, still, turned].map(|id| turn(&again, id));
        assert_eq!(
            turns,
            [FIRST, [3.0, 0.0, -4.0], [0.0, 1.0, 0.0], [0.0, 0.0, 9.0]]
        );
        assert_eq!(at(&again, lamp_id), [1.0; 3]);

        // Another version of its plugin moves nothing that was turned, and one that turned it in the same way has
        // nothing to keep.
        for (new, kept) in [([7.0; 3], 2), ([3.0, 0.0, -4.0], 1)] {
            let (stores, asleep) = loaded(&whole(&lamp(new)), &bytes);
            assert_eq!(turn(&stores, lamp_id), [3.0, 0.0, -4.0]);
            assert_eq!((stores.get(TURNS).len(), &asleep), (kept, NONE));
        }

        // Its plugin is gone, and back.
        let without = Game::new(&[base]);
        let (stores, asleep) = loaded(&without, &bytes);
        assert_eq!(stores.get(TURNS).len(), 1);
        assert_ne!(&asleep, NONE);
        let kept = saved(&without, &stores, &asleep);
        assert_eq!(kept, bytes);
        assert_eq!(turn(&loaded(&game, &kept).0, lamp_id), [3.0, 0.0, -4.0]);
    }

    #[test]
    fn what_was_switched_is_so_after_a_load_with_its_children_and_sleeps_without_its_plugin() {
        let there = |local| placed(local, 7, [1.0; 3]);
        // The lamp 0x10 is on and the lamp 0x11 is off. A reference of another plugin follows each.
        let base = [
            object(7),
            cell(ROOM, None),
            there(0x10),
            switched_off(there(0x11)),
        ];
        let base = ("Base.esm", &[][..], &base[..]);
        let follow = [
            with_parent(there(0x0100_0020), 0x10, false),
            with_parent(there(0x0100_0021), 0x11, true),
            there(0x0100_0022),
        ];
        let follow = ("Follow.esp", &["Base.esm"][..], &follow[..]);
        let whole = Game::new(&[base, follow]);
        let mut stores = whole.stores();
        let ids = [(0, 0x10), (0, 0x11), (1, 0x20), (1, 0x21), (1, 0x22)];
        let ids = ids.map(|(plugin, local)| id(plugin, local));
        let on = |stores: &Stores| ids.map(|id| is_enabled(stores.get(DISABLED), id));
        assert_eq!(on(&stores), [true, false, true, true, true]);
        let digest = |stores: &Stores| stores.get(DISABLED).digest(Precision::Exact);
        assert_eq!(saved(&whole, &stores, NONE), [&[0; 8], NO_MORE].concat());

        enable(&mut stores, ids[0], false);
        enable(&mut stores, ids[1], true);
        enable(&mut stores, ids[4], false);
        let room = Space::Inside(id(0, ROOM));
        let own = place(&mut stores, id(0, 7), room, [2.0; 3]);
        enable(&mut stores, own, false);
        let switched = [false, true, false, false, false];
        assert_eq!(on(&stores), switched);
        let bytes = saved(&whole, &stores, NONE);
        let (again, asleep) = loaded(&whole, &bytes);
        assert_eq!((on(&again), digest(&again)), (switched, digest(&stores)));
        assert!(!is_enabled(again.get(DISABLED), own));
        // The children are not in the save: four entries of 1 byte and a form.
        assert_eq!(
            asleep.switched.len() + read(&whole, &bytes).unwrap().switched.len(),
            4
        );

        // Without the other plugin its own reference sleeps, and what follows is switched when it is back.
        let without = Game::new(&[base]);
        let (stores, asleep) = loaded(&without, &bytes);
        assert_eq!(asleep.switched.len(), 1);
        let (back, asleep) = loaded(&whole, &saved(&without, &stores, &asleep));
        assert_eq!((on(&back), &asleep), (switched, NONE));

        // A new version of the plugin that says the same has nothing to keep, and one that gives a parent decides.
        let version = |record| Game::new(&[base, ("Follow.esp", &["Base.esm"], &[record])]);
        let last = there(0x0100_0022);
        let (stores, asleep) = loaded(&version(switched_off(last.clone())), &bytes);
        assert!(!is_enabled(stores.get(DISABLED), ids[4]));
        assert_eq!(
            (switched_of(&stores).contains(&ids[4]), &asleep),
            (false, NONE)
        );
        let decided = version(with_parent(last, 0x11, false));
        let (stores, asleep) = loaded(&decided, &bytes);
        assert!(is_enabled(stores.get(DISABLED), ids[4]));
        assert_eq!(saved(&decided, &stores, &asleep), bytes);
    }

    #[test]
    fn who_went_through_a_door_is_there_after_a_load_and_waits_outside_while_the_room_is_gone() {
        let world = RecordSpec::new(b"WRLD", 1);
        let body = placed(0x10, 7, [1.0; 3]);
        let base = [object(7), cell(ROOM, None), world, body];
        let base = ("Base.esm", &[][..], &base[..]);
        let room = [cell(ROOM, None)];
        let whole = Game::new(&[base, ("Rooms.esp", &[], &room)]);
        let mut stores = whole.stores();
        let (body, first) = (id(0, 0x10), Space::Inside(id(0, ROOM)));
        let behind = Space::Inside(id(1, ROOM));
        let own = place(&mut stores, id(0, 7), first, [2.0; 3]);
        // One who left the world while they were behind the door, as a player does.
        let left = place(&mut stores, id(0, 7), first, [2.0; 3]);
        let there = Stand::turned([5.0; 3], [0.0, 0.0, 2.0]);
        for reference in [body, own, left] {
            send_to(&mut stores, reference, behind, there);
        }
        by_a_rule(&mut stores, |change| {
            change.write(POSITIONS).remove(left);
            Ok(())
        });
        let bytes = saved(&whole, &stores, NONE);
        let section = read(&whole, &bytes).unwrap();
        assert!(section.moved.is_empty() && section.turned.is_empty());
        let is_at = |stores: &Stores, id| {
            let space = space_of(stores.forms(), stores.get(SPACES), id);
            (space, at(stores, id), turn(stores, id))
        };
        let (again, asleep) = loaded(&whole, &bytes);
        assert_eq!(&asleep, NONE);
        for id in [body, own] {
            assert_eq!(is_at(&again, id), (Some(behind), [5.0; 3], [0.0, 0.0, 2.0]));
        }
        assert_eq!(again.get(POSITIONS).get(left), None);
        let space = space_of(again.forms(), again.get(SPACES), left);
        assert_eq!(space, Some(behind));
        let digest = |stores: &Stores| stores.get(SPACES).digest(Precision::Exact);
        assert_eq!(digest(&again), digest(&stores));

        // The room is gone: everybody stands where they were first, and what sleeps is still in the save.
        for without in [
            Game::new(&[base]),
            Game::new(&[base, ("Rooms.esp", &[], &[])]),
        ] {
            let (mut stores, asleep) = loaded(&without, &bytes);
            assert!(stores.get(SPACES).is_empty());
            assert_eq!(is_at(&stores, body), (None, [1.0; 3], FIRST));
            assert_eq!(is_at(&stores, own), (Some(first), [2.0; 3], [0.0; 3]));
            assert_eq!(asleep.crossed.len(), 3);
            // Whoever had left is not back because the room is gone.
            assert_eq!(stores.get(POSITIONS).get(left), None);
            let (back, asleep_again) = loaded(&whole, &saved(&without, &stores, &asleep));
            assert_eq!(back.get(POSITIONS).get(left), None);
            assert_eq!(digest(&back), digest(&again));
            assert_eq!(
                is_at(&back, body),
                (Some(behind), [5.0; 3], [0.0, 0.0, 2.0])
            );
            assert_eq!(&asleep_again, NONE);

            // Play goes on without the room: who was moved or turned meanwhile stays.
            move_to(&mut stores, body, [7.0; 3]);
            turn_to(&mut stores, own, [1.0; 3]);
            // And whoever came back is where they came back, also when they were made just there.
            by_a_rule(&mut stores, |change| {
                let first = change.forms().get::<ReferenceForm>(left).unwrap().position;
                change.write(POSITIONS).insert(left, first);
                Ok(())
            });
            let (back, asleep) = loaded(&whole, &saved(&without, &stores, &asleep));
            assert_eq!(is_at(&back, left), (Some(first), [2.0; 3], [0.0; 3]));
            assert_eq!(is_at(&back, body), (None, [7.0; 3], FIRST));
            assert_eq!(is_at(&back, own), (Some(first), [2.0; 3], [1.0; 3]));
            assert_eq!(&asleep, NONE);
        }
    }

    #[test]
    fn whoever_left_the_room_where_they_were_made_stays_when_that_room_is_gone() {
        let base = [object(7), cell(ROOM, None)];
        let base = ("Base.esm", &[][..], &base[..]);
        let whole = Game::new(&[base, ("Rooms.esp", &[], &[cell(ROOM, None)])]);
        let mut stores = whole.stores();
        let (gone, stays) = (Space::Inside(id(1, ROOM)), Space::Inside(id(0, ROOM)));
        let [one, other] = [(); 2].map(|()| place(&mut stores, id(0, 7), gone, [2.0; 3]));
        let there = Stand::turned([5.0; 3], [0.0, 0.0, 2.0]);
        send_to(&mut stores, one, stays, there);
        let bytes = saved(&whole, &stores, NONE);

        let without = Game::new(&[base]);
        let (stores, asleep) = loaded(&without, &bytes);
        let is_at = |stores: &Stores, id| {
            let space = space_of(stores.forms(), stores.get(SPACES), id);
            (space, at(stores, id), turn(stores, id))
        };
        let expected = (Some(stays), [5.0; 3], [0.0, 0.0, 2.0]);
        assert_eq!(is_at(&stores, one), expected);
        assert_eq!(stores.forms().kind(other), None);
        assert_eq!((asleep.placed.len(), asleep.crossed.len()), (1, 0));
        // And it is so when the room is back, where the other one still is.
        let (back, asleep) = loaded(&whole, &saved(&without, &stores, &asleep));
        assert_eq!(is_at(&back, one), expected);
        assert_eq!(is_at(&back, other), (Some(gone), [2.0; 3], [0.0; 3]));
        assert_eq!(&asleep, NONE);
    }

    #[test]
    fn a_plugin_that_has_a_reference_where_play_put_it_leaves_nothing_to_keep() {
        let game = |room: u32, other: u32| {
            let person = standing(*b"ACHR", 0x10, 7, [1.0; 3]);
            let rooms = [(room, vec![person]), (other, Vec::new())];
            let rooms = rooms.map(|(id, held)| CellSpec::new(cell(id, None), held));
            let file = PluginFile::new().group(inner_cells(rooms.to_vec()));
            Game::of(Plugins::from_files(&[("Base.esm", file)]))
        };
        let (old, new) = (game(ROOM, 4), game(4, ROOM));
        let mut stores = old.stores();
        let (person, second) = (id(0, 0x10), Space::Inside(id(0, 4)));
        send_to(&mut stores, person, second, [2.0; 3]);
        let bytes = saved(&old, &stores, NONE);
        assert_eq!(
            loaded(&old, &bytes).0.get(SPACES).get(person),
            Some(&second)
        );
        let (stores, asleep) = loaded(&new, &bytes);
        assert_eq!((stores.get(SPACES).len(), &asleep), (0, NONE));
        assert_eq!(at(&stores, person), [2.0; 3]);
        assert_eq!(
            space_of(stores.forms(), stores.get(SPACES), person),
            Some(second)
        );
    }

    #[test]
    fn what_play_put_back_as_the_plugin_has_it_follows_the_next_version_of_the_plugin() {
        let game = |room: u32, other: u32, at: Stand, is_off: bool| {
            let lamp = standing(*b"REFR", 0x10, 7, at);
            let lamp = if is_off { switched_off(lamp) } else { lamp };
            let rooms = [(room, vec![lamp]), (other, Vec::new())];
            let rooms = rooms.map(|(id, held)| CellSpec::new(cell(id, None), held));
            let file = PluginFile::new().group(inner_cells(rooms.to_vec()));
            Game::of(Plugins::from_files(&[("Base.esm", file)]))
        };
        let first = Stand::turned([1.0; 3], [0.5; 3]);
        let old = game(ROOM, 4, first, false);
        let (mut stores, lamp) = (old.stores(), id(0, 0x10));
        let rooms = [ROOM, 4].map(|room| Space::Inside(id(0, room)));
        let there = Stand::turned([2.0; 3], [0.0, 0.0, 2.0]);
        for (space, to) in [(rooms[1], there), (rooms[0], first)] {
            send_to(&mut stores, lamp, space, to);
        }
        for on in [false, true] {
            enable(&mut stores, lamp, on);
        }
        let bytes = saved(&old, &stores, NONE);
        assert_eq!(bytes, saved(&old, &old.stores(), NONE));
        let next = Stand::turned([3.0; 3], [0.25; 3]);
        let (stores, _) = loaded(&game(4, ROOM, next, true), &bytes);
        assert_eq!(
            (at(&stores, lamp), turn(&stores, lamp)),
            ([3.0; 3], [0.25; 3])
        );
        let space = space_of(stores.forms(), stores.get(SPACES), lamp);
        assert_eq!(space, Some(rooms[1]));
        assert!(!is_enabled(stores.get(DISABLED), lamp));
    }

    /// The references that a save would name as switched.
    fn switched_of(stores: &Stores) -> Vec<FormId> {
        switched(stores).map(|(id, _)| id).collect()
    }

    #[test]
    fn a_person_stands_after_a_load_where_play_put_them_also_when_their_plugin_was_gone() {
        let base = ("Base.esm", &[][..], &[object(7)][..]);
        let people = [
            standing(*b"ACHR", 0x10, 7, [1.0; 3]),
            standing(*b"ACRE", 0x11, 7, [1.0; 3]),
        ];
        let whole = Game::new(&[base, ("People.esp", &[], &people)]);
        let ids = [0x10, 0x11].map(|local| id(1, local));
        let mut stores = whole.stores();
        let there = Stand::turned([2.0; 3], [0.0, 0.0, 3.0]);
        for person in ids {
            move_to(&mut stores, person, there);
        }
        let bytes = saved(&whole, &stores, NONE);
        let without = Game::new(&[base]);
        let (gone, asleep) = loaded(&without, &bytes);
        assert!(gone.get(POSITIONS).is_empty());
        for bytes in [&bytes, &saved(&without, &gone, &asleep)] {
            let (again, asleep) = loaded(&whole, bytes);
            assert_eq!(&asleep, NONE);
            assert_eq!(ids.map(|id| at(&again, id)), [[2.0; 3]; 2]);
            assert_eq!(ids.map(|id| turn(&again, id)), [[0.0, 0.0, 3.0]; 2]);
            let digest = |stores: &Stores| stores.digest(Precision::Exact);
            assert_eq!(digest(&again), digest(&stores));
        }
    }

    /// A save as the program wrote it before version 3: a reference that was moved, two that were made in a room, of which
    /// one was moved, and a body that attends the room in a square of 7 by 7 cells.
    const VERSION_2: &str = "\
        020000000100000008000000426173652e65736d10000000000000400000003f000040c0000000000000000000\
        00c0400000e0400000004102000000000000000000000001000000070000000201000000030000000000804000\
        008040000080400000000001000000010000000700000002010000000300000000001041000010410000104107\
        010000000000000000000000020100000003000000010000000100000003000000";

    #[test]
    fn a_save_of_version_2_loads_and_what_was_made_in_it_is_not_turned() {
        let old: Vec<_> = VERSION_2.as_bytes().chunks(2).collect();
        let old = old.iter().map(|two| std::str::from_utf8(two).unwrap());
        let old: Vec<_> = old
            .map(|two| u8::from_str_radix(two, 16).unwrap())
            .collect();
        let (moved, stays) = (placed(0x10, 7, [1.0; 3]), placed(0x11, 7, [5.0; 3]));
        let stays = switched_off(stays);
        let records = [object(7), moved, stays, cell(ROOM, None)];
        let game = Game::new(&[("Base.esm", &[], &records)]);
        let room = Space::Inside(id(0, ROOM));

        let mut stores = game.stores();
        let section = read_version(&game, 2, &old).unwrap();
        assert_eq!(&section.restore(&mut stores, &game.keys()), NONE);
        let stands = [id(0, 0x10), id(0, 0x11), made(0), made(1)];
        let stands = stands.map(|id| (at(&stores, id), turn(&stores, id)));
        assert_eq!(
            stands,
            [
                ([2.0, 0.5, -3.0], FIRST),
                ([5.0; 3], FIRST),
                ([6.0, 7.0, 8.0], [0.0; 3]),
                ([9.0; 3], [0.0; 3]),
            ]
        );
        for made in [made(0), made(1)] {
            let form = stores.forms().get::<ReferenceForm>(made).unwrap();
            assert_eq!((form.base, form.space), (id(0, 7), Some(room)));
        }
        // What that version could not say is as the plugin has it.
        assert!(stores.get(TURNS).is_empty() && stores.get(SPACES).is_empty());
        let off: Vec<_> = stores.get(DISABLED).iter().map(|(id, _)| id).collect();
        assert_eq!((off, switched_of(&stores)), (vec![id(0, 0x11)], vec![]));
        let place = CellPlace::Room(id(0, ROOM));
        let centres: Vec<_> = stores.get(CENTRES).iter().collect();
        assert_eq!(centres, [(made(0), &place)]);
        assert_eq!(stores.get(ATTENDED).get(id(0, ROOM)), Some(&place));
        assert_eq!(side(stores.get(SIDE)).cells(), 7);

        let (again, _) = loaded(&game, &saved(&game, &stores, NONE));
        let digest = |stores: &Stores| stores.digest(Precision::Exact);
        assert_eq!(digest(&again), digest(&stores));
        // Bytes after the four lists are of no version.
        assert!(read_version(&game, 2, &[&old[..], &[0; 4]].concat()).is_err());
    }

    /// A save of version 3 with an entry in each of its seven lists: a reference moved, one made in play in a room
    /// and turned, a body that attends a square of the grid and a room, a reference turned, one switched off, and one
    /// in another space.
    #[test]
    fn a_save_of_version_3_loads_and_no_place_is_found_in_it() {
        let records = [
            object(7),
            cell(ROOM, None),
            RecordSpec::new(b"WRLD", 1),
            placed(0x10, 7, [1.0; 3]),
            placed(0x11, 7, [5.0; 3]),
            placed(0x12, 7, [3.0; 3]),
            placed(0x13, 7, [4.0; 3]),
        ];
        let game = Game::new(&[("Base.esm", &[], &records)]);
        let mut stores = game.stores();
        move_to(&mut stores, id(0, 0x10), [2.0; 3]);
        let own = place(
            &mut stores,
            id(0, 7),
            Space::Inside(id(0, ROOM)),
            Stand::turned([6.0, 7.0, 8.0], [0.0, 0.0, 3.0]),
        );
        attending(
            &mut stores,
            made(9),
            CellPlace::Grid(id(0, 1), [2, 3]),
            &[(id(0, ROOM), CellPlace::Room(id(0, ROOM)))],
        );
        turn_to(&mut stores, id(0, 0x11), [1.0; 3]);
        enable(&mut stores, id(0, 0x12), false);
        send_to(
            &mut stores,
            id(0, 0x13),
            Space::Inside(id(0, ROOM)),
            Stand::turned([5.0; 3], [0.0, 0.0, 2.0]),
        );
        let bytes = saved(&game, &stores, NONE);
        // Version 3 ends after the seventh list: the last eight bytes are the two new empty lists.
        let old = &bytes[..bytes.len() - 8];
        let section = read_version(&game, 3, old).unwrap();
        assert_eq!(section, read(&game, &bytes).unwrap());
        assert!(section.found.is_empty() && section.visited.is_empty());
        // Every list of version 3 had an entry, so the upgrade has copied every kind of bytes.
        assert_eq!(section.moved.len(), 1);
        assert_eq!(section.placed.len(), 1);
        assert_eq!(section.centres.len(), 1);
        assert_eq!(section.attended.len(), 1);
        assert_eq!(section.turned.len(), 1);
        assert_eq!(section.switched.len(), 1);
        assert_eq!(section.crossed.len(), 1);
        let mut stores = game.stores();
        assert_eq!(&section.restore(&mut stores, &game.keys()), NONE);
        assert_eq!(at(&stores, id(0, 0x10)), [2.0; 3]);
        assert_eq!(at(&stores, own), [6.0, 7.0, 8.0]);
        assert_eq!(turn(&stores, id(0, 0x11)), [1.0; 3]);
        assert_eq!(side(stores.get(SIDE)).cells(), 7);
        // The next save is of the present version again, with the two lists, and the same bytes.
        assert_eq!(saved(&game, &stores, NONE), bytes);
    }
}
