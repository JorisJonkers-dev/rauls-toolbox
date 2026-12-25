// SPDX-License-Identifier: GPL-3.0-only

//! What the player holds, and what of it does an action.

use std::collections::{BTreeMap, BTreeSet};

use crate::action::{ActionDef, ActionId, InputContext};
use crate::bridge::Gives;
use crate::control::{ActionKind, Binding, Control, RawInput, Side};
use crate::map::InputMap;

/// How far a stick has to go to press something, and how far back it may come before it lets go. The
/// two differ, so that a stick that trembles between them does not press again and again.
pub const PRESSES: f32 = 0.5;
const HOLDS: f32 = 0.4;
/// A stick that is nearer to the middle is at rest.
const RESTS: f32 = 0.1;

/// What happened to an action.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ActionChange {
    /// It is pressed.
    Pressed,
    /// It is no longer pressed.
    Released,
    /// It stands here now, from -1 to 1, and stays there until it is told otherwise.
    At(f32),
    /// It moved so far, once. It is the way of the mouse since the last tick.
    Moved(f32),
}

/// Something that changes what a player does: the input of a device, or the engine that goes from
/// one context to another. A list of them is a recording of the input.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum InputChange {
    /// A device tells something.
    Device(RawInput),
    /// The player does something else from now on, such as looking at a menu.
    Context(InputContext),
}

pub type Events = Vec<(ActionId, ActionChange)>;

/// Where a control stands that is not at rest.
#[derive(Debug, Clone, Copy)]
struct Away {
    at: f32,
    /// It was held over a change of the context, so it does nothing until it was at rest.
    spent: bool,
}

/// What the player holds.
#[derive(Debug, Clone, Default)]
pub struct Held {
    context: InputContext,
    away: BTreeMap<Control, Away>,
    /// The actions that are pressed.
    pressed: BTreeSet<ActionId>,
    /// Where an axis was when a tick was last told.
    told: BTreeMap<ActionId, f32>,
    /// How far the mouse moved an axis since then.
    moved: BTreeMap<ActionId, f32>,
}

impl Held {
    pub const fn context(&self) -> InputContext {
        self.context
    }

    /// Takes a change in and says what it does at once. Where an axis stands is told by
    /// [`Held::for_tick`].
    pub fn hear(&mut self, map: &InputMap, change: InputChange) -> Events {
        match change {
            InputChange::Context(context) if context == self.context => Events::new(),
            InputChange::Context(context) => {
                let events = self.let_go();
                self.context = context;
                events
            }
            InputChange::Device(RawInput::Button { control, down }) => {
                self.put(map, control, f32::from(u8::from(down)))
            }
            InputChange::Device(RawInput::Stick { control, at }) => {
                self.put(map, control, at.clamp(-1.0, 1.0))
            }
            InputChange::Device(RawInput::Moved { control, by }) => {
                let mut events = Events::new();
                for (def, bindings) in self.actions(map, ActionKind::Axis) {
                    let moves = bindings.iter().any(|binding| binding.control == control);
                    if moves && by.is_finite() {
                        if !is_told(def) {
                            *self.moved.entry(def.id.clone()).or_default() += by;
                        } else if by.abs() > 0.0 {
                            events.push((def.id.clone(), ActionChange::Moved(by)));
                        }
                    }
                }
                events
            }
            InputChange::Device(RawInput::Gone(device)) => {
                let controls: Vec<_> = self.away.keys().copied().collect();
                let gone = controls.into_iter().filter(|one| one.device() == device);
                gone.flat_map(|control| self.put(map, control, 0.0))
                    .collect()
            }
        }
    }

    /// Where every axis stands that stands somewhere else than the tick before knew, and how far the
    /// mouse went since then. Call it once for a tick.
    pub fn for_tick(&mut self, map: &InputMap) -> Events {
        let mut events = Events::new();
        for (def, bindings) in self.actions(map, ActionKind::Axis) {
            let at = self.at(bindings);
            let before = self.told.insert(def.id.clone(), at).unwrap_or_default();
            if before.to_bits() != at.to_bits() {
                events.push((def.id.clone(), ActionChange::At(at)));
            }
        }
        events.extend(self.take_moved());
        events
    }

