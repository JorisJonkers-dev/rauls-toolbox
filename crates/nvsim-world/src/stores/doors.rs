// SPDX-License-Identifier: GPL-3.0-only

//! Which doors that only close a wall are open, and what play does with them.

use std::collections::BTreeMap;

use nvdata_resolve::FormId;
use nvsim_core::{
    Change, DomainSection, FormKind, Forms, HashState, Refusal, Start, StateHash, StoreKey, Stores,
    Tick,
};
use nvsim_save::{
    SaveError, SaveSection, SectionId, SectionReader, SectionWriter, SessionKeys, StableKey,
};

use crate::WorldEvent;
use crate::events::opened;
use crate::forms::person::is_somebody;
use crate::forms::reference::{find, is_locked};
use crate::stores::disabled::{DISABLED, is_enabled};
use crate::stores::positions::{POSITIONS, not_there};
use crate::stores::spaces::{SPACES, space_of};

/// How far a door that only closes a wall is open or closed.
///
/// That a door has an open and a closed state at all is a `[hypothesis]`: claim C3 of
/// `specs/world/doors-in-place.md`. No page that was read says what each state holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    /// It is closed and holds everybody.
    Closed,
    /// It is open and holds nobody.
    Open,
    /// It is open, but shall close as soon as nobody stands in its way. [`close`] closes it.
    Closing,
}

impl State {
    /// Whether it holds nobody now. One that waits to close is still open.
    #[must_use]
    pub const fn is_open(self) -> bool {
        !matches!(self, Self::Closed)
    }

    /// The number of the state in a save.
    const fn number(self) -> u8 {
        match self {
            Self::Closed => 0,
            Self::Open => 1,
            Self::Closing => 2,
        }
    }

    /// The state with this number in a save.
    fn from_number(number: u8) -> Option<Self> {
        match number {
            0 => Some(Self::Closed),
            1 => Some(Self::Open),
            2 => Some(Self::Closing),
            _ => None,
        }
    }
}

impl HashState for State {
    fn hash_state(&self, hash: &mut StateHash) {
        hash.put(&self.number());
    }
}

/// The state of every door that play has put into one, by its reference. A door that is not in it is as its plugin has
/// it: what state that is, is the choice named in `specs/world/doors-in-place.md` (one without a lock starts open, one
/// with a lock starts closed), and [`state_now`] reads the lock for that choice.
///
/// An entry stays even when the door is back in the state its plugin has it; what the store says counts, and the save
/// keeps it.
pub const DOORS: StoreKey<State> = StoreKey::new("world.doors");

/// How near a person has to be to a door for the door to count as standing in its way, in the unit of the plugin file.
/// It is as far as the reach with which `nvsim-ai` holds a person at a door, and it is a choice, not a claim.
pub const IN_THE_WAY: f32 = 64.0;

/// Where a door that only closes a wall reaches when it is shut: from where to where, along X, Y and Z, in the world.
/// The ground takes it from the model of the door, turned as it is turned and as large as its size says, so it is the
/// leaf and not the hinge that the reach counts from: a wide door is held by somebody at its edge as much as by somebody
/// at its hinge. For a door of 256 units somebody at its edge, 128 from where it stands, counts; for one of 64 units
/// the 64 of the reach are on both sides of the leaf and not up to 96 at one side of the hinge.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Leaf {
    /// The lowest corner of it.
    pub low: [f32; 3],
    /// The highest corner of it.
    pub high: [f32; 3],
}

impl Leaf {
    /// What stands in for the leaf of a door that has none, such as one whose model is not there: the place where it
    /// stands, taken to be as tall as [`IN_THE_WAY`]. So there is one rule for a door with a leaf and one without.
    #[must_use]
    pub fn of_place(at: [f32; 3]) -> Self {
        let [x, y, z] = at;
        Self {
            low: at,
            high: [x, y, z + IN_THE_WAY],
        }
    }

