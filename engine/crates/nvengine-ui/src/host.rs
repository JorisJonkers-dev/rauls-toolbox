// SPDX-License-Identifier: GPL-3.0-only

//! What is open, what has the focus, and what the player does with it.

mod face;
mod mouse;
mod open;
mod show;
mod writing;

use std::sync::Arc;

use face::Face;
use open::Open;

use crate::keys::Keys;
use crate::model::{MenuId, NodeId, Owner, PlayerId, UiAction, UiRequest};
use crate::parts::Kind;
use crate::places::{Direction, Places, usable};
use crate::texts::{ENGLISH, Texts};
use crate::theme::Theme;
use crate::tree::{Limits, UiProblem, UiTree};
use crate::value::Value;

/// What the player used last.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Device {
    /// A keyboard.
    #[default]
    Keyboard,
    /// A mouse.
    Mouse,
    /// A controller. A field gets a keyboard on the screen.
    Pad,
}

/// What a player did with a menu. It is no command: whoever owns the menu decides what follows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UiAnswer {
    /// Whose menu it is.
    pub owner: Owner,
    /// Who did it.
    pub player: PlayerId,
    /// The name of the menu.
    pub menu: MenuId,
    /// What was done.
    pub did: Did,
}

/// What a player did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Did {
    /// Used a part that has an action.
    Used {
        /// The part.
        node: NodeId,
        /// Its action.
        action: UiAction,
        /// The new value, of a part that has one.
        value: Option<Value>,
    },
    /// Wants the part to have the value again that it had at first.
    PutBack {
        /// The part.
        node: NodeId,
        /// Its action.
        action: UiAction,
    },
    /// Closed the menu. When the owner closes it, no answer comes.
    Closed,
}

/// What the player is writing. It is in the field with the focus of the menu on top.
#[derive(Debug, Clone, Default)]
struct Writing {
    text: String,
    /// The keyboard on the screen, when there is one.
    keys: Option<Box<Open>>,
    capitals: bool,
}

/// Every menu that is open for one player: which one is on top, what has the focus and what the player
/// does with it. All menus go through it, those of the engine too.
///
/// It knows no device. It is told where to go, what is pressed and where the mouse is, and it asks a
/// [`UiRenderer`] where the parts are.
#[derive(Debug, Clone)]
pub struct UiHost {
    player: PlayerId,
    texts: &'static Texts,
    device: Device,
    keys: Keys,
    /// The last one is on top.
    open: Vec<Open>,
    writing: Option<Writing>,
    /// The slider that the mouse holds.
    held: Option<NodeId>,
    answers: Vec<UiAnswer>,
    /// The next number of a menu.
    number: u64,
    places: Places,
    /// Whether the part with the focus has to come into view.
    reveal: bool,
    /// Whether something is other than what was drawn.
    changed: bool,
    /// What was drawn last.
    drawn: Option<Drawn>,
    face: Face,
}

/// What a picture depends on beside the menus themselves: which menu it is, how menus look and how large the screen is.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Drawn {
    menu: Option<u64>,
    theme: Theme,
    screen: Option<[f32; 2]>,
}

impl UiHost {
    /// The menus of this player. None is open.
    #[must_use]
    pub const fn new(player: PlayerId) -> Self {
        Self {
            player,
            texts: &ENGLISH,
            device: Device::Keyboard,
            keys: Keys::new(),
            open: Vec::new(),
            writing: None,
            held: None,
            answers: Vec::new(),
            number: 0,
            places: Places::new(),
            reveal: false,
            changed: true,
            drawn: None,
            face: Face::new(),
        }
    }

    /// Whose menus they are.
    #[must_use]
    pub const fn player(&self) -> PlayerId {
        self.player
    }

