// SPDX-License-Identifier: GPL-3.0-only

//! One function that makes the program in which a game is played.

mod plan;

use std::collections::BTreeMap;
use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use bevy::a11y::AccessibilityPlugin;
use bevy::app::{App, PluginGroup, PluginGroupBuilder, Startup, Update};
use bevy::core_pipeline::Core3d;
use bevy::ecs::resource::Resource;
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::schedule::common_conditions::condition_changed_to;
use bevy::ecs::system::{Res, ResMut};
use bevy::render::RenderApp;
use bevy::ui_render::ui_pass;
use bevy::winit::WinitPlugin;
use nvdata_ini::DefaultLand;
use nvdata_resolve::FormId;
use nvengine_actors::{ActorPlugins, FilesOfPeople};
use nvengine_assets::{AssetPlugins, AssetSource, GameFiles, Layers};
use nvengine_audio::AudioPlugins;
use nvengine_looks::LooksPlugins;
use nvengine_loop::{PluginFiles, Saves};
use nvengine_render::{DefaultGround, LandDirections, LandTexture};
use nvengine_render_wgpu::{RoomForCommands, TakesShot, Target, WgpuPlugins};
use nvengine_settings::{SettingValue, Settings, SettingsFile, use_file};
use nvengine_ui::tiles::{self, FontFiles};
use nvengine_ui::{Game, PlayerId};
use nvengine_ui_bevy::{
    ColoursOfTheGame, FontsOfTheGame, Menus, MenusPlugin, Pictures, Playing, PluginsOfTheGame,
    UiPlugins, open_start,
};
use nvengine_wgpu_far::FarPlugins;
use nvengine_wgpu_particles::ParticlesPlugins;
use nvengine_wgpu_plants::PlantsPlugins;
use nvengine_wgpu_screen::ScreenPlugins;
use nvengine_wgpu_water::WaterPlugins;
use nvsim_core::Grants;
use nvsim_game::Simulation;
use nvsim_world::Space;

use crate::arrive::ArrivePlugin;
use crate::beside::BesidePlugins;
use crate::frames::tell_of_seen_memory;
use crate::pointer::PointerPlugin;
use crate::rest::RestPlugin;
use crate::session::SessionPlugin;
use crate::share::SharePlugin;
use crate::talk::TalkPlugin;
use crate::wrist::WristPlugin;
use crate::{EnginePlugins, Names, OneThreadPlugin};

/// Makes the simulation of a new game, before its first tick, in which everybody may do what the grants say. The text says
/// why there is none. A save goes on in such a simulation too, so it is called again for each game that the player begins,
/// loads from the first screen or goes on with.
pub type Starts = Arc<dyn Fn(Grants) -> Result<Simulation, String> + Send + Sync>;

/// Where a new game begins, and as whom.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Enters {
    /// The object that the body of the player is.
    pub base: FormId,
    /// The worldspace or the room.
    pub space: Space,
    /// Where the feet are: X, Y and Z in the units of a plugin.
    pub at: [f32; 3],
    /// How the body is turned, like [`Look::around`](nvsim_actors::Look::around).
    pub around: u16,
}

/// Everything that makes one game out of the engine. Whoever starts the engine makes it: from the launch plan of a game, or
/// from a made-up world. It stays the same while the program runs.
#[derive(Resource, Clone)]
// state: presentation
pub struct Play {
    /// The game whose look and whose options the menus have.
    pub game: Game,
    /// The name on the first screen. When it is empty, it is that of the engine.
    pub name: String,
    /// Where the files are: models, textures, sounds.
    pub files: Layers,
    /// What makes a game.
    pub starts: Starts,
    /// Where a new one begins.
    pub enters: Enters,
    /// The settings files of the game, the weakest first. The menus have its colours and its fonts from them.
    pub inis: Vec<PathBuf>,
    /// The files of the people. Without any everybody is a plain figure.
    pub people: FilesOfPeople,
    /// What things and people are called. The plugins say it of everything that is not in it.
    pub names: Names,
    /// The plugins of which `starts` makes a game, when it is made of any: they say what the menus show of its things.
    pub plugins: Option<PluginFiles>,
    /// The folder with what the player chose in the settings. Without one a choice holds until the program ends.
    pub settings: Option<PathBuf>,
    /// The settings that whoever starts the program chose for the player.
    pub chosen: BTreeMap<String, SettingValue>,
    /// The folder of the saves of this game. It is made with the first one, and each character has one in it.
    pub saves: PathBuf,
    /// The folder with the pictures behind the first screen. Without one, what lies behind it is seen.
    pub pictures: Option<PathBuf>,
}

