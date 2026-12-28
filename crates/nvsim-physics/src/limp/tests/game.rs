// SPDX-License-Identifier: GPL-3.0-only

//! The system, the command and the save.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use nvdata_resolve::FormId;
use nvsim_core::{
    Access, Change, DomainSection as _, EventLog, EventSeq, Origin, Refusal, SimSystem as _,
    Stores, SystemId, Tick,
};
use nvsim_save::{SaveFile, SaveHeader, SaveSection as _, SessionKeys};
use nvsim_testkit::Plugins;

use super::*;
use crate::around::{Around, Moving};
use crate::events::{fell, rests, stays};
use crate::stores::fallen::{FALLEN, fall as fall_down};
use crate::testing::{WORLD, id, stores};
use crate::{CellKey, Contents, PhysicsEvent, SolidsCache};

/// Somebody stands in a world.
pub struct Told {
    cells: Mutex<BTreeMap<CellKey, Contents>>,
    at: [f32; 3],
    limbs: Option<Arc<Limbs>>,
    pub on: Option<On>,
    moved: Mutex<Vec<[f32; 3]>>,
}

impl Around<PhysicsEvent> for &Told {
    fn access(&self, access: Access) -> Access {
        access
    }

    fn bodies(&self, _: &Change<'_, PhysicsEvent>) -> Option<Vec<Moving>> {
        None
    }

    fn contents(&self, _: &Change<'_, PhysicsEvent>, cell: CellKey) -> Contents {
        self.cells
            .lock()
            .unwrap()
            .get(&cell)
            .cloned()
            .unwrap_or_default()
    }

    fn limp(&self, _: &Change<'_, PhysicsEvent>, _: FormId) -> Option<Limp> {
        Some(Limp {
            space: WORLD,
            room: false,
            stands: Stands::turned(self.at, 0.0),
            limbs: self.limbs.clone(),
            on: self.on.clone(),
        })
    }

    fn moved(&self, _: &mut Change<'_, PhysicsEvent>, _: FormId, to: [f32; 3]) {
        self.moved.lock().unwrap().push(to);
    }
}

pub struct Game<'a> {
    told: &'a Told,
    system: Fall<&'a Told>,
    pub stores: Stores,
    events: EventLog<PhysicsEvent>,
    pub tick: u64,
}

const RULE: Origin = Origin::System(SystemId("test"));

pub fn told(world: World, at: [f32; 3]) -> Told {
    Told {
        cells: Mutex::new(world.cells),
        at,
        limbs: Some(Arc::new(person())),
        on: None,
        moved: Mutex::default(),
    }
}

impl<'a> Game<'a> {
    pub fn new(told: &'a Told) -> Self {
        Self {
            told,
            system: Fall::new(told, Rules::default(), Arc::new(SolidsCache::new())),
            stores: stores(),
            events: EventLog::new(1000, EventSeq(0)),
            tick: 0,
        }
    }

