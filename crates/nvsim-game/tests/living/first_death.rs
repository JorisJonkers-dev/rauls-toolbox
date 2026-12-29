// SPDX-License-Identifier: GPL-3.0-only

//! The tick in which somebody dies opens no file, also when nobody who died before had the same skeleton or sat like that.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use nvbase_digest::Sha256;
use nvdata_resolve::{FormId, LocalId};
use nvsim_game::{NeededPiece, NeededSoon};
use nvsim_physics::PhysicsCommand;
use nvsim_physics::commands::fall;
use nvsim_physics::limp::Hit;
use nvsim_physics::stores::fallen::FALLEN;
use nvsim_testkit::hound_limbs;
use nvsim_testkit::looks::{CreatureSpec, creature};
use nvsim_testkit::village::functions;
use nvsim_world::commands::{enable, place};
use nvsim_world::{CellPlace, Position, Space, WorldCommand};

use crate::place::{Played, of};
use crate::seats::{ANN, BEN, CID, ED, dies, model, plugins, seat};
use crate::street::{HOUSE, comes_inside};

/// A creature with a skeleton that nobody else has.
const HOUND: u32 = 0x1a0;
const HOUNDS: &str = "meshes\\made\\hound.nif";
const PEOPLES: &str = "meshes\\made\\people.nif";
const HERE: [f32; 3] = [30.0, 30.0, 0.0];

struct Room {
    game: Played,
    opened: Arc<Mutex<Vec<String>>>,
    /// Nothing when nobody makes anything beforehand.
    ahead: Option<NeededSoon>,
}

impl Room {
    fn new(is_ahead: bool) -> Self {
        let looks = CreatureSpec {
            skeleton: "made\\hound.nif".to_owned(),
            size: 1.5,
            ..CreatureSpec::default()
        };
        let plugins = plugins(true, &[creature(HOUND, &looks)]);
        let mut game = Played::start(&plugins, functions());
        let opened = Arc::new(Mutex::new(Vec::new()));
        let notes = Arc::clone(&opened);
        game.game = game.game.with_models(move |path| {
            notes.lock().unwrap().push(path.to_owned());
            if path == HOUNDS {
                let file = hound_limbs().to_file().unwrap();
                return Ok(file.write().unwrap());
            }
            model(path)
        });
        Self {
            game,
            opened,
            ahead: is_ahead.then(NeededSoon::default),
        }
    }

    /// The files that were opened since the last question.
    fn opened(&self) -> Vec<String> {
        std::mem::take(&mut *self.opened.lock().unwrap())
    }

    /// Makes the piece that is needed next, as the thread of the engine does beside the ticks.
    fn makes_a_piece(&mut self) {
        let ahead = self.ahead.as_mut();
        let piece = ahead.and_then(|needed| needed.next(&self.game.game));
        piece.into_iter().for_each(NeededPiece::make);
    }

    fn passes_a_second(&mut self) {
        for _ in 0..60 {
            self.game.ticks(1);
            self.makes_a_piece();
        }
    }
}

/// Five deaths in one tick, each the first of its kind. It gives the files that the ticks of them opened, how much they made
/// themselves, and the digests of every store then.
fn first_deaths(is_ahead: bool) -> (Vec<String>, u64, BTreeMap<&'static str, Sha256>) {
    let mut room = Room::new(is_ahead);
    let switch = |on| {
        let reference = of(BEN);
        WorldCommand::from(enable::Command { reference, on })
    };
    room.game.lab(switch(false));
    let house = Space::Inside(of(HOUSE));
    if let Some(ahead) = &mut room.ahead {
        ahead.expect(CellPlace::at(house, Position::new(HERE).unwrap()));
        // The loading screen goes when all is ready, and somebody can die then. Nobody sits yet.
        while !room.ahead.as_ref().unwrap().is_ready() {
            room.makes_a_piece();
        }
        assert!(room.opened().contains(&PEOPLES.to_owned()));
    }
    room.game.lab(comes_inside(0, HOUSE, HERE));
    room.passes_a_second();
    let hound = place::Command {
        base: of(HOUND),
        space: house,
        at: [200.0, 60.0, 0.0],
    };
    room.game.lab(WorldCommand::from(hound));
    room.passes_a_second();

    room.opened();
    let before = room.game.game.made_in_ticks();
    let hound = FormId::run_time(LocalId::new(1).unwrap());
    let sit = [ANN, CID, ED].map(|local| seat(&room.game, local));
    assert!(sit.iter().all(Option::is_some));
    // Nobody could see him until now.
    room.game.lab(switch(true));
    for local in [ANN, BEN, CID, ED] {
        dies(&mut room.game, local);
    }
    let hit = Hit::default();
    let falls = fall::Command { body: hound, hit };
    room.game.lab(PhysicsCommand::from(falls));
    room.game.ticks(2);
    for body in [of(ANN), of(BEN), of(CID), of(ED), hound] {
        let fallen = room.game.stores().get(FALLEN).get(body).unwrap();
        assert_ne!(fallen.parts.len(), 0, "{body}");
    }
    let made = room.game.game.made_in_ticks() - before;
    (room.opened(), made, room.game.digests())
}

#[test]
fn the_first_death_opens_no_file_and_ends_as_if_it_had() {
    let (opened, made, plain) = first_deaths(false);
    let needed = [PEOPLES, HOUNDS].map(str::to_owned);
    assert!(
        needed.iter().all(|file| opened.contains(file)),
        "{opened:?}"
    );
    assert_eq!(made, 4, "two skeletons, and two poses of one of them");

    let (opened, made, ahead) = first_deaths(true);
    assert_eq!((opened, made), (Vec::new(), 0));
    assert!(ahead == plain, "what was made beforehand is something else");
}
