// SPDX-License-Identifier: GPL-3.0-only

//! What the backend is given, on its way to the entities.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, PoisonError};

use nvengine_render::{
    CameraState, CellId, FigureState, GroundState, InstanceId, MaterialModel, MeshState,
    RenderBackend, RenderCaps, SceneFrame, SkyState,
};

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
    /// The backend is switched off.
    pub off: bool,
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
        });
    }
}
