// SPDX-License-Identifier: GPL-3.0-only

//! Turns the camera of the scene to the page of the settings and back.

#![allow(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]

use std::collections::BTreeMap;
use std::f32::consts::PI;
use std::sync::Arc;
use std::time::{Duration, Instant};

use bevy::app::{App, Update};
use bevy::asset::{Assets, Handle};
use bevy::camera::{Camera, Camera2d, ClearColorConfig, RenderTarget};
use bevy::color::Color;
use bevy::diagnostic::DiagnosticsStore;
use bevy::ecs::bundle::Bundle;
use bevy::ecs::entity::Entity;
use bevy::ecs::query::{Has, With, Without};
use bevy::ecs::resource::Resource;
use bevy::ecs::schedule::{IntoScheduleConfigs, SystemSet};
use bevy::ecs::system::{Commands, Local, Query, Res, ResMut, Single, SystemParam};
use bevy::image::{Image, ImageSampler};
use bevy::math::{Quat, UVec2, Vec2, Vec3};
use bevy::mesh::Mesh;
use bevy::render::render_resource::{TextureFormat, TextureUsages};
use bevy::render::renderer::RenderDevice;
use bevy::ui::widget::ImageNode;
use bevy::ui::{GlobalZIndex, IsDefaultUiCamera, Node, PositionType, UiScale, UiTargetCamera, Val};
use nvdata_resolve::FormId;
use nvengine_assets::{AssetLoader, Model};
use nvengine_loop::{RunningGame, Stage};
use nvengine_places::far::FarSystems;
use nvengine_places::light::settings::{DISTANCE, share};
use nvengine_places::light::walls::are_wanted;
use nvengine_render::place::{FallsState, GrassId, GrassState};
use nvengine_render::{AirState, CameraState, LightState, Place, SceneStage, Sky, SkyState};
use nvengine_settings::{SettingValue, Settings};
use nvengine_sky::{Civil, REAL, SkyTime};
use nvengine_ui::screens::settings::{AFTER, BEFORE};
use nvengine_ui_bevy::{OptionPreview, Pictures};
use nvengine_wgpu_particles::Effects;
use nvengine_wgpu_plants::GRASS_DENSITY;
use nvengine_wgpu_screen::air::FogBox;
use nvengine_wgpu_screen::eye::AdaptsAtOnce;
use nvengine_wgpu_seam::SceneCamera;
use nvengine_world::axes::to_plugin;
use nvengine_world::{CELLS_AROUND, CameraSystems, Spot};
use nvsim_world::Space;

use crate::cost::{Shaders, memory, of_the_world};
use crate::landing::{self, Landing, fire};
use crate::views::{Air, At, LESS_MOTION, Tint, View, Weather, view};

/// For so many frames in a row every shader has to be there before a picture counts as whole.
const CALM: usize = 4;
/// The year of the made-up place.
const YEAR: i32 = 2031;

/// For so long the picture from before is measured, and so long the new one until its time is shown. A quarter of a second, unless
/// somebody needs the pictures and not their times.
#[derive(Resource, Debug, Clone, Copy)]
// state: presentation
pub struct MeasuredFor(pub Duration);

impl Default for MeasuredFor {
    fn default() -> Self {
        Self(Duration::from_millis(250))
    }
}

/// The swing of the camera while a view that turns is shown. On its own the camera turns slowly to and fro; a test holds it
/// at a moment with [`Swing::held`].
#[derive(Resource, Debug, Clone, Copy, Default)]
// state: presentation
pub struct Swing {
    /// The moment of the swing that the camera stands at, in frames from the middle of it. Nothing: it turns on from frame
    /// to frame.
    pub held: Option<u32>,
}

/// How far the camera swings to each side, in radians, while a view that turns is shown.
const SWING_ASIDE: f32 = 0.10;
/// How many frames a whole swing to and fro takes. A test steps the camera through them one by one.
pub const SWING_FRAMES: u32 = 24;

/// The angle of the swing at a moment, in radians: slowly to and fro, a whole swing over [`SWING_FRAMES`] frames. In the
/// middle of the swing the camera moves fastest.
#[allow(
    clippy::cast_precision_loss,
    reason = "a moment of the swing is some tens of frames"
)]
fn swung(at: u32) -> f32 {
    let step = 2.0 * PI / SWING_FRAMES as f32;
    SWING_ASIDE * (at as f32 * step).sin()
}