impl fmt::Debug for Play {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Play")
            .field("game", &self.game)
            .field("name", &self.name)
            .field("files", &self.files)
            .field("inis", &self.inis)
            .field("enters", &self.enters)
            .field("saves", &self.saves)
            .finish_non_exhaustive()
    }
}

/// What a program that plays a game has besides [`EnginePlugins`]: the people, the sound, the menus, and what follows them.
/// They come after `AssetPlugins` of `nvengine-assets`, and after `WgpuPlugins` of `nvengine-render-wgpu` when something is
/// drawn. A [`Play`] has to be there before the first frame.
#[derive(Debug, Clone, Copy)]
pub struct GamePlugins {
    /// Whether there is a picture. Without one the menus are there all the same, and nobody sees them.
    pub is_drawn: bool,
}

impl PluginGroup for GamePlugins {
    fn build(self) -> PluginGroupBuilder {
        let player = PlayerId(0);
        let group = PluginGroupBuilder::start::<Self>()
            .add_group(ActorPlugins)
            .add_group(AudioPlugins);
        let group = if self.is_drawn {
            group.add_group(UiPlugins { player })
        } else {
            group.add(MenusPlugin { player })
        };
        let is_drawn = self.is_drawn;
        group
            .add(SessionPlugin)
            .add(ArrivePlugin)
            .add(SharePlugin)
            .add(RestPlugin)
            .add(PointerPlugin)
            .add(TalkPlugin)
            .add(WristPlugin)
            .add_group(BesidePlugins { is_drawn })
    }
}

/// The program in which this game is played. It begins with the first screen, and there the player begins a game or goes on
/// with one. Where the pictures go is the `target`; without one nothing is drawn, and everything else is the same.
///
/// It is the one function that wires a game: a made-up world and an original game go through it in the same way.
///
/// Wherever a picture is drawn, the two looks are there ([`LooksPlugins`]) with what they put on it
/// ([`ScreenPlugins`](nvengine_wgpu_screen::ScreenPlugins)): the player chooses the look and the step of quality in the
/// settings, and every effect has its switch and the time that it costs. Nothing of it is made or measured until a look
/// needs it. A run without a picture has none of it.
pub fn play(play: Play, target: Option<Target>) -> App {
    wire(play, target, true)
}

/// The program like [`play`], without the two looks and what they put on the picture. It is for the check that the original
/// look is the same picture as it was before they were there.
pub fn play_without_the_looks(play: Play, target: Option<Target>) -> App {
    wire(play, target, false)
}

