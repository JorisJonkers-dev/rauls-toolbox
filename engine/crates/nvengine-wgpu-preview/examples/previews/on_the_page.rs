// SPDX-License-Identifier: GPL-3.0-only

//! The settings of the first screen with the preview, drawn into memory. The example writes what it sees into files, and the
//! tests that draw compare it.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Once};
use std::time::Duration;

use bevy::app::{App, Last, PluginGroup};
use bevy::asset::Handle;
use bevy::camera::{Camera, Camera2d, RenderTarget};
use bevy::ecs::change_detection::Mut;
use bevy::ecs::entity::Entity;
use bevy::ecs::query::{With, Without};
use bevy::ecs::resource::Resource;
use bevy::ecs::system::{Query, Res};
use bevy::image::Image;
use bevy::render::error_handler::RenderErrorHandler;
use bevy::time::TimeUpdateStrategy;
use bevy::ui::widget::ImageNode;
use bevy::ui::{GlobalZIndex, IsDefaultUiCamera};
use nvdata_testkit::TempDir;
use nvengine_actors::{ActorPlugins, OwnBodyPlugin};
use nvengine_app::EnginePlugins;
use nvengine_assets::{AssetPlugins, AssetSource, GameFiles, Layers, Loads, Model};
use nvengine_looks::LooksPlugins;
use nvengine_loop::RunningGame;
use nvengine_render_wgpu::{Picture, Target, WgpuPlugins};
use nvengine_settings::{SettingKind, SettingValue, Settings};
use nvengine_sky::{Civil, SkyTime};
use nvengine_testkit::MadeUpWorld;
use nvengine_testkit::places::{Hills, Place, Street};
use nvengine_ui::screens::settings::{is_seen, page_of};
use nvengine_ui::{Device, Direction, Game, PlayerId};
use nvengine_ui_bevy::{Menus, OptionPreview, Playing, UiPlugins, open_pause, open_start};
use nvengine_wgpu_far::FarPlugins;
use nvengine_wgpu_particles::ParticlesPlugins;
use nvengine_wgpu_plants::PlantsPlugins;
use nvengine_wgpu_preview::views::view;
use nvengine_wgpu_preview::{MeasuredFor, PreviewPlugins};
use nvengine_wgpu_screen::ScreenPlugins;
use nvengine_wgpu_seam::SceneCamera;
use nvengine_wgpu_water::WaterPlugins;
use nvengine_world::CameraSpace;
use nvsim_core::{CommandSource, Grants};

/// The engine with its menus, at the first screen or in a game.
pub struct OnThePage {
    pub app: App,
    /// The files of the made-up game.
    _folder: Option<TempDir>,
}

/// How long each part of a drawing test takes, printed as `PART <test> <part> <seconds> <count>` (thrown away with the
/// measurement patch).
pub mod parts {
    #![allow(missing_docs, reason = "the measurement patch is thrown away again")]
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::time::Instant;

    pub const START: usize = 0;
    pub const NAVIGATE: usize = 1;
    pub const FRAMES: usize = 2;
    pub const FIXED: usize = 3;
    pub const WAIT: usize = 4;
    pub const READBACK: usize = 5;
    pub const COMPARE: usize = 6;
    const ALL: [&str; 7] = [
        "start", "navigate", "frames", "fixed", "wait", "readback", "compare",
    ];

    static NANOS: [AtomicU64; ALL.len()] = [const { AtomicU64::new(0) }; ALL.len()];
    static COUNTS: [AtomicU64; ALL.len()] = [const { AtomicU64::new(0) }; ALL.len()];

    pub fn begin() -> Instant {
        Instant::now()
    }

    pub fn end(part: usize, since: Instant) {
        NANOS[part].fetch_add(since.elapsed().as_nanos() as u64, Ordering::Relaxed);
        COUNTS[part].fetch_add(1, Ordering::Relaxed);
    }