    /// The nearest point of the leaf, as seen from above, to somebody who stands at `body` and is near it: no farther
    /// than [`IN_THE_WAY`] from that point, and on the same height. On the height he is near when his feet are below the
    /// top of the leaf and, taken as tall as the leaf — no page says how tall somebody is, and a body is shorter than a
    /// door — his body reaches above its bottom. That keeps the floor above or below out only while the floors are
    /// farther apart than the leaf is high. Nothing when he is not near.
    #[must_use]
    pub fn near(self, body: [f32; 3]) -> Option<[f32; 2]> {
        let on = [0, 1].map(|axis| body[axis].clamp(self.low[axis], self.high[axis]));
        let to = [on[0] - body[0], on[1] - body[1]];
        let height = body[2] < self.high[2] && body[2] + (self.high[2] - self.low[2]) > self.low[2];
        (height && to[0] * to[0] + to[1] * to[1] <= IN_THE_WAY * IN_THE_WAY).then_some(on)
    }
}

/// Who may stand in the way of one door: the people to ask about, and the leaf of the door.
///
/// The caller says who the people are, because only it can say who counts: this domain cannot see who is dead, so
/// `nvsim-game` asks about those who are alive, and it takes the people of the cells around the door, so that a call
/// costs as much as there are near it and not as much as there are in the world.
#[derive(Debug, Clone, Copy)]
pub struct InTheWay<'a> {
    /// Who to ask about. Only these count.
    pub people: &'a [FormId],
    /// The leaf of the door. Nothing only for a door that has none, such as one whose model is not there: then the door
    /// counts as [`Leaf::of_place`].
    pub leaf: Option<Leaf>,
}

/// Adds the store of this file. The build calls it. It starts empty: every door is as its plugin has it.
pub fn register(start: &mut Start<'_>) {
    start.store(DOORS, []);
}

/// Whether a reference is a door that only closes a wall: the record of its base is a door, and it does not lead to
/// another one. One that leads to another cell is no door in place, and what happens with it is unchanged.
#[must_use]
pub fn is_in_place(forms: Forms<'_>, reference: FormId) -> bool {
    let Some(form) = find(forms, reference) else {
        return false;
    };
    let is_door = forms.record_kind(form.base) == Some(FormKind::new(*b"DOOR"));
    is_door && form.door.is_none()
}

/// Whether somebody stands in the way of a door: one of [`InTheWay::people`] who is a person or a creature, switched on,
/// in the same space, near its leaf and as tall as it. That this is who stands in the way is a `[hypothesis]`: claim C5
/// of `specs/world/doors-in-place.md`.
///
/// Who is switched off does not hold a door, and neither does the dead: whether somebody lives is not a question of this
/// domain, so the caller says who to ask about. How near and on which height somebody has to be, [`Leaf::near`] says.
#[must_use]
pub fn in_the_way_among<E>(change: &Change<'_, E>, door: FormId, who: &InTheWay<'_>) -> bool {
    let forms = change.forms();
    let positions = change.read(POSITIONS);
    let Some(at) = positions.get(door).map(|at| at.xyz()) else {
        return false;
    };
    let spaces = change.read(SPACES);
    let Some(space) = space_of(forms, spaces, door) else {
        return false;
    };
    let disabled = change.read(DISABLED);
    who.people.iter().any(|id| {
        if *id == door || !is_enabled(disabled, *id) {
            return false;
        }
        let Some(there) = positions.get(*id) else {
            return false;
        };
        if space_of(forms, spaces, *id) != Some(space) {
            return false;
        }
        let is_person = find(forms, *id)
            .is_some_and(|form| forms.record_kind(form.base).is_some_and(is_somebody));
        if !is_person {
            return false;
        }
        let leaf = who.leaf.unwrap_or_else(|| Leaf::of_place(at));
        leaf.near(there.xyz()).is_some()
    })
}

/// The state the door is in now: the one that play has put it in, or, when play has not touched it, the one its plugin
/// has it in. That start state is the choice named in `specs/world/doors-in-place.md`: one without a lock starts open,
/// one with a lock starts closed, and [`is_locked`] says which it is.
fn state_now<E>(change: &Change<'_, E>, reference: FormId) -> State {
    match change.read(DOORS).get(reference) {
        Some(state) => *state,
        None if is_locked(change.forms(), reference) => State::Closed,
        None => State::Open,
    }
}