    pub fn change<T>(&mut self, make: impl FnOnce(&mut Change<'_, PhysicsEvent>) -> T) -> T {
        let (stores, events) = (&mut self.stores, &mut self.events);
        make(&mut Change::new(stores, events, Tick(self.tick), RULE))
    }

    pub fn go(&mut self, ticks: u64) {
        for _ in 0..ticks {
            self.tick += 1;
            let mut change = Change::new(&mut self.stores, &mut self.events, Tick(self.tick), RULE);
            self.system.run(&mut change);
        }
    }

    pub fn body(&self) -> &Fallen {
        self.stores.get(FALLEN).get(id(1)).unwrap()
    }

    fn said(&self) -> Vec<PhysicsEvent> {
        let all = self.events.since(EventSeq(0)).unwrap();
        all.map(|record| record.event.clone()).collect()
    }
}

#[test]
fn who_falls_is_said_once_and_so_is_who_lies() {
    let told = told(World::flat(&[]), [1000.0, 1000.0, 0.0]);
    let mut game = Game::new(&told);
    let hit = Hit::default();
    game.change(|change| fall_down(change, id(1), hit)).unwrap();
    assert_eq!(game.body().parts, []);
    game.go(400);
    assert!(game.body().rests);
    let body = id(1);
    let expected = [
        fell::Event { body, hit }.into(),
        rests::Event { body }.into(),
    ];
    assert_eq!(game.said(), expected);
    // The person is where the body is, on the ground.
    let last = *game.told.moved.lock().unwrap().last().unwrap();
    let from = Vector::from_array(last).distance(Vector::from_array(told.at));
    assert!(from < 100.0 && last[2].abs() < 1.0, "{last:?}");
    // Nothing changes any more.
    let moved = game.told.moved.lock().unwrap().len();
    let mark = Tick(game.tick);
    game.go(200);
    assert_eq!(game.told.moved.lock().unwrap().len(), moved);
    let new = game.stores.get(FALLEN).changed_since(mark);
    assert!(new.changed.is_empty() && new.added.is_empty());
}

#[test]
fn a_push_wakes_who_lies_and_a_wrong_one_is_refused() {
    let told = told(World::flat(&[]), [1000.0, 1000.0, 0.0]);
    let mut game = Game::new(&told);
    game.change(|change| fall_down(change, id(1), Hit::default()))
        .unwrap();
    game.go(400);
    let before = game.body().clone();
    let hit = |push| Hit { push, place: None };
    for push in [[0.0, f32::NAN, 0.0], [1e9, 0.0, 0.0]] {
        let refused = game.change(|change| fall_down(change, id(1), hit(push)));
        assert!(matches!(refused, Err(Refusal::Impossible { .. })));
    }
    assert_eq!(*game.body(), before);
    game.change(|change| fall_down(change, id(1), hit([0.0, 20_000.0, 10_000.0])))
        .unwrap();
    game.go(400);
    assert!(game.body().rests);
    let way = places(game.body())[0].y - places(&before)[0].y;
    assert!(way > 40.0, "{way}");
    // It fell once, and came to rest twice.
    assert_eq!(game.said().len(), 3);
}

#[test]
fn a_body_falls_on_when_what_held_it_is_gone() {
    let table = block(1, [900.0, 900.0, 0.0], [1100.0, 1100.0, 100.0]);
    let told = told(World::flat(&[table]), [1000.0, 1000.0, 100.0]);
    let mut game = Game::new(&told);
    game.change(|change| fall_down(change, id(1), Hit::default()))
        .unwrap();
    game.go(400);
    assert!(game.body().rests && places(game.body())[0].z > 100.0);
    *told.cells.lock().unwrap() = World::flat(&[]).cells;
    game.go(460);
    assert!(game.body().rests && places(game.body())[0].z < 30.0);
}

#[test]
fn who_falls_out_of_the_world_does_not_fall_forever() {
    let told = told(World::flat(&[]), [1000.0, 1000.0, -60_000.0]);
    told.cells.lock().unwrap().clear();
    let mut game = Game::new(&told);
    game.change(|change| fall_down(change, id(1), Hit::default()))
        .unwrap();
    game.go(400);
    assert!(game.body().rests, "{:?}", game.body());
    // Nothing holds it, and that is not asked again.
    let mark = Tick(game.tick);
    game.go(200);
    let new = game.stores.get(FALLEN).changed_since(mark);
    assert!(new.changed.is_empty() && new.added.is_empty());
}

#[test]
fn a_body_without_limbs_stays_as_it_is() {
    let mut told = told(World::flat(&[]), [1000.0, 1000.0, 0.0]);
    told.limbs = None;
    let mut game = Game::new(&told);
    game.change(|change| fall_down(change, id(1), Hit::default()))
        .unwrap();
    game.go(1);
    let mark = Tick(game.tick);
    game.go(100);
    assert_eq!(game.body().parts, []);
    assert!(told.moved.lock().unwrap().is_empty());
    // It is looked at once, and costs nothing from then on.
    assert!(game.body().rests && game.body().begins.is_none());
    let new = game.stores.get(FALLEN).changed_since(mark);
    assert!(new.changed.is_empty() && new.added.is_empty());
    // It never fell, and that is said once, also when somebody pushes it again.
    game.change(|change| fall_down(change, id(1), Hit::default()))
        .unwrap();
    game.go(1);
    assert_eq!(game.said(), [stays::Event { body: id(1) }.into()]);
}

#[test]
fn a_save_in_the_middle_of_a_fall_changes_nothing() {
    let told = told(World::flat(&[]), [1000.0, 1000.0, 200.0]);
    let mut game = Game::new(&told);
    let hit = Hit {
        push: [4000.0, 100.0, 0.0],
        place: Some([1000.0, 1000.0, 300.0]),
    };
    for before in [0, 1, 40, 400] {
        game.stores = stores();
        game.change(|change| fall_down(change, id(1), hit)).unwrap();
        game.go(before);
        let plugins = Plugins::new(&[("Base.esm", &[][..], &[][..])]);
        let keys = SessionKeys::new(plugins.order());
        let section = FallenSection::of(&game.stores, &keys, FallenSection::default()).unwrap();
        let mut file = SaveFile::new(SaveHeader {
            card: None,
            plugins: plugins.order().iter().cloned().collect(),
            tick: 7,
        });
        file.put::<FallenSection>(&section, &keys).unwrap();
        // How much one body adds to a save is in the design.
        let size = file.section(&FallenSection::ID).unwrap().body().len();
        let parts = game.body().parts.len() * if game.body().rests { 28 } else { 52 };
        // Until the first tick the push waits: a speed, the push itself, and the place that it hits.
        let waits = if game.body().begins.is_some() { 37 } else { 0 };
        let all = parts + waits;
        assert!((all + 24..all + 60).contains(&size), "{size} for {all}");
        let mut loaded = Game::new(&told);
        let read = file.get::<FallenSection>(&keys).unwrap().unwrap();
        assert_eq!(
            read.restore(&mut loaded.stores, &keys),
            FallenSection::default()
        );
        assert_eq!(loaded.body(), game.body());
        loaded.tick = game.tick;
        loaded.go(400);
        game.go(400);
        assert_eq!(loaded.body(), game.body(), "after {before}");
        assert!(game.body().rests);
    }
}