    /// Says the parts of one test and makes the counters ready for the next one.
    pub fn said(test: &str) {
        for (part, name) in ALL.iter().enumerate() {
            let nanos = NANOS[part].swap(0, Ordering::Relaxed);
            let count = COUNTS[part].swap(0, Ordering::Relaxed);
            if nanos > 0 || count > 0 {
                println!("PART {test} {name} {:.3} {count}", nanos as f64 / 1e9);
            }
        }
    }
}

/// A game that the player has: which one it is, and its data folder. The menus come out of its files then.
pub type OfAGame = (Game, PathBuf);

/// These files, and below them those of the game.
fn files_with(mut layers: Layers, of: Option<&OfAGame>) -> GameFiles {
    if let Some((_, data)) = of {
        let all = std::fs::read_dir(data).into_iter().flatten().flatten();
        let is_archive = |path: &PathBuf| {
            let kind = path.extension();
            kind.is_some_and(|kind| kind.eq_ignore_ascii_case("bsa"))
        };
        let mut all: Vec<_> = all.map(|file| file.path()).filter(is_archive).collect();
        all.sort();
        layers.archives.splice(0..0, all);
        layers.folders.insert(0, ("Game".to_owned(), data.clone()));
    }
    GameFiles(Arc::new(AssetSource::mount(&layers)))
}

fn playing(of: Option<&OfAGame>) -> Playing {
    let plain = Playing::default();
    let game = of.map_or(plain.game, |(game, _)| *game);
    Playing { game, ..plain }
}

impl OnThePage {
    /// At the first screen, where no game runs.
    pub fn new(screen: [u32; 2], of: Option<&OfAGame>) -> Self {
        let since = parts::begin();
        let app = engine(screen, |app| {
            app.add_plugins(ActorPlugins).insert_resource(playing(of));
            if of.is_some() {
                app.insert_resource(files_with(Layers::default(), of));
            }
        });
        let mut page = Self { app, _folder: None };
        let playing = page.app.world().resource::<Playing>().clone();
        open_start(&mut page.menus(), &playing);
        page.app.update();
        parts::end(parts::START, since);
        page
    }

