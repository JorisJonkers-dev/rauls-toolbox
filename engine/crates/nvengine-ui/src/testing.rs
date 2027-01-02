// SPDX-License-Identifier: GPL-3.0-only

//! What the tests of the screens share: a player in front of one of them.

use std::collections::{BTreeMap, BTreeSet};

use crate::host::{UiAnswer, UiHost};
use crate::keys::Keys;
use crate::model::{Owner, PlayerId, UiChange, UiModel, UiPatch, UiRequest};
use crate::places::{Direction, Places};
use crate::plain::{PlainText, spoken};
use crate::renderer::{Shown, UiRenderer};
use crate::texts::ENGLISH;
use crate::theme::Theme;
use crate::tree::{Limits, UiTree};

/// A menu as lines of text, without a focus.
pub fn as_text(menu: &UiModel) -> String {
    let tree = UiTree::check(menu, &Limits::OF_THE_ENGINE).unwrap();
    let mut screen = PlainText::default();
    let shown = Shown {
        tree: &tree,
        arrangement: None,
        below: &[],
        of_mod: None,
        focus: None,
        writing: None,
        scroll: &BTreeMap::new(),
        texts: &ENGLISH,
        keys: &Keys::new(),
    };
    screen.draw(Some(&shown), &Theme::CALM);
    screen.text().to_owned()
}

/// A player with the menus of the engine as text.
#[derive(Debug, Clone)]
pub struct Screen {
    host: UiHost,
    text: PlainText,
}

impl Screen {
    /// One whose lists show this many lines.
    pub fn with_lists_of(lines: usize) -> Self {
        Self {
            host: UiHost::new(PlayerId(1)),
            text: PlainText::with_lists_of(lines),
        }
    }

    /// Shows a menu as its owner does: opens it, or changes the one that is open and leaves it where it is.
    pub fn show(&mut self, menu: UiModel) -> String {
        let request = if self.host.has(&Owner::Engine, &menu.id) {
            UiRequest::Update(menu.id, UiPatch(vec![UiChange::Put(menu.nodes)]))
        } else {
            UiRequest::Open(self.host.player(), menu)
        };
        self.host.handle(&Owner::Engine, request).unwrap();
        self.sees()
    }

    /// What the player sees.
    pub fn sees(&mut self) -> String {
        self.host.show(&mut self.text, &Theme::CALM);
        self.text.text().to_owned()
    }

    /// The part with the focus.
    pub fn focus(&self) -> &str {
        self.host.focus().map_or("", |id| id.as_str())
    }

    /// Goes there step by step, as with a controller or the arrows, and says which part has the focus then.
    pub fn go(&mut self, way: &[Direction]) -> &str {
        for direction in way {
            self.sees();
            self.host.navigate(*direction);
        }
        self.sees();
        self.focus()
    }

    /// Turns to the next page.
    pub fn turn(&mut self) {
        self.turns(true);
    }

    /// Turns to the next page or to the one before, and says which is shown then.
    pub fn turns(&mut self, ahead: bool) -> &str {
        self.host.turn(ahead);
        self.sees();
        self.host.page().map_or("", |id| id.as_str())
    }

    /// What somebody hears who does not see the part with the focus.
    pub fn says(&self) -> String {
        spoken(&self.host.shown().unwrap()).unwrap()
    }

    /// Uses the part with the focus, and gives what the owner hears.
    pub fn press(&mut self) -> Vec<UiAnswer> {
        self.host.activate();
        self.host.answers()
    }

    /// Writes these letters into the field that is written in.
    pub fn write(&mut self, letters: &str) {
        self.host.write(letters);
    }

    /// Makes a step back, and gives what the owner hears.
    pub fn back(&mut self) -> Vec<UiAnswer> {
        self.host.back();
        self.host.answers()
    }

    /// The names of all parts that can be used, in the order of reading.
    pub fn usable(&self) -> Vec<String> {
        let shown = self.host.shown().unwrap();
        let tree = shown.tree;
        let parts = (0..tree.parts().len()).filter(|&at| tree.is_used(at));
        parts.map(|at| tree.parts()[at].id.to_string()).collect()
    }

