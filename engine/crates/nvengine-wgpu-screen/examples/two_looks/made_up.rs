// SPDX-License-Identifier: GPL-3.0-only

//! The whole engine with a made-up world, drawn into memory. The example writes its pictures to files, and the tests that draw
//! look at them.

use std::sync::Arc;
use std::time::Duration;

use bevy::app::{App, PluginGroup, PostStartup};
use bevy::camera::Camera3d;
use bevy::ecs::entity::Entity;
use bevy::ecs::query::With;
use bevy::ecs::system::{Commands, Query};
use bevy::image::Image;
use bevy::time::TimeUpdateStrategy;
use nvdata_testkit::TempDir;
use nvengine_actors::{ActorPlugins, Does, FilesOfPeople, MoveFiles, OwnBodyPlugin, PersonFiles};
use nvengine_app::EnginePlugins;
use nvengine_assets::{AssetPlugins, AssetSource, GameFiles, Layers, Loads, Model};
use nvengine_looks::LooksPlugins;
use nvengine_loop::RunningGame;
use nvengine_render_wgpu::{Picture, Target, WgpuPlugins};
use nvengine_settings::{SettingValue, Settings};
use nvengine_sky::{Civil, SkyTime};
use nvengine_testkit::places::{Hills, Place, Size, Village};
use nvengine_testkit::{MadeUpWorld, person};
use nvengine_wgpu_screen::ScreenPlugins;
use nvengine_wgpu_seam::{SceneCamera, SeamPlugins};
use nvengine_world::CameraSpace;
use nvsim_core::{CommandSource, Grants};

/// A made-up place between its hills under the real sky, as somebody sees it who stands there. No time passes by itself.
pub struct MadeUp {
    pub app: App,
    _folder: TempDir,
}

impl MadeUp {
    /// An app that draws pictures of this size. `more` adds what comes after the backend, such as [`looks`].
    ///
    /// The village is for a picture that people look at, and the street for a test. In the village a wall meets the ground in
    /// one row of pixels, where two pictures of the same can differ.
    pub fn new(
        [width, height]: [u32; 2],
        place: &'static dyn Place,
        more: impl FnOnce(&mut App),
    ) -> Self {
        let folder = TempDir::new("made-up-looks");
        let archive = folder.path().join("Made Up.bsa");
        let world = MadeUpWorld::of(&[&Hills, place]).size(Size {
            cells_around: 8,
            pixels: 256,
        });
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
            .insert_resource(CameraSpace(Some(place.space())))
            .insert_resource(place.stands()[0].camera());
        more(&mut app);
        // What `App::run` does before the first frame.
        app.finish();
        app.cleanup();
        let mut made_up = Self {
            app,
            _folder: folder,
        };
        made_up.at(13, 0);
        made_up
    }

    /// Goes to this time of a day in October.
    pub fn at(&mut self, hours: u8, minutes: u8) {
        let seconds = f64::from(hours) * 3600.0 + f64::from(minutes) * 60.0;
        let civil = Civil::new(2281, 10, 19, seconds).expect("it is a time of a day");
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

/// Adds the two looks and what they put on the picture.
pub fn looks(app: &mut App) {
    app.add_plugins((LooksPlugins, SeamPlugins, ScreenPlugins))
        .add_systems(PostStartup, mark);
}

/// The backend does not mark its camera yet, because no part is linked to it so far.
fn mark(mut commands: Commands<'_, '_>, cameras: Query<'_, '_, Entity, With<Camera3d>>) {
    for camera in &cameras {
        commands.entity(camera).insert(SceneCamera);
    }
}