    /// In a street that code made up, by day. No menu is open, and no time passes.
    pub fn in_a_game(screen: [u32; 2], of: Option<&OfAGame>) -> Self {
        let since = parts::begin();
        let folder = TempDir::new("option-previews");
        let archive = folder.path().join("Made Up.bsa");
        let world = MadeUpWorld::of(&[&Hills, &Street]);
        std::fs::write(&archive, world.archive()).expect("the folder can be written");
        let layers = Layers {
            archives: vec![archive],
            ..Layers::default()
        };
        let grants = Grants::new().with_everything(CommandSource::Lab);
        let game = world.begin(grants).expect("the place is a game");
        let noon = Civil::new(2281, 10, 19, 13.0 * 3600.0).expect("it is a time of a day");
        let app = engine(screen, |app| {
            // Nobody plays, so the camera stays where it is put.
            app.add_plugins(ActorPlugins.build().disable::<OwnBodyPlugin>())
                .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::ZERO))
                .insert_resource(RunningGame::new(game))
                .insert_resource(files_with(layers, of))
                .insert_resource(playing(of))
                .insert_resource(CameraSpace(Some(Street.space())))
                .insert_resource(Street.stands()[0].camera())
                .insert_resource(SkyTime(Some(noon)));
        });
        let mut page = Self {
            app,
            _folder: Some(folder),
        };
        page.load();
        parts::end(parts::START, since);
        page
    }

    /// Waits for every file.
    fn load(&mut self) {
        self.app.update();
        let loading = |app: &App| {
            let world = app.world();
            world.resource::<Loads<Model>>().pending() + world.resource::<Loads<Image>>().pending()
        };
        while loading(&self.app) > 0 {
            self.app.update();
        }
    }

    /// Shows a picture once it is whole, and does not wait to know what it costs.
    #[allow(dead_code, reason = "the example wants the times")]
    pub fn takes_no_times(&mut self) {
        self.app.insert_resource(MeasuredFor(Duration::ZERO));
    }

    /// Opens the pause menu.
    pub fn pauses(&mut self) {
        let since = parts::begin();
        let playing = self.app.world().resource::<Playing>().clone();
        open_pause(&mut self.menus(), &playing);
        self.app.update();
        parts::end(parts::NAVIGATE, since);
    }

    /// From now on the player has a controller in the hand.
    #[allow(dead_code, reason = "the tests of the page have a keyboard")]
    pub fn takes_a_controller(&mut self) {
        self.menus().0.use_device(Device::Pad);
    }

    pub fn menus(&mut self) -> Mut<'_, Menus> {
        self.app.world_mut().resource_mut::<Menus>()
    }

    /// Every option that one sees, in the order of the page: those of the display, then the others, each by their names.
    pub fn options(&self) -> Vec<String> {
        let settings = self.app.world().resource::<Settings>();
        let names = settings.defs().iter().map(|def| def.name().to_owned());
        let mut names: Vec<_> = names.filter(|name| is_seen(name)).collect();
        names.sort_by_key(|name| page_of(name) != "display");
        names
    }

    /// The lowest and the highest value of an option, or its first and its last one, or the two that its view names.
    pub fn ends(&self, option: &str) -> [SettingValue; 2] {
        if let Some(values) = view(option).and_then(|view| view.compares) {
            return values.map(SettingValue::Integer);
        }
        let settings = self.app.world().resource::<Settings>();
        let def = settings.defs().get(option).expect("it is an option");
        match &def.setting.kind {
            SettingKind::Integer { min, max } => [*min, *max].map(SettingValue::Integer),
            SettingKind::Choice { options } => {
                let ends = [options.first(), options.last()];
                ends.map(|word| SettingValue::Text(word.cloned().unwrap_or_default()))
            }
            _ => [false, true].map(SettingValue::Bool),
        }
    }

    /// Chooses what another option has to be for this one to do something.
    pub fn makes_ready(&mut self, option: &str) {
        let settings = self.app.world().resource::<Settings>();
        if let Some((other, value)) = view(option).and_then(|view| view.lacks(settings)) {
            self.choose(&other, value);
        }
    }

    /// Nothing is chosen any more for this option, and for the one that it needs.
    pub fn puts_back(&mut self, option: &str) {
        let needs = view(option).and_then(|view| view.needs);
        let mut settings = self.app.world_mut().resource_mut::<Settings>();
        for name in needs.iter().map(|needs| needs.option).chain([option]) {
            settings.reset(name).expect("it is an option");
        }
    }

    pub fn choose(&mut self, option: &str, value: SettingValue) {
        let mut settings = self.app.world_mut().resource_mut::<Settings>();
        settings.set(option, value).expect("the option takes it");
    }

    pub fn tries(&mut self, option: &str, value: SettingValue) {
        let mut settings = self.app.world_mut().resource_mut::<Settings>();
        settings
            .try_out(option, value)
            .expect("the option takes it");
    }

    pub fn focus(&self) -> Option<String> {
        let menus = self.app.world().resource::<Menus>();
        menus.0.focus().map(|focus| focus.as_str().to_owned())
    }

    pub fn step(&mut self, way: Direction) {
        self.menus().0.navigate(way);
        self.update_navigating();
    }

    /// One frame while navigating: no one looks at the preview, so its camera stays off.
    fn update_navigating(&mut self) {
        self.app.world_mut().resource_mut::<SkipScene>().0 = true;
        self.app.update();
        self.app.world_mut().resource_mut::<SkipScene>().0 = false;
    }

    /// Goes down to a part from where the focus is, and on to the next page at the end of one. The second time it begins with the
    /// first page.
    pub fn go_to(&mut self, part: &str) {
        let since = parts::begin();
        self.leads_to(part);
        parts::end(parts::NAVIGATE, since);
    }

    fn leads_to(&mut self, part: &str) {
        for round in 0..2 {
            if round > 0 {
                for _ in 0..12 {
                    self.menus().0.turn(false);
                    self.update_navigating();
                }
            }
            for _ in 0..600 {
                let focus = self.focus();
                if focus.as_deref() == Some(part) {
                    return;
                }
                self.step(Direction::Down);
                let is_last = focus
                    .as_ref()
                    .is_some_and(|focus| focus.starts_with("reset "));
                if focus == self.focus() || is_last {
                    self.menus().0.turn(true);
                    self.update_navigating();
                    if focus == self.focus() {
                        break;
                    }
                }
            }
        }
        panic!("nothing leads to {part}");
    }

    pub fn uses(&mut self, part: &str) {
        let since = parts::begin();
        self.leads_to(part);
        self.menus().0.activate();
        self.app.update();
        parts::end(parts::NAVIGATE, since);
    }

    /// Presses the key of a button, wherever the focus is.
    pub fn presses(&mut self, button: &str) {
        let since = parts::begin();
        let mut menus = self.app.world_mut().resource_mut::<Menus>();
        menus.0.use_button(&button.into());
        self.app.update();
        parts::end(parts::NAVIGATE, since);
    }

    /// Waits until both pictures are there and measured.
    pub fn settle(&mut self) {
        // The page tells the preview its option, and the preview begins in the frame after that.
        let mut since = parts::begin();
        for _ in 0..4 {
            self.app.update();
            parts::end(parts::FIXED, since);
            since = parts::begin();
        }
        for _ in 0..4000 {
            let frame = parts::begin();
            self.app.update();
            parts::end(parts::FRAMES, frame);
            let preview = self.app.world().resource::<OptionPreview>();
            if preview.is_shown {
                return;
            }
            let sleep = parts::begin();
            std::thread::sleep(Duration::from_millis(1));
            parts::end(parts::WAIT, sleep);
        }
        panic!("the preview never came");
    }

    /// Waits for the pictures of the page itself. Nobody says when those are there.
    #[allow(dead_code, reason = "the tests wait for a preview")]
    pub fn rests(&mut self) {
        for _ in 0..200 {
            self.frame();
            std::thread::sleep(Duration::from_millis(2));
        }
    }

    /// One frame of the screen. The picture is not taken: no one looks at it, and taking it
    /// would wait for the graphics card and copy every pixel for nothing.
    pub fn frame(&mut self) {
        let since = parts::begin();
        self.app.update();
        parts::end(parts::FRAMES, since);
    }

    /// The whole screen as a player sees it, with the page.
    pub fn picture(&mut self) -> Picture {
        let since = parts::begin();
        self.app.world_mut().resource_mut::<ShowsPage>().0 = true;
        let picture = Picture::of(&mut self.app);
        self.app.world_mut().resource_mut::<ShowsPage>().0 = false;
        parts::end(parts::READBACK, since);
        picture
    }

    /// The game as it was when the settings were opened, which stays behind the page.
    #[allow(dead_code, reason = "only a test asks for it")]
    pub fn behind(&mut self) -> Option<Picture> {
        let since = parts::begin();
        let world = self.app.world_mut();
        let mut nodes = world.query::<(&ImageNode, &GlobalZIndex)>();
        let mut nodes = nodes.iter(world);
        let image = nodes.find_map(|(node, z)| (z.0 == i32::MIN).then(|| node.image.clone()))?;
        let picture = Picture::copy_of(&self.app, &image);
        parts::end(parts::READBACK, since);
        Some(picture)
    }

    /// The two pictures of the preview.
    pub fn both(&self) -> [Picture; 2] {
        let since = parts::begin();
        let images: &[Handle<Image>; 2] = &self.app.world().resource::<OptionPreview>().images;
        let both = images
            .each_ref()
            .map(|image| Picture::copy_of(&self.app, image));
        parts::end(parts::READBACK, since);
        both
    }
}

