// SPDX-License-Identifier: GPL-3.0-only

//! The wrist computer: a key opens it on the section on which it was closed, and it shows what whoever has the simulation knows.
//!
//! What it shows is worked out only while it is open. So whoever fills [`Wrist::known`] asks [`Wrist::is_open`] first, and a closed
//! one costs the look at two flags in a frame.
//!
//! The same key switches the light of the device when it is held. Whoever has the scene asks [`Wrist::is_lit`] and hangs the lamp up.

#![expect(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]

use std::time::Duration;

use bevy::ecs::change_detection::DetectChanges;
use bevy::ecs::message::{Message, MessageReader, MessageWriter};
use bevy::ecs::resource::Resource;
use bevy::ecs::system::{Res, ResMut};
use bevy::time::{Real, Time};
use nvengine_input::{Act, ActionChange, ActionDef, ActionId, Acts, InputContext};
use nvengine_loop::RunningGame;
use nvengine_ui::screens::wrist::{self, Known, Section, Sort, Wish};
use nvengine_ui::{NodeId, Owner};

use crate::engine_menus::{close, open_own, update};
use crate::menus::{Answered, Menus};

/// Opens it while the player plays.
const OPEN: &str = "play.wrist";
/// Closes it. It is the same key, so that one key does both.
const CLOSE: &str = "menu.wrist";
/// So long somebody holds the key for the light. That a held key does it is `[documented]`, claim C2 of
/// `specs/menus/wrist-computer.md`; how long is a choice of this engine.
const HOLDS: Duration = Duration::from_millis(350);
/// Drops the thing with the focus.
const DROP: &str = "menu.drop";

/// The actions. That Tab opens and closes it, and that a click with the right button drops a thing, is as in both games:
/// `[documented]`, claims C2 and C20 of `specs/menus/wrist-computer.md`. The buttons of a controller are a choice of this engine.
pub fn actions() -> [ActionDef; 3] {
    let button = |id, context, name, about, keys| {
        ActionDef::button(ActionId::new(id), context, name, about, keys).told()
    };
    [
        button(
            OPEN,
            InputContext::Play,
            "Wrist computer",
            "Opens the pages with your items, your stats and your data. Hold it for the light.",
            "key:Tab pad:East",
        ),
        button(
            CLOSE,
            InputContext::Menu,
            "Close wrist computer",
            "Closes the pages with your items, your stats and your data.",
            "key:Tab",
        ),
        button(
            DROP,
            InputContext::Menu,
            "Drop item",
            "Drops the item that is marked in the list of your items.",
            "key:KeyQ mouse:Right pad:LeftTrigger2",
        ),
    ]
}

/// The wrist computer of the player at this machine.
#[derive(Resource, Debug, Default)]
// state: presentation
pub struct Wrist {
    /// What there is to show. Whoever has the simulation keeps it as it is, for as long as it is open.
    pub known: Known,
    /// A line about what the player just wanted. It goes when he goes on to another row.
    pub said: Option<String>,
    /// The section that is open.
    open: Option<Section>,
    /// Whether its menu is there already.
    is_shown: bool,
    /// The row with the focus when it was drawn last.
    row: Option<NodeId>,
    /// The row of the quest whose objectives the page shows while the focus is on one of them: the one whose row had
    /// the focus last.
    quest: Option<NodeId>,
    /// Since when the key is held, as long as nothing followed from it.
    held: Option<Duration>,
    /// Whether its light is on.
    is_lit: bool,
    /// The section, the page of each of them, and the order of the things, as they were when it was closed.
    section: Section,
    pages: [Option<NodeId>; 3],
    sort: Sort,
}

impl Wrist {
    /// Whether it is open.
    #[must_use]
    pub const fn is_open(&self) -> bool {
        self.open.is_some()
    }

    /// Whether its light is on.
    #[must_use]
    pub const fn is_lit(&self) -> bool {
        self.is_lit
    }

    /// Opens it on the section on which it was closed.
    pub fn open(&mut self) {
        self.open.get_or_insert(self.section);
    }

    /// The key is held: a short press opens it, a long one switches the light, and that already while it is held.
    fn waits(&mut self, now: Duration, is_over: bool, plays: bool) {
        let since = *self.held.get_or_insert(now);
        if !plays {
            self.held = None;
        } else if now.saturating_sub(since) >= HOLDS {
            self.held = None;
            self.is_lit = !self.is_lit;
        } else if is_over {
            self.held = None;
            self.open();
        }
    }

    /// The section goes, and this one comes in its place, or none.
    fn turn(&mut self, menus: &mut Menus, to: Option<Section>) {
        if let Some(section) = self.open.take() {
            let id = section.id();
            if menus.0.top() == Some((&Owner::Engine, &id)) {
                self.pages[section as usize] = menus.0.page().cloned();
            }
            close(menus, id);
            self.section = to.unwrap_or(section);
        }
        self.open = to;
        self.is_shown = false;
        self.said = None;
        self.row = None;
        self.quest = None;
        if to.is_none() {
            // Nobody keeps it any more, and it can be much.
            self.known = Known::default();
        }
    }
}

