// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-ui-model
//! The toolkit-free state of the Side by side page of the Mods group (demo: "Side by side", US-TESTS-07 to 09): which
//! place is shown, the search over the places, side by side or single, the two pictures compared (a profile and one of its
//! versions each, by id), and the zoom and pan the pictures share.

/// The zooms the buttons give.
pub const ZOOMS: [f32; 4] = [1.0, 2.0, 4.0, 8.0];

/// How many places show before the card offers all of them.
pub const PLACES_STRIP: usize = 8;

/// How the two sets show.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Compare {
    /// Set A and set B next to each other.
    #[default]
    SideBySide,
    /// Only set B, the one chosen last (the newest by default).
    Single,
}

impl Compare {
    /// Both, in the order the control shows them.
    pub const ALL: [Compare; 2] = [Compare::SideBySide, Compare::Single];

    /// Its label.
    pub fn label(self) -> &'static str {
        match self {
            Compare::SideBySide => "Side by side",
            Compare::Single => "Single",
        }
    }
}

/// A view of the pictures: how far in, and where.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct View {
    /// How many times the picture is enlarged: 1 shows it whole.
    pub zoom: f32,
    /// How far the picture is moved, in widths and heights of the frame, to the right and down.
    pub pan: (f32, f32),
}

impl Default for View {
    fn default() -> Self {
        View {
            zoom: 1.0,
            pan: (0.0, 0.0),
        }
    }
}

impl View {
    /// How far the picture may move each way: what the enlargement adds, half on each side.
    fn limit(self) -> f32 {
        (self.zoom - 1.0) / 2.0
    }

    fn clamp(&mut self) {
        let limit = self.limit();
        self.pan = (
            self.pan.0.clamp(-limit, limit),
            self.pan.1.clamp(-limit, limit),
        );
    }

    /// The zoom button that is on: the zoom when it is one of the four.
    pub fn button(self) -> Option<usize> {
        ZOOMS.iter().position(|z| (*z - self.zoom).abs() < 1e-3)
    }

    /// Sets the zoom to one of the buttons (the picture stays where it is, as far as it still can).
    pub fn set_button(&mut self, index: usize) {
        if let Some(z) = ZOOMS.get(index) {
            self.zoom = *z;
            self.clamp();
        }
    }

    /// One zoom step in (`true`) or out: the next button's zoom, from a zoom between buttons the next one in that way.
    pub fn step(&mut self, in_: bool) {
        let next = if in_ {
            ZOOMS.iter().copied().find(|z| *z > self.zoom + 1e-3)
        } else {
            ZOOMS.iter().rev().copied().find(|z| *z < self.zoom - 1e-3)
        };
        if let Some(z) = next {
            self.zoom = z;
            self.clamp();
        }
    }

    /// The wheel: scrolling up zooms in a step, down out.
    pub fn wheel(&mut self, scroll_y: f32) {
        if scroll_y > 0.0 {
            self.step(true);
        } else if scroll_y < 0.0 {
            self.step(false);
        }
    }

    /// Moves the picture by `dx`, `dy` frames (a drag, or an arrow key).
    pub fn pan_by(&mut self, dx: f32, dy: f32) {
        self.pan = (self.pan.0 + dx, self.pan.1 + dy);
        self.clamp();
    }

    /// Back to the whole picture.
    pub fn reset(&mut self) {
        *self = View::default();
    }
}

/// The state of the card.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct State {
    /// The search over the places.
    pub query: String,
    /// The place shown; `None` until the card has a list of places to choose from.
    pub place: Option<String>,
    /// All the places are shown, wrapped, instead of one strip to scroll.
    pub show_all: bool,
    /// Side by side or single.
    pub compare: Compare,
    /// The set on the left (A), by id.
    pub a: Option<String>,
    /// The set on the right (B), by id.
    pub b: Option<String>,
    /// Zoom and pan.
    pub view: View,
}

impl State {
    /// Puts the card in order for the places and sets there are now: the place shown is one of the places (the first one
    /// when it is not), B is a set (the newest when it is not) and A another one (the one before B when it is not).
    pub fn settle(&mut self, places: &[String], sets: &[String]) {
        self.settle_place(places);
        self.settle_sets(sets);
    }

    /// The place shown is one of `places`: the first one when it is not.
    pub fn settle_place(&mut self, places: &[String]) {
        if self.place.as_ref().is_none_or(|p| !places.contains(p)) {
            self.place = places.first().cloned();
        }
    }

    /// B is one of `sets` (the newest when it is not) and A another one (the one before B when it is not).
    pub fn settle_sets(&mut self, sets: &[String]) {
        if self.b.as_ref().is_none_or(|b| !sets.contains(b)) {
            self.b = sets.last().cloned();
        }
        if self.a.as_ref().is_none_or(|a| !sets.contains(a)) {
            self.a = sets
                .iter()
                .rev()
                .find(|s| Some(*s) != self.b.as_ref())
                .cloned();
        }
    }

    /// Chooses `place` and shows it whole.
    pub fn choose_place(&mut self, place: &str) {
        self.place = Some(place.to_owned());
        self.view.reset();
    }

