// SPDX-License-Identifier: GPL-3.0-only

//! What a place consists of beside meshes, people, the ground and the real sky.
//!
//! Each kind of thing is one file in `src/place/`: its state, and what of it counts for a digest. [`Place`] is what
//! whoever knows a kind writes, and [`PlaceFrame`] is the same in the scene of a frame. This file is the only one that names
//! every kind.

mod clouds;
mod dome;
mod effects;
mod emitter;
mod falls;
mod far;
mod fog;
mod glow;
mod grass;
mod lamp;
mod list;
mod mark;
mod screen;
mod shared;
mod trees;
mod walls;
mod water;
mod wind;

use std::time::Duration;

use bevy::ecs::resource::Resource;
use bevy::math::Rect;
use nvdata_resolve::FormId;

pub use clouds::{CloudState, CloudsState};
pub use dome::{DISCS, DiscState, DomeState, MaskState, NightState};
pub use effects::{EdgeState, EffectState, EffectsState, FillState, HolesState};
pub use emitter::EmitterState;
pub use falls::{FallsState, RoofsState};
pub use far::{FarBlockState, FarId, FarPictures};
pub use fog::FogState;
pub use glow::GlowState;
pub use grass::{GrassId, GrassState, TuftState};
pub use lamp::{LampState, SpotState};
pub use list::PlaceList;
pub use mark::{MarkAlpha, MarkId, MarkState};
pub use screen::{BloomState, CoverState, EyeState, FocusState, ScreenState, StreakState};
pub use shared::Shared;
pub use trees::{TreeState, TreesId, TreesState};
pub use walls::WallsState;
pub use water::{WaterFog, WaterId, WaterLook, WaterState, WaterSurface, WaveState};
pub use wind::WindState;

use crate::digest::{Digest, Digester, PLACE, digest};
use crate::frame::{InstanceId, Tracked};
use crate::sky::LightState;

/// What gives light or particles: a placed thing or a weather, and which of its lamps or emitters.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SourceId {
    /// The thing or the weather.
    pub form: FormId,
    /// The number among those that it has.
    pub number: u16,
}

/// What is in the place, for the next frame.
///
/// Whoever knows a kind of thing writes its field before [`Stage::Present`](nvengine_loop::Stage::Present) and leaves the
/// others alone, as with [`Figures`](crate::Figures). What is not in it any more is gone. Everything in it is in the frame,
/// so the writer leaves out what is too far away. All of it is as it is at the moment of the frame and does not lie between
/// two ticks. Places have the axes and the unit of `nvengine_world::axes`.
#[derive(Resource, Debug, Clone, Default)]
// state: presentation
pub struct Place {
    /// How long the place has been there. What moves by itself goes by it: water, grass and particles. It stands still while
    /// the world rests.
    pub time: Duration,
    /// The light of a room or of the sky of the original. It takes the place of the light of
    /// [`SceneFrame::sky`](crate::SceneFrame::sky).
    pub light: Option<LightState>,
    /// The lamps that are on.
    pub lamps: PlaceList<SourceId, LampState>,
    /// The meshes whose glow comes from outside, by their id.
    pub glows: PlaceList<InstanceId, GlowState>,
    /// The fog.
    pub fog: Option<FogState>,
    /// The wind. Nothing is no wind.
    pub wind: Option<WindState>,
    /// The clouds, under the real sky and under that of the original.
    pub clouds: Option<CloudsState>,
    /// The sky of the original, when the real one is switched off.
    pub dome: Option<DomeState>,
    /// Rain and snow.
    pub falls: Option<FallsState>,
    /// What is done to the whole picture.
    pub screen: Option<ScreenState>,
    /// The water, near and far.
    pub waters: PlaceList<WaterId, WaterState>,
    /// Fire, smoke and dust.
    pub emitters: PlaceList<SourceId, EmitterState>,
    /// The marks on surfaces.
    pub marks: PlaceList<MarkId, MarkState>,
    /// What effects do to the figures, by the id of the figure.
    pub effects: PlaceList<InstanceId, EffectsState>,
    /// The grass of the cells.
    pub grasses: PlaceList<GrassId, GrassState>,
    /// The flat trees of the cells.
    pub trees: PlaceList<TreesId, TreesState>,
    /// The blocks of far land.
    pub far_land: PlaceList<FarId, FarBlockState>,
    /// The blocks of far things.
    pub far_things: PlaceList<FarId, FarBlockState>,
    /// The far trees. One that stands inside [`Place::near`] is left out here.
    pub far_trees: PlaceList<FarId, TreesState>,
    /// The square of the cells that are near, from its north-west to its south-east corner: east and south, as x and z of
    /// a place. The far land and the far water are cut along it. Without one nothing is cut.
    pub near: Option<Rect>,
}

