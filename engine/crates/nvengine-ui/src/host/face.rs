// SPDX-License-Identifier: GPL-3.0-only

//! Where the parts of what is on the screen stand.

use std::sync::Arc;

use super::UiHost;
use super::open::Open;
use crate::arrange::{Around, Arrangement, Asked, Decor, Drawn, Faces};
use crate::model::Owner;
use crate::renderer::Below;
use crate::theme::Theme;

/// Who says where the parts stand, and what was said for the picture of now.
#[derive(Debug, Clone, Default)]
pub struct Face {
    faces: Option<Arc<dyn Faces>>,
    pub on_top: Option<Arrangement>,
    /// What is seen around it, the lowest one first.
    pub below: Vec<Below>,
}

impl Face {
    pub const fn new() -> Self {
        Self {
            faces: None,
            on_top: None,
            below: Vec::new(),
        }
    }
}

impl UiHost {
    /// From now on these say where the parts of a menu stand. Without them the parts stand below each other in the middle
    /// of the screen.
    pub fn use_faces(&mut self, faces: Arc<dyn Faces>) {
        self.face.faces = Some(faces);
        self.changed = true;
    }

    /// Asks where everything stands on a screen of this size. One without a size draws no arrangement.
    pub(super) fn arrange(&mut self, theme: &Theme, screen: Option<[f32; 2]>) {
        let asked = screen.zip(self.face.faces.clone());
        let arranged = asked.map(|(screen, faces)| self.arranged(faces.as_ref(), theme, screen));
        (self.face.on_top, self.face.below) = arranged.unwrap_or_default();
    }

    fn arranged(
        &self,
        faces: &dyn Faces,
        theme: &Theme,
        screen: [f32; 2],
    ) -> (Option<Arrangement>, Vec<Below>) {
        let arrange = |open: &Open, writing: Option<&str>, is_on_top: bool| {
            let arrangement = faces.arrange(&Asked {
                focus: open.focus.filter(|_| is_on_top),
                writing,
                scroll: &open.scroll,
                texts: self.texts,
                keys: &self.keys,
                owner: &open.owner,
                menu: &open.model.id,
                tree: &open.tree,
                theme,
                screen,
            })?;
            // One that hides what can be used could hide the way out of the menu.
            let lacks = arrangement.lacks(&open.tree).next().is_some();
            (!lacks).then_some(arrangement)
        };
        let writing = self.writing.as_ref();
        let text = writing.filter(|writing| writing.keys.is_none());
        let text = text.map(|writing| writing.text.as_str());
        let on_top = self.front().and_then(|open| arrange(open, text, true));
        let mut seen = on_top
            .as_ref()
            .map_or(Around::Nothing, |on_top| on_top.around);
        // The keyboard on the screen is no menu of its own, so the next one is the menu in which the player writes.
        let has_keys = writing.is_some_and(|writing| writing.keys.is_some());
        let next = self.open.iter().rev().skip(usize::from(!has_keys));
        let mut below = Vec::new();
        let is_veil = |decor: &Decor| matches!(decor.what, Drawn::Veil(_));
        let mut has_veil = on_top
            .as_ref()
            .is_some_and(|on_top| on_top.decor.iter().any(is_veil));
        for open in next {
            if seen == Around::Nothing {
                break;
            }
            let Some(mut arrangement) = arrange(open, None, false) else {
                break;
            };
            if has_veil {
                arrangement.decor.retain(|decor| !is_veil(decor));
            }
            has_veil |= arrangement.decor.iter().any(is_veil);
            let has_parts = seen == Around::Everything;
            seen = seen.min(arrangement.around);
            below.push(Below {
                tree: Arc::clone(&open.tree),
                arrangement,
                of_mod: match &open.owner {
                    Owner::Mod(id) => Some(id.as_str().to_owned()),
                    Owner::Engine => None,
                },
                scroll: open.scroll.clone(),
                has_parts,
            });
        }
        below.reverse();
        (on_top, below)
    }
}

#[cfg(test)]
mod tests;