/// Says that a door that only closes a wall shall be open, or shall be closed.
///
/// Opening it is done at once. A door that shall close does not close here: it stays open in the state
/// [`State::Closing`], and [`close`] closes it when nobody stands in its way. So there is one place that decides who is in
/// the way, and it is asked with the leaf of the door, which this function cannot know. `nvsim-game` calls [`close`] for
/// every waiting door in every tick in which the world does not rest. That a door does not close on somebody is a
/// `[hypothesis]`: claim C5 of `specs/world/doors-in-place.md`.
///
/// One event says so when the door opens. There is none when it is open already, or closed already, or only starts to
/// wait.
///
/// # Errors
///
/// Returns [`Refusal::Impossible`] with the reason when there is no such reference, when it is not a door that only
/// closes a wall, when it is not in the world, or when it is switched off. Nothing is changed then.
pub fn set_open<E: From<WorldEvent>>(
    change: &mut Change<'_, E>,
    reference: FormId,
    open: bool,
) -> Result<State, Refusal> {
    check(change, reference)?;
    let before = state_now(change, reference);
    let state = match (open, before) {
        (true, _) => State::Open,
        (false, State::Closed) => State::Closed,
        (false, _) => State::Closing,
    };
    if before != state {
        put(change, reference, state);
    }
    Ok(state)
}

/// Closes a door that only closes a wall when nobody of [`InTheWay::people`] stands in its way, with one event. When
/// somebody does, it stays open and waits in [`State::Closing`]. A closed one stays as it is.
///
/// # Errors
///
/// Like [`set_open`].
pub fn close<E: From<WorldEvent>>(
    change: &mut Change<'_, E>,
    reference: FormId,
    who: &InTheWay<'_>,
) -> Result<State, Refusal> {
    check(change, reference)?;
    let before = state_now(change, reference);
    if before == State::Closed {
        return Ok(before);
    }
    let state = if in_the_way_among(change, reference, who) {
        State::Closing
    } else {
        State::Closed
    };
    if before != state {
        put(change, reference, state);
    }
    Ok(state)
}

/// Whether a reference is a door whose state can be changed now, and why not when it is not.
fn check<E>(change: &Change<'_, E>, reference: FormId) -> Result<(), Refusal> {
    let forms = change.forms();
    if find(forms, reference).is_none() {
        return Err(not_there(reference));
    }
    if !is_in_place(forms, reference) {
        let reason = format!("{reference} is not a door that only closes a wall");
        return Err(Refusal::Impossible { reason });
    }
    if change.read(POSITIONS).get(reference).is_none() {
        return Err(not_there(reference));
    }
    if !is_enabled(change.read(DISABLED), reference) {
        let reason = format!("{reference} is switched off");
        return Err(Refusal::Impossible { reason });
    }
    Ok(())
}

/// Writes the state, and says so with one event when the door opens or closes by it.
fn put<E: From<WorldEvent>>(change: &mut Change<'_, E>, reference: FormId, state: State) {
    let was_open = state_now(change, reference).is_open();
    change.write(DOORS).insert(reference, state);
    if was_open == state.is_open() {
        return;
    }
    let event = WorldEvent::from(opened::Event {
        reference,
        open: state.is_open(),
    });
    change.emit(event.into());
}

/// The section `world-doors`: the doors that play has put into a state. A save from before it has none, and then every
/// door is as its plugin has it.
///
/// An entry whose plugin is gone sleeps, as the switched references of [`WorldSection`](crate::WorldSection) do: when
/// the plugin is back, the door is in that state again.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DoorsSection(BTreeMap<StableKey, State>);

impl DomainSection for DoorsSection {
    fn of(stores: &Stores, keys: &SessionKeys<'_>, asleep: Self) -> Result<Self, SaveError> {
        let mut section = asleep;
        for (id, state) in stores.get(DOORS).iter() {
            section.0.insert(keys.to_stable(id)?, *state);
        }
        Ok(section)
    }

    /// # Panics
    ///
    /// Panics when these stores were changed in a tick already.
    fn restore(mut self, stores: &mut Stores, keys: &SessionKeys<'_>) -> Self {
        self.0.retain(|key, state| {
            let id = keys
                .from_stable(key)
                .filter(|id| is_in_place(stores.forms(), *id));
            let Some(id) = id else {
                return true;
            };
            let mut doors = stores.get_mut(DOORS).at(Tick(0), &Start::ORIGIN);
            doors.insert(id, *state);
            false
        });
        self
    }
}

/// Version 1 is a list of doors: the reference, and its state as a number, 0 closed, 1 open, 2 closing.
impl SaveSection for DoorsSection {
    type State = Self;
    const ID: SectionId = SectionId::new("world-doors");
    const VERSION: u32 = 1;
    // Without it every door is as its plugin has it.
    const CAN_START_EMPTY: bool = true;