/// The system that turns the camera. It comes before everything that asks from where the scene is seen.
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PreviewSystems;

pub fn add(app: &mut App) {
    app.init_resource::<OptionPreview>()
        .init_resource::<MeasuredFor>()
        .init_resource::<Swing>()
        .init_resource::<Pictures>()
        .init_resource::<UiScale>()
        .add_systems(
            Update,
            (is_there_room, turn, stage)
                .chain()
                .in_set(PreviewSystems)
                .after(Stage::Mirror)
                .after(CameraSystems)
                .after(FarSystems)
                .before(Stage::Present),
        );
}

/// Whether the page has a place for the preview. Without one every option counts at once, because nothing would be there to
/// apply it with.
fn is_there_room(mut preview: ResMut<'_, OptionPreview>) {
    let is_drawn = preview.place.is_some();
    if preview.is_drawn != is_drawn {
        preview.is_drawn = is_drawn;
    }
}

/// What a picture shows. With another one everything begins anew.
#[derive(Debug, Clone, PartialEq)]
struct Shown {
    option: String,
    /// The value from before. When the player applies another one, that is the one from before.
    before: Option<SettingValue>,
    size: UVec2,
    /// How much of the height of the screen of the game that is. Less than all of it is a part of the picture, pixel by pixel.
    part: f32,
}

/// The preview while the settings are open.
#[derive(Debug, Resource)]
// state: presentation
struct Open {
    /// The camera of the menus.
    menus: Entity,
    /// Where the camera of the scene drew before, and from where it saw.
    target: RenderTarget,
    /// The camera of the scene was marked as that of the menus.
    had_menus: bool,
    /// The last picture of a game, which stands still behind the page.
    still: Option<Entity>,
    seen_from: CameraState,
    time: SkyTime,
    /// The sky that was there, and the same one in the light of a weather, while that is shown.
    weather: Option<(Weather, [Arc<SkyState>; 2])>,
    shown: Option<Shown>,
    images: [Handle<Image>; 2],
    /// Which of the two is drawn.
    draws: Draws,
    since: Instant,
    /// The moment of the swing, counted in frames from the beginning of the picture, while the view turns.
    turned: u32,
    /// [`Settings::revision`] of what the new picture was measured with.
    revision: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Draws {
    Nothing,
    /// The world around the player as large as the screen, once.
    Still,
    /// The one from before, until it is whole and measured.
    Before,
    /// The new one. The flag says that it was whole once, so it can be shown.
    After(bool),
}

type SceneCameras = (With<SceneCamera>, Without<Camera2d>);
/// The camera of the scene, what it draws on, and whether the menus are on it too.
type Eye<'a> = (
    Entity,
    &'a mut Camera,
    &'a RenderTarget,
    Has<IsDefaultUiCamera>,
);

/// Turns the camera of the scene to the picture that is wanted, and back when the settings are closed.
fn turn(
    mut set: Turning<'_, '_>,
    mut open: Option<ResMut<'_, Open>>,
    eye: Single<'_, '_, Eye<'_>, SceneCameras>,
    cameras: Query<'_, '_, &Camera, Without<SceneCamera>>,
) {
    let (entity, mut eye, target, had_menus) = eye.into_inner();
    let Some(open) = &mut open else {
        if set.option().is_some() {
            set.open(entity, &eye, target, had_menus);
        }
        // From the next frame on, when the menus have their camera.
        return;
    };
    if !set.preview.is_open {
        eye.is_active = true;
        set.close(open, entity);
        return;
    }
    if open.draws == Draws::Still {
        // Whoever draws into memory has the camera off in most frames, and the game behind the menus would stay black.
        eye.is_active = true;
        if set.shaders.calm_for() < CALM {
            return;
        }
        open.draws = Draws::Nothing;
    }
    let of_menus = cameras.get(open.menus).ok();
    let screen = of_menus.and_then(|camera| {
        let physical = camera.physical_target_size()?;
        Some((physical, camera.logical_target_size()?))
    });
    let wanted = screen.and_then(|(physical, logical)| set.wanted(physical, logical));
    eye.is_active = wanted.is_some();
    let Some(wanted) = wanted else {
        // Nothing is asked for, so nothing is drawn.
        set.settings.hold_before(None);
        set.preview.needs = None;
        (open.shown, open.draws) = (None, Draws::Nothing);
        return;
    };
    if open.shown.as_ref() != Some(&wanted) {
        set.begin(open, entity, wanted);
    }
    set.go_on(open, entity);
}

