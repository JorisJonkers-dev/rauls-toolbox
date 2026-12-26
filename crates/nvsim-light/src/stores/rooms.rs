// SPDX-License-Identifier: GPL-3.0-only

//! The light of every room as it is now.

use nvdata_resolve::FormId;
use nvsim_core::{Access, Change, Forms, Refusal, Start, Store, StoreKey};

use crate::changed::finite;
use crate::forms::cell::{CellLight, SET_IN_PLAY};
use crate::forms::template::Template;
use crate::{Changed, RoomLight, RoomValue};

/// What play has set of the light of a cell. A cell of which it has set nothing is not here.
pub const CELLS: StoreKey<Changed<RoomValue>> = StoreKey::new("light.cells");

/// What play has set of a template. Every room that takes a value from it has that value.
pub const TEMPLATES: StoreKey<Changed<RoomValue>> = StoreKey::new("light.templates");

/// What play has made a room or a template follow, or nothing where it has cut the bond: the template of a cell, and the
/// cell whose values a template has.
pub const LINKS: StoreKey<Option<FormId>> = StoreKey::new("light.links");

/// Adds the stores of this file. The build calls it.
pub fn register(start: &mut Start<'_>) {
    start.store(CELLS, []);
    start.store(TEMPLATES, []);
    start.store(LINKS, []);
}

/// What the plugins and play together say of the light of rooms. Whoever needs a light asks here.
#[derive(Debug, Clone, Copy)]
pub struct Rooms<'a> {
    forms: Forms<'a>,
    cells: &'a Store<Changed<RoomValue>>,
    templates: &'a Store<Changed<RoomValue>>,
    links: &'a Store<Option<FormId>>,
}

impl<'a> Rooms<'a> {
    /// The rooms of this tick. A system states what [`Rooms::access`] adds.
    #[must_use]
    pub fn of<E>(change: &'a Change<'_, E>) -> Self {
        Self {
            forms: change.forms(),
            cells: change.read(CELLS),
            templates: change.read(TEMPLATES),
            links: change.read(LINKS),
        }
    }

    /// Adds the stores that [`Rooms::of`] reads.
    #[must_use]
    pub fn access(access: Access) -> Access {
        access.reads(CELLS).reads(TEMPLATES).reads(LINKS)
    }

    /// What a cell says itself, with what play has set of it. Nothing when no plugin has the cell, or when its record is
    /// damaged.
    #[must_use]
    pub fn cell(self, cell: FormId) -> Option<CellLight> {
        let mut now = *self.forms.get::<CellLight>(cell)?;
        if let Some(changed) = self.cells.get(cell) {
            now.marks = changed.marks(now.marks);
            now.own = changed.values().fold(now.own, |own, (which, to)| {
                let mut own = own.unwrap_or_default();
                own.set(which, to);
                Some(own)
            });
        }
        if let Some(link) = self.links.get(cell) {
            now.template = *link;
        }
        Some(now)
    }

    /// What a template says: what play has set of it, and else what the cell states itself that it copies, or what its
    /// plugin says (claim C31). Nothing when there is no such template.
    #[must_use]
    pub fn template(self, template: FormId) -> Option<RoomLight> {
        let Template(first) = *self.forms.get::<Template>(template)?;
        let copied = self.copied(template).and_then(|cell| self.cell(cell)?.own);
        let mut now = copied.unwrap_or(first);
        let changed = self.templates.get(template);
        for (which, to) in changed.into_iter().flat_map(Changed::values) {
            now.set(which, to);
        }
        Some(now)
    }

    /// The cell whose values a template has, when play has given it one.
    #[must_use]
    pub fn copied(self, template: FormId) -> Option<FormId> {
        *self.links.get(template)?
    }

    /// The light of a room: its own values, and those that its template gives. Nothing when neither says anything.
    #[must_use]
    pub fn light(self, cell: FormId) -> Option<RoomLight> {
        let cell = self.cell(cell)?;
        let template = cell.template.and_then(|template| self.template(template));
        cell.with_template(template.as_ref())
    }
}

/// Whether there is a room with this id: a cell that lies in no worldspace, whose light could be read.
pub(crate) fn is_room(forms: Forms<'_>, cell: FormId) -> bool {
    forms
        .get::<CellLight>(cell)
        .is_some_and(|cell| cell.is_room)
}

/// Whether there is a template with this id that could be read.
pub(crate) fn is_template(forms: Forms<'_>, template: FormId) -> bool {
    forms.get::<Template>(template).is_some()
}

