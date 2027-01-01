// SPDX-License-Identifier: GPL-3.0-only

//! What turns the bytes of a file into an engine asset. Reading a format is the work of an
//! `nvdata` crate; a converter only turns its result into the asset. One file per format, or per asset
//! where a format gives several.

mod dds;
mod face;
mod font;
mod kf;
mod material;
mod nif;
mod segments;
mod shade;
mod shapes;
mod skeleton;
mod skin;

use std::fmt::Debug;
use std::hash::Hash;
use std::time::Duration;

use bevy::asset::Asset;
use bevy::ecs::system::{SystemParam, SystemParamItem};
use nvengine_world::Taking;

use crate::report::Gaps;

pub use dds::DdsConverter;
pub use face::{ColoursConverter, ShapesConverter};
pub use font::{LettersConverter, solid_in_light};
pub use kf::KfConverter;
pub(crate) use material::material;
pub use nif::NifConverter;
pub use segments::SEGMENT;
pub use shapes::Moving;
pub use skeleton::SkeletonConverter;
pub use skin::SkinConverter;

/// An engine asset that is made from files of the game.
pub trait EngineAsset: Asset {
    /// What the asset is used for, as far as that changes how a file is read or what stands in for
    /// it. One file may be loaded for two uses, and is then two assets.
    type Kind: Copy + Debug + Eq + Hash + Send + Sync;
    /// What [`EngineAsset::complete`] writes to, or `()`.
    type Needs: SystemParam + 'static;

    /// What is shown when the file is missing or refused. It is made here, never read from a file.
    fn placeholder(kind: Self::Kind) -> Self;

    /// How long a frame takes because of it after it was put in its place: on its way to the graphics card, and there. It is
    /// asked for before [`EngineAsset::complete`].
    fn later(&self) -> Duration {
        Duration::ZERO
    }

    /// Makes what a converter cannot, because it has no access to the app: assets within the asset.
    /// It runs once for each asset, also for a placeholder, before anybody sees it.
    fn complete(&mut self, _needs: &mut SystemParamItem<'_, '_, Self::Needs>) {}

    /// Does as much of [`EngineAsset::complete`] as the frame has room for, and says whether that was all of it. If not, it is
    /// called again in the next frame, and nobody sees the asset before it is whole.
    ///
    /// An asset that can cost more than a frame has does a part of it here, at least one step each time, and tells the frame what
    /// each step [costs](Taking::costs). [`EngineAsset::later`] is then only what the first step costs.
    fn complete_in_parts(
        &mut self,
        needs: &mut SystemParamItem<'_, '_, Self::Needs>,
        frame: &Taking,
    ) -> bool {
        frame.costs(self.later());
        self.complete(needs);
        true
    }

    /// What the file has that is not shown, for the [report](crate::AssetReport::gaps). It is asked for
    /// after [`EngineAsset::complete`].
    fn gaps(&self) -> Option<&Gaps> {
        None
    }
}

/// What a converter knows besides the bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct ConvertCtx<K> {
    /// What the asset is used for.
    pub kind: K,
}

impl<K> ConvertCtx<K> {
    pub(crate) const fn new(kind: K) -> Self {
        Self { kind }
    }
}

/// Reads one file format.
pub trait Converter: 'static {
    /// The extension of the files, in lower case and without a dot.
    const EXTENSION: &'static str;
    /// The asset it makes.
    type Out: EngineAsset;

    /// Turns the bytes of a file into the asset. The bytes may come from any mod, so nothing about
    /// them can be trusted.
    ///
    /// # Errors
    ///
    /// Returns what is wrong with the file, for the player to read.
    fn convert(
        bytes: &[u8],
        ctx: &ConvertCtx<<Self::Out as EngineAsset>::Kind>,
    ) -> Result<Self::Out, String>;
}
