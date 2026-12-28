// SPDX-License-Identifier: GPL-3.0-only

//! What the backend is given, on its way to the entities.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, PoisonError};

use bevy::math::Vec3;
use nvengine_render::place::{CloudsState, DomeState, FallsState, LampState, SourceId};
use nvengine_render::{
    CameraState, CellId, FigureState, GroundState, InstanceId, LightState, MaterialModel,
    MeshState, RenderBackend, RenderCaps, SceneFrame, SkyState,
};
use nvengine_wgpu_seam::ViewValues;

use crate::light;

/// Draws with Bevy's renderer. [`WgpuPlugins`](crate::WgpuPlugins) switches it on.
///
/// Bevy draws entities, and a backend has none. So this one writes down what a frame changes, and
/// systems of this crate bring the entities up to date in the same frame. When another backend takes
/// its place, nothing is left in the picture.
#[derive(Debug, Default)]
pub struct WgpuBackend(Inbox);

/// What the systems have not taken yet.
#[derive(Debug, Clone, Default)]
pub struct Inbox(Arc<Mutex<News>>);

/// What the frames since the last look changed.
#[derive(Debug, Default)]
pub struct News {
    pub fraction: f32,
    /// Nothing before the first frame.
    pub camera: Option<CameraState>,
    /// The states of what is new or other, and nothing for what is gone.
    pub changes: BTreeMap<InstanceId, Option<[MeshState; 2]>>,
    /// The same for the figures, which have one state.
    pub figures: BTreeMap<InstanceId, Option<FigureState>>,
    /// The same for the ground of the cells.
    pub ground: BTreeMap<CellId, Option<Arc<GroundState>>>,
    /// The sky of the last frame.
    pub sky: Option<Arc<SkyState>>,
    /// The sky of the original in the last frame.
    pub dome: Option<DomeState>,
    /// The clouds of the last frame.
    pub clouds: Option<CloudsState>,
    /// What falls in the last frame.
    pub falls: Option<FallsState>,
    /// The light from one side in the last frame, and whether it throws shadows. Nothing under the plain sky.
    pub sun: Option<(LightState, bool)>,
    /// How much of that light the clouds spread over the whole sky, from 0 to 1.
    pub spread: f32,
    /// The states of the lamps that are new or other, and nothing for those that are gone.
    pub lamps: BTreeMap<SourceId, Option<LampState>>,
    /// The light that comes from the place, for the things that have one now or lost it.
    pub glows: BTreeMap<InstanceId, Option<Vec3>>,
    /// What every surface shares in the last frame.
    pub view: ViewValues,
    /// The backend is switched off.
    pub off: bool,
}

impl News {
    /// Takes the light and the clouds of a frame.
    fn light(&mut self, frame: &SceneFrame) {
        let place = &frame.place;
        let sky = frame.sky.as_ref().map(|sky| sky.light);
        self.view = ViewValues::of(frame);
        let light = place.light.or(sky);
        // The light of a room throws no shadow: claim C7 of `specs/light/rooms-and-lamps.md`, a `[hypothesis]`.
        self.sun = light.map(|light| (light, !self.view.is_a_room));
        self.spread = match (&frame.sky, &place.dome) {
            (_, Some(dome)) => 1.0 - dome.clear,
            (Some(sky), None) if place.light.is_none() => 1.0 - sky.clear,
            _ => 0.0,
        };
        if place.light.is_none() {
            let sky = sky.map_or(Vec3::splat(light::SKY), |sky| sky.around);
            let flash = place.clouds.as_ref().map(|clouds| clouds.flash);
            self.view.around = sky * LightState::OF_A_SKY + flash.unwrap_or_default();
        }
        if self.dome != place.dome {
            self.dome.clone_from(&place.dome);
        }
        if self.clouds != place.clouds {
            self.clouds.clone_from(&place.clouds);
        }
        if self.falls != place.falls {
            self.falls.clone_from(&place.falls);
        }
        let lamps = &place.lamps;
        let changes = lamps.changed().map(|id| (id, lamps.current(id).cloned()));
        self.lamps.extend(changes);
        let glows = &place.glows;
        let light = |id| glows.current(id).map(|glow| glow.colour);
        self.glows.extend(glows.changed().map(|id| (id, light(id))));
    }
}

impl WgpuBackend {
    pub(crate) fn inbox(&self) -> Inbox {
        self.0.clone()
    }
}

impl Inbox {
    /// Gives access to the news. What is written there is whole at every step, so a panic of another
    /// holder does no harm.
    pub fn with<T>(&self, look: impl FnOnce(&mut News) -> T) -> T {
        look(&mut self.0.lock().unwrap_or_else(PoisonError::into_inner))
    }
}

impl RenderBackend for WgpuBackend {
    fn capabilities(&self) -> RenderCaps {
        RenderCaps {
            ray_tracing: false,
            materials: &[MaterialModel::Plain],
        }
    }

    fn submit(&mut self, frame: &SceneFrame) {
        let meshes = &frame.meshes;
        let states = |id| Some([meshes.previous(id)?.clone(), meshes.current(id)?.clone()]);
        self.0.with(|news| {
            news.fraction = frame.fraction;
            news.camera = Some(frame.camera);
            news.sky.clone_from(&frame.sky);
            news.light(frame);
            let changes = meshes.changed().map(|id| (id, states(id)));
            news.changes.extend(changes);
            let figures = &frame.figures;
            let changes = figures
                .changed()
                .map(|id| (id, figures.current(id).cloned()));
            news.figures.extend(changes);
            let ground = &frame.ground;
            let changes = ground.changed().map(|id| (id, ground.current(id).cloned()));
            news.ground.extend(changes);
        });
    }
}

impl Drop for WgpuBackend {
    fn drop(&mut self) {
        self.0.with(|news| {
            news.off = true;
            news.sky = None;
            news.light(&SceneFrame::default());
        });
    }
}
