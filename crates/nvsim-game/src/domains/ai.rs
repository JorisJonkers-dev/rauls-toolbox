// SPDX-License-Identifier: GPL-3.0-only

//! What people do by themselves.

pub use nvsim_ai::AiEvent as Event;

use std::sync::Arc;

use nvdata_resolve::FormId;
use nvsim_actors::stores::players::PLAYERS;
use nvsim_actors::{ActorValue, People};
use nvsim_ai::{AiSection, Around, Decide, Mark, Person, SeatsSection, Spot, Task, turned};
use nvsim_conditions::{Asked, Condition, Doubt};
use nvsim_core::{Access, Change, Forms, Guarded, Permission, Refusal, SaveCommand};
use nvsim_physics::stores::fallen::FALLEN;
use nvsim_quests::holds_for;
use nvsim_save::{SaveError, SectionReader, SectionWriter, SessionKeys};
use nvsim_world::forms::reference::find;
use nvsim_world::stores::attended::ATTENDED;
use nvsim_world::stores::disabled::{DISABLED, is_enabled};
use nvsim_world::stores::positions::POSITIONS;
use nvsim_world::stores::spaces::{SPACES, behind, send_reference, space_of};
use nvsim_world::stores::turns::{TURNS, turn_of};

use super::quests::ByGame;
use crate::ground::{Ground, key_of};
use crate::on_places::{self, Places};
use crate::parts::{Given, Kept, Phase};
use crate::{Event as Any, Parts};

/// Nobody tells people what to do from outside: a script that does it changes their tasks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {}

impl Command {
    pub const fn apply(&self, _: &mut Change<'_, Any>) -> Result<Option<FormId>, Refusal> {
        match *self {}
    }
}

impl Guarded for Command {
    fn permission(&self) -> Permission {
        match *self {}
    }
}

impl SaveCommand for Command {
    fn write(&self, _: &SessionKeys<'_>, _: &mut SectionWriter) -> Result<(), SaveError> {
        match *self {}
    }

    fn read(_: u32, input: &mut SectionReader<'_>, _: &SessionKeys<'_>) -> Result<Self, SaveError> {
        Err(input.wrong("nobody tells people what to do"))
    }
}

/// The answers of the other domains to whoever decides for the people.
struct World {
    ground: Arc<Ground>,
    game: ByGame,
    places: Places,
}

impl Around<Any> for World {
    /// The conditions of a task ask every domain, and nobody can say beforehand which stores an answer reads. It is the same
    /// with a script.
    fn access(&self, access: Access) -> Access {
        access.runs_scripts()
    }

    fn people(&self, change: &Change<'_, Any>) -> Option<Vec<Person>> {
        self.ground.look(change);
        let cells = change.read(ATTENDED).iter();
        let there = cells.flat_map(|(_, cell)| self.ground.people(change, key_of(*cell)));
        let mut people: Vec<_> = there.filter_map(|id| person(change, id)).collect();
        people.sort_unstable_by_key(|person| person.id);
        // Of two plugins each can have a record for one cell of the grid.
        people.dedup_by_key(|person| person.id);
        Some(people)
    }

    fn spot(&self, change: &Change<'_, Any>, reference: FormId) -> Option<Spot> {
        let space = space_of(change.forms(), change.read(SPACES), reference)?;
        let at = change.read(POSITIONS).get(reference)?.xyz();
        Some(Spot { space, at })
    }

    fn is_on(&self, change: &Change<'_, Any>, reference: FormId) -> bool {
        is_enabled(change.read(DISABLED), reference)
    }

    /// The person is the subject. A condition about the target asks for a player, and holds when it does for one of those who
    /// are here (P17 in `docs/design/README.md`). That a task has the player as its target is a `[hypothesis]`.
    fn holds(
        &self,
        change: &Change<'_, Any>,
        person: FormId,
        conditions: &[Condition],
    ) -> Result<bool, Doubt> {
        holds_for(&self.game, change, conditions, None, |player| Asked {
            subject: Some(person),
            target: player,
        })
    }

    /// The door is asked again, because it can be switched off by now. Whoever looks for a way leaves out every door with a
    /// lock.
    fn through(&self, change: &mut Change<'_, Any>, person: FormId, door: FormId, _: Spot) -> bool {
        let Some(way) = behind(change, door) else {
            return false;
        };
        send_reference(change, person, way.space, way.at).is_ok()
    }

    fn marks(&self, change: &Change<'_, Any>, furniture: FormId) -> Vec<Mark> {
        self.places.marks(change, furniture)
    }

    fn after(&self, mark: &Mark, comes: &str, rests: &str) -> Option<(Spot, u16)> {
        self.places.after(mark, comes, rests)
    }

    fn put(&self, change: &mut Change<'_, Any>, person: FormId, to: Spot, look: u16) -> bool {
        send_reference(change, person, to.space, on_places::stand(to, look)).is_ok()
    }
}

/// Somebody who does things by himself: no player plays him, he is alive as far as anybody knows, and he does not lie there limp.
fn person(change: &Change<'_, Any>, id: FormId) -> Option<Person> {
    let forms = change.forms();
    let is_played = change.read(PLAYERS).get(id).is_some();
    let health = People::during(change).now(id, ActorValue::HEALTH);
    let is_limp = change.read(FALLEN).get(id).is_some();
    if is_played || is_limp || health.is_ok_and(|health| health <= 0.0) {
        return None;
    }
    let form = find(forms, id)?;
    let space = space_of(forms, change.read(SPACES), id)?;
    let at = change.read(POSITIONS).get(id)?.xyz();
    let [_, _, look] = turn_of(forms, change.read(TURNS), id).radians();
    Some(Person {
        id,
        base: form.base,
        spot: Spot { space, at },
        home: Spot {
            space: form.space.unwrap_or(space),
            at: form.position.xyz(),
        },
        look: turned(look),
    })
}

/// Whether some plugin has a task for somebody. Without one nobody has anything to decide.
fn has_tasks(forms: Forms<'_>) -> bool {
    forms.ids_of::<Task>().next().is_some()
}

/// Hands the parts of this domain over. The build calls it.
pub fn register(parts: &mut Parts) {
    nvsim_ai::forms::register(&mut parts.kinds);
    on_places::answer(parts);
    parts.stores.push(nvsim_ai::stores::register);
    parts.systems_from.push((Phase::People, |given: Given<'_>| {
        let forms = given.forms;
        let world = World {
            ground: Arc::clone(given.ground),
            game: ByGame::of(given),
            places: Places::new(Arc::clone(given.ground.models())),
        };
        let decide = || Decide::new(world, Arc::clone(given.paths), forms);
        has_tasks(forms).then(|| Box::new(decide()) as Box<_>)
    }));
    parts.sections.push(Kept {
        // It keeps what people want beside what players want, so those have to be there first.
        comes_last: true,
        ..Kept::of::<AiSection>()
    });
    parts.sections.push(Kept::of::<SeatsSection>());
}