/// Whether the camera of the scene may be kept off: while navigating no one looks at the preview.
#[derive(Resource, Default)]
pub struct SkipScene(pub bool);

/// Whether the page itself is drawn, which only [`OnThePage::picture`] asks for.
#[derive(Resource, Default)]
struct ShowsPage(bool);

/// The camera of the scene, and not that of the menus.
type OfScene = (With<SceneCamera>, Without<Camera2d>);

/// While something waits, nobody looks at the page itself, only at the preview that the camera of the scene draws.
/// Keeping the camera of the menus off spares drawing the whole page in every such frame.
/// While navigating, the camera of the scene is kept off too: no one looks at the preview then.
#[allow(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]
fn stop_the_page(
    mut menus: Query<'_, '_, &mut Camera, (With<IsDefaultUiCamera>, With<Camera2d>)>,
    mut scene: Query<'_, '_, (&mut Camera, &RenderTarget), OfScene>,
    preview: Res<'_, OptionPreview>,
    page: Res<'_, ShowsPage>,
    skip: Res<'_, SkipScene>,
) {
    for mut camera in &mut menus {
        camera.is_active = page.0;
    }
    for (mut camera, target) in &mut scene {
        // Not while it draws the game that stays behind the page.
        let of_preview = target
            .as_image()
            .is_some_and(|image| preview.images.contains(image));
        camera.is_active &= !(skip.0 && of_preview);
    }
}