    fn write(
        state: &Self,
        _keys: &SessionKeys<'_>,
        out: &mut SectionWriter,
    ) -> Result<(), SaveError> {
        out.list(&state.0, |out, (reference, state)| {
            out.form(reference)?;
            out.u8(state.number());
            Ok(())
        })
    }

    fn read(input: &mut SectionReader<'_>, _keys: &SessionKeys<'_>) -> Result<Self, SaveError> {
        let mut doors = BTreeMap::new();
        input.list(|input| {
            let reference = input.form()?;
            let number = input.u8()?;
            let state = State::from_number(number)
                .ok_or_else(|| input.wrong(format!("a door is no {number}")))?;
            if doors.contains_key(&reference) {
                return Err(input.wrong(format!("{reference} has a state twice")));
            }
            doors.insert(reference, state);
            Ok(())
        })?;
        Ok(Self(doors))
    }
}

#[cfg(test)]
mod tests {
    use nvdata_testkit::plugin_file::RecordSpec;
    use nvsim_core::{EventSeq, Origin, Precision, SystemId};
    use nvsim_save::{SaveFile, SaveHeader};
    use nvsim_testkit::Plugins;

    use super::*;
    use crate::WorldCommand;
    use crate::commands::open;
    use crate::stores::positions::move_reference;
    use crate::testing::{Game, by_a_rule, cell, id, leading, log, placed, small_world, standing};

    const RULE: Origin = Origin::System(SystemId("a rule"));
    /// The base of every door.
    const DOOR: u32 = 7;
    /// The base of the person.
    const PERSON: u32 = 8;
    /// A door in place in the worldspace.
    const IN_PLACE: u32 = 0x10;
    /// A door that leads into the room of `small_world`.
    const OUT: u32 = 0x11;
    /// A door in place with a lock.
    const LOCKED: u32 = 0x12;
    /// Somebody, far from both doors.
    const BODY: u32 = 0x30;

    /// The records of the game: two bases, a door in place, a door that leads away, and a person.
    fn records() -> Vec<RecordSpec> {
        vec![
            RecordSpec::new(b"DOOR", DOOR),
            RecordSpec::new(b"NPC_", PERSON),
            placed(IN_PLACE, DOOR, [0.0; 3]),
            leading(placed(OUT, DOOR, [500.0; 3]), 0x13, [0.0; 3]),
            // Its lock is level 25, and no key is named.
            placed(LOCKED, DOOR, [2000.0; 3])
                .sub(b"XLOC", &[[25, 0, 0, 0], [0; 4], [0; 4]].concat()),
            standing(*b"ACHR", BODY, PERSON, [1000.0, 1000.0, 0.0]),
        ]
    }

    /// A worldspace with those records in one cell of its grid.
    fn game() -> Game {
        let near = cell(0x20, Some([0, 0]));
        let game = small_world(vec![(near, records())]);
        assert_eq!(game.problems, []);
        game
    }

    fn states(stores: &Stores) -> Vec<(FormId, State)> {
        stores
            .get(DOORS)
            .iter()
            .map(|(id, state)| (id, *state))
            .collect()
    }

    fn said(events: &nvsim_core::EventLog<WorldEvent>, from: u64) -> Vec<WorldEvent> {
        events
            .since(EventSeq(from))
            .unwrap()
            .map(|said| said.event.clone())
            .collect()
    }

