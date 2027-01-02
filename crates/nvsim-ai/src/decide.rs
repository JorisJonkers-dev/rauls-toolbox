// SPDX-License-Identifier: GPL-3.0-only

//! [`Decide`]: the system that gives everybody who is no player a task and lets him walk.

use std::collections::BTreeMap;
use std::fmt;
use std::sync::{Arc, Mutex, PoisonError};

use nvdata_resolve::FormId;
use nvsim_actors::stores::wishes::{Asked, WISHES, ask};
use nvsim_actors::{Look, Wish};
use nvsim_core::{Access, Change, Forms, SimSystem, SystemId, Tick};
use nvsim_time::stores::clock::{CLOCK, clock};
use nvsim_world::Space;

use crate::AiEvent;
use crate::area::{Area, has_arrived};
use crate::around::{Around, Person};
use crate::doing::{Doing, Now, Route, Stage};
use crate::events::{chosen, done, gave_up};
use crate::forms::furniture::furniture_of;
use crate::forms::person::tasks;
use crate::forms::placed::{Creature, Human, Thing};
use crate::grounds::{Grounds, Spot};
use crate::idles::Idles;
use crate::lines::{length, length_over, point};
use crate::luck::Luck;
use crate::marks::Round;
use crate::numbers::{
    AT_A_DOOR, CHOICE, GIVEN_UP, LOOK_AT, NEARER, PAUSE, STEPS_IN_A_TICK, WAYS_TO_A_GOAL,
};
use crate::steer::{steer, turned_to};
use crate::stores::routes::ROUTES;
use crate::stores::seats::SEATS;
use crate::stores::tasks::TASKS;
use crate::task::{Choice, Kind, Near, Task, WhyNot, choose};
use crate::way::{NoWay, Search, Stop};

/// Why somebody does not get where his task wants him.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Why {
    /// The place of the task is nowhere: its reference is not in the world, the person has no linked reference, or the
    /// piece of furniture is switched off.
    NoPlace,
    /// There is no way.
    NoWay(NoWay),
    /// There is a way, and something holds him on it.
    Stuck,
    /// He cannot go through this door. It is one that leads to another mesh. A door that only closes a wall is no stop of
    /// his way here: the game domain opens it when he walks at it, by `specs/world/doors-in-place.md`, and he walks on.
    Door(FormId),
    /// There is no room for him on this piece of furniture.
    NoMark(FormId, WhyNoMark),
}

impl fmt::Display for Why {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoPlace => f.write_str("the place of the task is nowhere"),
            Self::NoWay(why) => why.fmt(f),
            Self::Stuck => f.write_str("something is in the way"),
            Self::Door(door) => write!(f, "nobody gets through the door {door}"),
            Self::NoMark(piece, why) => write!(f, "{why}: {piece}"),
        }
    }
}

mod furniture;
use furniture::Free;
pub use furniture::WhyNoMark;

/// What comes next in a task.
enum Next {
    /// He stands until another task comes.
    Rests,
    /// He stands for so many ticks.
    Waits(u32),
    /// He goes there, and this near is near enough.
    Goes(Spot, f32),
    /// He is at this mark and sits down.
    Sits(Free),
    /// He sits where he has to.
    Stays,
}

/// Lets everybody who is no player choose a task, find his way and walk.
///
/// It writes one wish for everybody, as a player does, and the mover moves them all. So the mover has to run after
/// [`Decide::ID`], and where a person is here is where the last tick has left him.
#[derive(Debug)]
pub struct Decide<A> {
    around: A,
    grounds: Arc<Grounds>,
    /// The first marker that is linked to a marker.
    before: BTreeMap<FormId, FormId>,
    /// The poses of those who sit and lie.
    idles: Idles,
    /// The searches that are not at their end. They are no state: each is made again from the route when it is not here.
    open: Mutex<BTreeMap<FormId, Open>>,
}

/// A search, and from where to where it goes.
#[derive(Debug)]
struct Open {
    from: Spot,
    goal: Spot,
    search: Search,
}

impl<A> Decide<A> {
    /// Its name.
    pub const ID: SystemId = SystemId("ai.decide");