/// Ends the program when a fault of the renderer happens in a thread of one of the pools, which is set once.
static END_AT_A_FAULT: Once = Once::new();

/// Says that the renderer has told its fault, which only the program itself does before it ends at the panic of the fault.
static THE_RENDERER_HAS_A_FAULT: AtomicBool = AtomicBool::new(false);

/// A thread of one of the pools cannot reach the thread that waits for it, so without this a fault of the renderer in it
/// would only stop the pictures and the program would wait for its answer forever. Only the renderer ends the program: the
/// engine catches the panics of other parts on purpose (of a converter of assets, for example) and makes an error of them,
/// so a panic ends nothing until the renderer has said its fault. The hook that was there before writes it, and then the
/// program ends at once instead of hanging.
fn end_at_a_fault() {
    END_AT_A_FAULT.call_once(|| {
        let hook = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |fault| {
            hook(fault);
            let is_main = std::thread::current()
                .name()
                .is_some_and(|name| name == "main");
            if !is_main && THE_RENDERER_HAS_A_FAULT.load(Ordering::Relaxed) {
                std::process::abort();
            }
        }));
    });
}

/// Everything of the engine that is in a picture of a menu.
fn engine([width, height]: [u32; 2], more: impl FnOnce(&mut App)) -> App {
    end_at_a_fault();
    let mut app = App::new();
    // A fault of the renderer ends it here, and says what it is. Without this the pictures would only stop.
    app.insert_resource(RenderErrorHandler(|error, _, _| {
        // The fault is said first, so that the program ends at its panic and at no other.
        THE_RENDERER_HAS_A_FAULT.store(true, Ordering::Relaxed);
        panic!("the renderer has a fault: {}", error.description)
    }));
    app.add_plugins((EnginePlugins, AssetPlugins))
        .add_plugins(WgpuPlugins(Target::Memory { width, height }))
        .add_plugins((FarPlugins, ParticlesPlugins, PlantsPlugins))
        .add_plugins(UiPlugins {
            player: PlayerId(0),
        });
    more(&mut app);
    app.add_plugins((LooksPlugins, ScreenPlugins, WaterPlugins, PreviewPlugins));
    app.init_resource::<SkipScene>();
    app.init_resource::<ShowsPage>();
    app.add_systems(Last, stop_the_page);
    // What `App::run` does before the first frame.
    app.finish();
    app.cleanup();
    app.update();
    // It draws into memory and to no window, so Bevy has to be told which camera shows the menus.
    let mut cameras = app
        .world_mut()
        .query_filtered::<Entity, With<SceneCamera>>();
    let camera = cameras
        .single(app.world())
        .expect("the engine has one camera");
    app.world_mut().entity_mut(camera).insert(IsDefaultUiCamera);
    app
}

/// How wide a picture is and how high.
pub fn size(picture: &Picture) -> [u32; 2] {
    let last = picture.pixels().last();
    last.map_or([0; 2], |([x, y], _)| [x + 1, y + 1])
}