    /// Nobody who could stand in the way.
    fn nobody() -> InTheWay<'static> {
        InTheWay {
            people: &[],
            leaf: None,
        }
    }

    fn opened_event(local: u32, open: bool) -> WorldEvent {
        WorldEvent::Opened(opened::Event {
            reference: id(0, local),
            open,
        })
    }

    #[test]
    fn a_door_in_place_is_put_into_a_state_and_says_so_once() {
        let (mut stores, mut events) = (game().stores(), log());
        let before = stores.digest(Precision::Exact);
        let door = id(0, IN_PLACE);
        {
            let mut change = Change::new(&mut stores, &mut events, Tick(1), RULE);
            // Nobody stands in its way, so it closes at once. The same state again says nothing.
            assert_eq!(set_open(&mut change, door, false), Ok(State::Closing));
            assert_eq!(close(&mut change, door, &nobody()), Ok(State::Closed));
            assert_eq!(set_open(&mut change, door, false), Ok(State::Closed));
            assert_eq!(close(&mut change, door, &nobody()), Ok(State::Closed));
        }
        assert_eq!(states(&stores), [(door, State::Closed)]);
        assert_ne!(stores.digest(Precision::Exact), before);
        assert_eq!(said(&events, 0), [opened_event(IN_PLACE, false)]);
        {
            let mut change = Change::new(&mut stores, &mut events, Tick(1), RULE);
            assert_eq!(set_open(&mut change, door, true), Ok(State::Open));
            assert_eq!(set_open(&mut change, door, true), Ok(State::Open));
        }
        assert_eq!(states(&stores), [(door, State::Open)]);
        assert_eq!(
            said(&events, 0),
            [opened_event(IN_PLACE, false), opened_event(IN_PLACE, true)]
        );
        assert_eq!(events.end(), EventSeq(2));
    }

    #[test]
    fn a_door_that_shall_close_on_somebody_waits_until_the_way_is_free() {
        let (mut stores, mut events) = (game().stores(), log());
        let (door, body) = (id(0, IN_PLACE), id(0, BODY));
        // The person stands in the way of the door.
        by_a_rule(&mut stores, |change| {
            move_reference(change, body, [10.0, 0.0, 0.0])
        });
        let people = [body];
        let who = InTheWay {
            people: &people,
            leaf: Some(leaf()),
        };
        {
            let mut change = Change::new(&mut stores, &mut events, Tick(1), RULE);
            assert_eq!(set_open(&mut change, door, false), Ok(State::Closing));
            // While he stands there, asking closes nothing.
            assert_eq!(close(&mut change, door, &who), Ok(State::Closing));
        }
        // It is still open, as it was, so nothing is said.
        assert_eq!(states(&stores), [(door, State::Closing)]);
        assert_eq!(said(&events, 0), []);
        // When he has gone, it closes.
        by_a_rule(&mut stores, |change| {
            move_reference(change, body, [1000.0, 1000.0, 0.0])
        });
        {
            let mut change = Change::new(&mut stores, &mut events, Tick(2), RULE);
            assert_eq!(close(&mut change, door, &who), Ok(State::Closed));
        }
        assert_eq!(states(&stores), [(door, State::Closed)]);
        assert_eq!(said(&events, 0), [opened_event(IN_PLACE, false)]);
    }

    #[test]
    fn what_is_no_door_in_place_is_refused_and_nothing_changes() {
        let (mut stores, mut events) = (game().stores(), log());
        let before = stores.digest(Precision::Exact);
        {
            let mut change = Change::new(&mut stores, &mut events, Tick(1), RULE);
            for (local, told) in [
                (OUT, "00000011 is not a door that only closes a wall"),
                (BODY, "00000030 is not a door that only closes a wall"),
                (0x99, "there is no placed reference with the id 00000099"),
            ] {
                for open in [true, false] {
                    let reference = id(0, local);
                    let command = WorldCommand::from(open::Command { reference, open });
                    let refusal = command.apply(&mut change).unwrap_err();
                    assert_eq!(refusal.to_string(), told);
                }
            }
        }
        assert_eq!(states(&stores), []);
        assert_eq!(events.end(), EventSeq(0));
        assert_eq!(stores.digest(Precision::Exact), before);
        // A door that is switched off is refused too.
        by_a_rule(&mut stores, |change| {
            crate::stores::disabled::enable_reference(change, id(0, IN_PLACE), false)
        });
        let mut change = Change::new(&mut stores, &mut events, Tick(1), RULE);
        let command = WorldCommand::from(open::Command {
            reference: id(0, IN_PLACE),
            open: true,
        });
        let refusal = command.apply(&mut change).unwrap_err();
        assert_eq!(refusal.to_string(), "00000010 is switched off");
        assert_eq!(states(&stores), []);
        assert_eq!(events.end(), EventSeq(0));
    }

    #[test]
    fn a_door_out_of_the_world_is_refused() {
        let (mut stores, mut events) = (game().stores(), log());
        let door = id(0, IN_PLACE);
        let mut change = Change::new(&mut stores, &mut events, Tick(1), RULE);
        change.write(POSITIONS).remove(door);
        let refusal = set_open(&mut change, door, true).unwrap_err();
        assert_eq!(
            refusal.to_string(),
            "there is no placed reference with the id 00000010"
        );
        assert_eq!(states(&stores), []);
        assert_eq!(events.end(), EventSeq(0));
    }

    /// A leaf as the model of the door of the tests has it: 80 wide, 6 thick, 130 high, around where it stands.
    fn leaf() -> Leaf {
        Leaf {
            low: [-40.0, -3.0, 0.0],
            high: [40.0, 3.0, 130.0],
        }
    }

    #[test]
    fn who_is_switched_off_does_not_hold_a_door() {
        let (mut stores, mut events) = (game().stores(), log());
        let (door, body) = (id(0, IN_PLACE), id(0, BODY));
        // He stands in its way, but he is switched off.
        by_a_rule(&mut stores, |change| {
            move_reference(change, body, [10.0, 0.0, 0.0])
        });
        by_a_rule(&mut stores, |change| {
            crate::stores::disabled::enable_reference(change, body, false)
        });
        let mut change = Change::new(&mut stores, &mut events, Tick(1), RULE);
        let people = [body];
        let who = InTheWay {
            people: &people,
            leaf: Some(leaf()),
        };
        assert_eq!(close(&mut change, door, &who), Ok(State::Closed));
        assert_eq!(states(&stores), [(door, State::Closed)]);
    }

    #[test]
    fn the_leaf_and_not_the_hinge_decides_who_stands_in_the_way() {
        let (mut stores, mut events) = (game().stores(), log());
        let (door, body) = (id(0, IN_PLACE), id(0, BODY));
        // 100 from where the door stands, but only 60 from the edge of its leaf.
        by_a_rule(&mut stores, |change| {
            move_reference(change, body, [100.0, 0.0, 0.0])
        });
        let change = Change::new(&mut stores, &mut events, Tick(1), RULE);
        let who = InTheWay {
            people: &[body],
            leaf: Some(leaf()),
        };
        assert!(in_the_way_among(&change, door, &who));
        // A wide door holds somebody at its edge, far from where it stands.
        let wide = Leaf {
            low: [-128.0, -3.0, 0.0],
            high: [128.0, 3.0, 130.0],
        };
        by_a_rule(&mut stores, |change| {
            move_reference(change, body, [130.0, 0.0, 0.0])
        });
        let change = Change::new(&mut stores, &mut events, Tick(1), RULE);
        let who = InTheWay {
            people: &[body],
            leaf: Some(wide),
        };
        assert!(in_the_way_among(&change, door, &who));
        // Nobody of the floor above and nobody of the floor below holds it.
        for at in [[10.0, 0.0, 200.0], [10.0, 0.0, -200.0]] {
            by_a_rule(&mut stores, |change| move_reference(change, body, at));
            let change = Change::new(&mut stores, &mut events, Tick(1), RULE);
            let who = InTheWay {
                people: &[body],
                leaf: Some(leaf()),
            };
            assert!(!in_the_way_among(&change, door, &who), "at {at:?}");
        }
    }

    #[test]
    fn opening_a_door_that_is_open_already_says_nothing() {
        let (mut stores, mut events) = (game().stores(), log());
        let door = id(0, IN_PLACE);
        let before = stores.digest(Precision::Exact);
        // It has no lock, so its plugin has it open. Telling it to open changes nothing.
        {
            let mut change = Change::new(&mut stores, &mut events, Tick(1), RULE);
            assert_eq!(set_open(&mut change, door, true), Ok(State::Open));
        }
        assert_eq!(states(&stores), []);
        assert_eq!(events.end(), EventSeq(0));
        assert_eq!(stores.digest(Precision::Exact), before);
        // Closing it does.
        {
            let mut change = Change::new(&mut stores, &mut events, Tick(1), RULE);
            assert_eq!(set_open(&mut change, door, false), Ok(State::Closing));
            assert_eq!(close(&mut change, door, &nobody()), Ok(State::Closed));
        }
        assert_eq!(states(&stores), [(door, State::Closed)]);
        assert_eq!(events.end(), EventSeq(1));
        assert_ne!(stores.digest(Precision::Exact), before);
    }

    #[test]
    fn a_locked_door_starts_closed_and_says_nothing_while_it_stays_so() {
        let (mut stores, mut events) = (game().stores(), log());
        let door = id(0, LOCKED);
        let before = stores.digest(Precision::Exact);
        {
            let mut change = Change::new(&mut stores, &mut events, Tick(1), RULE);
            // Its plugin has it closed, so telling it to close changes nothing.
            assert_eq!(set_open(&mut change, door, false), Ok(State::Closed));
            // Opening it does.
            assert_eq!(set_open(&mut change, door, true), Ok(State::Open));
        }
        assert_eq!(states(&stores), [(door, State::Open)]);
        assert_eq!(events.end(), EventSeq(1));
        assert_ne!(stores.digest(Precision::Exact), before);
    }

    /// Every state a door can be in, every command, with and without somebody in its way, with and without a lock.
    #[test]
    fn every_state_and_command_with_and_without_somebody_and_a_lock() {
        let states = [
            None,
            Some(State::Closed),
            Some(State::Open),
            Some(State::Closing),
        ];
        for (local, at) in [(IN_PLACE, [0.0; 3]), (LOCKED, [2000.0; 3])] {
            for (start, open, somebody) in states.into_iter().flat_map(|start| {
                [(true, false), (true, true), (false, false), (false, true)]
                    .map(|(open, somebody)| (start, open, somebody))
            }) {
                let told = format!("{local:#x} {start:?} {open} {somebody}");
                let (mut stores, mut events) = (game().stores(), log());
                let (door, body) = (id(0, local), id(0, BODY));
                if somebody {
                    by_a_rule(&mut stores, |change| move_reference(change, body, at));
                }
                if let Some(state) = start {
                    by_a_rule(&mut stores, |change| {
                        change.write(DOORS).insert(door, state);
                        Ok(())
                    });
                }
                let before = start.unwrap_or(if local == LOCKED {
                    State::Closed
                } else {
                    State::Open
                });
                let after = match (open, before) {
                    (true, _) => State::Open,
                    (false, State::Closed) => State::Closed,
                    (false, _) if somebody => State::Closing,
                    (false, _) => State::Closed,
                };
                let mut change = Change::new(&mut stores, &mut events, Tick(1), RULE);
                let command = open::Command {
                    reference: door,
                    open,
                };
                WorldCommand::from(command).apply(&mut change).unwrap();
                let now = state_now(&change, door);
                // A command never closes by itself and never opens what is told to close.
                assert_eq!(now.is_open(), open || before.is_open(), "{told}");
                // Then the one who knows the people asks, as the game does for every door that waits.
                if now == State::Closing {
                    let people = if somebody { vec![body] } else { Vec::new() };
                    let who = InTheWay {
                        people: &people,
                        leaf: None,
                    };
                    close(&mut change, door, &who).unwrap();
                }
                assert_eq!(state_now(&change, door), after, "{told}");
                let expected: &[WorldEvent] = match (before.is_open(), after.is_open()) {
                    (false, true) => &[opened_event(local, true)],
                    (true, false) => &[opened_event(local, false)],
                    _ => &[],
                };
                assert_eq!(said(&events, 0), expected, "{told}");
            }
        }
    }

    #[test]
    fn the_section_keeps_the_state_and_one_whose_plugin_is_gone_sleeps() {
        let records = records();
        let plugins = Plugins::new(&[("Base.esm", &[], &records)]);
        let order = plugins.order().clone();
        let game = Game::of(plugins);
        let keys = SessionKeys::new(&order);
        let (mut stores, mut events) = (game.stores(), log());
        let door = id(0, IN_PLACE);
        {
            let mut change = Change::new(&mut stores, &mut events, Tick(1), RULE);
            close(&mut change, door, &nobody()).unwrap();
        }
        let section = DoorsSection::of(&stores, &keys, DoorsSection::default()).unwrap();
        // Written and read back, it is the same.
        let header = SaveHeader::new(order.iter().cloned().collect(), 9);
        let mut file = SaveFile::new(header);
        file.put::<DoorsSection>(&section, &keys).unwrap();
        let read = file.get::<DoorsSection>(&keys).unwrap().unwrap();
        assert_eq!(read, section);
        // Restored into fresh stores, the door is closed again, and nothing sleeps.
        let mut fresh = game.stores();
        let asleep = read.clone().restore(&mut fresh, &keys);
        assert_eq!(asleep, DoorsSection::default());
        assert_eq!(states(&fresh), [(door, State::Closed)]);
        // When no plugin has the door any more, the entry sleeps instead of being lost.
        let gone = Game::new(&[("Base.esm", &[], &[])]);
        let asleep = section.restore(&mut gone.stores(), &gone.keys());
        assert_eq!(asleep.0.len(), 1);
        assert_eq!(states(&gone.stores()), []);
    }
}
