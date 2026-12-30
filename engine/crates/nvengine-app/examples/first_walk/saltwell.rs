// SPDX-License-Identifier: GPL-3.0-only

//! The made-up village as a game of the engine. This is all that knows that the world is made up: the engine gets a [`Play`],
//! as it gets one from the launch plan of an original game.

use std::path::Path;
use std::sync::Arc;

use nvdata_testkit::TempDir;
use nvengine_actors::{Does, FilesOfPeople, MoveFiles, PersonFiles, Way};
use nvengine_app::{Enters, Names, Play};
use nvengine_assets::Layers;
use nvengine_testkit::places::village::RUSK;
use nvengine_testkit::places::{Hills, Place, Size, Village, village};
use nvengine_testkit::{MadeUpWorld, hound, person};
use nvengine_ui::Game;
use nvengine_world::axes::to_plugin;
use nvsim_testkit::id;

/// The village with everything that makes a game of it, and the folder with its files, which goes when this is dropped.
pub struct Saltwell {
    pub play: Play,
    _files: TempDir,
}

/// The village at this hour of its first day. What the player saves lies in `home`.
pub fn saltwell(size: Size, hour: f32, home: &Path) -> Saltwell {
    let world = MadeUpWorld::of(&[&Hills, &Village]).size(size);
    let world = world.and("The Hour.esp", Village::hour(hour));
    let files = TempDir::new("saltwell");
    let archive = files.path().join("Made Up.bsa");
    std::fs::write(&archive, world.archive()).expect("the folder can be written");
    let gate = Village::gate();
    let play = Play {
        game: Game::NewVegas,
        name: "The silent bell".to_owned(),
        files: Layers {
            folders: vec![("Game".to_owned(), files.path().to_owned())],
            archives: vec![archive],
            ..Layers::default()
        },
        inis: Vec::new(),
        starts: Arc::new(move |grants| world.begin(grants)),
        enters: Enters {
            base: id(0, village::VISITOR),
            space: Village.space(),
            at: to_plugin(gate.feet),
            around: gate.look.around(),
        },
        people: people(),
        names: Names(Village::names()),
        plugins: None,
        settings: None,
        chosen: std::collections::BTreeMap::new(),
        saves: home.join("saves"),
        pictures: None,
    };
    Saltwell {
        play,
        _files: files,
    }
}

/// Everybody has a body of their own, and all people move alike.
fn people() -> FilesOfPeople {
    let animations = [
        (Does::Stands, person::STANDS),
        (Does::Walks(Way::Ahead), person::WALKS),
        (Does::Runs(Way::Ahead), person::RUNS),
    ];
    let moves = Arc::new(MoveFiles {
        skeleton: person::skeleton().0,
        animations: animations
            .map(|(does, file)| (does, file.to_owned()))
            .into(),
        head: person::head().to_owned(),
    });
    let own = Village::bodies().into_iter().map(|(who, body)| {
        let files = PersonFiles {
            moves: Arc::clone(&moves),
            models: [body.into()].into(),
            ..PersonFiles::default()
        };
        (who, Arc::new(files))
    });
    let hound = PersonFiles {
        moves: Arc::new(MoveFiles {
            skeleton: hound::SKELETON.to_owned(),
            ..MoveFiles::default()
        }),
        models: [hound::BODY.to_owned().into()].into(),
        ..PersonFiles::default()
    };
    FilesOfPeople {
        own: own.chain([(RUSK.id(), Arc::new(hound))]).collect(),
        ..FilesOfPeople::default()
    }
}