    /// The places the search lets through, in their order; all of them without a search.
    pub fn places_shown<'a>(&self, places: &'a [String]) -> Vec<&'a String> {
        let q = self.query.trim().to_lowercase();
        places
            .iter()
            .filter(|p| q.is_empty() || p.to_lowercase().contains(&q))
            .collect()
    }

    /// Whether the card offers "All N": there are more places than the strip shows and no search narrows them.
    pub fn offers_all(&self, places: &[String]) -> bool {
        self.query.trim().is_empty() && places.len() > PLACES_STRIP
    }

    /// The place after (or before) the one shown among the ones the search lets through; stays at the ends.
    pub fn step_place(&mut self, places: &[String], forward: bool) {
        let shown = self.places_shown(places);
        let at = self
            .place
            .as_ref()
            .and_then(|p| shown.iter().position(|s| *s == p));
        let next = match (at, forward) {
            (None, _) => shown.first().copied(),
            (Some(i), true) => shown.get(i + 1).or(shown.get(i)).copied(),
            (Some(i), false) => shown.get(i.saturating_sub(1)).copied(),
        };
        if let Some(next) = next.cloned() {
            self.choose_place(&next);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(n: &[&str]) -> Vec<String> {
        n.iter().map(|s| (*s).to_owned()).collect()
    }

    #[test]
    fn the_card_settles_on_the_first_place_the_newest_set_and_the_one_before_it() {
        let mut s = State::default();
        s.settle(&names(&["a", "b"]), &names(&["s1", "s2", "s3"]));
        assert_eq!(s.place.as_deref(), Some("a"));
        assert_eq!((s.b.as_deref(), s.a.as_deref()), (Some("s3"), Some("s2")));
        // A choice that is still there stays; one that is gone is replaced.
        s.a = Some("s1".into());
        s.place = Some("b".into());
        s.settle(&names(&["a", "b"]), &names(&["s1", "s2", "s3"]));
        assert_eq!(
            (s.a.as_deref(), s.place.as_deref()),
            (Some("s1"), Some("b"))
        );
        s.settle(&names(&["z"]), &names(&["s9"]));
        assert_eq!(s.place.as_deref(), Some("z"));
        assert_eq!((s.b.as_deref(), s.a.as_deref()), (Some("s9"), None));
        s.settle(&[], &[]);
        assert_eq!((s.place, s.a, s.b), (None, None, None));
    }

    #[test]
    fn the_search_narrows_the_places_and_all_is_offered_only_for_a_long_list_without_one() {
        let places = names(&["Goodsprings", "Primm", "Novac"]);
        let mut s = State::default();
        assert_eq!(s.places_shown(&places).len(), 3);
        s.query = "  NO ".into();
        assert_eq!(s.places_shown(&places), [&places[2]]);
        s.query = "zz".into();
        assert!(s.places_shown(&places).is_empty());
        s.query.clear();
        assert!(!s.offers_all(&places));
        let many: Vec<String> = (0..9).map(|i| format!("p{i}")).collect();
        assert!(s.offers_all(&many));
        s.query = "p".into();
        assert!(!s.offers_all(&many));
    }

    #[test]
    fn stepping_through_the_places_follows_the_search_and_stops_at_the_ends() {
        let places = names(&["a1", "b", "a2"]);
        let mut s = State::default();
        s.step_place(&places, true);
        assert_eq!(s.place.as_deref(), Some("a1"), "from none, the first");
        s.step_place(&places, true);
        assert_eq!(s.place.as_deref(), Some("b"));
        s.step_place(&places, false);
        s.step_place(&places, false);
        assert_eq!(s.place.as_deref(), Some("a1"));
        s.query = "a".into();
        s.step_place(&places, true);
        assert_eq!(s.place.as_deref(), Some("a2"));
        s.step_place(&places, true);
        assert_eq!(s.place.as_deref(), Some("a2"));
        s.query = "zz".into();
        s.step_place(&places, true);
        assert_eq!(s.place.as_deref(), Some("a2"), "nothing to step to");
    }

    #[test]
    fn choosing_a_place_shows_it_whole() {
        let mut s = State::default();
        s.view.set_button(2);
        s.view.pan_by(0.5, 0.0);
        s.choose_place("novac");
        assert_eq!(s.view, View::default());
    }

    #[test]
    fn the_zoom_buttons_and_steps_go_through_one_x_two_x_four_x_eight_x() {
        let mut v = View::default();
        assert_eq!(v.button(), Some(0));
        v.set_button(2);
        assert_eq!((v.zoom, v.button()), (4.0, Some(2)));
        v.set_button(9);
        assert_eq!(v.zoom, 4.0, "no such button");
        v.step(true);
        assert_eq!(v.zoom, 8.0);
        v.step(true);
        assert_eq!(v.zoom, 8.0, "the end");
        v.step(false);
        v.step(false);
        v.step(false);
        v.step(false);
        assert_eq!(v.zoom, 1.0);
        v.zoom = 3.0;
        assert_eq!(v.button(), None);
        v.step(true);
        assert_eq!(v.zoom, 4.0);
        v.zoom = 3.0;
        v.step(false);
        assert_eq!(v.zoom, 2.0);
    }

    #[test]
    fn the_wheel_zooms_by_a_step_and_a_drag_cannot_leave_the_picture() {
        let mut v = View::default();
        v.wheel(10.0);
        assert_eq!(v.zoom, 2.0);
        v.wheel(0.0);
        assert_eq!(v.zoom, 2.0);
        v.pan_by(5.0, -5.0);
        assert_eq!(v.pan, (0.5, -0.5), "half a frame each way at 2x");
        v.wheel(-1.0);
        assert_eq!(
            (v.zoom, v.pan),
            (1.0, (0.0, 0.0)),
            "whole again, so nowhere to be moved to"
        );
        v.set_button(3);
        v.pan_by(1.0, 1.0);
        v.set_button(1);
        assert_eq!(
            v.pan,
            (0.5, 0.5),
            "zooming out brings the picture back as far as it can be"
        );
        v.reset();
        assert_eq!(v, View::default());
    }

    #[test]
    fn the_two_ways_to_compare_have_names() {
        let labels: Vec<_> = Compare::ALL.iter().map(|c| c.label()).collect();
        assert_eq!(labels, ["Side by side", "Single"]);
    }
}
