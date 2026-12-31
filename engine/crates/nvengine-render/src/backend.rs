// SPDX-License-Identifier: GPL-3.0-only

//! What draws the scene.

use std::collections::BTreeSet;
use std::fmt;
use std::sync::Mutex;
use std::sync::PoisonError;
use std::sync::mpsc::Receiver;

use bevy::asset::{AssetId, Handle};
use bevy::ecs::resource::Resource;
use bevy::ecs::system::{Res, ResMut};
use bevy::image::Image;

use crate::builder::Scene;
use crate::frame::SceneFrame;

/// Something that draws, such as a graphics library.
///
/// It exists so that the rest of the engine knows no graphics library. A backend gets the scene and
/// nothing else of the engine.
pub trait RenderBackend: Send + Sync + 'static {
    /// What it can do. This does not change while it is switched on.
    fn capabilities(&self) -> RenderCaps;

    /// Draws a frame. A backend gets every frame from the moment it is switched on. In the first
    /// one everything counts as changed, and in each later one what is other than in the one
    /// before, so it needs to look at nothing else.
    fn submit(&mut self, frame: &SceneFrame);
}

/// A way in which the surface of a thing takes the light.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MaterialModel {
    /// One texture for the colours, the colours of the vertices, and light that comes back in every
    /// direction alike. A material whose own model a backend does not have is drawn with this one.
    Plain,
}

/// What a [`RenderBackend`] can do. A setting that needs more is shown as not available. What it
/// says about effects joins with the first of them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct RenderCaps {
    /// It can follow the path of light, for shadows and mirrors that need no trick.
    pub ray_tracing: bool,
    /// The material models that it has.
    pub materials: &'static [MaterialModel],
}

/// What of the scene the backend has not put into its picture yet. It puts in a [`Portion`](nvengine_world::Portion) in each
/// frame, and writes here how much is left.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq, Default)]
// state: presentation
pub struct StillToCome {
    /// The things, those among them whose model is on its way too.
    pub things: usize,
    /// The cells whose ground is missing.
    pub cells: usize,
    /// Those who are still the plain figure, or have the clothes of before.
    pub people: usize,
    /// The textures that came and are not where they are drawn from.
    pub textures: usize,
    /// The shaders that are still being made. What needs one of them is not seen yet.
    pub shaders: usize,
}

impl StillToCome {
    /// All of it together.
    #[must_use]
    pub const fn all(&self) -> usize {
        self.things + self.cells + self.people + self.textures + self.shaders
    }
}

/// The images that the graphics card has, as the backend tells it in [`Self::has`].
///
/// An image can be there for the processor and still not where it is drawn from, and what is drawn from it is not in the picture
/// until then. Whoever must not show a gap — such as the land that is cut out where the near ground is drawn — asks this before it
/// takes the old one away.
#[derive(Resource, Debug)]
// state: presentation
pub struct OnTheCard {
    /// What the backend said and nobody took yet.
    said: Mutex<Receiver<AssetId<Image>>>,
    /// The images that the card has.
    there: BTreeSet<AssetId<Image>>,
}

impl OnTheCard {
    /// With what the backend says. The other end of it has whoever puts the images on the card.
    #[must_use]
    pub fn hears(said: Receiver<AssetId<Image>>) -> Self {
        Self {
            said: Mutex::new(said),
            there: BTreeSet::new(),
        }
    }

    /// Whether the card has this image, after taking in what the backend said since the last ask.
    #[must_use]
    pub fn has(&mut self, image: &Handle<Image>) -> bool {
        let said = self.said.lock().unwrap_or_else(PoisonError::into_inner);
        while let Ok(one) = said.try_recv() {
            self.there.insert(one);
        }
        self.there.contains(&image.id())
    }
}

/// The backend that is switched on. There is none at first, and then nothing is drawn.
#[derive(Resource, Default)]
// state: presentation
pub struct Renderer {
    backend: Option<Box<dyn RenderBackend>>,
    /// Whether the backend has the scene of the last frame.
    has_scene: bool,
}

impl fmt::Debug for Renderer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Renderer")
            .field("capabilities", &self.capabilities())
            .field("has_scene", &self.has_scene)
            .finish_non_exhaustive()
    }
}

impl Renderer {
    /// Switches a backend on, in the place of the one before.
    pub fn switch_to(&mut self, backend: impl RenderBackend) {
        self.backend = Some(Box::new(backend));
        self.has_scene = false;
    }

    /// What the backend can do, when one is switched on.
    #[must_use]
    pub fn capabilities(&self) -> Option<RenderCaps> {
        self.backend.as_ref().map(|backend| backend.capabilities())
    }
}

/// Hands the scene of this frame to the backend.
#[allow(
    clippy::needless_pass_by_value,
    reason = "a system takes its parameters by value"
)]
pub fn submit(mut renderer: ResMut<'_, Renderer>, scene: Res<'_, Scene>) {
    let Renderer { backend, has_scene } = &mut *renderer;
    let Some(backend) = backend else { return };
    if std::mem::replace(has_scene, true) {
        backend.submit(scene.frame());
    } else {
        backend.submit(&scene.frame().all_new());
    }
}
