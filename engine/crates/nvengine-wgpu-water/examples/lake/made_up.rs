// SPDX-License-Identifier: GPL-3.0-only

//! The whole engine with the village at the lake, drawn into memory.

use std::sync::Arc;
use std::time::Duration;

use bevy::app::{App, PluginGroup, PostStartup, Update};
use bevy::camera::Camera3d;
use bevy::ecs::entity::Entity;
use bevy::ecs::query::With;
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::system::{Commands, Query, Res, ResMut};
use bevy::image::Image;
use bevy::time::TimeUpdateStrategy;
use nvdata_testkit::TempDir;
use nvengine_actors::{ActorPlugins, Does, FilesOfPeople, MoveFiles, OwnBodyPlugin, PersonFiles};
use nvengine_app::EnginePlugins;
use nvengine_assets::{AssetPlugins, AssetSource, GameFiles, Layers, Loads, Model};
use nvengine_loop::{RunningGame, Stage};
use nvengine_render::place::{Place as PlaceState, WaterId};
use nvengine_render::{CellId, Scene};
use nvengine_render_wgpu::{Picture, Target, WgpuPlugins};
use nvengine_settings::{SettingValue, Settings};
use nvengine_sky::{Civil, SkyTime};
use nvengine_testkit::places::{Place, Size, Village};
use nvengine_testkit::{MadeUpWorld, person};
use nvengine_wgpu_seam::{PartSystems, SceneCamera, SeamPlugin, SeamPlugins, ViewValues};
use nvengine_world::CameraSpace;
use nvsim_core::{CommandSource, Grants};
use nvsim_world::Space;

use super::shore::{Shore, water};

/// The village at the lake under the real sky. No time passes by itself.
pub struct MadeUp {
    pub app: App,
    _folder: TempDir,
}

impl MadeUp {
    /// An app that draws pictures of so many pixels of a world of this size, with these parts of the engine beside what always
    /// draws. The lake is dry.
    pub fn new([width, height]: [u32; 2], size: Size, parts: impl FnOnce(&mut App)) -> Self {
        let folder = TempDir::new("made-up-lake");
        let archive = folder.path().join("Made Up.bsa");
        let world = MadeUpWorld::of(&[&Shore, &Village]).size(size);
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
        if !app.is_plugin_added::<SeamPlugin>() {
            // The backend does not do its side of the seam yet.
            app.add_plugins(SeamPlugins)
                .add_systems(PostStartup, mark)
                .add_systems(Update, fill.after(Stage::Present).before(PartSystems));
        }
        parts(&mut app);
        // What `App::run` does before the first frame.
        app.finish();
        app.cleanup();
        Self {
            app,
            _folder: folder,
        }
    }

    /// Lets the water in, or out again.
    pub fn fill(&mut self, is_full: bool) {
        let Space::World(id) = Village.space() else {
            unreachable!("the village is in the open");
        };
        let id = WaterId::Cell(CellId(id));
        let mut place = self.app.world_mut().get_resource_or_init::<PlaceState>();
        if is_full {
            place.waters.insert(id, water());
        } else {
            place.waters.remove(&id);
        }
    }

    /// Puts the waves where they are after this time.
    #[allow(dead_code, reason = "a test looks at waves that stand still")]
    pub fn waves(&mut self, time: Duration) {
        let mut place = self.app.world_mut().get_resource_or_init::<PlaceState>();
        place.time = time;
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

    /// Draws what is seen now, with every file loaded.
    pub fn picture(&mut self) -> Picture {
        // The first frame asks for the files.
        self.app.update();
        let loading = |app: &App| {
            let world = app.world();
            world.resource::<Loads<Model>>().pending() + world.resource::<Loads<Image>>().pending()
        };
        while loading(&self.app) > 0 {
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
            models: vec![body],
        };
        (who, Arc::new(files))
    });
    FilesOfPeople {
        others: None,
        own: own.collect(),
    }
}

/// Marks the camera of the scene.
fn mark(mut commands: Commands<'_, '_>, cameras: Query<'_, '_, Entity, With<Camera3d>>) {
    for camera in &cameras {
        commands.entity(camera).insert(SceneCamera);
    }
}

/// Fills the values that all parts share.
#[allow(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]
fn fill(scene: Res<'_, Scene>, mut values: ResMut<'_, ViewValues>) {
    *values = ViewValues::of(scene.frame());
}