/// What is in the place in one frame, with what changed since the last one. The fields are those of [`Place`].
#[derive(Debug, Clone, PartialEq, Default)]
pub struct PlaceFrame {
    /// See [`Place::time`].
    pub time: Duration,
    /// See [`Place::light`].
    pub light: Option<LightState>,
    /// See [`Place::lamps`]. Both states of a lamp are the same, and so are those of every kind below.
    pub lamps: Tracked<SourceId, LampState>,
    /// See [`Place::glows`].
    pub glows: Tracked<InstanceId, GlowState>,
    /// See [`Place::fog`].
    pub fog: Option<FogState>,
    /// See [`Place::wind`].
    pub wind: Option<WindState>,
    /// See [`Place::clouds`].
    pub clouds: Option<CloudsState>,
    /// See [`Place::dome`].
    pub dome: Option<DomeState>,
    /// See [`Place::falls`].
    pub falls: Option<FallsState>,
    /// See [`Place::screen`].
    pub screen: Option<ScreenState>,
    /// See [`Place::waters`].
    pub waters: Tracked<WaterId, WaterState>,
    /// See [`Place::emitters`].
    pub emitters: Tracked<SourceId, EmitterState>,
    /// See [`Place::marks`].
    pub marks: Tracked<MarkId, MarkState>,
    /// See [`Place::effects`].
    pub effects: Tracked<InstanceId, EffectsState>,
    /// See [`Place::grasses`].
    pub grasses: Tracked<GrassId, GrassState>,
    /// See [`Place::trees`].
    pub trees: Tracked<TreesId, TreesState>,
    /// See [`Place::far_land`].
    pub far_land: Tracked<FarId, FarBlockState>,
    /// See [`Place::far_things`].
    pub far_things: Tracked<FarId, FarBlockState>,
    /// See [`Place::far_trees`].
    pub far_trees: Tracked<FarId, TreesState>,
    /// See [`Place::near`].
    pub near: Option<Rect>,
}

impl PlaceFrame {
    /// Begins a frame with what is in the place now.
    pub fn follow(&mut self, now: &Place) {
        let Place {
            time,
            light,
            lamps,
            glows,
            fog,
            wind,
            clouds,
            dome,
            falls,
            screen,
            waters,
            emitters,
            marks,
            effects,
            grasses,
            trees,
            far_land,
            far_things,
            far_trees,
            near,
        } = now;
        self.time = *time;
        self.light = *light;
        self.lamps.follow_list(lamps);
        self.glows.follow_list(glows);
        self.fog = *fog;
        self.wind = *wind;
        self.clouds.clone_from(clouds);
        self.dome.clone_from(dome);
        self.falls.clone_from(falls);
        self.screen.clone_from(screen);
        self.waters.follow_list(waters);
        self.emitters.follow_list(emitters);
        self.marks.follow_list(marks);
        self.effects.follow_list(effects);
        self.grasses.follow_list(grasses);
        self.trees.follow_list(trees);
        self.far_land.follow_list(far_land);
        self.far_things.follow_list(far_things);
        self.far_trees.follow_list(far_trees);
        self.near = *near;
    }