/// What turning the camera needs of the menus and of the scene.
#[derive(SystemParam)]
struct Turning<'w, 's> {
    commands: Commands<'w, 's>,
    preview: ResMut<'w, OptionPreview>,
    settings: ResMut<'w, Settings>,
    pictures: ResMut<'w, Pictures>,
    images: ResMut<'w, Assets<Image>>,
    game: Option<Res<'w, RunningGame>>,
    camera: ResMut<'w, CameraState>,
    time: ResMut<'w, SkyTime>,
    sky: ResMut<'w, Sky>,
    scale: Res<'w, UiScale>,
    shaders: Res<'w, Shaders>,
    measured_for: Res<'w, MeasuredFor>,
    store: Option<Res<'w, DiagnosticsStore>>,
    device: Option<Res<'w, RenderDevice>>,
}

impl Turning<'_, '_> {
    /// The option that is looked at, when it has a view.
    fn option(&self) -> Option<String> {
        let option = self.preview.option.clone();
        option.filter(|option| view(option).is_some())
    }

    /// The settings are open: the menus get a camera of their own, and in a game its last picture stays behind them.
    fn open(&mut self, entity: Entity, eye: &Camera, target: &RenderTarget, had_menus: bool) {
        let menus = Camera {
            // The world is drawn first, and the menus take the place of what the window had.
            order: eye.order + 1,
            clear_color: ClearColorConfig::Custom(Color::BLACK),
            ..Camera::default()
        };
        let menus = (Camera2d, menus, target.clone(), IsDefaultUiCamera);
        let menus = self.commands.spawn(menus).id();
        self.commands
            .entity(entity)
            .remove::<IsDefaultUiCamera>()
            .insert(AdaptsAtOnce);
        let screen = eye.physical_target_size().filter(|_| self.game.is_some());
        let still = screen.map(|size| {
            let image = self.images.add(picture(size, 1));
            self.draw_on(entity, &image);
            self.commands.spawn(behind(image, menus)).id()
        });
        self.commands.insert_resource(Open {
            menus,
            target: target.clone(),
            had_menus,
            still,
            seen_from: *self.camera,
            time: *self.time,
            weather: None,
            shown: None,
            images: [Handle::default(), Handle::default()],
            draws: if still.is_some() {
                Draws::Still
            } else {
                Draws::Nothing
            },
            since: Instant::now(),
            turned: 0,
            revision: 0,
        });
        self.shaders.begin();
    }

    /// The settings are closed: everything gets back what it had.
    fn close(&mut self, open: &mut Open, entity: Entity) {
        self.settings.hold_before(None);
        self.commands.entity(open.menus).despawn();
        self.commands
            .entity(entity)
            .remove::<AdaptsAtOnce>()
            .insert(open.target.clone());
        if open.had_menus {
            self.commands.entity(entity).insert(IsDefaultUiCamera);
        }
        if let Some(still) = open.still {
            self.commands.entity(still).despawn();
        }
        *self.camera = open.seen_from;
        *self.time = open.time;
        let is_real = self.settings.get(REAL);
        shine(&mut self.sky, &mut open.weather, is_real, None);
        for role in [BEFORE, AFTER] {
            self.pictures.take_away(role);
        }
        self.preview.costs = [None; 2];
        self.preview.memory = [None; 2];
        self.preview.needs = None;
        self.commands.remove_resource::<Open>();
    }

    fn draw_on(&mut self, entity: Entity, image: &Handle<Image>) {
        let target = RenderTarget::Image(image.clone().into());
        self.commands.entity(entity).insert(target);
    }