/// Wires the program.
fn wire(play: Play, target: Option<Target>, looks: bool) -> App {
    let mut app = App::new();
    if matches!(target, Some(Target::Window(_))) {
        app.add_plugins((AccessibilityPlugin, WinitPlugin::default()));
        #[cfg(feature = "controller")]
        app.add_plugins(bevy::gilrs::GilrsPlugin);
    }
    app.add_plugins((EnginePlugins, AssetPlugins));
    let is_drawn = target.is_some();
    if let Some(target) = target {
        // The backend, and its parts that draw one kind of thing each.
        app.add_plugins((
            WgpuPlugins(target),
            FarPlugins,
            ParticlesPlugins,
            PlantsPlugins,
            WaterPlugins,
        ));
        if looks {
            // The two looks come after the backend, which marks the camera and brings the seam, and before anything reads
            // the settings: what was chosen for this start counts for them too.
            app.add_plugins((LooksPlugins, ScreenPlugins));
        }
    }
    if is_drawn {
        let is_there = |room: Res<'_, RoomForCommands>| room.is_there();
        // So that whoever looks for the cause of a late frame knows it.
        let tell_of_room = |room: Res<'_, RoomForCommands>| {
            let frames = room.frames();
            tracing::info!(frames, "there is room for the commands of a frame");
        };
        let tell_of_room = tell_of_room.run_if(condition_changed_to(true, is_there));
        app.add_systems(Startup, tell_of_seen_memory)
            .add_systems(Update, tell_of_room);
    }
    app.add_plugins((GamePlugins { is_drawn }, OneThreadPlugin));
    if let Some(draws) = app.get_sub_app_mut(RenderApp) {
        // The picture of a save has no menu in it.
        draws.configure_sets(Core3d, TakesShot.before(ui_pass));
    }
    give(&mut app, play);
    app.add_systems(
        Startup,
        |mut menus: ResMut<'_, Menus>, playing: Res<'_, Playing>| {
            open_start(&mut menus, &playing);
        },
    );
    app
}

/// Gives every crate what the game has for it.
fn give(app: &mut App, play: Play) {
    if let Some(folder) = &play.settings {
        use_file(app, SettingsFile::new(folder));
    }
    choose(&mut app.world_mut().resource_mut::<Settings>(), &play);
    if let Some(folder) = &play.pictures
        && let Some(mut pictures) = app.world_mut().get_resource_mut::<Pictures>()
    {
        pictures.read(folder);
    }
    let said: Vec<_> = play.inis.iter().filter_map(|file| text_of(file)).collect();
    if !said.is_empty() {
        let said: Vec<_> = said.iter().map(String::as_str).collect();
        let colours = tiles::palette(play.game, &said);
        app.insert_resource(ColoursOfTheGame(Some(colours)))
            .insert_resource(FontsOfTheGame(FontFiles::of(&said)))
            .insert_resource(DefaultGround(default_ground(&said)));
    }
    if let Some(plugins) = &play.plugins {
        let plugins = plugins.names().map(str::to_owned).collect();
        app.insert_resource(PluginsOfTheGame(plugins));
    }
    app.insert_resource(GameFiles(Arc::new(AssetSource::mount(&play.files))))
        .insert_resource(Saves::in_folder(&play.saves))
        .insert_resource(play.people.clone())
        .insert_resource(play.names.clone())
        .insert_resource(Playing {
            game: play.game,
            name: play.name.clone(),
            ..Playing::default()
        })
        .insert_resource(play);
}

/// The texture that these settings files name for ground without one, the weakest file first.
fn default_ground(said: &[&str]) -> Option<LandTexture> {
    let DefaultLand {
        colours,
        directions,
    } = DefaultLand::of(said);
    let file = |path| format!("textures\\{path}").into();
    let Some(colours) = colours else {
        tracing::warn!(
            "no settings file of the game names a texture for ground without one, so that has one plain colour"
        );
        return None;
    };
    // The files say nothing of a shine.
    let directions = directions.map(|directions| LandDirections {
        file: file(directions),
        gloss: None,
    });
    Some(LandTexture {
        colours: file(colours),
        directions,
    })
}

/// What a settings file says. One that cannot be read leaves the menus and the ground as they are without it.
fn text_of(file: &Path) -> Option<String> {
    match std::fs::read(file) {
        Ok(bytes) => Some(String::from_utf8_lossy(&bytes).into_owned()),
        Err(why) => {
            let file = file.display();
            tracing::warn!(%file, %why, "a settings file of the game cannot be read");
            None
        }
    }
}

/// Takes what was chosen for the player. One that is no setting stops nothing.
fn choose(settings: &mut Settings, play: &Play) {
    for (name, value) in &play.chosen {
        if let Err(why) = settings.set(name, value.clone()) {
            let why = why.to_string();
            tracing::warn!(
                why,
                "a setting that was chosen for this start does not count"
            );
        }
    }
}
