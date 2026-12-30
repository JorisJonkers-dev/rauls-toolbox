// SPDX-License-Identifier: GPL-3.0-only

//! The whole engine with the village in the meadow, drawn into memory.

use std::sync::Arc;
use std::time::Duration;

use bevy::app::{App, PluginGroup};
use bevy::image::Image;
use bevy::math::Vec2;
use bevy::time::TimeUpdateStrategy;
use nvdata_testkit::TempDir;
use nvengine_actors::{ActorPlugins, Does, FilesOfPeople, MoveFiles, OwnBodyPlugin, PersonFiles};
use nvengine_app::EnginePlugins;
use nvengine_assets::{AssetPlugins, AssetSource, GameFiles, Layers, Loads, Model};
use nvengine_loop::RunningGame;
use nvengine_places::plants::Plants;
use nvengine_render::CellId;
use nvengine_render::place::{Place as PlaceState, TreesId, WindState};
use nvengine_render_wgpu::{Picture, Target, WgpuPlugins};
use nvengine_settings::{SettingKey, SettingValue, Settings};
use nvengine_sky::{Civil, SkyTime};
use nvengine_testkit::places::{Place, Size, Village};
use nvengine_testkit::{MadeUpWorld, person};
use nvengine_wgpu_plants::Field;
use nvengine_world::CameraSpace;
use nvsim_core::{CommandSource, Grants};
use nvsim_world::Space;

use super::field::{Meadow, standing};

/// The village in the meadow under the real sky. No time passes by itself.
pub struct MadeUp {
    pub app: App,
    _folder: TempDir,
}

impl MadeUp {
    /// An app that draws pictures of so many pixels of a world of this size, with these parts of the engine beside what always
    /// draws. There is no wind yet.
    pub fn new([width, height]: [u32; 2], size: Size, parts: impl FnOnce(&mut App)) -> Self {
        let folder = TempDir::new("made-up-meadow");
        let archive = folder.path().join("Made Up.bsa");
        let world = MadeUpWorld::of(&[&Meadow, &Village]).size(size);
        std::fs::write(&archive, world.archive()).expect("the folder can be written");
        let layers = Layers {
            archives: vec![archive],
            ..Layers::default()
        };
        let grants = Grants::new().with_everything(CommandSource::Lab);
        let game = world.begin(grants).expect("the place is a game");
        // Nobody plays, so the camera stays where it is put.
        let people_only = ActorPlugins.build().disable::<OwnBodyPlugin>();
        let mut app = App::new();
        app.add_plugins((EnginePlugins, AssetPlugins, people_only))
            .add_plugins(WgpuPlugins(Target::Memory { width, height }))
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::ZERO))
            .insert_resource(RunningGame::new(game))
            .insert_resource(GameFiles(Arc::new(AssetSource::mount(&layers))))
            .insert_resource(people())
            .insert_resource(CameraSpace(Some(Village.space())));
        parts(&mut app);
        // What `App::run` does before the first frame.
        app.finish();
        app.cleanup();
        Self {
            app,
            _folder: folder,
        }
    }

    /// Puts the trees there, or takes them away.
    pub fn plant(&mut self, are_there: bool) {
        let Space::World(id) = Village.space() else {
            unreachable!("the village is in the open");
        };
        let all = TreesId {
            cell: CellId(id),
            kind: id,
        };
        let mut place = self.app.world_mut().get_resource_or_init::<PlaceState>();
        if are_there {
            place.trees.insert(all, standing());
        } else {
            place.trees.remove(&all);
        }
    }

    /// Lets the wind blow to the east and a little to the south, for so long.
    pub fn blow(&mut self, strength: f32, time: Duration) {
        const FRAME: Duration = Duration::from_millis(100);
        let mut left = time;
        while !left.is_zero() {
            let step = left.min(FRAME);
            left -= step;
            let mut place = self.app.world_mut().get_resource_or_init::<PlaceState>();
            place.time += step;
            place.wind = Some(WindState {
                direction: Vec2::new(0.8, 0.6),
                strength,
            });
            self.app.update();
        }
    }

    /// Goes to this time of a day in 2281.
    pub fn at(&mut self, [month, day]: [u8; 2], [hours, minutes]: [u8; 2]) {
        let seconds = f64::from(hours) * 3600.0 + f64::from(minutes) * 60.0;
        let civil = Civil::new(2281, month, day, seconds).expect("it is a time of a day");
        self.app.insert_resource(SkyTime(Some(civil)));
    }

    /// Chooses a value, as the player does.
    pub fn set(&mut self, name: &str, value: SettingValue) -> Result<(), String> {
        let mut settings = self.app.world_mut().resource_mut::<Settings>();
        let set = settings.set(name, value);
        set.map(drop).map_err(|error| error.to_string())
    }

    /// The number that a setting has now.
    pub fn number(&self, key: SettingKey<i64>) -> i64 {
        self.app.world().resource::<Settings>().get(key)
    }

    /// The word that a setting has now.
    pub fn word(&self, name: &str) -> String {
        match self.app.world().resource::<Settings>().value(name) {
            Some(SettingValue::Text(word)) => word.clone(),
            _ => String::new(),
        }
    }

    /// Draws what is seen now, with every file loaded.
    pub fn picture(&mut self) -> Picture {
        // The first frame asks for the files.
        self.app.update();
        let loading = |app: &App| {
            let world = app.world();
            world.resource::<Loads<Model>>().pending() + world.resource::<Loads<Image>>().pending()
        };
        let grows = |app: &App| {
            let world = app.world();
            !world.resource::<Plants>().is_settled() || !world.resource::<Field>().is_settled()
        };
        while loading(&self.app) > 0 || grows(&self.app) {
            self.app.update();
        }
        // What came with the last file asks for others, and the last patches are seen from the next frame on.
        for _ in 0..3 {
            self.app.update();
        }
        Picture::of(&mut self.app)
    }
}

/// Everybody in the village stands there in their own clothes.
fn people() -> FilesOfPeople {
    let moves = Arc::new(MoveFiles {
        skeleton: person::skeleton().0,
        animations: [(Does::Stands, person::STANDS.to_owned())].into(),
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
    FilesOfPeople {
        own: own.collect(),
        ..FilesOfPeople::default()
    }
}