/// Sets one number of the light that a room states itself. A value that the room takes from its template does not show
/// that: claim C27. A room without a light of its own has one from then on, with 0 in every other value.
///
/// # Errors
///
/// Returns [`Refusal::Impossible`] with the reason when there is no such room, or when the number is not finite. Nothing
/// is changed then.
pub fn set_room_value<E>(
    change: &mut Change<'_, E>,
    room: FormId,
    which: RoomValue,
    to: f32,
) -> Result<(), Refusal> {
    need_room(change.forms(), room)?;
    let to = finite(to)?;
    keep(change, CELLS, room, |changed| changed.with(which, to));
    Ok(())
}

/// Sets a mark of a room that has to do with its light, or takes it away: that it behaves like the outside, or that a
/// value comes from its template. They are numbered like [`CellLight::marks`].
///
/// # Errors
///
/// Returns [`Refusal::Impossible`] with the reason when there is no such room, or when the mark is another one. Nothing
/// is changed then.
pub fn set_room_mark<E>(
    change: &mut Change<'_, E>,
    room: FormId,
    mark: u8,
    on: bool,
) -> Result<(), Refusal> {
    need_room(change.forms(), room)?;
    if !SET_IN_PLAY.has(mark) {
        return refused(format!(
            "the mark {mark} of a cell says nothing of its light"
        ));
    }
    keep(change, CELLS, room, |changed| changed.with_mark(mark, on));
    Ok(())
}

/// Gives a room this template, or none. Its marks say which values it takes from there, and they stay.
///
/// # Errors
///
/// Returns [`Refusal::Impossible`] with the reason when there is no such room or no such template. Nothing is changed
/// then.
pub fn set_template<E>(
    change: &mut Change<'_, E>,
    room: FormId,
    template: Option<FormId>,
) -> Result<(), Refusal> {
    need_room(change.forms(), room)?;
    if let Some(template) = template {
        need_template(change.forms(), template)?;
    }
    link(change, room, template);
    Ok(())
}

/// Sets one number of a template, for every room that takes it from there.
///
/// # Errors
///
/// Returns [`Refusal::Impossible`] with the reason when there is no such template, or when the number is not finite.
/// Nothing is changed then.
pub fn set_template_value<E>(
    change: &mut Change<'_, E>,
    template: FormId,
    which: RoomValue,
    to: f32,
) -> Result<(), Refusal> {
    need_template(change.forms(), template)?;
    let to = finite(to)?;
    let set = |changed: Changed<_>| changed.with(which, to);
    keep(change, TEMPLATES, template, set);
    Ok(())
}

/// Gives a template the values that this room states itself, now and later, or its own ones again: claim C31.
///
/// # Errors
///
/// Returns [`Refusal::Impossible`] with the reason when there is no such template or no such room. Nothing is changed
/// then.
pub fn copy_room<E>(
    change: &mut Change<'_, E>,
    template: FormId,
    room: Option<FormId>,
) -> Result<(), Refusal> {
    need_template(change.forms(), template)?;
    if let Some(room) = room {
        need_room(change.forms(), room)?;
    }
    link(change, template, room);
    Ok(())
}

/// Writes what play has set of a form after this change, unless that is what is there already.
pub(crate) fn keep<E, V: crate::Numbered>(
    change: &mut Change<'_, E>,
    store: StoreKey<Changed<V>>,
    id: FormId,
    set: impl FnOnce(Changed<V>) -> Changed<V>,
) {
    let before = change.read(store).get(id);
    let after = set(before.cloned().unwrap_or_default());
    if before != Some(&after) {
        change.write(store).insert(id, after);
    }
}

fn link<E>(change: &mut Change<'_, E>, from: FormId, to: Option<FormId>) {
    if change.read(LINKS).get(from) != Some(&to) {
        change.write(LINKS).insert(from, to);
    }
}

fn need_room(forms: Forms<'_>, room: FormId) -> Result<(), Refusal> {
    if is_room(forms, room) {
        return Ok(());
    }
    refused(format!("there is no room with the id {room}"))
}

fn need_template(forms: Forms<'_>, template: FormId) -> Result<(), Refusal> {
    if is_template(forms, template) {
        return Ok(());
    }
    refused(format!(
        "there is no template of light with the id {template}"
    ))
}

pub(crate) fn refused<T>(reason: String) -> Result<T, Refusal> {
    Err(Refusal::Impossible { reason })
}