    /// The system with these answers, for the game with these forms. The grounds are [`Grounds::of`] the same forms.
    pub fn new(around: A, grounds: Arc<Grounds>, forms: Forms<'_>) -> Self {
        let mut before = BTreeMap::new();
        for id in forms.ids_of::<Thing>() {
            if let Some(next) = link(forms, id) {
                before.entry(next).or_insert(id);
            }
        }
        Self {
            around,
            grounds,
            before,
            idles: Idles::of(forms),
            open: Mutex::default(),
        }
    }
}

/// The linked reference of a marker or of a person.
fn link(forms: Forms<'_>, id: FormId) -> Option<FormId> {
    let thing = forms.get::<Thing>(id).map(|it| it.link);
    let human = || forms.get::<Human>(id).map(|it| it.link);
    let creature = || forms.get::<Creature>(id).map(|it| it.link);
    thing.or_else(human).or_else(creature).flatten()
}

impl<E: From<AiEvent>, A: Around<E>> SimSystem<E> for Decide<A> {
    fn id(&self) -> SystemId {
        Self::ID
    }

    fn access(&self) -> Access {
        let access = Access::new().reads(CLOCK).writes(WISHES);
        self.around
            .access(access.writes(TASKS).writes(ROUTES).writes(SEATS))
    }

    fn run(&self, change: &mut Change<'_, E>) {
        let Some(people) = self.around.people(change) else {
            return;
        };
        for person in &people {
            self.decide(change, person);
        }
        self.search(change, &people);
        for person in &people {
            let wish = self.walk(change, person);
            want(change, person.id, wish);
        }
        let is_here = |id| people.binary_search_by_key(&id, |person| person.id).is_ok();
        let routes = change.read(ROUTES).iter().map(|(id, _)| id);
        for id in routes.filter(|id| !is_here(*id)).collect::<Vec<_>>() {
            let wish = Wish::stand(look(change, id).unwrap_or_default());
            want(change, id, wish);
        }
    }
}

/// Which way this body looks.
fn look<E>(change: &Change<'_, E>, id: FormId) -> Option<Look> {
    let asked = change.read(WISHES).get(id)?;
    Some(asked.in_tick(change.tick()).look)
}

/// Writes a wish when it is another one than that which counts now. So whoever stands is no change that anybody is told of.
fn want<E>(change: &mut Change<'_, E>, id: FormId, wish: Wish) {
    let now = change.tick();
    match change.read(WISHES).get(id) {
        Some(asked) if asked.in_tick(now) == wish => return,
        Some(_) => {}
        None => {
            change.write(WISHES).insert(id, Asked::default());
        }
    }
    let asked = ask(change, id, wish);
    debug_assert_eq!(asked, Ok(()), "he has a wish now");
}