    /// Where the actions stand that another crate reads, without those at rest.
    pub fn standing(&self, map: &InputMap) -> BTreeMap<ActionId, f32> {
        let axes = self.actions(map, ActionKind::Axis);
        let axes = axes.map(|(def, bindings)| (def, self.at(bindings)));
        let buttons = self.actions(map, ActionKind::Button);
        let pressed = |def: &ActionDef| f32::from(u8::from(self.pressed.contains(&def.id)));
        let buttons = buttons.map(|(def, _)| (def, pressed(def)));
        axes.chain(buttons)
            .filter(|(def, at)| is_told(def) && at.abs() > 0.0)
            .map(|(def, at)| (def.id.clone(), at))
            .collect()
    }

    /// Lets go of everything. What the player still holds does nothing until it was at rest.
    pub fn let_go(&mut self) -> Events {
        for away in self.away.values_mut() {
            away.spent = true;
        }
        let pressed = std::mem::take(&mut self.pressed).into_iter();
        let mut events: Events = pressed.map(|id| (id, ActionChange::Released)).collect();
        events.extend(self.take_moved());
        let told = std::mem::take(&mut self.told).into_iter();
        let not_at_rest = told.filter(|(_, at)| at.abs() > 0.0);
        events.extend(not_at_rest.map(|(id, _)| (id, ActionChange::At(0.0))));
        events
    }

    fn take_moved(&mut self) -> Events {
        let moved = std::mem::take(&mut self.moved).into_iter();
        let moved = moved.filter(|(_, by)| by.abs() > 0.0);
        moved
            .map(|(id, by)| (id, ActionChange::Moved(by)))
            .collect()
    }

    /// A control stands here now. Says which actions are pressed or released by it.
    fn put(&mut self, map: &InputMap, control: Control, at: f32) -> Events {
        // A number that is none is at rest too.
        if at.abs() >= RESTS {
            let away = self.away.entry(control);
            away.or_insert(Away { at, spent: false }).at = at;
        } else {
            self.away.remove(&control);
        }
        let mut events = Events::new();
        for (def, bindings) in self.actions(map, ActionKind::Button) {
            if bindings.iter().all(|binding| binding.control != control) {
                continue;
            }
            let was = self.pressed.contains(&def.id);
            let is = bindings.iter().any(|binding| self.presses(*binding, was));
            if is && !was {
                self.pressed.insert(def.id.clone());
                events.push((def.id.clone(), ActionChange::Pressed));
            } else if was && !is {
                self.pressed.remove(&def.id);
                events.push((def.id.clone(), ActionChange::Released));
            }
        }
        events
    }

    /// The actions of a kind that can be done now, each with what does it.
    fn actions<'a>(
        &self,
        map: &'a InputMap,
        kind: ActionKind,
    ) -> impl Iterator<Item = (&'a ActionDef, &'a [Binding])> + use<'a> {
        let context = self.context;
        let now = move |def: &ActionDef| def.context == context && def.kind == kind;
        map.iter().filter(move |(def, _)| now(def))
    }

    /// Where a control stands, when it counts.
    fn stands(&self, control: Control) -> f32 {
        let away = self.away.get(&control).filter(|away| !away.spent);
        away.map_or(0.0, |away| away.at)
    }

    /// Whether a button action is pressed by this. `was` says whether it was pressed before.
    fn presses(&self, binding: Binding, was: bool) -> bool {
        let far = if was { HOLDS } else { PRESSES };
        let at = self.stands(binding.control);
        match binding.side {
            Some(Side::Less) => -at >= far,
            Some(Side::More) | None => at >= far,
        }
    }

    /// Where an axis action stands that these move.
    fn at(&self, bindings: &[Binding]) -> f32 {
        let at = bindings.iter().map(|binding| self.pull(*binding));
        at.sum::<f32>().clamp(-1.0, 1.0)
    }

    /// How far this moves an axis action.
    fn pull(&self, binding: Binding) -> f32 {
        let at = self.stands(binding.control);
        match binding.side {
            Some(Side::Less) => -at,
            Some(Side::More) | None => at,
        }
    }
}

/// Whether the crate that declared the action reads it by itself.
fn is_told(def: &ActionDef) -> bool {
    matches!(def.gives, Gives::Told)
}