    /// What is to be drawn for a screen of this size, in pixels and in the unit of the menus.
    #[allow(
        clippy::cast_precision_loss,
        reason = "a screen has some thousand pixels"
    )]
    fn wanted(&self, physical: UVec2, logical: Vec2) -> Option<Shown> {
        let option = self.option()?;
        let enlarged = view(&option).map_or(1, |view| view.enlarged.max(1));
        let (size, part) = if self.preview.is_whole {
            (physical, 1.0)
        } else {
            let unit = self.scale.0 * physical.y as f32 / logical.y;
            let size = self
                .preview
                .place?
                .map(|side| whole(side * unit).div_ceil(enlarged));
            let part = size[1] as f32 / physical.y as f32;
            (UVec2::from(size), if enlarged > 1 { part } else { 1.0 })
        };
        let before = self.settings.chosen(&option).cloned();
        Some(Shown {
            option,
            before,
            size,
            part,
        })
    }

    /// Draws the picture from before, for an option, a value from before or a size that was not there.
    fn begin(&mut self, open: &mut Open, entity: Entity, wanted: Shown) {
        let old = open.shown.as_ref().map(|shown| shown.size);
        let is_part = wanted.part < 1.0;
        if old != Some(wanted.size) {
            // Whole pixels, so that one sees them as they are.
            let enlarged = if is_part { 2 } else { 1 };
            open.images = [0, 1].map(|_| self.images.add(picture(wanted.size, enlarged)));
        }
        self.settings.hold_before(Some(&wanted.option));
        let first = open.images[0].clone();
        self.draw_on(entity, &first);
        // Until the new one is there, both sides show the one that is.
        for role in [BEFORE, AFTER] {
            self.pictures.put(role, first.clone(), [0.5, 0.5]);
        }
        let view = view(&wanted.option);
        let enlarged = view.filter(|_| is_part).map_or(1, |view| view.enlarged);
        let preview = &mut self.preview;
        preview.enlarged = enlarged;
        preview.needs = view.and_then(|view| view.lacks(&self.settings));
        preview.costs = [None; 2];
        preview.memory = [None; 2];
        preview.images.clone_from(&open.images);
        preview.is_shown = false;
        open.shown = Some(wanted);
        open.draws = Draws::Before;
        open.since = Instant::now();
        open.turned = 0;
        self.shaders.begin();
    }

    /// Goes from the picture from before to the new one once everything of it is there, and measures both.
    fn go_on(&mut self, open: &mut Open, entity: Entity) {
        let revision = self.settings.revision();
        // The player moved on to another value, so the time of the last one says nothing any more. The picture goes on.
        if matches!(open.draws, Draws::After(_)) && open.revision != revision {
            open.revision = revision;
            open.since = Instant::now();
            self.preview.costs[1] = None;
            self.preview.memory[1] = None;
            self.preview.is_shown = false;
            self.shaders.begin();
        }
        let is_whole = self.shaders.calm_for() >= CALM;
        if !is_whole {
            open.since = Instant::now();
        }
        let is_measured = is_whole && open.since.elapsed() >= self.measured_for.0;
        match open.draws {
            Draws::Before if is_measured => {
                self.measure(0, open.since);
                self.settings.hold_before(None);
                let second = open.images[1].clone();
                self.draw_on(entity, &second);
                open.draws = Draws::After(false);
                open.since = Instant::now();
                open.turned = 0;
                self.shaders.begin();
            }
            Draws::After(false) if is_whole => {
                self.pictures.put(AFTER, open.images[1].clone(), [0.5, 0.5]);
                open.draws = Draws::After(true);
            }
            Draws::After(true) if is_measured && !self.preview.is_shown => {
                self.measure(1, open.since);
                self.preview.is_shown = true;
            }
            _ => {}
        }
    }

    /// Notes what the picture from before or the new one takes of the graphics card.
    fn measure(&mut self, which: usize, since: Instant) {
        let store = self.store.as_deref();
        self.preview.costs[which] = store.and_then(|store| of_the_world(store, since));
        self.preview.memory[which] = self.device.as_deref().and_then(memory);
    }
}

#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a screen has some thousand pixels"
)]
fn whole(length: f32) -> u32 {
    length.round().max(1.0) as u32
}

