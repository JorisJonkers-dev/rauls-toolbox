// SPDX-License-Identifier: GPL-3.0-only

//! The dark ground behind what is read in a menu that stands over a picture or over the world. The games have a shade only
//! behind the middle of a page, and on a white picture nobody reads what stands beside that.

use super::Face;
use super::draw::common;
use crate::arrange::{Arrangement, Asked, Decor, Drawn, Paint};
use crate::contrast::Ground;
use crate::places::Rect;

/// How far a ground goes beyond what is read on it, to the sides and up and down.
const AROUND: [f32; 2] = [10.0, 4.0];
/// Over this length it goes over into nothing, so that it looks like a shadow on the picture and not like a box.
const SOFT: f32 = 90.0;
/// Two places become one when they are no further apart than this, and when that one is not more than so many times as large as
/// both.
const TOGETHER: (f32, f32) = (20.0, 1.3);

/// The place around both.
pub fn joined(one: Rect, other: Rect) -> Rect {
    let (left, top) = (one.left.min(other.left), one.top.min(other.top));
    Rect {
        left,
        top,
        width: one.right().max(other.right()) - left,
        height: one.bottom().max(other.bottom()) - top,
    }
}

/// The same places, with one for those that stand close together, such as lines below each other. Two soft edges over each other
/// would be a dark stripe between them.
fn together(mut places: Vec<Rect>) -> Vec<Rect> {
    let size = |rect: &Rect| rect.width * rect.height;
    let mut all: Vec<Rect> = Vec::new();
    while let Some(mut place) = places.pop() {
        while let Some(at) = all.iter().position(|other| {
            let aside = place.left.max(other.left) - place.right().min(other.right());
            let above = place.top.max(other.top) - place.bottom().min(other.bottom());
            let (apart, larger) = TOGETHER;
            aside.max(above) <= apart
                && size(&joined(place, *other)) <= larger * (size(&place) + size(other))
        }) {
            place = joined(place, all.swap_remove(at));
        }
        all.push(place);
    }
    all
}

/// Whether the ground of a place goes as far as what is read here. A text that only touches a list stands beside its ground.
fn is_on(place: &Rect, read: &Rect) -> bool {
    let [aside, above] = AROUND;
    place.left - aside <= read.left
        && place.top - above <= read.top
        && place.right() + aside >= read.right()
        && place.bottom() + above >= read.bottom()
}

/// What is read in a menu, for the ground behind it.
pub struct Read<'a> {
    /// The lists that are shown, each with the marks beside it.
    pub lists: Vec<Rect>,
    /// The preview of an option with what is said below it.
    pub preview: Option<Rect>,
    /// How deep the lowest tile lies that is no picture behind everything.
    pub lowest: f32,
    pub asked: &'a Asked<'a>,
}

impl Face {
    /// Puts a dark ground behind everything that is read, and makes each text on it bright enough. The preview has one in every
    /// file, as no file has something behind it.
    pub(super) fn darken(&self, read: &Read<'_>, all: &mut Arrangement) {
        let colours = &read.asked.theme.of_files;
        // As dark as the darkest letters need it, and those of the preview at least.
        let mut solid = Ground::of(colours.first_screen).solid;
        let [width, height] = all.units;
        let screen = Rect {
            width,
            height,
            ..Rect::default()
        };
        let is_dark = self.binding.ground;
        // The words on the two pictures have a ground of their own there.
        let pictures = read.preview.and(all.preview);
        let meets = |place: Option<Rect>, rect| place.is_some_and(|it| common(it, rect).is_some());
        let mut places: Vec<_> = read.preview.into_iter().collect();
        if is_dark {
            places.extend(&read.lists);
        }
        let mut others = Vec::new();
        let mut is_read = |rect: Rect, paint: &mut Paint| {
            if paint.solid == 0 || meets(pictures, rect) {
                return;
            }
            let has_one = |place: &Rect| common(*place, rect).is_some();
            let is_there = places.iter().any(has_one);
            if is_there || is_dark {
                let ground = Ground::of(colours.colour(paint.tint));
                solid = solid.max(ground.solid);
                *paint = ground.readable(*paint);
            }
            if is_dark && !places.iter().any(|place| is_on(place, &rect)) {
                others.push(rect);
            }
        };
        for decor in &mut all.decor {
            if let Drawn::Words(_, letters) = &mut decor.what
                && let Some(seen) = common(decor.rect, decor.clip.unwrap_or(screen))
            {
                is_read(seen, &mut letters.paint);
            }
        }
        let parts = all.placed.values_mut().filter(|part| !part.hollow);
        let focus = read.asked.focus.map(|part| &read.asked.tree.parts()[part]);
        let is_said = focus.and_then(|part| part.about.as_deref()).is_some();
        for placed in parts.chain(all.about.as_mut().filter(|_| is_said)) {
            if let Some(letters) = &mut placed.letters {
                is_read(placed.rect, &mut letters.paint);
            }
        }
        places.extend(others);
        let grounds = together(places).into_iter().map(|place| {
            let [aside, above] = AROUND;
            let place = Rect {
                left: place.left - aside,
                top: place.top - above,
                width: place.width + 2.0 * aside,
                height: place.height + 2.0 * above,
            };
            Decor {
                depth: read.lowest - 0.5,
                ..Decor::among(place, Drawn::Soft(Paint::dark(solid), SOFT))
            }
        });
        all.decor.extend(grounds);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines_below_each_other_have_one_ground_and_lists_beside_each_other_two() {
        let rect = |left: f32, top: f32, width: f32, height: f32| Rect {
            left,
            top,
            width,
            height,
        };
        let line = |at: f32| rect(80.0, 800.0 + 40.0 * at, 860.0, 30.0);
        let [options, pages] = [
            rect(480.0, 260.0, 820.0, 430.0),
            rect(1460.0, 260.0, 200.0, 290.0),
        ];
        let mut all = together(vec![line(0.0), options, line(2.0), pages, line(1.0)]);
        all.sort_by(|one, other| one.left.total_cmp(&other.left));
        assert_eq!(all, [rect(80.0, 800.0, 860.0, 110.0), options, pages]);
        // A line that begins far beside the list and only touches its lower end is not on its ground. A row of it is, also with
        // letters that go a little beyond it.
        assert!(!is_on(&options, &rect(80.0, 680.0, 860.0, 60.0)));
        assert!(is_on(&options, &rect(475.0, 655.0, 400.0, 36.0)));
    }
}