#[cfg(test)]
mod tests {
    use nvdata_testkit::plugin_file::{GroupSpec, PluginFile, RecordSpec};
    use nvsim_core::{Changes, Tick};
    use nvsim_testkit::{CellSpec, Plugins, inner_cells, worldspace};

    use super::*;
    use crate::testing::{Game, at, bytes, cell, id, light, like, room, template};
    use crate::{Numbered, Part};

    const ROOM: u32 = 0x10;
    const LIKE_IT: u32 = 0x11;
    const DARK: u32 = 0x12;
    const LOST: u32 = 0x13;
    const OUTSIDE: u32 = 0x20;
    const TEMPLATE: u32 = 0x50;
    const OTHER: u32 = 0x51;
    const DAMAGED: u32 = 0x52;

    /// Two rooms that take the light around from a template, one without any light, and one whose template is damaged.
    fn game() -> Game {
        let bare = |record| CellSpec::new(record, Vec::new());
        let rooms = [
            like(room(ROOM, &light(1)), TEMPLATE, 1),
            like(room(LIKE_IT, &light(20)), TEMPLATE, 1),
            cell(DARK, None),
            like(room(LOST, &light(40)), DAMAGED, 0x1FF),
        ];
        let templates = [
            template(TEMPLATE, &light(100)),
            template(OTHER, &light(150)),
            RecordSpec::new(b"LGTM", DAMAGED).sub(b"DATA", &bytes(&light(1))[..39]),
        ];
        let templates = templates.into_iter();
        let world = worldspace(
            RecordSpec::new(b"WRLD", 1),
            bare(RecordSpec::new(b"CELL", 2)),
            vec![bare(cell(OUTSIDE, Some([0, 0])))],
        );
        let file = PluginFile::new()
            .group(templates.fold(GroupSpec::top(b"LGTM"), GroupSpec::record))
            .group(inner_cells(rooms.into_iter().map(bare).collect()))
            .group(world);
        Game::new(&Plugins::from_files(&[("Base.esm", file)]))
    }

    fn of(local: u32) -> FormId {
        id(0, local)
    }

    const RED: RoomValue = RoomValue::Ambient(Part::Red);

    #[test]
    fn a_damaged_template_costs_what_it_gives_and_the_report_names_it() {
        let game = game();
        let told = game.told();
        assert_eq!(told.len(), 1, "{told:?}");
        let start = "Base.esm: LGTM Base.esm:000052 is left out: DATA";
        assert!(told[0].starts_with(start), "{told:?}");
        at(&mut game.stores(), 1, |change| {
            let rooms = Rooms::of(change);
            assert_eq!(rooms.light(of(LOST)), Some(light(40)));
            let ambient = light(100).ambient;
            let lit = RoomLight {
                ambient,
                ..light(1)
            };
            assert_eq!(rooms.light(of(ROOM)), Some(lit));
            assert_eq!(rooms.light(of(DARK)), None);
            assert_eq!(rooms.light(of(OUTSIDE)), None);
            assert_eq!(rooms.light(of(0x99)), None);
        });
    }

    #[test]
    fn a_value_of_a_template_changes_every_room_that_takes_it_and_no_other_one() {
        let game = game();
        at(&mut game.stores(), 1, |change| {
            let before = Rooms::of(change).light(of(LOST));
            set_template_value(change, of(TEMPLATE), RED, 7.9).unwrap();
            // Its rooms do not take this one.
            set_template_value(change, of(TEMPLATE), RoomValue::FogNear, 9.0).unwrap();
            // What the room says itself is hidden behind the value of the template.
            set_room_value(change, of(ROOM), RED, 200.0).unwrap();
            let rooms = Rooms::of(change);
            let lit = |local| rooms.light(of(local)).unwrap();
            assert_eq!([lit(ROOM).ambient[0], lit(LIKE_IT).ambient[0]], [7; 2]);
            assert_eq!(lit(ROOM).fog_near.to_bits(), light(1).fog_near.to_bits());
            assert_eq!(rooms.cell(of(ROOM)).unwrap().own.unwrap().ambient[0], 200);
            assert_eq!(rooms.light(of(LOST)), before);

            set_room_mark(change, of(ROOM), 8, false).unwrap();
            assert_eq!(Rooms::of(change).light(of(ROOM)).unwrap().ambient[0], 200);
            assert_eq!(Rooms::of(change).light(of(LIKE_IT)).unwrap().ambient[0], 7);
        });
    }