/// The angle of a part of a picture, of which it has this share of the height.
fn angle_of_a_part(angle: f32, part: f32) -> f32 {
    2.0 * ((angle / 2.0).tan() * part).atan()
}

/// A picture behind everything on the page, all over it.
fn behind(image: Handle<Image>, menus: Entity) -> impl Bundle {
    let all = Node {
        position_type: PositionType::Absolute,
        width: Val::Percent(100.0),
        height: Val::Percent(100.0),
        ..Node::default()
    };
    (
        all,
        ImageNode::new(image),
        GlobalZIndex(i32::MIN),
        UiTargetCamera(menus),
    )
}

/// A picture that the camera draws on and a menu shows. One that is shown larger keeps its pixels.
fn picture(size: UVec2, enlarged: u32) -> Image {
    let mut image = Image::new_target_texture(size.x, size.y, TextureFormat::Rgba8UnormSrgb, None);
    image.texture_descriptor.usage |= TextureUsages::COPY_SRC;
    if enlarged > 1 {
        image.sampler = ImageSampler::nearest();
    }
    image
}

/// What the made-up place needs of the rest of the engine.
#[derive(SystemParam)]
struct Set<'w, 's> {
    commands: Commands<'w, 's>,
    game: Option<Res<'w, RunningGame>>,
    settings: Res<'w, Settings>,
    sky: ResMut<'w, Sky>,
    camera: ResMut<'w, CameraState>,
    time: ResMut<'w, SkyTime>,
    place: ResMut<'w, Place>,
    meshes: ResMut<'w, Assets<Mesh>>,
    images: AssetLoader<'w, Image>,
    models: AssetLoader<'w, Model>,
    effects: AssetLoader<'w, Effects>,
}

/// What of the made-up place is there.
#[derive(Default)]
struct Built {
    landing: Option<Landing>,
    /// From which cell it is seen, and how many are shown around that.
    seen: Option<(Spot, u32)>,
    dust: Option<(Entity, Air)>,
    /// The grass, with the density that it was made for.
    grass: Option<(i64, BTreeMap<GrassId, GrassState>)>,
    /// How long the place had been there before.
    time: Option<Duration>,
    /// The angle that a part of the picture of a game got, and the one that it had before.
    part: Option<[f32; 2]>,
}

/// Puts up the made-up place while the settings are open and no game runs, and takes it away again.
fn stage(
    mut set: Set<'_, '_>,
    mut open: Option<ResMut<'_, Open>>,
    mut built: Local<'_, Built>,
    swing: Res<'_, Swing>,
) {
    if let Some(open) = &mut open {
        let view = open.shown.as_ref().and_then(|shown| view(&shown.option));
        let wanted = view
            .filter(|_| set.game.is_none())
            .and_then(|view| view.weather);
        let is_real = set.settings.get(REAL);
        shine(&mut set.sky, &mut open.weather, is_real, wanted);
    }
    let shown = open.as_ref().and_then(|open| open.shown.as_ref());
    if set.game.is_some() {
        set.enlarge(&mut built, shown);
    }
    let shown = shown.filter(|_| set.game.is_none());
    let Some((view, part)) = shown.and_then(|shown| Some((view(&shown.option)?, shown.part)))
    else {
        // A game has a place of its own, also when it begins while the settings are open.
        if open.is_none() || set.game.is_some() {
            set.take_away(&mut built);
        }
        return;
    };
    let mut eye = set.look(view, part);
    // While a view that turns is shown, the camera turns slowly to and fro, so that the blur of motion has movement to
    // smear. Each picture begins its own swing at the same moment, so both are seen from the same direction at the same
    // moment. A test holds the swing at a moment; while the page asks for less motion, the camera stands still.
    if view.turns
        && set.settings.value(LESS_MOTION) != Some(&SettingValue::Bool(true))
        && let Some(open) = &mut open
    {
        let at = swing.held.unwrap_or(open.turned);
        if swing.held.is_none() {
            open.turned = open.turned.wrapping_add(1);
        }
        eye.rotation = Quat::from_rotation_y(swung(at)) * eye.rotation;
        if *set.camera != eye {
            *set.camera = eye;
        }
    }
    let Built {
        landing,
        seen,
        dust,
        grass,
        time,
        ..
    } = &mut *built;
    let landing = landing.get_or_insert_with(|| {
        Landing::make(
            &mut set.meshes,
            &mut set.images,
            &mut set.models,
            &mut set.effects,
        )
    });
    set.put_up(landing, seen, view, eye.place);
    set.plant_and_burn(landing, view.air, grass, time);
    set.fill_air(dust, view.air);
    set.rain(view.weather);
    let tint = view.tint.map(landing::tint);
    if set.place.screen != tint {
        set.place.screen = tint;
    }
}

