// SPDX-License-Identifier: GPL-3.0-only

//! Puts files together by the names of their bones, and tells the report what does not fit.

use bevy::ecs::system::{Res, ResMut, SystemParam};
use nvdata_vfs::VPath;

use super::{Animation, Doubts, Fit, Moves, Skeleton, SkinnedModel};
use crate::loader::GameFiles;
use crate::report::{AssetNote, AssetReport};

/// An asset with the path of its file.
pub type Filed<'a, A> = (&'a str, &'a A);

/// Puts a model or an animation on a skeleton, and the report gets a line for a file whose bones do not
/// fit.
///
/// Do it once for each pair, when both are there, and keep the answer.
#[derive(SystemParam)]
pub struct Matcher<'w> {
    files: Res<'w, GameFiles>,
    report: ResMut<'w, AssetReport>,
}

impl Matcher<'_> {
    /// Puts a model on a skeleton: [`SkinnedModel::fit`].
    pub fn fit(
        &mut self,
        skeleton: Filed<Skeleton>,
        model: Filed<SkinnedModel>,
        head: Option<&str>,
    ) -> Fit {
        let fit = model.1.fit(skeleton.1, head);
        self.tell(skeleton.0, model.0, &fit.doubts);
        fit
    }

    /// Finds the bones of an animation in a skeleton: [`Animation::fit`].
    pub fn moves(&mut self, skeleton: Filed<Skeleton>, animation: Filed<Animation>) -> Moves {
        let moves = animation.1.fit(skeleton.1);
        self.tell(skeleton.0, animation.0, &moves.doubts);
        moves
    }

    fn tell(&mut self, skeleton: &str, path: &str, doubts: &Doubts) {
        if doubts.is_empty() {
            return;
        }
        let path = VPath::new(path).map_or_else(|_| path.to_owned(), |path| path.as_str().into());
        self.report.note(AssetNote {
            from: self.files.0.provider(&path),
            path,
            text: format!("bones that are not as in the skeleton {skeleton}: {doubts}"),
        });
    }
}