impl<A> Decide<A> {
    /// Gives a person his task, and what comes next in it.
    fn decide<E: From<AiEvent>>(&self, change: &mut Change<'_, E>, person: &Person)
    where
        A: Around<E>,
    {
        let now = change.tick();
        let known = change.read(TASKS).get(person.id).copied();
        let mut doing = known.unwrap_or(Doing {
            task: None,
            again: now,
            here: person.spot,
            mark: None,
            now: Now::Rests,
        });
        if now >= doing.again {
            self.choose(change, person, &mut doing, known.is_none());
        }
        match doing.now {
            Now::Waits(until) | Now::GaveUp(until) if now >= until => doing.now = Now::Begins,
            Now::Goes => match change.read(ROUTES).get(person.id) {
                // It is gone when a machine was repaired.
                None => doing.now = Now::Begins,
                Some(route) if is_there(route, person.spot) => {
                    change.write(ROUTES).remove(person.id);
                    self.sits_at_marker(change, person, &doing);
                    doing.now = arrived(change, person.id, &doing);
                }
                Some(_) => {}
            },
            _ => {}
        }
        if doing.task.is_none() {
            self.gets_up(change, person);
        }
        if let (Now::Begins, Some(id)) = (doing.now, doing.task) {
            self.begin(change, person, id, &mut doing, known.is_none());
            let was_there = known.is_some_and(|it| it.task == doing.task && it.now == Now::Rests);
            let journey = change.forms().get::<Task>(id);
            let is_journey = journey.is_some_and(|task| task.kind == Kind::Travel);
            if doing.now == Now::Rests && is_journey && !was_there {
                // Whoever is done chooses again at once: claim C4 of `specs/actors/tasks-of-a-person.md`.
                doing.again = Tick(now.0 + 1);
                let (person, task) = (person.id, id);
                change.emit(AiEvent::from(done::Event { person, task }).into());
            }
        }
        if known != Some(doing) {
            change.write(TASKS).insert(person.id, doing);
        }
    }

    /// Chooses a task. The same one goes on, and another one begins.
    fn choose<E: From<AiEvent>>(
        &self,
        change: &mut Change<'_, E>,
        person: &Person,
        doing: &mut Doing,
        is_new: bool,
    ) where
        A: Around<E>,
    {
        let now = change.tick();
        // The next tick after this one that has the person's own number in every row of `CHOICE` ticks.
        let own = person.id.as_u64() % CHOICE;
        doing.again = Tick(now.0 + 1 + (own + CHOICE - (now.0 + 1) % CHOICE) % CHOICE);
        let choice = {
            let (forms, change) = (change.forms(), &*change);
            let holds = |conditions: &[_]| self.around.holds(change, person.id, conditions);
            let list = tasks(forms, person.base);
            let has_place = |task: &Task| self.has_place(change, person.id, task);
            choose(list, |id| forms.get(id), &clock(change), holds, has_place)
        };
        if is_new && choice == Choice::default() {
            return;
        }
        if is_new || choice.task != doing.task {
            *doing = Doing {
                task: choice.task,
                again: doing.again,
                here: person.spot,
                mark: None,
                now: choice.task.map_or(Now::Rests, |_| Now::Begins),
            };
            if change.read(ROUTES).get(person.id).is_some() {
                change.write(ROUTES).remove(person.id);
            }
            let event = chosen::Event {
                person: person.id,
                task: choice.task,
                left_out: choice.left_out,
            };
            change.emit(AiEvent::from(event).into());
        } else if doing.now == Now::Rests && doing.task.is_some() {
            // Somebody may have pushed him away.
            doing.now = Now::Begins;
        }
    }

    /// Whether the reference that a task needs is there, and why not when it is not. A task without one has a place in
    /// any case, except one to eat, to sleep or to use something: that goes only to a piece of furniture with a mark
    /// that can be used, claims C32 and C33 of `specs/actors/tasks-of-a-person.md`. A piece of furniture and the first
    /// marker of a patrol that are switched off are nowhere for every task: the original still uses them, which counts as a
    /// fault, claim C19 of `specs/original-faults/engine-bugs-jip-jg-ttw.md`. Any other marker only says where a place
    /// is, and it says that switched off too.
    fn has_place<E>(
        &self,
        change: &Change<'_, E>,
        person: FormId,
        task: &Task,
    ) -> Result<(), WhyNot>
    where
        A: Around<E>,
    {
        let forms = change.forms();
        let to_a_piece = matches!(task.kind, Kind::Eat | Kind::Sleep | Kind::UseItemAt);
        let mark = match (task.kind, task.place.near) {
            (Kind::Patrol, _) | (_, Near::Linked) => link(forms, person),
            (_, Near::Reference(id)) => Some(id),
            _ if to_a_piece => return Err(WhyNot::NoFurniture),
            _ => return Ok(()),
        };
        let Some(mark) = mark else {
            return Err(WhyNot::Nowhere);
        };
        let piece = furniture_of(forms, mark);
        if to_a_piece && piece.is_none() {
            return Err(WhyNot::NoFurniture);
        }
        let is_used = piece.is_some() || task.kind == Kind::Patrol;
        if is_used && !self.around.is_on(change, mark) {
            return Err(WhyNot::Nowhere);
        }
        if self.around.spot(change, mark).is_none() {
            return Err(WhyNot::Nowhere);
        }
        if let Some(piece) = piece.filter(|_| to_a_piece) {
            // A piece without a mark that can be used, no model that can be read or all of its marks switched off, is
            // left out with its reason, as a place that is no piece is. One whose marks are all taken is not: he gives
            // up there and tries again.
            let marks = self.around.marks(change, mark);
            if !marks.iter().enumerate().any(|(at, _)| piece.uses(at)) {
                return Err(WhyNot::NoMark);
            }
        }
        Ok(())
    }

    /// Takes the next step of a task. Whoever is new begins at his place, when that is a piece of furniture.
    fn begin<E: From<AiEvent>>(
        &self,
        change: &mut Change<'_, E>,
        person: &Person,
        id: FormId,
        doing: &mut Doing,
        is_new: bool,
    ) where
        A: Around<E>,
    {
        let now = change.tick();
        let next = self.next(change, person, id, doing, is_new);
        let spot = match next {
            Ok(Next::Stays | Next::Sits(_)) => person.spot,
            _ => self.gets_up(change, person),
        };
        let person = &Person { spot, ..*person };
        match next {
            Ok(Next::Rests | Next::Stays) => doing.now = Now::Rests,
            Ok(Next::Waits(ticks)) => doing.now = Now::Waits(Tick(now.0 + u64::from(ticks))),
            Ok(Next::Goes(goal, radius)) => {
                doing.now = Now::Goes;
                let stage = seeks(person, now);
                let route = Route {
                    goal,
                    radius,
                    failed: 0,
                    stage,
                };
                change.write(ROUTES).insert(person.id, route);
            }
            Ok(Next::Sits(free)) => {
                self.sits(change, person, free);
                doing.now = arrived(change, person.id, doing);
            }
            Err(why) => *doing = gives_up(change, person.id, *doing, why),
        }
    }

    fn next<E>(
        &self,
        change: &Change<'_, E>,
        person: &Person,
        id: FormId,
        doing: &mut Doing,
        is_new: bool,
    ) -> Result<Next, Why>
    where
        A: Around<E>,
    {
        let forms = change.forms();
        let task = forms.get::<Task>(id).ok_or(Why::NoPlace)?;
        if task.kind == Kind::Patrol {
            return self.next_marker(change, person, doing, is_new);
        }
        let place = |id: Option<FormId>| {
            let spot = id.and_then(|id| self.around.spot(change, id));
            spot.ok_or(Why::NoPlace)
        };
        let radius = task.place.radius;
        // One with a width is an area around the piece, and nobody has to be on it. A task to eat, to sleep or to use
        // something goes to the piece itself, however wide its place is: claim C32 of `specs/actors/tasks-of-a-person.md`.
        let to_a_piece = matches!(task.kind, Kind::Eat | Kind::Sleep | Kind::UseItemAt);
        let named = match task.place.near {
            Near::Reference(id) if radius <= 0.0 || to_a_piece => Some(id),
            Near::Linked if radius <= 0.0 || to_a_piece => link(forms, person.id),
            _ => None,
        };
        // A piece that is switched off stands where it stood, but nobody sits on it: claim C32 of
        // `specs/actors/tasks-of-a-person.md` for a task to eat, to sleep or to use something, and
        // `docs/features/engine-people-on-places.md` for every task.
        let named = named.filter(|id| self.around.is_on(change, *id));
        if let Some(next) = named.and_then(|id| self.next_on(change, person, id, is_new)) {
            return next;
        }
        if to_a_piece {
            // `has_place` let only a piece of furniture through, so this one is gone since.
            return Err(Why::NoPlace);
        }
        let round = |middle| Area::round(&self.grounds, middle, radius);
        let area = match task.place.near {
            Near::Reference(id) => round(place(Some(id))?),
            Near::Linked => round(place(link(forms, person.id))?),
            Near::Here => round(doing.here),
            Near::Home => round(person.home),
            Near::Cell(cell) => Area::Cell(cell),
            Near::Other(_) => return Err(Why::NoPlace),
        };
        if !area.holds(&self.grounds, person.spot) {
            let goal = area.goal(&self.grounds);
            let (goal, radius) = goal.ok_or(Why::NoWay(NoWay::NoGroundThere))?;
            return Ok(Next::Goes(goal, radius));
        }
        let has_no_width = matches!(area, Area::Round(_, radius) if radius <= 0.0);
        if task.kind == Kind::Travel || has_no_width {
            return Ok(Next::Rests);
        }
        let mut luck = luck(change.tick(), person.id, id);
        let drawn = area.draw(&self.grounds, &mut luck);
        Ok(drawn.map_or_else(|| Next::Waits(pause(&mut luck)), |to| Next::Goes(to, 0.0)))
    }

    /// The next marker of a patrol. A person begins at the one that is nearest to him.
    fn next_marker<E>(
        &self,
        change: &Change<'_, E>,
        person: &Person,
        doing: &mut Doing,
        is_new: bool,
    ) -> Result<Next, Why>
    where
        A: Around<E>,
    {
        let forms = change.forms();
        let first = link(forms, person.id).ok_or(Why::NoPlace)?;
        let before = |mark| self.before.get(&mark).copied();
        let round = Round::of(first, |mark| link(forms, mark), before);
        let spot = |mark| self.around.spot(change, mark);
        let (mark, back) = doing.mark.map_or_else(
            || {
                let from = point(person.spot.at);
                let far = |mark| {
                    let spot = spot(mark).filter(|spot| spot.space == person.spot.space);
                    spot.map_or(f64::INFINITY, |spot| length(from, point(spot.at)))
                };
                let marks = round.marks().iter().copied();
                let nearest = marks.min_by(|a, b| far(*a).total_cmp(&far(*b)));
                (nearest.unwrap_or(first), false)
            },
            |(mark, back)| round.after(mark, back),
        );
        let stays = doing.mark.is_some_and(|(before, _)| before == mark);
        doing.mark = Some((mark, back));
        // Nobody sits down on a chair that he only passes, or on a piece that is switched off.
        if (round.marks().len() == 1 || waits_at(forms, mark) > 0)
            && self.around.is_on(change, mark)
            && let Some(next) = self.next_on(change, person, mark, is_new)
        {
            return next;
        }
        let middle = spot(mark).ok_or(Why::NoPlace)?;
        let area = Area::round(&self.grounds, middle, 0.0);
        if stays && area.holds(&self.grounds, person.spot) {
            return Ok(Next::Rests);
        }
        let goal = area.goal(&self.grounds);
        let (goal, radius) = goal.unwrap_or((middle, 0.0));
        Ok(Next::Goes(goal, radius))
    }

    /// Lets everybody who seeks a way search on, [`STEPS_IN_A_TICK`] all together. Whoever has made the fewest steps comes
    /// first, so nobody waits for a long search of somebody else, and of those the one who has waited longest.
    fn search<E: From<AiEvent>>(&self, change: &mut Change<'_, E>, people: &[Person]) {
        let seeker = |person: &Person| {
            let route = change.read(ROUTES).get(person.id)?;
            let Stage::Seeks { from, since, spent } = route.stage else {
                return None;
            };
            Some(((spent, since, person.id), from, route.goal))
        };
        let mut seekers: Vec<_> = people.iter().filter_map(seeker).collect();
        seekers.sort_by_key(|(order, ..)| *order);
        // Nobody else has this lock, and what is in it is only a cache.
        let mut open = self.open.lock().unwrap_or_else(PoisonError::into_inner);
        // Somebody whom nobody attends now goes on with his later.
        let routes = change.read(ROUTES);
        let still_seeks = |id: FormId| {
            let route = routes.get(id);
            route.is_some_and(|route| matches!(route.stage, Stage::Seeks { .. }))
        };
        open.retain(|id, _| still_seeks(*id));
        let mut budget = STEPS_IN_A_TICK;
        for ((spent, since, id), from, goal) in seekers {
            if budget == 0 {
                break;
            }
            let way = match self.open_search(open.remove(&id), from, goal, spent) {
                Err(why) => Some(Err(why)),
                Ok(mut search) => {
                    let way = search.run(&self.grounds, budget);
                    let steps = search.steps();
                    budget -= (steps - spent).min(budget);
                    if way.is_none() {
                        let spent = steps;
                        set_stage(change, id, Stage::Seeks { from, since, spent });
                        open.insert(id, Open { from, goal, search });
                    }
                    way
                }
            };
            match way {
                Some(Ok(way)) => {
                    let walks = Stage::Walks {
                        left: left(&way.stops, point(from.at)),
                        stops: way.stops,
                        next: 0,
                        space: from.space,
                        look_at: Tick(change.tick().0 + LOOK_AT),
                    };
                    set_stage(change, id, walks);
                }
                Some(Err(why)) => stops(change, id, Why::NoWay(why)),
                None => {}
            }
        }
    }

    /// The search of a route, that has made so many steps. After a load it is made again up to there.
    fn open_search(
        &self,
        known: Option<Open>,
        from: Spot,
        goal: Spot,
        spent: u32,
    ) -> Result<Search, NoWay> {
        match known {
            Some(open) if (open.from, open.goal, open.search.steps()) == (from, goal, spent) => {
                Ok(open.search)
            }
            _ => {
                let mut search = Search::new(&self.grounds, from, goal)?;
                // It was not at its end after these steps, or the route would say so.
                search.run(&self.grounds, spent);
                Ok(search)
            }
        }
    }

    /// Lets a person walk on, and gives what he wants in this tick.
    fn walk<E: From<AiEvent>>(&self, change: &mut Change<'_, E>, person: &Person) -> Wish
    where
        A: Around<E>,
    {
        let now = change.tick();
        let looks = look(change, person.id).map_or(person.look, Look::around);
        let stands = |look| Wish::stand(Look::level(look));
        let route = change.read(ROUTES).get(person.id);
        let Some(Stage::Walks {
            stops: way,
            next,
            space,
            left: before,
            look_at,
        }) = route.map(|route| &route.stage)
        else {
            return stands(
                waits_turned(change, person.id).map_or(looks, |to| turned_to(looks, to)),
            );
        };
        if *space != person.spot.space {
            tries_again(change, person);
            return stands(looks);
        }
        let at = point(person.spot.at);
        let is_at = |stop: &Stop| {
            let near = stop.door.map_or(0.0, |_| AT_A_DOOR);
            has_arrived(at, point(stop.at), near)
        };
        let rest = way.get(*next as usize..).unwrap_or_default();
        let behind = rest
            .iter()
            .take_while(|stop| stop.door.is_none() && is_at(stop));
        let behind = behind.count();
        let rest = &rest[behind..];
        let Some(stop) = rest.first().copied() else {
            // The next tick finds that he is there.
            pass(change, person.id, behind, None);
            return stands(looks);
        };
        if let Some(door) = stop.door
            && is_at(&stop)
        {
            let Some(exit) = self.grounds.through(door).copied() else {
                stops(change, person.id, Why::Door(door));
                return stands(looks);
            };
            let is_through = self.around.through(change, person.id, door, exit.to);
            if !is_through {
                stops(change, person.id, Why::Door(door));
                return stands(looks);
            }
            pass(change, person.id, behind + 1, Some(exit.to.space));
            return stands(exit.turn);
        }
        if now >= *look_at {
            let left = left(rest, at);
            // Nobody looked at him in the meantime when it is later than that.
            if now == *look_at && f64::from(left) > f64::from(*before) - NEARER {
                tries_again(change, person);
                return stands(looks);
            }
            if let Some(route) = change.write(ROUTES).get_mut(person.id)
                && let Stage::Walks {
                    left: before,
                    look_at,
                    ..
                } = &mut route.stage
            {
                (*before, *look_at) = (left, Tick(now.0 + LOOK_AT));
            }
        }
        if behind > 0 {
            pass(change, person.id, behind, None);
        }
        steer(at, looks, point(stop.at))
    }
}

/// Whether somebody who is here is at the end of his route.
fn is_there(route: &Route, spot: Spot) -> bool {
    let is_at_the_end =
        matches!(&route.stage, Stage::Walks { stops, next, .. } if *next as usize >= stops.len());
    let goal = route.goal;
    let is_near = || has_arrived(point(spot.at), point(goal.at), route.radius.into());
    is_at_the_end || (spot.space == goal.space && is_near())
}

/// What a person does who has just come to the end of his route.
fn arrived<E>(change: &Change<'_, E>, person: FormId, doing: &Doing) -> Now {
    let now = change.tick();
    let task = doing.task.unwrap_or(FormId::MAX);
    let kind = change.forms().get::<Task>(task).map(|task| task.kind);
    let ticks = match kind {
        Some(Kind::Wander) => pause(&mut luck(now, person, task)),
        Some(Kind::Patrol) => {
            let marker = doing.mark;
            marker.map_or(0, |(mark, _)| waits_at(change.forms(), mark))
        }
        _ => 0,
    };
    if ticks == 0 {
        Now::Begins
    } else {
        Now::Waits(Tick(now.0 + u64::from(ticks)))
    }
}

/// For how many ticks somebody waits at this marker of a patrol.
fn waits_at(forms: Forms<'_>, marker: FormId) -> u32 {
    let wait = forms.get::<Thing>(marker).and_then(|marker| marker.wait);
    wait.map_or(0, |wait| wait.ticks)
}

/// Which way somebody turns while he waits at a marker. Whoever sits there is turned already.
fn waits_turned<E>(change: &Change<'_, E>, person: FormId) -> Option<u16> {
    if change.read(SEATS).get(person).is_some() {
        return None;
    }
    let doing = change.read(TASKS).get(person)?;
    let (mark, _) = doing.mark.filter(|_| matches!(doing.now, Now::Waits(_)))?;
    Some(change.forms().get::<Thing>(mark)?.wait?.turn)
}

fn luck(now: Tick, person: FormId, task: FormId) -> Luck {
    Luck::new([now.0, person.as_u64(), task.as_u64()])
}

/// For how many ticks somebody stands who wanders.
fn pause(luck: &mut Luck) -> u32 {
    let [least, most] = PAUSE;
    least + luck.below(most - least + 1)
}

/// How long the rest of a way is from here. What is behind a door counts from where a person arrives.
fn left(stops: &[Stop], from: [f64; 3]) -> f32 {
    let mut from = from;
    let mut is_behind_a_door = false;
    let mut all = 0.0;
    for stop in stops {
        let at = point(stop.at);
        if !is_behind_a_door {
            all += length_over(from, at);
        }
        is_behind_a_door = stop.door.is_some();
        from = at;
    }
    #[allow(clippy::cast_possible_truncation, reason = "the nearest is wanted")]
    let all = all as f32;
    all
}

fn seeks(person: &Person, since: Tick) -> Stage {
    let (from, spent) = (person.spot, 0);
    Stage::Seeks { from, since, spent }
}

fn set_stage<E>(change: &mut Change<'_, E>, id: FormId, stage: Stage) {
    if let Some(route) = change.write(ROUTES).get_mut(id) {
        route.stage = stage;
    }
}

/// So many stops are behind him, and behind a door he is in another space.
fn pass<E>(change: &mut Change<'_, E>, id: FormId, count: usize, to: Option<Space>) {
    if let Some(route) = change.write(ROUTES).get_mut(id)
        && let Stage::Walks { next, space, .. } = &mut route.stage
    {
        *next += u32::try_from(count).unwrap_or(u32::MAX);
        *space = to.unwrap_or(*space);
    }
}

/// This way is not to be walked to its end from here. Another one is looked for, [`WAYS_TO_A_GOAL`] in all.
fn tries_again<E: From<AiEvent>>(change: &mut Change<'_, E>, person: &Person) {
    let stage = seeks(person, change.tick());
    if let Some(route) = change.write(ROUTES).get_mut(person.id) {
        route.failed += 1;
        route.stage = stage;
        if route.failed >= WAYS_TO_A_GOAL {
            stops(change, person.id, Why::Stuck);
        }
    }
}

/// This person gives up his way.
fn stops<E: From<AiEvent>>(change: &mut Change<'_, E>, id: FormId, why: Why) {
    if let Some(doing) = change.read(TASKS).get(id).copied() {
        let doing = gives_up(change, id, doing, why);
        change.write(TASKS).insert(id, doing);
    }
}

/// What a person does from now on who gives up. One event says so.
fn gives_up<E: From<AiEvent>>(
    change: &mut Change<'_, E>,
    person: FormId,
    doing: Doing,
    why: Why,
) -> Doing {
    if change.read(ROUTES).get(person).is_some() {
        change.write(ROUTES).remove(person);
    }
    if let Some(task) = doing.task {
        change.emit(AiEvent::from(gave_up::Event { person, task, why }).into());
    }
    let now = Now::GaveUp(Tick(change.tick().0 + GIVEN_UP));
    Doing { now, ..doing }
}

#[cfg(test)]
mod tests;