/// How much of the light from all sides is left in the light of a weather. Under the real sky it is a third of all light. In a
/// weather of a game shade is much darker. This is a choice for a clear day, and no weather has just these numbers.
const SHADE_OF_A_WEATHER: f32 = 0.3;

/// A heavy shower.
const SHOWER: FallsState = FallsState {
    rain: 1.0,
    snow: 0.0,
    wet: 1.0,
    roofs: None,
};

/// The air under thick clouds, as light. It is as bright as the lower part of the sky of a clear day.
const GREY: Vec3 = Vec3::new(0.36, 0.4, 0.42);

/// Makes the light of the sky like that of a weather, or puts back what was there. What faces the sun is as bright in both, and in
/// the shade it is darker.
///
/// The sky is worked out only when something of it changed, so what was there has to come back as it was. Without the real sky none
/// comes back, because who made it has forgotten it already.
fn shine(
    sky: &mut ResMut<'_, Sky>,
    weather: &mut Option<(Weather, [Arc<SkyState>; 2])>,
    is_real: bool,
    wanted: Option<Weather>,
) {
    let wanted = wanted.filter(|_| is_real);
    let is_ours = weather.as_ref().zip(sky.0.as_ref());
    let is_ours = is_ours.is_some_and(|((_, [_, ours]), sky)| Arc::ptr_eq(ours, sky));
    if is_ours && wanted.is_some() && wanted == weather.as_ref().map(|(is, _)| *is) {
        return;
    }
    let before = weather.take().filter(|_| is_ours);
    if let Some((_, [own, _])) = before {
        sky.0 = is_real.then_some(own);
    }
    let own = sky.0.as_ref().filter(|sky| !sky.is_of_weather);
    let Some((wanted, own)) = wanted.zip(own.map(Arc::clone)) else {
        return;
    };
    let LightState {
        from,
        direct,
        around,
    } = own.light;
    let left_out = around * (1.0 - SHADE_OF_A_WEATHER);
    let mut ours = SkyState {
        is_of_weather: true,
        light: LightState {
            from,
            // A white surface gives back one part of PI of it.
            direct: direct + left_out * PI,
            around: around - left_out,
        },
        ..SkyState::clone(&own)
    };
    if wanted != Weather::Clear {
        ours.clear = 0.0;
        ours.spread = 1.0;
        ours.air = AirState {
            overhead: GREY,
            horizon: GREY,
            glow_strength: 0.0,
            halo: Vec3::ZERO,
            ..ours.air
        };
    }
    let ours = Arc::new(ours);
    sky.0 = Some(Arc::clone(&ours));
    *weather = Some((wanted, [own, ours]));
}

impl Set<'_, '_> {
    /// In a game the place is the player's own, and only a part of what he sees is shown larger.
    fn enlarge(&mut self, built: &mut Built, shown: Option<&Shown>) {
        let now = self.camera.field_of_view;
        let whole = built
            .part
            .filter(|[part, _]| part.to_bits() == now.to_bits())
            .map_or(now, |[_, whole]| whole);
        let part = shown
            .filter(|shown| shown.part < 1.0)
            .map_or(whole, |shown| angle_of_a_part(whole, shown.part));
        if part.to_bits() != now.to_bits() {
            self.camera.field_of_view = part;
        }
        built.part = shown.map(|_| [part, whole]);
    }

    /// Makes it the hour of the view, and looks from there.
    fn look(&mut self, view: &View, part: f32) -> CameraState {
        let [month, day, hour, minute] = view.when;
        let seconds = f64::from(hour) * 3600.0 + f64::from(minute) * 60.0;
        let when = Civil::new(YEAR, month, day, seconds).ok();
        if self.time.0 != when {
            self.time.0 = when;
        }
        let mut eye = seen_from(view, &self.settings, &self.sky);
        if part < 1.0 {
            eye.field_of_view = angle_of_a_part(eye.field_of_view, part);
        }
        if *self.camera != eye {
            *self.camera = eye;
        }
        eye
    }