    /// The engine's own texts.
    #[must_use]
    pub const fn texts(&self) -> &'static Texts {
        self.texts
    }

    /// Does what an owner asks for.
    ///
    /// A new menu comes on top. That of a mod comes below those of the engine, and below the menu in
    /// which the player is writing. One of the engine is never hidden: it ends the writing, and the
    /// field has the text that it had before. A menu for another player is checked and not opened.
    ///
    /// # Errors
    ///
    /// Returns [`UiProblem`] when the menu is not one or is not there. Then nothing changes.
    pub fn handle(&mut self, from: &Owner, request: UiRequest) -> Result<(), UiProblem> {
        let at = |menu: &MenuId| self.open.iter().position(|open| open.is(from, menu));
        match request {
            UiRequest::Open(player, model) => {
                let mut new = Open::new(from.clone(), model, self.number)?;
                if player != self.player {
                    return Ok(());
                }
                let before = at(&new.model.id);
                let most = Limits::of(from).menus;
                let of_owner = self.open.iter().filter(|open| open.owner == *from);
                if before.is_none() && of_owner.count() >= most {
                    return Err(UiProblem::TooManyMenus(most));
                }
                self.number += 1;
                let mut writing = None;
                if let Some(before) = before {
                    if before + 1 == self.open.len() {
                        writing = self.writing.take();
                    }
                    let before = self.remove(before);
                    let focus = before.focused().cloned();
                    // It is the same menu for the player, so the focus stays where it was.
                    let (model, tree) = (new.model.clone(), new.tree.clone());
                    new = Open {
                        number: new.number,
                        ..before
                    };
                    new.becomes(model, tree);
                    writing = writing.filter(|_| new.writes_on(focus.as_ref()));
                }
                let of_engine = |open: &&Open| open.owner == Owner::Engine;
                let above = if *from == Owner::Engine {
                    0
                } else {
                    let of_engine = self.open.iter().rev().take_while(of_engine).count();
                    of_engine.max(usize::from(self.writing.is_some()))
                };
                self.open.insert(self.open.len() - above, new);
                if above == 0 {
                    self.writing = writing;
                    self.held = None;
                }
            }
            UiRequest::Update(menu, patch) => {
                let at = at(&menu).ok_or(UiProblem::NotOpen(menu))?;
                let limits = Limits::of(from);
                if patch.size() > limits.parts {
                    return Err(UiProblem::TooManyParts(limits.parts));
                }
                let is_seen = self.front().is_some_and(|open| {
                    let focus = open.focus;
                    focus.is_some_and(|part| self.places.is_seen(&open.tree, part))
                });
                let open = &mut self.open[at];
                let model = open
                    .model
                    .changed(patch)
                    .map_err(UiProblem::NothingToChange)?;
                let tree = Arc::new(UiTree::check(&model, limits)?);
                let focus = open.focused().cloned();
                open.becomes(model, tree);
                let same = open.focused() == focus.as_ref();
                let writes_on = open.writes_on(focus.as_ref());
                if at + 1 == self.open.len() {
                    if !writes_on {
                        self.writing = None;
                    }
                    // It stays in view, unless the player scrolled away from it.
                    self.reveal |= !same || is_seen;
                }
                self.changed = true;
                return Ok(());
            }
            UiRequest::Close(menu) => {
                let at = at(&menu).ok_or(UiProblem::NotOpen(menu))?;
                self.remove(at);
            }
        }
        self.touch();
        Ok(())
    }

    fn remove(&mut self, at: usize) -> Open {
        if at + 1 == self.open.len() {
            self.writing = None;
            self.held = None;
        }
        self.open.remove(at)
    }

    fn touch(&mut self) {
        if let Some(open) = self.front_mut() {
            open.sees_the_names();
        }
        self.changed = true;
        self.reveal = true;
    }

    /// Whether a menu is open.
    #[must_use]
    pub const fn is_open(&self) -> bool {
        !self.open.is_empty()
    }

    /// Whether the menu with this name is open, also below others.
    #[must_use]
    pub fn has(&self, owner: &Owner, menu: &MenuId) -> bool {
        self.open.iter().any(|open| open.is(owner, menu))
    }

    /// The owner and the name of the menu on top.
    #[must_use]
    pub fn top(&self) -> Option<(&Owner, &MenuId)> {
        self.open.last().map(|open| (&open.owner, &open.model.id))
    }

    /// The page that is shown in the menu on top, when it has pages. Where a page has pages again, it is the outer one.
    #[must_use]
    pub fn page(&self) -> Option<&NodeId> {
        let parts = self.open.last()?.tree.parts();
        let page = parts.iter().find_map(|part| match part.kind {
            Kind::Tabs { shown, .. } => part.children.get(shown),
            _ => None,
        })?;
        Some(&parts[*page].id)
    }

    /// The part that has the focus in what is on top.
    #[must_use]
    pub fn focus(&self) -> Option<&NodeId> {
        self.front()?.focused()
    }

    /// Whether the player writes into a field with a keyboard, so that a key is a letter.
    #[must_use]
    pub const fn takes_letters(&self) -> bool {
        matches!(&self.writing, Some(Writing { keys: None, .. }))
    }

    /// What the player did since the last call, the oldest first.
    pub fn answers(&mut self) -> Vec<UiAnswer> {
        std::mem::take(&mut self.answers)
    }

    /// The player uses this device now. A field that is written in gets a keyboard on the screen for a
    /// controller, and loses it for a keyboard.
    pub fn use_device(&mut self, device: Device) {
        if std::mem::replace(&mut self.device, device) == device {
            return;
        }
        let Some(writing) = &mut self.writing else {
            return;
        };
        match device {
            Device::Pad if writing.keys.is_none() => self.show_keys(),
            Device::Keyboard if writing.keys.is_some() => {
                writing.keys = None;
                self.touch();
            }
            _ => {}
        }
    }

    /// What the player used last.
    #[must_use]
    pub const fn device(&self) -> Device {
        self.device
    }

    /// These keys do the steps now, so the menus name them.
    pub fn use_keys(&mut self, keys: Keys) {
        if self.keys != keys {
            self.keys = keys;
            self.changed = true;
        }
    }

    /// Wants the part with the focus to be as it was at first, when it is not. Its owner does it.
    pub fn put_back(&mut self) {
        if self.writing.is_some() || self.is_locked() || self.comes_back() {
            return;
        }
        let part = self.front().and_then(|open| {
            let part = &open.tree.parts()[open.focus?];
            part.changed.then_some(part)
        });
        if let Some(part) = part
            && let Some(action) = part.action.clone()
        {
            let node = part.id.clone();
            self.answer(Did::PutBack { node, action });
        }
    }

    /// Uses a button of the menu on top by its name, wherever the focus is, as a key of its own does. A menu without such a
    /// button does nothing.
    pub fn use_button(&mut self, name: &NodeId) {
        if self.writing.is_some() {
            return;
        }
        let part = self.front().and_then(|open| {
            let at = open.tree.find(name)?;
            let part = &open.tree.parts()[at];
            let is_button = matches!(part.kind, Kind::Button { .. }) && !part.locked;
            (is_button && usable(&open.tree).any(|one| one == at)).then_some(part)
        });
        if let Some(part) = part
            && let Some(action) = part.action.clone()
        {
            let node = part.id.clone();
            let value = None;
            self.answer(Did::Used {
                node,
                action,
                value,
            });
        }
    }

    /// What the player sees: the keyboard on the screen, or the menu on top.
    fn front(&self) -> Option<&Open> {
        let keys = self
            .writing
            .as_ref()
            .and_then(|writing| writing.keys.as_deref());
        keys.or(self.open.last())
    }

    fn front_mut(&mut self) -> Option<&mut Open> {
        let keys = self
            .writing
            .as_mut()
            .and_then(|writing| writing.keys.as_deref_mut());
        keys.or(self.open.last_mut())
    }

    fn focus_kind(&self) -> Option<&Kind> {
        let open = self.front()?;
        Some(&open.tree.parts()[open.focus?].kind)
    }

    /// Whether nothing happens now with the part that has the focus.
    fn is_locked(&self) -> bool {
        let locked = |open: &Open| open.focus.map(|part| open.tree.parts()[part].locked);
        self.front().and_then(locked).unwrap_or_default()
    }

    /// Goes to the next part in a direction. To the left and to the right a slider and a choice change
    /// their value instead.
    pub fn navigate(&mut self, direction: Direction) {
        if self.takes_letters() {
            return;
        }
        let ahead = match direction {
            Direction::Left => false,
            Direction::Right => true,
            Direction::Up | Direction::Down => return self.go(direction),
        };
        let new = match self.focus_kind() {
            _ if self.is_locked() => return self.go(direction),
            Some(Kind::Slider { .. }) => self.stepped(ahead),
            Some(Kind::Choice {
                options, chosen, ..
            }) => {
                let next = if ahead {
                    chosen + 1
                } else {
                    chosen.wrapping_sub(1)
                };
                options.get(next).map(|option| option.clone().into())
            }
            _ => return self.go(direction),
        };
        if let Some(value) = new
            && !self.comes_back()
        {
            self.change(value);
        }
    }

    /// Brings the part with the focus back when the player scrolled it out of view, and says whether it
    /// was. Nobody uses a part without seeing it.
    fn comes_back(&mut self) -> bool {
        let is_away = self.is_away();
        if is_away {
            self.touch();
        }
        is_away
    }

    /// Whether the part with the focus is scrolled out of view.
    fn is_away(&self) -> bool {
        let is_away = |open: &Open| {
            open.focus
                .is_some_and(|part| self.places.is_hidden(&open.tree, part))
        };
        self.front().is_some_and(is_away)
    }

    fn go(&mut self, direction: Direction) {
        let Some(from) = self.front().and_then(|open| open.focus) else {
            return;
        };
        if self.is_beyond(from, direction) && self.read_on(from, direction) {
            return;
        }
        let Some(next) = self.next(from, direction) else {
            // There is nothing to go to, but there can be something to read.
            self.read_on(from, direction);
            return;
        };
        if !self.is_in_list_of(from, next) && self.read_on(from, direction) {
            return;
        }
        if let Some(open) = self.front_mut() {
            open.focus = Some(next);
            open.show_page(next);
        }
        self.touch();
    }

    /// The name of the page that is shown, for somebody who comes to its row of names from elsewhere: the way there turns no page.
    fn shown_beside(&self, from: usize, name: usize) -> Option<usize> {
        let parts = self.front()?.tree.parts();
        let tabs = parts[name]
            .parent
            .filter(|_| parts[name].parent != parts[from].parent)?;
        let Kind::Tabs { shown, .. } = parts[tabs].kind else {
            return None;
        };
        let page = *parts[tabs].children.get(shown)?;
        parts[page].is_used().then_some(page)
    }

    /// The part to which a direction leads from this one.
    fn next(&self, from: usize, direction: Direction) -> Option<usize> {
        let tree = &self.front()?.tree;
        let places = &self.places;
        let page_of = |part: usize| tree.parts()[part].parent;
        let is_page = |part: usize| matches!(tree.parts()[part].kind, Kind::Page { .. });
        // The way down from the name of a page leads into it, unless the page is above its name.
        let inside = usable(tree)
            .find(|&part| tree.around(part).any(|one| one == from))
            .filter(|_| is_page(from) && direction == Direction::Down);
        let inside = inside.filter(|&inside| {
            let tabs = page_of(from);
            !tabs.is_some_and(|tabs| places.is_column(tree, tabs))
                && !places.is_above(tree, inside, from)
        });
        let next = inside.or_else(|| places.next(tree, from, direction));
        // To the sides these change their value, so the way out of a row is up and down.
        let has_sides = !self.is_locked()
            && matches!(
                tree.parts()[from].kind,
                Kind::Slider { .. } | Kind::Choice { .. }
            );
        let next = next.or_else(|| {
            let next = || Places::new().next(tree, from, direction);
            let is_out = matches!(direction, Direction::Up | Direction::Down);
            (has_sides && is_out).then(next).flatten()
        });
        next.map(|part| {
            // The way out of it leads to its own name, also when that of another one is nearer.
            let mut own = tree.around(from).filter(|_| is_page(part));
            own.find(|&page| page_of(page) == page_of(part))
                .or_else(|| self.shown_beside(from, part))
                .unwrap_or(part)
        })
    }

    /// Goes to the next page or to the one before. In a menu without pages it goes some parts further.
    pub fn turn(&mut self, ahead: bool) {
        /// How many parts are a page in a menu without pages.
        const FURTHER: usize = 8;
        if self.takes_letters() {
            return;
        }
        let Some(open) = self.front_mut() else {
            return;
        };
        let next = |at: usize, by: usize| {
            if ahead {
                at + by
            } else {
                at.saturating_sub(by)
            }
        };
        if let Some(tabs) = open.tabs() {
            let part = &open.tree.parts()[tabs];
            let Kind::Tabs { shown, .. } = part.kind else {
                return;
            };
            if let Some(&page) = part
                .children
                .get(next(shown, 1))
                .filter(|_| next(shown, 1) != shown)
            {
                open.show_page(page);
                open.enter(page);
            }
        } else {
            let list = |part: usize| open.tree.scrolled_by(part).next();
            let same = open.focus.and_then(list);
            let can = usable(&open.tree).filter(|&part| list(part) == same);
            let can: Vec<_> = can.collect();
            let at = can.iter().position(|part| Some(*part) == open.focus);
            let to = next(at.unwrap_or_default(), FURTHER).min(can.len().saturating_sub(1));
            open.focus = can.get(to).copied();
        }
        self.touch();
    }

    /// Uses the part that has the focus, or brings it back into view. While the player writes with a keyboard, it keeps the text.
    pub fn activate(&mut self) {
        if self.takes_letters() {
            return self.keep();
        }
        if self.comes_back() || self.is_locked() {
            return;
        }
        let new = match self.focus_kind() {
            Some(Kind::Button { .. } | Kind::Unknown { .. }) => return self.press_button(),
            Some(Kind::Switch { on, .. }) => (!on).into(),
            Some(Kind::Choice {
                options, chosen, ..
            }) => options[(chosen + 1) % options.len()].clone().into(),
            Some(Kind::Field { value, .. }) => {
                let text = value.clone();
                self.writing = Some(Writing {
                    text,
                    ..Writing::default()
                });
                if self.device == Device::Pad {
                    self.show_keys();
                }
                return self.touch();
            }
            Some(Kind::Page { .. }) => {
                if let Some(open) = self.front_mut()
                    && let Some(page) = open.focus
                {
                    open.show_page(page);
                    open.enter(page);
                }
                return self.touch();
            }
            _ => return,
        };
        self.change(new);
    }

    /// Leaves what is on top: the keyboard on the screen, the field that is written in, the page, or the menu.
    /// Nothing that was written counts then. The owner of a menu is told that it closed. A menu of the
    /// engine can say what happens instead, with an action of its first part, and then it stays open.
    pub fn back(&mut self) {
        if self.writing.take().is_some() {
            return self.touch();
        }
        if let Some(open) = self.open.last_mut()
            && let Some(page) = open.page_before()
        {
            open.focus = Some(page);
            return self.touch();
        }
        if let Some((node, action)) = self.open.last().and_then(Open::steps_back) {
            let value = None;
            return self.answer(Did::Used {
                node,
                action,
                value,
            });
        }
        if !self.open.is_empty() {
            let open = self.remove(self.open.len() - 1);
            self.answers.push(UiAnswer {
                owner: open.owner,
                player: self.player,
                menu: open.model.id,
                did: Did::Closed,
            });
            self.touch();
        }
    }

    fn press_button(&mut self) {
        let Some(open) = self.front() else { return };
        let Some(part) = open.focus.map(|part| &open.tree.parts()[part]) else {
            return;
        };
        let Some(action) = part.action.clone() else {
            return;
        };
        if self.writing.is_some() {
            return self.press_key(&action);
        }
        let did = Did::Used {
            node: part.id.clone(),
            action,
            value: None,
        };
        self.answer(did);
    }

    fn answer(&mut self, did: Did) {
        if let Some(open) = self.open.last() {
            self.answers.push(UiAnswer {
                owner: open.owner.clone(),
                player: self.player,
                menu: open.model.id.clone(),
                did,
            });
        }
    }

    /// Gives the part with the focus another value, and tells the owner.
    fn change(&mut self, value: Value) {
        let Some(open) = self.open.last_mut() else {
            return;
        };
        let Some(at) = open.focus else { return };
        let before = open.tree.parts()[at].kind.state();
        let Some((name, _)) = before else { return };
        Arc::make_mut(&mut open.tree).set(&mut open.model, at, name, value);
        let part = &open.tree.parts()[at];
        let now = part.kind.state();
        if now == before {
            return;
        }
        let used = part.action.clone().map(|action| Did::Used {
            node: part.id.clone(),
            action,
            value: now.map(|(_, value)| value),
        });
        self.changed = true;
        if let Some(did) = used {
            self.answer(did);
        }
    }

    /// The value of the slider with the focus after one step.
    fn stepped(&self, ahead: bool) -> Option<Value> {
        let Some(&Kind::Slider {
            value,
            least,
            most,
            step,
            ..
        }) = self.focus_kind()
        else {
            return None;
        };
        let [value, least, step] = [value, least, step].map(i128::from);
        let steps = (value - least).div_euclid(step);
        // A value between two steps goes to the nearest one on that side.
        let between = i128::from((value - least).rem_euclid(step) != 0);
        let steps = if ahead {
            steps + 1
        } else {
            steps - 1 + between
        };
        Some(at_step(steps, [least, most.into(), step]).into())
    }
}

/// The value of a slider after this many steps from its least one.
fn at_step(steps: i128, [least, most, step]: [i128; 3]) -> i64 {
    let value = least
        .saturating_add(steps.saturating_mul(step))
        .clamp(least, most);
    i64::try_from(value).expect("it is between two of them")
}

#[cfg(test)]
mod tests;