    /// Goes everywhere with the directions alone, and everywhere again with the mouse and its wheel. Each part has to be
    /// seen there and has to be there to be pressed.
    pub fn reaches_everything(&mut self) {
        let all: BTreeSet<_> = self.usable().into_iter().collect();
        self.sees();
        let mut reached = BTreeSet::from([self.focus().to_owned()]);
        let mut next = vec![self.clone()];
        while let Some(from) = next.pop() {
            for way in [
                Direction::Up,
                Direction::Down,
                Direction::Left,
                Direction::Right,
            ] {
                let mut there = from.clone();
                let mut before = there.sees();
                // Some steps only read on, but that has an end.
                for step in 0.. {
                    let is_the_same = there.go(&[way]) == from.focus();
                    let sees = there.sees();
                    if !is_the_same || sees == before {
                        break;
                    }
                    assert!(step < 100, "{way:?} never ends:\n{before}\n\n{sees}");
                    before = sees;
                }
                let focus = there.focus().to_owned();
                if reached.insert(focus.clone()) {
                    assert!(there.sees().contains("> "), "{focus} is out of view");
                    next.push(there);
                }
            }
        }
        assert_eq!(reached, all, "with the directions");
        let mut reached = BTreeSet::new();
        let mut mouse = self.clone();
        mouse.goes_to_the_top();
        // The names of the pages can be pressed, and each page is another one to go through.
        let mut pages: Vec<_> = all.iter().filter(|id| id.starts_with("page ")).collect();
        for _ in 0..=mouse.lines().len() * (1 + pages.len()) {
            for (at, line) in mouse.sees().lines().enumerate() {
                for left in 0..line.chars().count() {
                    mouse.host.point([small(left), small(at)]);
                    reached.insert(mouse.focus().to_owned());
                }
            }
            // The list is at the top of every screen that has one, below the title.
            let before = mouse.sees();
            for at in 0..before.lines().count() {
                mouse.host.wheel([0.0, small(at)], 1.0);
                if mouse.sees() != before {
                    break;
                }
            }
            if mouse.sees() == before && !pages.is_empty() {
                // The pages within a page are there only while that one is.
                let mut there = pages.iter().enumerate();
                let next = there.find_map(|(at, page)| Some((at, mouse.finds(page)?)));
                let (at, place) = next.unwrap_or_else(|| panic!("{pages:?} are out of view"));
                pages.remove(at);
                mouse.host.press(place.map(small));
                mouse.host.release();
                mouse.goes_to_the_top();
            }
        }
        assert_eq!(reached, all, "with the mouse");
    }

    /// Turns the wheel until the list is at its upper end. A page can begin further down, with the first part with which something
    /// happens.
    fn goes_to_the_top(&mut self) {
        loop {
            let before = self.sees();
            for at in 0..before.lines().count() {
                self.host.wheel([0.0, small(at)], -1.0);
            }
            if self.sees() == before {
                return;
            }
        }
    }

    /// Points at this part, wherever it is seen, and says where that is.
    fn finds(&mut self, part: &str) -> Option<[usize; 2]> {
        let lines: Vec<_> = self
            .sees()
            .lines()
            .map(|line| line.chars().count())
            .collect();
        let places = lines.iter().enumerate();
        let mut places = places.flat_map(|(at, wide)| (0..*wide).map(move |left| [left, at]));
        places.find(|place| {
            self.host.point(place.map(small));
            self.focus() == part
        })
    }

    /// Every line of the menu, however far a list is scrolled. What says what the focus is for is not among them.
    pub fn lines(&self) -> Vec<String> {
        let mut all = PlainText::default();
        all.draw(self.host.shown().as_ref(), &Theme::CALM);
        let lines = all.text().split("\n\n").next().unwrap();
        lines.lines().map(without_focus).collect()
    }

    /// Goes up as far as it goes and then down, and wants to see every line of the menu on the way.
    pub fn reads_everything(&mut self) {
        let mut left: Vec<_> = self.lines();
        let steps = 2 * left.len() + 2;
        let ways = [Direction::Up, Direction::Down].into_iter();
        for way in ways.flat_map(|way| std::iter::repeat_n(way, steps)) {
            self.go(&[way]);
            let seen: Vec<_> = self.sees().lines().map(without_focus).collect();
            left.retain(|line| !seen.contains(line));
        }
        assert_eq!(left, [""; 0], "never seen");
    }

    /// Where the parts are, as the player sees them.
    pub fn places(&self) -> Places {
        let mut screen = self.text.clone();
        screen.draw(self.host.shown().as_ref(), &Theme::CALM);
        screen.places().unwrap()
    }

    /// Presses the mouse in the middle of where a part was, and gives what the owner hears.
    pub fn press_at(&mut self, part: &str, places: &Places) -> Vec<UiAnswer> {
        let rect = places.parts[&part.into()];
        let at = [rect.left + rect.width / 2.0, rect.top + rect.height / 2.0];
        self.host.press(at);
        self.host.release();
        self.host.answers()
    }
}

/// A line of the text as it is when nothing in it has the focus.
fn without_focus(line: &str) -> String {
    line.replace("> [", "  [").trim().to_owned()
}

fn small(number: usize) -> f32 {
    f32::from(u16::try_from(number).unwrap())
}