    /// Shows the things and the ground of the cells around the eye, as many as the player chose, and the lamps that still give light
    /// there at night.
    fn put_up(
        &mut self,
        landing: &mut Landing,
        seen: &mut Option<(Spot, u32)>,
        view: &View,
        eye: Vec3,
    ) {
        let world = Space::World(FormId::MAX);
        let around = u32::try_from(self.settings.get(CELLS_AROUND)).unwrap_or(0);
        let spot = Spot::of(world, to_plugin(eye));
        let now = spot.map(|spot| (spot, around));
        if *seen != now {
            *seen = now;
            let near = |place: Vec3| {
                let there = Spot::of(world, to_plugin(place));
                there.zip(spot).is_some_and(|(there, here)| {
                    (0..2).all(|axis| there.grid[axis].abs_diff(here.grid[axis]) <= around)
                })
            };
            let things = landing.things.iter().filter(|(_, thing)| near(thing.place));
            let ground = landing.ground.iter().filter(|(_, cell)| {
                let ends = cell.points.first().zip(cell.points.last());
                ends.is_some_and(|(first, last)| near((first.place + last.place) / 2.0))
            });
            self.commands.insert_resource(SceneStage {
                things: things.map(|(id, thing)| (*id, thing.clone())).collect(),
                ground: ground.map(|(id, cell)| (*id, cell.clone())).collect(),
            });
        }
        if let Some(spot) = spot {
            let place = &mut self.place;
            landing.far.show(&self.settings, spot.grid, around, place);
        }
        if *self.place.waters != landing.waters {
            self.place.waters = landing.waters.clone().into();
        }
        #[allow(clippy::cast_precision_loss, reason = "it is at most 500")]
        let limit = self.settings.get(DISTANCE) as f32;
        let [_, _, hour, _] = view.when;
        let is_dark = !(6..18).contains(&hour);
        let inside = landing
            .lamps_inside
            .iter()
            .filter(|_| view.weather.is_some());
        let lamps = landing.lamps.iter().filter(|_| is_dark).chain(inside);
        let has_shadows = are_wanted(&self.settings);
        let lamps = lamps.filter_map(|(id, lamp)| {
            let share = share(limit, lamp.place.distance(eye) - lamp.radius);
            let mut lamp = lamp.clone();
            lamp.colour *= share;
            lamp.walls = has_shadows.then(|| landing.walls(*id)).flatten();
            (share > 0.0).then_some((*id, lamp))
        });
        self.place.lamps = lamps.collect();
    }

    /// Lets the grass, the bushes, the fire and the mist be there. The time stands still at a moment when the fire has its smoke.
    fn plant_and_burn(
        &mut self,
        landing: &Landing,
        air: Air,
        grass: &mut Option<(i64, BTreeMap<GrassId, GrassState>)>,
        time: &mut Option<Duration>,
    ) {
        let density = self.settings.get(GRASS_DENSITY);
        let (_, grass) = match grass.take() {
            Some(known) if known.0 == density => grass.insert(known),
            _ => grass.insert((density, landing.meadow.grass(density))),
        };
        let place = &mut self.place;
        if *place.grasses != *grass {
            place.grasses = grass.clone().into();
        }
        if *place.trees != landing.meadow.bushes {
            place.trees = landing.meadow.bushes.clone().into();
        }
        let mist = landing.mist.iter().filter(|_| air == Air::Mist);
        let emitters = landing.emitters.iter().chain(mist);
        if !place.emitters.iter().eq(emitters.clone()) {
            place.emitters = emitters.map(|(id, one)| (*id, one.clone())).collect();
        }
        time.get_or_insert(place.time);
        place.time = fire::AGE;
    }