    #[test]
    fn every_number_of_a_room_can_be_set_and_a_dark_one_has_a_light_then() {
        let game = game();
        at(&mut game.stores(), 1, |change| {
            for (number, which) in (1_u8..).zip(RoomValue::ALL) {
                set_room_value(change, of(DARK), *which, number.into()).unwrap();
            }
            assert_eq!(Rooms::of(change).light(of(DARK)), Some(light(1)));
        });
    }

    #[test]
    fn a_room_gets_another_template_and_none() {
        let game = game();
        at(&mut game.stores(), 1, |change| {
            set_template(change, of(ROOM), Some(of(OTHER))).unwrap();
            let ambient = Rooms::of(change).light(of(ROOM)).unwrap().ambient;
            assert_eq!(ambient, light(150).ambient);
            set_template(change, of(ROOM), None).unwrap();
            assert_eq!(Rooms::of(change).light(of(ROOM)), Some(light(1)));
            assert_eq!(Rooms::of(change).cell(of(ROOM)).unwrap().template, None);
        });
    }

    #[test]
    fn a_template_has_the_values_of_the_room_that_it_copies_and_its_own_ones_first() {
        let game = game();
        at(&mut game.stores(), 1, |change| {
            copy_room(change, of(TEMPLATE), Some(of(LIKE_IT))).unwrap();
            let said = |change: &Change<'_, ()>| Rooms::of(change).template(of(TEMPLATE)).unwrap();
            // The room itself has the light around of this very template, and that goes round no circle.
            assert_eq!(said(change), light(20));
            set_room_value(change, of(LIKE_IT), RED, 5.0).unwrap();
            assert_eq!(said(change).ambient[0], 5);
            assert_eq!(Rooms::of(change).light(of(ROOM)).unwrap().ambient[0], 5);
            set_template_value(change, of(TEMPLATE), RED, 6.0).unwrap();
            assert_eq!(said(change).ambient[0], 6);
            copy_room(change, of(TEMPLATE), None).unwrap();
            assert_eq!(said(change).ambient, [6, 101, 102]);
            assert_eq!(Rooms::of(change).copied(of(TEMPLATE)), None);
            // A room without a light has nothing to copy.
            copy_room(change, of(OTHER), Some(of(DARK))).unwrap();
            assert_eq!(Rooms::of(change).template(of(OTHER)), Some(light(150)));
        });
    }

    #[test]
    fn what_is_not_there_is_refused_and_nothing_is_changed() {
        let game = game();
        let mut stores = game.stores();
        let told = at(&mut stores, 1, |change| {
            let (room, template) = (of(ROOM), of(TEMPLATE));
            [
                set_room_value(change, of(OUTSIDE), RED, 1.0),
                set_room_value(change, room, RED, f32::NAN),
                set_room_mark(change, room, 1, true),
                set_room_mark(change, room, 17, true),
                set_template(change, template, None),
                set_template(change, room, Some(of(DAMAGED))),
                set_template_value(change, room, RED, 1.0),
                set_template_value(change, template, RED, f32::INFINITY),
                copy_room(change, template, Some(of(OUTSIDE))),
                copy_room(change, room, None),
            ]
            .map(|done| done.unwrap_err().to_string())
        });
        let of = |local| of(local).to_string();
        let no_room = |local| format!("there is no room with the id {}", of(local));
        let no_template =
            |local| format!("there is no template of light with the id {}", of(local));
        let expected = [
            no_room(OUTSIDE),
            "NaN is no number of a light".to_owned(),
            "the mark 1 of a cell says nothing of its light".to_owned(),
            "the mark 17 of a cell says nothing of its light".to_owned(),
            no_room(TEMPLATE),
            no_template(DAMAGED),
            no_template(ROOM),
            "inf is no number of a light".to_owned(),
            no_room(OUTSIDE),
            no_template(ROOM),
        ];
        assert_eq!(told, expected);
        for store in [CELLS, TEMPLATES] {
            assert!(stores.get(store).is_empty());
        }
        assert!(stores.get(LINKS).is_empty());
    }

    #[test]
    fn what_is_so_already_is_no_change() {
        let game = game();
        let mut stores = game.stores();
        let set = |change: &mut Change<'_, ()>| {
            set_room_value(change, of(ROOM), RED, 9.0).unwrap();
            set_room_mark(change, of(ROOM), 7, true).unwrap();
            set_template(change, of(ROOM), Some(of(OTHER))).unwrap();
        };
        at(&mut stores, 1, set);
        at(&mut stores, 2, set);
        assert_eq!(stores.get(CELLS).changed_since(Tick(1)), Changes::default());
        assert_eq!(stores.get(LINKS).changed_since(Tick(1)), Changes::default());
    }
}