/// The player wants something with a thing that he carries.
#[derive(Message, Debug, Clone, PartialEq, Eq)]
pub struct WithThing {
    /// The key that whoever fills [`Known::things`] gave it.
    pub key: String,
    /// What he wants.
    pub does: Does,
}

/// The player wants to follow the quest with this key.
#[derive(Message, Debug, Clone, PartialEq, Eq)]
pub struct WithQuest {
    /// The key that whoever fills [`Known::quests`] gave it.
    pub key: String,
}

/// What a player does with a thing in the list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Does {
    /// He uses it, puts it on or takes it into his hands.
    Use,
    /// He drops one.
    Drop,
}

/// Whether this happened to the key for this.
fn has(acts: &Acts, name: &'static str, change: ActionChange) -> bool {
    acts.0.contains(&Act::Change(ActionId::new(name), change))
}

/// Whether the player pressed the key for this.
fn is_pressed(acts: &Acts, name: &'static str) -> bool {
    has(acts, name, ActionChange::Pressed)
}

/// Opens it, closes it and drops things with the keys for that. It is marked as open before its menu is there, so that whoever
/// fills it does so first.
pub fn hear(
    acts: Res<'_, Acts>,
    mut menus: ResMut<'_, Menus>,
    game: Option<Res<'_, RunningGame>>,
    time: Option<Res<'_, Time<Real>>>,
    mut wrist: ResMut<'_, Wrist>,
    mut wants: MessageWriter<'_, WithThing>,
) {
    let Some(section) = wrist.open else {
        let is_held = is_pressed(&acts, OPEN) || wrist.held.is_some();
        let plays = game.is_some() && !menus.0.is_open();
        if game.is_none() && wrist.is_lit {
            wrist.is_lit = false;
        }
        if is_held {
            let now = time.map_or(Duration::ZERO, |time| time.elapsed());
            let is_over = has(&acts, OPEN, ActionChange::Released);
            wrist.waits(now, is_over, plays);
        }
        return;
    };
    if menus.0.top() != Some((&Owner::Engine, &section.id())) {
        return;
    }
    if is_pressed(&acts, CLOSE) {
        wrist.turn(&mut menus, None);
    } else if is_pressed(&acts, DROP)
        && let Some(key) = menus.0.focus().and_then(wrist::thing_of)
    {
        let key = key.to_owned();
        let does = Does::Drop;
        wants.write(WithThing { key, does });
    }
}

/// Does what the player wants there, and shows what is other than before.
pub fn follow(
    mut answers: MessageReader<'_, '_, Answered>,
    mut menus: ResMut<'_, Menus>,
    game: Option<Res<'_, RunningGame>>,
    mut wrist: ResMut<'_, Wrist>,
    mut wants: MessageWriter<'_, WithThing>,
    mut follows: MessageWriter<'_, WithQuest>,
) {
    if wrist.open.is_none() {
        answers.clear();
        return;
    }
    let texts = menus.0.texts();
    for Answered(answer) in answers.read() {
        match Wish::of(answer) {
            Some(Wish::Close) => wrist.turn(&mut menus, None),
            Some(Wish::Turn(to)) => wrist.turn(&mut menus, Some(to)),
            Some(Wish::Sort(sort)) => wrist.sort = sort,
            Some(Wish::Use(key)) => {
                let does = Does::Use;
                wants.write(WithThing { key, does });
            }
            Some(Wish::Follow(key)) => {
                follows.write(WithQuest { key });
            }
            None => {}
        }
    }
    let Some(section) = wrist.open else { return };
    let id = section.id();
    let has_it = |menus: &Menus| menus.0.has(&Owner::Engine, &id);
    if game.is_none() || (wrist.is_shown && !has_it(&menus)) {
        // The game ended, or another one was loaded.
        wrist.turn(&mut menus, None);
        return;
    }
    let menu = |wrist: &Wrist, page: Option<&NodeId>| {
        let shown = wrist::Wrist {
            section,
            page,
            focus: wrist.row.as_ref(),
            quest: wrist.quest.as_ref(),
            sort: wrist.sort,
            said: wrist.said.as_deref(),
            known: &wrist.known,
        };
        wrist::menu(texts, &shown)
    };
    let is_new = !wrist.is_shown;
    if is_new {
        let page = wrist.pages[section as usize].as_ref();
        open_own(&mut menus, menu(&wrist, page));
        wrist.is_shown = true;
    }
    let is_on_top = menus.0.top() == Some((&Owner::Engine, &id));
    let has_moved = is_on_top && menus.0.focus() != wrist.row.as_ref();
    if has_moved {
        wrist.row = menus.0.focus().cloned();
        // While the focus is on an objective, the page goes on showing the objectives of the quest whose row had the
        // focus last, so that the directions reach every one of them and lead back to its row.
        if let Some(row) = menus.0.focus()
            && wrist::quest_of(row).is_some()
        {
            wrist.quest = Some(row.clone());
        }
        if !is_new {
            wrist.said = None;
        }
    }
    // It is marked as changed too in the frame after this system changed it, which draws it once more and no more than that.
    if has_moved || wrist.is_changed() || menus.has_other_buttons(&id) {
        update(&mut menus, &id, || menu(&wrist, None));
    }
}

#[cfg(test)]
mod tests;