    /// Takes away what was put up, and nothing else. In a game that just began there are lamps already, and it writes each of them
    /// only when that changes.
    fn take_away(&mut self, built: &mut Built) {
        let Some(mut landing) = built.landing.take() else {
            return;
        };
        let place = &mut self.place;
        landing.far.hide(place);
        place
            .waters
            .retain(|id, _| !landing.waters.contains_key(id));
        let lamps = [&landing.lamps, &landing.lamps_inside];
        place
            .lamps
            .retain(|id, _| lamps.iter().all(|lamps| !lamps.contains_key(id)));
        let bushes = &landing.meadow.bushes;
        place.trees.retain(|id, _| !bushes.contains_key(id));
        let emitters = [&landing.emitters, &landing.mist];
        place
            .emitters
            .retain(|id, _| emitters.iter().all(|emitters| !emitters.contains_key(id)));
        if let Some((_, grass)) = built.grass.take() {
            place.grasses.retain(|id, _| !grass.contains_key(id));
        }
        // The place of a game writes its own look in this frame, before this or after it.
        let ours = [Tint::HotLand, Tint::ColdNight].map(landing::tint);
        if place
            .screen
            .as_ref()
            .is_some_and(|screen| ours.contains(screen))
        {
            place.screen = None;
        }
        if place.falls == Some(SHOWER) {
            place.falls = None;
        }
        // A game that began has a time of its own.
        if let Some(time) = built.time.take().filter(|_| place.time == fire::AGE) {
            place.time = time;
        }
        self.commands.remove_resource::<SceneStage>();
        if let Some((dust, _)) = built.dust.take() {
            self.commands.entity(dust).despawn();
        }
        built.seen = None;
    }

    /// Lets it rain, or stops that.
    fn rain(&mut self, weather: Option<Weather>) {
        let falls = (weather == Some(Weather::Rain)).then_some(SHOWER);
        if self.place.falls != falls {
            self.place.falls = falls;
        }
    }

    /// Fills the air with the dust of the view, or takes that of the last one away.
    fn fill_air(&mut self, dust: &mut Option<(Entity, Air)>, air: Air) {
        if dust.map(|(_, air)| air) == Some(air) {
            return;
        }
        if let Some((there, _)) = dust.take() {
            self.commands.entity(there).despawn();
        }
        let ((place, size), density) = match air {
            Air::Clear | Air::Mist => return,
            Air::Dust => (landing::DUST, 0.09),
            Air::DustOutside => (landing::DUST_ON_THE_ROAD, 0.011),
        };
        let colour = Vec3::new(1.0, 0.93, 0.8);
        let fog = FogBox {
            place,
            size,
            density,
            colour,
        };
        *dust = Some((self.commands.spawn(fog).id(), air));
    }
}

/// From where the made-up place is seen. The eyes are as high and the angle is as wide as the player chose.
fn seen_from(view: &View, settings: &Settings, sky: &Sky) -> CameraState {
    let number = |name: &str| match settings.value(name) {
        #[allow(clippy::cast_precision_loss, reason = "it is some hundred")]
        Some(SettingValue::Integer(number)) => Some(*number as f32),
        _ => None,
    };
    let [x, z] = view.stands;
    let eyes = number("view.height-of-eyes").unwrap_or(165.0) / 100.0;
    let place = Vec3::new(x, landing::height(x, z) + eyes, z);
    // Where the plain sky has nothing, one looks where the sun of an evening would be.
    let west = Vec3::new(-0.94, 0.25, -0.22).normalize();
    let sky = sky.0.as_ref();
    let (way, [beside, above]) = match view.at {
        At::Place(at) => ((at - place).normalize_or(Vec3::NEG_Z), [0.0; 2]),
        At::Sun(off) => (sky.map_or(west, |sky| sky.sun.direction), off),
        At::Moon(off) => (sky.map_or(west, |sky| sky.moon.direction), off),
        At::MilkyWay(off) => (
            sky.map_or(west, |sky| sky.milky_way.from_map * Vec3::X),
            off,
        ),
    };
    let around = (-way.x).atan2(-way.z) - beside.to_radians();
    let up = way.y.clamp(-1.0, 1.0).asin() + above.to_radians();
    let angle = view.angle.or_else(|| number("view.field-of-view"));
    CameraState {
        place,
        rotation: Quat::from_rotation_y(around) * Quat::from_rotation_x(up),
        field_of_view: angle.unwrap_or(60.0).to_radians(),
    }
}