    /// Takes in what `news` lists as changed and nothing else, as a backend does that keeps the scene on a graphics card.
    /// When `news` lists all that changed, the two are the same afterwards.
    pub fn take_in(&mut self, news: &Self) {
        let Self {
            time,
            light,
            lamps,
            glows,
            fog,
            wind,
            clouds,
            dome,
            falls,
            screen,
            waters,
            emitters,
            marks,
            effects,
            grasses,
            trees,
            far_land,
            far_things,
            far_trees,
            near,
        } = news;
        self.time = *time;
        self.light = *light;
        self.lamps.take_in(lamps);
        self.glows.take_in(glows);
        self.fog = *fog;
        self.wind = *wind;
        self.clouds.clone_from(clouds);
        self.dome.clone_from(dome);
        self.falls.clone_from(falls);
        self.screen.clone_from(screen);
        self.waters.take_in(waters);
        self.emitters.take_in(emitters);
        self.marks.take_in(marks);
        self.effects.take_in(effects);
        self.grasses.take_in(grasses);
        self.trees.take_in(trees);
        self.far_land.take_in(far_land);
        self.far_things.take_in(far_things);
        self.far_trees.take_in(far_trees);
        self.near = *near;
    }

    /// The same with everything as new.
    pub(crate) fn all_new(&self) -> Self {
        Self {
            time: self.time,
            light: self.light,
            lamps: self.lamps.all_new(),
            glows: self.glows.all_new(),
            fog: self.fog,
            wind: self.wind,
            clouds: self.clouds.clone(),
            dome: self.dome.clone(),
            falls: self.falls.clone(),
            screen: self.screen.clone(),
            waters: self.waters.all_new(),
            emitters: self.emitters.all_new(),
            marks: self.marks.all_new(),
            effects: self.effects.all_new(),
            grasses: self.grasses.all_new(),
            trees: self.trees.all_new(),
            far_land: self.far_land.all_new(),
            far_things: self.far_things.all_new(),
            far_trees: self.far_trees.all_new(),
            near: self.near,
        }
    }
}

/// A kind of which nothing is there adds nothing. So a scene has the digest that it had before there was that kind.
impl Digest for PlaceFrame {
    fn digest(&self, _: f32, to: &mut dyn Digester) {
        fn kind(name: &str, is_there: bool, state: &dyn Digest, to: &mut dyn Digester) {
            if is_there {
                to.text(name);
                // The only kind of number that stands here by itself is the place of `near`.
                state.digest(PLACE, to);
            }
        }
        let Self {
            time,
            light,
            lamps,
            glows,
            fog,
            wind,
            clouds,
            dome,
            falls,
            screen,
            waters,
            emitters,
            marks,
            effects,
            grasses,
            trees,
            far_land,
            far_things,
            far_trees,
            near,
        } = self;
        kind("time", !time.is_zero(), time, to);
        kind("light", light.is_some(), light, to);
        kind("lamps", !lamps.is_empty(), lamps, to);
        kind("glows", !glows.is_empty(), glows, to);
        kind("fog", fog.is_some(), fog, to);
        kind("wind", wind.is_some(), wind, to);
        kind("clouds", clouds.is_some(), clouds, to);
        kind("dome", dome.is_some(), dome, to);
        kind("falls", falls.is_some(), falls, to);
        kind("screen", screen.is_some(), screen, to);
        kind("waters", !waters.is_empty(), waters, to);
        kind("emitters", !emitters.is_empty(), emitters, to);
        kind("marks", !marks.is_empty(), marks, to);
        kind("effects", !effects.is_empty(), effects, to);
        kind("grasses", !grasses.is_empty(), grasses, to);
        kind("trees", !trees.is_empty(), trees, to);
        kind("far land", !far_land.is_empty(), far_land, to);
        kind("far things", !far_things.is_empty(), far_things, to);
        kind("far trees", !far_trees.is_empty(), far_trees, to);
        kind("near", near.is_some(), near, to);
    }
}

digest!(SourceId { form, number });
